use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use slot_gfx::{Compositor, TexId};
use slot_store::Cart;
use slot_ui::shelf_life::{apply_look_labelled, film_of, seed_of, Look, Money};
use slot_ui::{cart_face_with, cart_interior, shows_interior, CartFace};

use crate::app::{App, FaceWant};
use crate::label_cache::label_art;

const WORKERS: usize = 2;

/// How long a wrapped cart sits selected before its film is drawn ahead of time, so running
/// along the shelf draws none.
const FILM_REST: Duration = Duration::from_millis(250);

type Key = (usize, usize);

/// A cart's face and, for a clear GBA cart, the game-coloured inside it is drawn over.
type Built = (Key, CartFace, Option<CartFace>);

/// A cart and how it has been kept: a face is built for both.
type Job = (Cart, Look);

#[derive(Default)]
struct Queue {
    jobs: VecDeque<(Key, Job)>,
    closed: bool,
}

type Shared = Arc<(Mutex<Queue>, Condvar)>;

#[derive(Default)]
struct Building {
    carts: HashMap<Key, Job>,
    outdated: HashSet<Key>,
}

impl Building {
    fn start(&mut self, key: Key, cart: &Job) -> bool {
        match self.carts.get(&key) {
            None => {
                self.carts.insert(key, cart.clone());
                true
            }
            Some(building) => {
                if building != cart {
                    self.outdated.insert(key);
                }
                false
            }
        }
    }

    fn unqueue(&mut self, key: Key) {
        self.carts.remove(&key);
        self.outdated.remove(&key);
    }

    fn finish(&mut self, key: Key, seated: Option<&Job>) -> bool {
        let built = self.carts.remove(&key);
        !self.outdated.remove(&key) && built.as_ref() == seated
    }
}

/// A wrapped cart's film alone, and the cart without it.
struct Film {
    job: Job,
    film: CartFace,
    bare: CartFace,
    interior: Option<CartFace>,
}

/// Draws films on a thread of its own: on the handheld one takes most of the rip's half
/// second, which the shelf used to spend stopped, with only the rip's end left to show.
struct Films {
    jobs: Sender<Job>,
    made: Receiver<Film>,
    asked: Option<Job>,
    ready: Option<Film>,
    resting: Option<(Job, Instant)>,
}

impl Films {
    fn spawn(root: PathBuf) -> Films {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (outbox, made) = mpsc::channel();
        let spawned = thread::Builder::new()
            .name("slot-films".into())
            .spawn(move || {
                while let Ok(mut job) = inbox.recv() {
                    // Only the newest matters.
                    while let Ok(newer) = inbox.try_recv() {
                        job = newer;
                    }
                    if outbox.send(film_job(job, &root)).is_err() {
                        return;
                    }
                }
            });
        if let Err(e) = spawned {
            eprintln!("slot: cart films: worker thread failed to start: {e}");
        }
        Films {
            jobs,
            made,
            asked: None,
            ready: None,
            resting: None,
        }
    }

    /// Ask for `want`'s film once it has sat still, or at once if it's being torn. The film
    /// comes back when it's torn and ready.
    fn tend(&mut self, want: Option<Job>, tearing: bool, now: Instant) -> Option<Film> {
        while let Ok(film) = self.made.try_recv() {
            if self.asked.as_ref() == Some(&film.job) {
                self.asked = None;
            }
            self.ready = Some(film);
        }
        let Some(want) = want else {
            self.resting = None;
            return None;
        };
        if self.ready.as_ref().is_some_and(|f| f.job == want) {
            return tearing.then(|| self.ready.take()).flatten();
        }
        if self.asked.as_ref() == Some(&want) {
            return None;
        }
        let since = match &self.resting {
            Some((job, since)) if *job == want => *since,
            _ => {
                self.resting = Some((want.clone(), now));
                now
            }
        };
        if (tearing || now.duration_since(since) >= FILM_REST)
            && self.jobs.send(want.clone()).is_ok()
        {
            self.asked = Some(want);
        }
        None
    }
}

fn film_job((cart, look): Job, root: &Path) -> Film {
    let film = film_of(
        &cart_face_with(&cart, None),
        seed_of(&cart),
        Money::of_cart(&cart),
    );
    let bare = looked(
        cart_face_with(&cart, label_art(root, &cart)),
        &cart,
        look,
        root,
    );
    let interior = shows_interior(&cart).then(|| cart_interior(&cart));
    Film {
        job: (cart, look),
        film,
        bare,
        interior,
    }
}

pub struct CartFaces {
    queue: Shared,
    built: Receiver<Built>,
    building: Building,
    asked: Vec<FaceWant>,
    free: Vec<TexId>,
    films: Films,
}

impl CartFaces {
    pub fn spawn(root: PathBuf) -> Self {
        let queue: Shared = Arc::default();
        let (outbox, built) = mpsc::channel();
        let films = Films::spawn(root.clone());
        for n in 0..WORKERS {
            let (queue, outbox, root) = (queue.clone(), outbox.clone(), root.clone());
            let spawned = thread::Builder::new()
                .name(format!("slot-carts-{n}"))
                .spawn(move || work(&queue, &outbox, &root));
            if let Err(e) = spawned {
                eprintln!("slot: cart faces: worker thread failed to start: {e}");
            }
        }
        CartFaces {
            queue,
            built,
            building: Building::default(),
            asked: Vec::new(),
            free: Vec::new(),
            films,
        }
    }

    pub fn sync(&mut self, app: &mut App, compositor: &mut Compositor) {
        self.free.extend(app.shed_faces());
        while let Ok((key, face, interior)) = self.built.try_recv() {
            self.place(app, compositor, key, face, interior);
        }
        app.show_tears();
        self.tear(app, compositor);
        let wants = app.face_wants();
        if wants != self.asked {
            self.requeue(app, &wants);
            self.asked = wants;
        }
        let mut waiting: Vec<Key> = self
            .asked
            .iter()
            .filter(|w| w.on_screen)
            .map(|w| (w.shelf, w.index))
            .collect();
        while !waiting.is_empty() {
            let Ok((key, face, interior)) = self.built.recv() else {
                return;
            };
            waiting.retain(|k| *k != key);
            self.place(app, compositor, key, face, interior);
        }
    }

    /// The film and the cart under it go up together, so neither shows without the other.
    fn tear(&mut self, app: &mut App, compositor: &mut Compositor) {
        let want = app.tear_next().map(|(cart, bare)| (cart.clone(), bare));
        let tearing = app.tear_wants().is_some();
        let Some(film) = self.films.tend(want, tearing, Instant::now()) else {
            return;
        };
        let tex = self.texture(compositor, &film.film);
        app.set_tear_film(tex);
        let (shelf, index) = app.selected_seat();
        let seated = app
            .face_cart(shelf, index)
            .is_some_and(|c| *c == film.job.0 && app.face_look(c) == film.job.1);
        if seated {
            let tex = self.texture(compositor, &film.bare);
            self.free.extend(app.set_cart_face(shelf, index, tex));
            if let Some(interior) = film.interior {
                let tex = self.texture(compositor, &interior);
                self.free.extend(app.set_cart_interior(shelf, index, tex));
            }
        }
    }

    fn requeue(&mut self, app: &App, wants: &[FaceWant]) {
        let (lock, wake) = &*self.queue;
        let mut queue = lock.lock().unwrap_or_else(|e| e.into_inner());
        for (key, _) in queue.jobs.drain(..) {
            self.building.unqueue(key);
        }
        for w in wants {
            let key = (w.shelf, w.index);
            if let Some(cart) = app.face_cart(w.shelf, w.index) {
                let job = (cart.clone(), app.face_look(cart));
                if self.building.start(key, &job) {
                    queue.jobs.push_back((key, job));
                }
            }
        }
        wake.notify_all();
    }

    fn texture(&mut self, compositor: &mut Compositor, face: &CartFace) -> TexId {
        match self.free.pop() {
            Some(tex) => {
                compositor.update_texture(tex, face.w, face.h, &face.rgba);
                tex
            }
            None => compositor.create_texture(face.w, face.h, &face.rgba),
        }
    }

    fn place(
        &mut self,
        app: &mut App,
        compositor: &mut Compositor,
        key: Key,
        face: CartFace,
        interior: Option<CartFace>,
    ) {
        self.asked.retain(|w| (w.shelf, w.index) != key);
        let seated = app
            .face_cart(key.0, key.1)
            .map(|c| (c.clone(), app.face_look(c)));
        if !self.building.finish(key, seated.as_ref()) {
            return;
        }
        let tex = self.texture(compositor, &face);
        self.free.extend(app.set_cart_face(key.0, key.1, tex));
        if let Some(interior) = interior {
            let tex = self.texture(compositor, &interior);
            self.free.extend(app.set_cart_interior(key.0, key.1, tex));
        }
    }
}

impl Drop for CartFaces {
    fn drop(&mut self) {
        let (lock, wake) = &*self.queue;
        lock.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        wake.notify_all();
    }
}

fn work(queue: &Shared, outbox: &Sender<Built>, root: &Path) {
    let (lock, wake) = &**queue;
    loop {
        let (key, (cart, look)) = {
            let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if q.closed {
                    return;
                }
                if let Some(job) = q.jobs.pop_front() {
                    break job;
                }
                q = wake.wait(q).unwrap_or_else(|e| e.into_inner());
            }
        };
        slot_store::header_index::verify(&cart.rom);
        let face = looked(
            cart_face_with(&cart, label_art(root, &cart)),
            &cart,
            look,
            root,
        );
        let interior = shows_interior(&cart).then(|| cart_interior(&cart));
        if outbox.send((key, face, interior)).is_err() {
            return;
        }
    }
}

/// slotPlus Shelf Life: draw how the cart has been kept into its face. A game with a save
/// on the card has been played somewhere, so it never comes wrapped.
pub fn looked(mut face: CartFace, cart: &Cart, mut look: Look, root: &Path) -> CartFace {
    if look.wrap && crate::persist::has_save(root, cart.platform, &cart.stem) {
        look.wrap = false;
    }
    let [x, y, w, h] = slot_ui::label_well(cart);
    let (aw, ah) = slot_ui::cart_art_size(cart);
    let (sx, sy) = (
        face.w as f32 / aw.max(1) as f32,
        face.h as f32 / ah.max(1) as f32,
    );
    let label = [
        (x as f32 * sx) as u32,
        (y as f32 * sy) as u32,
        (w as f32 * sx) as u32,
        (h as f32 * sy) as u32,
    ];
    apply_look_labelled(
        &mut face,
        &look,
        seed_of(cart),
        Some(label),
        Money::of_cart(cart),
    );
    face
}

#[cfg(test)]
mod tests {
    use super::*;
    use slot_store::Platform;

    fn cart(stem: &str) -> Cart {
        Cart {
            platform: Platform::Gba,
            stem: stem.into(),
            rom: "a.gba".into(),
            label: None,
            title: stem.into(),
            code: String::new(),
            shell: None,
            tags: Vec::new(),
        }
    }

    fn job(stem: &str) -> Job {
        (cart(stem), Look::default())
    }

    #[test]
    fn a_face_built_for_an_old_look_is_thrown_away() {
        let mut b = Building::default();
        let dusty = (
            cart("A"),
            Look {
                wrap: false,
                dust: 2,
                wear: 0,
                stamp: None,
            },
        );
        assert!(b.start((0, 0), &dusty));
        assert!(!b.finish((0, 0), Some(&job("A"))));
    }

    #[test]
    fn a_face_built_from_an_old_cart_is_thrown_away() {
        let mut b = Building::default();
        let old = (cart("A"), Look::default());
        let mut new = old.clone();
        new.0.label = Some("new.png".into());
        assert!(b.start((0, 0), &old));
        assert!(!b.start((0, 0), &new));
        assert!(!b.finish((0, 0), Some(&new)));
        assert!(b.start((0, 0), &new));
        assert!(b.finish((0, 0), Some(&new)));
    }

    #[test]
    fn the_same_cart_asked_twice_builds_once_and_lands() {
        let mut b = Building::default();
        assert!(b.start((0, 0), &job("A")));
        assert!(!b.start((0, 0), &job("A")));
        assert!(b.finish((0, 0), Some(&job("A"))));
    }

    #[test]
    fn a_face_whose_seat_now_holds_another_cart_is_thrown_away() {
        let mut b = Building::default();
        assert!(b.start((3, 0), &job("A")));
        assert!(!b.finish((3, 0), Some(&job("B"))));
        assert!(b.start((3, 1), &job("A")));
        assert!(!b.finish((3, 1), None));
    }
}
