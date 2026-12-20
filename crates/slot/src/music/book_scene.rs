//! slotPlus 3.4: Yan-chan, the little cart from Play-On's stairs, in Book-On.
//!
//! On the shelf he peeks in from the right edge of the screen while the list is moved through,
//! and slips away again when it rests. When a book is opened he hops in from the right, a
//! comfy armchair slides in after him and a lamp comes up beside it, and he hops into the
//! chair. While the book plays he reads one of his own, held up so only his eyes show over
//! it, kicking his feet and turning a page now and then; paused, he lowers it to his lap and
//! looks out.
//!
//! Now and then, while a book plays and he's on screen, something small happens: he sips
//! his tea, he nods off and starts awake, or the lamp goes out and he waves it back on. Never
//! more often than every three minutes of listening, each under five seconds.

use super::screen::{Palette, Pose, Screen, H, W};

/// The floor of his corner, just above the bottom line.
const FLOOR: i32 = 143;
/// Where the chair stands, and where he lands before it arrives.
const CHAIR_X: i32 = 190;
const STAND_X: i32 = 170;
const LAMP_X: i32 = 220;

/// The entrance, in frames: two hops in, a look round, the chair, the lamp, into the chair.
const HOPS_END: u64 = 30;
const LOOK_END: u64 = 44;
const CHAIR_END: u64 = 84;
const LAMP_END: u64 = 104;
const SIT_END: u64 = 124;

/// The extras come no sooner than this much listening after the last, and no later than
/// twice it; none lasts longer than `EXTRA_MOST`.
pub const EXTRA_GAP: u64 = 3 * 60 * 60;
pub const EXTRA_MOST: u64 = 5 * 60;

/// How long he stays peeking after the list last moved, and how fast he comes and goes.
const PEEK_STAY: u64 = 80;
const PEEK_STEP: f32 = 0.12;
/// A page is turned this often, taking this long.
const PAGE_EVERY: u64 = 7 * 60 + 20;
const PAGE_FRAMES: u64 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    /// He lifts his mug from the chair's arm, sips, and puts it back.
    Tea,
    /// His eyes close, a few Zs drift up, and he starts awake.
    NodOff,
    /// The lamp flickers out; he looks up and waves it back on.
    Lamp,
}

impl Extra {
    const ALL: [Extra; 3] = [Extra::Tea, Extra::NodOff, Extra::Lamp];

    /// How long it runs, in frames.
    pub fn frames(self) -> u64 {
        match self {
            Extra::Tea => 230,
            Extra::NodOff => 280,
            Extra::Lamp => 190,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    /// Looking out of the screen.
    Front,
    /// Down at his book, over its top edge.
    Down,
    Closed,
    /// Up and to the right, at the lamp.
    Aside,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Book {
    /// Held up in front of him.
    Up,
    /// On his lap.
    Lap,
}

pub struct Scene {
    /// When he began to come in; `None` until a book has been opened.
    entered: Option<u64>,
    extra: Option<(Extra, u64)>,
    last: Option<Extra>,
    /// Frames of listening until the next extra is due.
    wait: u64,
    rng: u64,
    /// How far he's peeking in on the shelf, 0 to 1, and the frame he stays until.
    peek: f32,
    peek_until: u64,
}

impl Default for Scene {
    fn default() -> Self {
        Scene::new()
    }
}

impl Scene {
    pub fn new() -> Scene {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x9e37_79b9, |d| d.as_nanos() as u64);
        Scene::seeded(seed)
    }

    pub fn seeded(seed: u64) -> Scene {
        let mut s = Scene {
            entered: None,
            extra: None,
            last: None,
            wait: 0,
            rng: seed | 1,
            peek: 0.0,
            peek_until: 0,
        };
        s.wait = s.next_wait();
        s
    }

    fn random(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    /// Between one gap and two: three to six minutes of listening.
    fn next_wait(&mut self) -> u64 {
        EXTRA_GAP + self.random() % EXTRA_GAP
    }

    /// A book was opened: he comes in from the right and sets up his chair.
    pub fn enter(&mut self, frame: u64) {
        self.entered = Some(frame);
        self.extra = None;
    }

    /// He's already in his chair (the cart went back in on a book, say).
    pub fn settle(&mut self, frame: u64) {
        if self.entered.is_none() {
            self.entered = Some(frame.saturating_sub(SIT_END));
        }
    }

    pub fn seated(&self, frame: u64) -> bool {
        self.entered.is_some_and(|at| frame >= at + SIT_END)
    }

    pub fn extra(&self) -> Option<Extra> {
        self.extra.map(|(e, _)| e)
    }

    /// The list moved: he peeks in.
    pub fn nudge(&mut self, frame: u64) {
        self.peek_until = frame + PEEK_STAY;
    }

    /// Once a frame: `listening` while a book plays, `watched` while he's on screen.
    pub fn tick(&mut self, frame: u64, listening: bool, watched: bool) {
        let want = match frame < self.peek_until {
            true => 1.0,
            false => 0.0,
        };
        self.peek += (want - self.peek).clamp(-PEEK_STEP, PEEK_STEP);
        if let Some((e, at)) = self.extra {
            if frame >= at + e.frames() {
                self.extra = None;
                self.wait = self.next_wait();
            }
            return;
        }
        if !listening {
            return;
        }
        self.wait = self.wait.saturating_sub(1);
        if self.wait == 0 && watched && self.seated(frame) {
            let pick = loop {
                let e = Extra::ALL[(self.random() % 3) as usize];
                if Some(e) != self.last {
                    break e;
                }
            };
            self.last = Some(pick);
            self.extra = Some((pick, frame));
        }
    }

    // ---- Drawing.

    /// On the shelf: him leaning in from the right edge, under the cover.
    pub fn draw_peek(&self, s: &mut Screen, frame: u64) {
        if self.peek <= 0.01 {
            return;
        }
        let ease = self.peek * self.peek * (3.0 - 2.0 * self.peek);
        let x = W as i32 + 1 - (10.0 * ease).round() as i32;
        // A little bob as he looks.
        let bob = ((frame / 14) % 2) as i32;
        s.guide(x, FLOOR - bob, Pose::Stand, 16);
        // His near arm on the edge of the screen.
        let body = s.pal.body;
        s.put(x - 1, FLOOR - bob - 9, body);
    }

    /// On the Reading screen: his corner, at whatever point of setting up or reading he is.
    pub fn draw(&self, s: &mut Screen, frame: u64, playing: bool) {
        let Some(at) = self.entered else {
            return;
        };
        let t = frame.saturating_sub(at);
        let pal = s.pal;
        if t < SIT_END {
            return self.draw_entrance(s, t, pal);
        }
        let x = self.extra.map(|(e, from)| (e, frame.saturating_sub(from)));
        // The lamp: lit, but for a moment in its own extra.
        let lit = match x {
            Some((Extra::Lamp, k)) if k < 24 => (k / 4) % 2 == 0,
            Some((Extra::Lamp, k)) => k >= 130,
            _ => true,
        };
        lamp(s, pal, 26, lit);
        chair_back(s, pal, CHAIR_X);
        // How he is: reading, lowered, or in the middle of something.
        let mut eyes = match playing {
            true => Eyes::Down,
            false => Eyes::Front,
        };
        let mut book = match playing {
            true => Book::Up,
            false => Book::Lap,
        };
        let (mut dy, mut arm_up, mut mug_at) = (0, false, None);
        match x {
            Some((Extra::Tea, k)) => {
                book = Book::Lap;
                eyes = Eyes::Front;
                // Up to his mouth, a sip, and back.
                let lift = match k {
                    0..=39 => k as f32 / 40.0,
                    40..=169 => 1.0,
                    _ => 1.0 - (k - 170).min(60) as f32 / 60.0,
                };
                if (70..150).contains(&k) {
                    eyes = Eyes::Closed;
                }
                mug_at = Some(lift);
            }
            Some((Extra::NodOff, k)) => match k {
                0..=199 => {
                    eyes = Eyes::Closed;
                    book = Book::Lap;
                    dy = 1;
                }
                200..=229 => {
                    eyes = Eyes::Front;
                    book = Book::Lap;
                    dy = -2;
                }
                _ => {}
            },
            Some((Extra::Lamp, k)) => {
                if (24..160).contains(&k) {
                    eyes = Eyes::Aside;
                    book = Book::Lap;
                }
                arm_up = (80..130).contains(&k) && (k / 8) % 2 == 0;
            }
            None => {}
        }
        // He kicks his feet while he reads.
        let kick = playing && x.is_none() && (frame / 24).is_multiple_of(2);
        let page = playing && x.is_none() && t % PAGE_EVERY < PAGE_FRAMES;
        let turn = page.then_some((t % PAGE_EVERY) as i32);
        yan_seated(s, pal, CHAIR_X, dy, eyes, book, arm_up, turn);
        chair_front(s, pal, CHAIR_X);
        feet(s, pal, CHAIR_X, kick);
        mug(s, pal, CHAIR_X, mug_at, frame);
        match x {
            Some((Extra::NodOff, k)) if (40..200).contains(&k) => zs(s, pal, k - 40),
            Some((Extra::NodOff, k)) if (200..230).contains(&k) => {
                // Awake with a start.
                let (bx, by) = (CHAIR_X + 18, FLOOR - 30);
                s.vline(bx, by, by + 3, pal.note);
                s.put(bx, by + 5, pal.note);
            }
            _ => {}
        }
    }

    fn draw_entrance(&self, s: &mut Screen, t: u64, pal: Palette) {
        // The lamp comes up out of the floor once the chair is in.
        if t >= CHAIR_END {
            let k = (t - CHAIR_END).min(LAMP_END - CHAIR_END) as i32;
            let rise = 26 * k / (LAMP_END - CHAIR_END) as i32;
            lamp(s, pal, rise, t >= LAMP_END);
        }
        // The chair slides in from the right, easing to a stop.
        if t >= LOOK_END {
            let k = ((t - LOOK_END) as f32 / (CHAIR_END - LOOK_END) as f32).min(1.0);
            let ease = 1.0 - (1.0 - k) * (1.0 - k);
            let cx = W as i32 + 4 - ((W as i32 + 4 - CHAIR_X) as f32 * ease).round() as i32;
            chair_back(s, pal, cx);
            chair_front(s, pal, cx);
        }
        // Him: two hops in from off screen, a look, waving the chair in, then up into it.
        let hop = |k: f32| (k * std::f32::consts::PI).sin();
        let (x, y, pose) = match t {
            t if t < HOPS_END => {
                let half = HOPS_END / 2;
                let (from, to, k) = match t < half {
                    true => (W as f32 + 4.0, 206.0, t as f32 / half as f32),
                    false => (206.0, STAND_X as f32, (t - half) as f32 / half as f32),
                };
                let x = from + (to - from) * k;
                (x, FLOOR as f32 - 12.0 * hop(k), Pose::Hop)
            }
            t if t < LOOK_END => (STAND_X as f32, FLOOR as f32, Pose::Stand),
            t if t < LAMP_END => {
                let pose = match (t / 7) % 2 {
                    0 => Pose::DanceRight,
                    _ => Pose::Stand,
                };
                (STAND_X as f32, FLOOR as f32, pose)
            }
            t => {
                let k = (t - LAMP_END) as f32 / (SIT_END - LAMP_END) as f32;
                let x = STAND_X as f32 + (CHAIR_X + 5 - STAND_X) as f32 * k;
                let y = FLOOR as f32 - 5.0 * k - 14.0 * hop(k);
                (x, y, Pose::Hop)
            }
        };
        s.guide(x.round() as i32, y.round() as i32, pose, 16);
    }
}

/// The floor lamp, `rise` rows of its 26 up out of the floor, its shade lit or not.
fn lamp(s: &mut Screen, pal: Palette, rise: i32, lit: bool) {
    let x = LAMP_X;
    let top = FLOOR - rise;
    // Its foot and pole.
    s.hline(x + 1, x + 7, FLOOR, pal.dim);
    if rise > 7 {
        s.vline(x + 4, top + 7, FLOOR - 1, pal.dim);
    }
    // The shade, wider toward its foot.
    let (fill, edge) = match lit {
        true => (pal.text, pal.text_on),
        false => (pal.pick, pal.dim),
    };
    for (r, half) in [2, 3, 3, 4, 4, 5, 5].into_iter().enumerate() {
        let y = top + r as i32;
        if y >= FLOOR {
            break;
        }
        s.hline(x + 4 - half, x + 4 + half, y, fill);
        s.put(x + 4 - half, y, edge);
        s.put(x + 4 + half, y, edge);
    }
    if lit && rise >= 26 {
        // A little light falling from it.
        for (dx, dy) in [(-4, 9), (0, 10), (4, 9), (-6, 12), (6, 12)] {
            s.put(x + 4 + dx, top + dy, pal.dim);
        }
    }
}

/// The armchair's back and seat, behind him: 22 wide, a rounded back and a cushion.
fn chair_back(s: &mut Screen, pal: Palette, cx: i32) {
    let (fill, edge) = (pal.pick_hi, pal.dim);
    let top = FLOOR - 27;
    s.rect(cx + 3, top + 1, 16, 20, fill);
    s.hline(cx + 5, cx + 16, top, edge);
    s.put(cx + 4, top + 1, edge);
    s.put(cx + 17, top + 1, edge);
    s.vline(cx + 3, top + 2, FLOOR - 8, edge);
    s.vline(cx + 18, top + 2, FLOOR - 8, edge);
    // Two buttons in the back, for comfort.
    s.put(cx + 8, top + 5, edge);
    s.put(cx + 13, top + 5, edge);
    // The cushion.
    s.rect(cx + 4, FLOOR - 8, 14, 3, pal.pick);
}

/// Its arms, skirt and feet, in front of him.
fn chair_front(s: &mut Screen, pal: Palette, cx: i32) {
    let (fill, edge) = (pal.pick_hi, pal.dim);
    for ax in [cx, cx + 17] {
        s.rect(ax, FLOOR - 13, 5, 9, fill);
        s.hline(ax + 1, ax + 3, FLOOR - 14, edge);
        s.vline(ax, FLOOR - 13, FLOOR - 5, edge);
        s.vline(ax + 4, FLOOR - 13, FLOOR - 5, edge);
    }
    s.rect(cx + 1, FLOOR - 5, 20, 4, fill);
    s.hline(cx + 1, cx + 20, FLOOR - 5, edge);
    s.hline(cx + 1, cx + 20, FLOOR - 2, edge);
    s.vline(cx + 1, FLOOR - 5, FLOOR - 2, edge);
    s.vline(cx + 20, FLOOR - 5, FLOOR - 2, edge);
    for fx in [cx + 2, cx + 19] {
        s.vline(fx, FLOOR - 1, FLOOR, edge);
    }
}

/// Him in the chair: the cart's body with his face on its label, his arms and his book.
#[allow(clippy::too_many_arguments)]
fn yan_seated(
    s: &mut Screen,
    pal: Palette,
    cx: i32,
    dy: i32,
    eyes: Eyes,
    book: Book,
    arm_up: bool,
    turn: Option<i32>,
) {
    let (body, face) = (pal.body, pal.face);
    let bx = cx + 5;
    let top = FLOOR - 20 + dy;
    // The body: a cart, its top corners cut.
    for y in 0..11 {
        for x in 1..=9 {
            if !(y == 0 && (x == 1 || x == 9)) {
                s.put(bx + x, top + y, body);
            }
        }
    }
    // His label, and his face on it.
    s.rect(bx + 3, top + 2, 5, 6, face);
    match eyes {
        Eyes::Front => {
            s.put(bx + 4, top + 4, body);
            s.put(bx + 6, top + 4, body);
            s.hline(bx + 4, bx + 6, top + 6, body);
        }
        Eyes::Down => {
            s.put(bx + 4, top + 5, body);
            s.put(bx + 6, top + 5, body);
        }
        Eyes::Closed => {
            s.hline(bx + 3, bx + 4, top + 5, body);
            s.hline(bx + 6, bx + 7, top + 5, body);
            s.put(bx + 5, top + 7, body);
        }
        Eyes::Aside => {
            s.put(bx + 5, top + 3, body);
            s.put(bx + 7, top + 3, body);
            s.hline(bx + 5, bx + 6, top + 6, body);
        }
    }
    // The contacts' edge, on the cushion.
    s.hline(bx + 2, bx + 8, top + 11, body);
    match book {
        Book::Up => {
            // Held up, its cover to us and his eyes over the top of it.
            s.rect(bx + 1, top + 6, 9, 5, pal.note);
            s.vline(bx + 5, top + 6, top + 10, face);
            s.hline(bx + 1, bx + 9, top + 6, pal.text_on);
            // A hand at each lower corner.
            s.put(bx, top + 9, body);
            s.put(bx + 10, top + 9, body);
            if let Some(k) = turn {
                // A page going over, from the right to the left.
                let px = bx + 9 - (k * 8 / PAGE_FRAMES as i32);
                let lift = 2 - (k - PAGE_FRAMES as i32 / 2).abs() / 3;
                s.put(px, top + 5 - lift.max(0), pal.text_on);
            }
        }
        Book::Lap => {
            // Shut on his lap, an arm down each side.
            s.rect(bx + 2, top + 9, 7, 2, pal.note);
            s.hline(bx + 2, bx + 8, top + 9, pal.text_on);
            s.vline(bx, top + 5, top + 7, body);
            if !arm_up {
                s.vline(bx + 10, top + 5, top + 7, body);
            }
        }
    }
    if arm_up {
        // Waving at the lamp.
        for (dx, dy) in [(10, 4), (11, 3), (12, 2)] {
            s.put(bx + dx, top + dy, body);
        }
    }
}

/// His feet over the front of the seat, one kicking.
fn feet(s: &mut Screen, pal: Palette, cx: i32, kick: bool) {
    let bx = cx + 5;
    let (l, r) = match kick {
        true => (1, 0),
        false => (0, 1),
    };
    s.vline(bx + 3, FLOOR - 8, FLOOR - 5 - l, pal.body);
    s.vline(bx + 7, FLOOR - 8, FLOOR - 5 - r, pal.body);
}

/// His mug: on the chair's right arm with a wisp of steam, or (`lift` 0 to 1) at his mouth.
fn mug(s: &mut Screen, pal: Palette, cx: i32, lift: Option<f32>, frame: u64) {
    let rest = (cx + 18, FLOOR - 16);
    let mouth = (cx + 12, FLOOR - 15);
    let k = lift.unwrap_or(0.0);
    let x = rest.0 + ((mouth.0 - rest.0) as f32 * k).round() as i32;
    let y = rest.1 + ((mouth.1 - rest.1) as f32 * k).round() as i32;
    s.rect(x, y, 3, 2, pal.note);
    s.put(x + 3, y, pal.note);
    if k < 0.2 {
        let wisp = ((frame / 20) % 2) as i32;
        s.put(x + 1 + wisp, y - 2, pal.dim);
        s.put(x + 2 - wisp, y - 4, pal.dim);
    } else if k > 0.9 {
        // An arm up to hold it.
        s.put(x + 3, y + 1, pal.body);
        s.put(x + 4, y + 2, pal.body);
    }
}

/// Zs drifting up from him as he dozes, `k` frames in.
fn zs(s: &mut Screen, pal: Palette, k: u64) {
    for i in 0..3u64 {
        let born = i * 45;
        if k < born {
            continue;
        }
        let age = (k - born) as i32;
        if age > 90 {
            continue;
        }
        let x = CHAIR_X + 17 + i as i32 * 3 + age / 30;
        let y = FLOOR - 24 - age / 5;
        if y < 0 || y >= H as i32 {
            continue;
        }
        s.hline(x, x + 3, y, pal.note);
        s.put(x + 2, y + 1, pal.note);
        s.put(x + 1, y + 2, pal.note);
        s.hline(x, x + 3, y + 3, pal.note);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_comes_in_sets_up_and_sits() {
        let mut sc = Scene::seeded(7);
        assert!(!sc.seated(0));
        sc.enter(100);
        assert!(!sc.seated(100 + SIT_END - 1));
        assert!(sc.seated(100 + SIT_END));
        let mut s = Screen::default();
        for f in 100..100 + SIT_END + 30 {
            sc.tick(f, true, true);
            sc.draw(&mut s, f, true);
        }
    }

    /// The user's rule: an extra no more often than every three minutes of listening, each
    /// five seconds at most, and not the same one twice running.
    #[test]
    fn extras_come_no_more_than_every_three_minutes_and_last_under_five_seconds() {
        for seed in [1u64, 99, 123_456_789] {
            let mut sc = Scene::seeded(seed);
            sc.settle(0);
            let mut s = Screen::default();
            let (mut began, mut last_end, mut seen) = (None::<u64>, 0u64, Vec::new());
            for f in 0..60 * 60 * 60 {
                sc.tick(f, true, true);
                match (sc.extra(), began) {
                    (Some(e), None) => {
                        assert!(
                            f - last_end >= EXTRA_GAP,
                            "{e:?} only {} frames on",
                            f - last_end
                        );
                        assert!(f - last_end <= 2 * EXTRA_GAP + 1);
                        began = Some(f);
                        seen.push(e);
                    }
                    (None, Some(from)) => {
                        assert!(f - from <= EXTRA_MOST, "it ran {} frames", f - from);
                        began = None;
                        last_end = f;
                    }
                    _ => {}
                }
                if sc.extra().is_some() {
                    sc.draw(&mut s, f, true);
                }
            }
            assert!(
                seen.len() >= 9,
                "an hour has room for at least nine: {}",
                seen.len()
            );
            assert!(
                seen.windows(2).all(|w| w[0] != w[1]),
                "never the same twice running"
            );
            for e in Extra::ALL {
                assert!(e.frames() <= EXTRA_MOST);
            }
        }
    }

    #[test]
    fn nothing_extra_happens_while_paused_or_off_screen() {
        let mut sc = Scene::seeded(5);
        sc.settle(0);
        for f in 0..3 * EXTRA_GAP {
            sc.tick(f, false, true);
        }
        assert_eq!(sc.extra(), None, "paused");
        for f in 0..3 * EXTRA_GAP {
            sc.tick(f, true, false);
        }
        assert_eq!(sc.extra(), None, "on the shelf, he waits");
        sc.tick(3 * EXTRA_GAP, true, true);
        assert!(sc.extra().is_some(), "and does it once he's watched");
    }

    #[test]
    fn he_peeks_while_the_list_moves_and_goes_when_it_rests() {
        let mut sc = Scene::seeded(3);
        let mut s = Screen::default();
        sc.nudge(10);
        for f in 10..40 {
            sc.tick(f, false, false);
        }
        assert!(sc.peek > 0.9);
        sc.draw_peek(&mut s, 40);
        for f in 40..10 + PEEK_STAY + 40 {
            sc.tick(f, false, false);
        }
        assert_eq!(sc.peek, 0.0);
    }
}
