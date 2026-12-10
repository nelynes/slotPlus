use slot_store::pico8::SploreScreen;
use slot_store::Core;
use slot_ui::{ease, Millis, Refusal, CHIP_TIP};

pub const SLIDE_MS: Millis = 160;
pub const LIFT_MS: Millis = 260;
pub const OPEN_MS: Millis = SLIDE_MS + LIFT_MS;
pub const CLOSE_MS: Millis = 320;
pub const HOP_MS: Millis = 180;
/// slotPlus 3.3: A's sparks, the chip soldered into its socket, before the lid comes down.
pub const SOLDER_MS: Millis = 300;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Press {
    Left,
    Right,
    /// slotPlus 3.3: to the top socket of a three-socket board, and back down from it.
    Up,
    Down,
    Keep,
    Back,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Outcome<T = Core> {
    Nothing,
    Refused,
    Write(T),
}

/// Where the chip is: between the sockets at places `from` and `to` (the board's own
/// order), `along` the way (eased), lifted and tipped as it hops. `across` is the same as a
/// place number, `from` plus the way to `to`: on a two-socket board, 0 in the first socket
/// and 1 in the second.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Chip<T = Core> {
    pub across: f32,
    pub from: usize,
    pub to: usize,
    pub along: f32,
    pub lift: f32,
    pub tip: f32,
    pub seated: Option<T>,
    pub shake: f32,
}

#[derive(Copy, Clone)]
struct Hop<T> {
    from: T,
    started: Millis,
}

#[derive(Copy, Clone)]
struct Close {
    started: Millis,
    from: f32,
}

/// The board's cores, in its order: two side by side, or (slotPlus 3.3, the GBA's three)
/// a triangle: bottom left, top, bottom right.
pub type CorePicker = Picker<Core>;

/// slotPlus 3.3: what a chip on an opened cart's board stands for: the core a game plays on,
/// or, on the Splore cart, how PICO-8 draws its screen.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Seat {
    Core(Core),
    Splore(SploreScreen),
}

impl Seat {
    /// Its socket's and chip's place in the faces: the cores' by their number, then Splore's.
    pub fn face(self) -> usize {
        match self {
            Seat::Core(core) => core.index(),
            Seat::Splore(screen) => Core::BY_INDEX.len() + screen.index(),
        }
    }
}

/// slotPlus 3.3: a chip hopped between the sockets of an opened cart's board. Its choices
/// are cores (`CorePicker`) or, on the Splore cart, how PICO-8 fills the screen.
#[derive(Copy, Clone)]
pub struct Picker<T: Copy + PartialEq> {
    cores: [T; 3],
    count: usize,
    /// slotPlus 3.3: three sockets side by side (a Game Boy board) rather than a triangle.
    row: bool,
    seat: T,
    /// slotPlus 3.3: the bottom socket the chip last left for the top one, where Down goes.
    below: Option<T>,
    opened: Millis,
    started: Option<Millis>,
    hop: Option<Hop<T>>,
    close: Option<Close>,
    refusal: Option<Refusal>,
    /// slotPlus 3.3: when A soldered the chip in, so its sparks show before the lid shuts.
    soldered: Option<Millis>,
}

impl<T: Copy + PartialEq> Picker<T> {
    pub fn open(cores: &[T], seat: T, now: Millis) -> Self {
        let count = cores.len().clamp(1, 3);
        let mut held = [cores.first().copied().unwrap_or(seat); 3];
        held[..count].copy_from_slice(&cores[..count]);
        Picker {
            cores: held,
            count,
            row: false,
            seat,
            below: None,
            opened: now,
            started: None,
            hop: None,
            close: None,
            refusal: None,
            soldered: None,
        }
    }

    pub fn start(&mut self, now: Millis) {
        self.started.get_or_insert(now);
    }

    pub fn waiting(&self) -> bool {
        self.started.is_none()
    }

    pub fn waited(&self, now: Millis) -> Millis {
        now.saturating_sub(self.opened)
    }

    pub fn seat(&self) -> T {
        self.seat
    }

    /// The board's cores, in its order.
    pub fn cores(&self) -> &[T] {
        &self.cores[..self.count]
    }

    /// slotPlus: a board with one core: only the board to look at.
    pub fn alone(&self) -> bool {
        self.cores().iter().all(|c| *c == self.cores[0])
    }

    /// slotPlus 3.3: three sockets, in a triangle.
    /// The GBA's three, in a triangle: Up reaches the top one. A Game Boy board's three are
    /// in a row (`in_a_row`), stepped through with Left and Right.
    pub fn triangle(&self) -> bool {
        self.count == 3 && !self.row
    }

    /// slotPlus 3.3: the board's three sockets are side by side.
    pub fn in_a_row(mut self) -> Self {
        self.row = true;
        self
    }

    pub fn closing(&self) -> bool {
        self.close.is_some()
    }

    pub fn openness(&self, now: Millis) -> f32 {
        match (self.close, self.started) {
            (Some(Close { started, from }), _) => {
                (from - now.saturating_sub(started) as f32 / CLOSE_MS as f32).max(0.0)
            }
            (None, Some(started)) => (now.saturating_sub(started) as f32 / OPEN_MS as f32).min(1.0),
            (None, None) => 0.0,
        }
    }

    pub fn finished(&self, now: Millis) -> bool {
        self.close.is_some() && self.openness(now) <= 0.0
    }

    /// Where a press sends the chip from `from`, or `None` when there's no socket that way.
    /// Two sockets: Left the first, Right the second. Three, in a triangle: Left and Right
    /// along it, Up to the top, Down back to the bottom socket it came up from.
    fn toward(&self, press: Press, from: T) -> Option<T> {
        let at = self.place(from);
        let last = self.count - 1;
        if self.row {
            return match press {
                Press::Left => (at > 0).then(|| self.cores[at - 1]),
                Press::Right => (at < last).then(|| self.cores[at + 1]),
                _ => None,
            };
        }
        match (self.triangle(), press) {
            (false, Press::Left) => Some(self.cores[0]),
            (false, Press::Right) => Some(self.cores[last]),
            (false, _) => None,
            (true, Press::Left) => (at > 0).then(|| self.cores[at - 1]),
            (true, Press::Right) => (at < last).then(|| self.cores[at + 1]),
            (true, Press::Up) => Some(self.cores[1]),
            (true, Press::Down) if at == 1 => Some(self.below.unwrap_or(self.cores[0])),
            (true, _) => Some(from),
        }
    }

    pub fn press(&mut self, press: Press, now: Millis) -> Outcome<T> {
        if self.close.is_some() {
            return Outcome::Nothing;
        }
        if press == Press::Keep {
            // slotPlus 3.3: sparks fly as the chip is soldered in, then the lid comes down.
            self.soldered = Some(now);
            self.begin_close(now + SOLDER_MS);
            return Outcome::Write(self.seat);
        }
        if press == Press::Back {
            self.begin_close(now);
            return Outcome::Nothing;
        }
        if self.waiting() {
            return Outcome::Nothing;
        }
        if let (Some(hop), Some(progress)) = (self.hop, self.hop_progress(now)) {
            // Mid-hop only back the way it came turns it round, from where it is.
            if self.toward(press, self.seat) != Some(hop.from) {
                return Outcome::Nothing;
            }
            let done = ((1.0 - progress) * HOP_MS as f32) as Millis;
            self.hop = Some(Hop {
                from: self.seat,
                started: now.saturating_sub(done),
            });
            self.seat = hop.from;
            self.refusal = None;
            return Outcome::Nothing;
        }
        let Some(target) = self.toward(press, self.seat).filter(|t| *t != self.seat) else {
            self.refusal = Some(Refusal::started(now));
            return Outcome::Refused;
        };
        if self.triangle() && self.place(target) == 1 {
            self.below = Some(self.seat);
        }
        self.hop = Some(Hop {
            from: self.seat,
            started: now,
        });
        self.seat = target;
        self.refusal = None;
        Outcome::Nothing
    }

    pub fn chip(&self, now: Millis) -> Chip<T> {
        let shake = self.refusal.map_or(0.0, |r| r.offset(now));
        match (self.hop, self.hop_progress(now)) {
            (Some(hop), Some(q)) => {
                let (from, to) = (self.place(hop.from), self.place(self.seat));
                let lean = if to > from { 1.0 } else { -1.0 };
                let arc = (std::f32::consts::PI * q).sin();
                let along = ease(q);
                Chip {
                    across: from as f32 + (to as f32 - from as f32) * along,
                    from,
                    to,
                    along,
                    lift: arc,
                    tip: lean * CHIP_TIP * arc,
                    seated: None,
                    shake,
                }
            }
            _ => {
                let at = self.place(self.seat);
                Chip {
                    across: at as f32,
                    from: at,
                    to: at,
                    along: 1.0,
                    lift: 0.0,
                    tip: 0.0,
                    seated: Some(self.seat),
                    shake,
                }
            }
        }
    }

    fn place(&self, core: T) -> usize {
        self.cores().iter().position(|c| *c == core).unwrap_or(0)
    }

    fn begin_close(&mut self, now: Millis) {
        self.close = Some(Close {
            started: now,
            from: self.openness(now),
        });
    }

    /// slotPlus 3.3: how far A's sparks are, 0 to 1, while they fly.
    pub fn solder(&self, now: Millis) -> Option<f32> {
        let q = now.checked_sub(self.soldered?)? as f32 / SOLDER_MS as f32;
        (q < 1.0).then_some(q)
    }

    fn hop_progress(&self, now: Millis) -> Option<f32> {
        let hop = self.hop?;
        let q = now.saturating_sub(hop.started) as f32 / HOP_MS as f32;
        (q < 1.0).then_some(q)
    }
}
