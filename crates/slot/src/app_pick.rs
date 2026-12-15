//! slotPlus 3.4: Pick for Me. SELECT + Y on a shelf spins it like a slot machine's reel and
//! lands on a cart picked at random: one never played on this card if there is any, and
//! never the one already in front.

use super::{App, Millis, Phase};

/// How long the spin takes, slowing all the way.
pub const SPIN_MS: Millis = 1400;
/// A spin passes at least this many carts, going round a short shelf more than once.
const FEWEST_STEPS: usize = 12;
/// And at most this many: on a long shelf it starts with a jump to this many carts before
/// the pick, so the reel only passes carts whose pictures it has (too many to load at speed
/// left the shelf blank until it stopped).
const MOST_STEPS: usize = 16;

pub(super) struct Spin {
    from: usize,
    to: usize,
    steps: usize,
    started: Millis,
}

impl App {
    /// slotPlus 3.4: the generator's seed, for a test that wants the same pick each time.
    pub fn set_pick_seed(&mut self, seed: u64) {
        self.pick_seed = seed.max(1);
    }

    pub fn spinning(&self) -> bool {
        self.spin.is_some()
    }

    /// The carts the reel passes on its way to the pick, and the pick: their pictures are
    /// loaded as it starts, and kept until it stops.
    pub(super) fn spin_path(&self) -> Vec<usize> {
        let Some(spin) = &self.spin else {
            return Vec::new();
        };
        let n = self.shelf().carts.len().max(1);
        let mut path = Vec::new();
        for k in 0..=spin.steps + 3 {
            let i = (spin.from + k) % n;
            if !path.contains(&i) {
                path.push(i);
            }
        }
        path
    }

    fn next_random(&mut self) -> u64 {
        // xorshift64*: plenty for picking a game.
        let mut x = self.pick_seed.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.pick_seed = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// The carts a pick may land on: never played first, else any; never the one in front,
    /// Splore or Play-On.
    fn pick_pool(&self) -> Vec<usize> {
        let shelf = self.shelf();
        let open: Vec<usize> = (0..shelf.carts.len())
            .filter(|&i| i != shelf.index)
            .filter(|&i| {
                let c = &shelf.carts[i];
                !slot_store::pico8::is_splore(c) && !slot_store::music::is_music(c)
            })
            .collect();
        let fresh: Vec<usize> = open
            .iter()
            .copied()
            .filter(|&i| {
                let c = &shelf.carts[i];
                !self.play_log.record(c.platform, &c.stem).played()
            })
            .collect();
        match fresh.is_empty() {
            true => open,
            false => fresh,
        }
    }

    /// SELECT + Y on the shelf.
    pub(super) fn pick_for_me(&mut self) {
        if self.spin.is_some() || !matches!(self.phase, Phase::Shelf) {
            return;
        }
        let pool = self.pick_pool();
        if pool.is_empty() {
            return self.refuse();
        }
        let to = pool[(self.next_random() % pool.len() as u64) as usize];
        let shelf = self.shelf();
        let (mut from, n) = (shelf.index, shelf.carts.len());
        let mut steps = (to + n - from) % n;
        while steps < FEWEST_STEPS {
            steps += n;
        }
        if steps > MOST_STEPS {
            steps = MOST_STEPS;
            from = (to + n * MOST_STEPS - MOST_STEPS) % n;
        }
        // The reel starts from the cart it starts on, at rest: on a long shelf that's a jump
        // (a slide there would pass every cart on the way), made while the reel is at its
        // fastest so it isn't seen as one.
        self.shelf_mut().select(from);
        let pick = &self.shelf().carts[to];
        eprintln!("slot: pick for me: {} ({steps} carts on)", pick.stem);
        let started = self.now();
        self.spin = Some(Spin {
            from,
            to,
            steps,
            started,
        });
    }

    /// Each frame: the reel's place, fast then slow (an ease-out), set on the shelf itself.
    /// The shelf's own easing can't follow a reel this fast (it trailed, and only the last
    /// few carts were seen); and it counts on past the shelf's end, so going round is smooth.
    pub(super) fn spin_tick(&mut self) {
        let Some(spin) = &self.spin else {
            return;
        };
        let (from, to, steps) = (spin.from, spin.to, spin.steps);
        let t = (self.now().saturating_sub(spin.started) as f32 / SPIN_MS as f32).min(1.0);
        let n = self.shelf().carts.len();
        if n == 0 || !matches!(self.phase, Phase::Shelf) {
            self.spin = None;
            return;
        }
        let along = steps as f32 * (1.0 - (1.0 - t).powi(3));
        if t >= 1.0 {
            self.spin = None;
            self.shelf_mut().select(to);
        } else {
            self.shelf_mut().set_reel(from as f32 + along);
        }
    }

    /// While the reel spins, the shelf takes no other press.
    pub(super) fn spin_holds_input(&self) -> bool {
        self.spin.is_some()
    }
}
