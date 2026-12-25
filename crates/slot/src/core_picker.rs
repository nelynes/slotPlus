use slot_store::Core;
use slot_ui::{ease, Millis, Refusal, CHIP_TIP};

pub const SLIDE_MS: Millis = 160;
pub const LIFT_MS: Millis = 260;
pub const OPEN_MS: Millis = SLIDE_MS + LIFT_MS;
pub const CLOSE_MS: Millis = 320;
pub const HOP_MS: Millis = 180;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Press {
    Left,
    Right,
    /// To the top socket of a triangle, and back down from it.
    Up,
    Down,
    Keep,
    Back,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Nothing,
    Refused,
    Write(Core),
}

/// Where the chip is: `along` the way from the socket at place `from` to the one at `to`, lifted
/// and tipped as it hops. `across` is the same as a place number.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Chip {
    pub across: f32,
    pub from: usize,
    pub to: usize,
    pub along: f32,
    pub lift: f32,
    pub tip: f32,
    pub seated: Option<Core>,
    pub shake: f32,
}

#[derive(Copy, Clone)]
struct Hop {
    from: Core,
    started: Millis,
}

#[derive(Copy, Clone)]
struct Close {
    started: Millis,
    from: f32,
}

#[derive(Copy, Clone)]
pub struct CorePicker {
    cores: &'static [Core],
    /// The sockets are in a row, a Game Boy board's, rather than a triangle.
    row: bool,
    seat: Core,
    /// The bottom socket the chip last left for the top one, where Down goes.
    below: Option<Core>,
    opened: Millis,
    started: Option<Millis>,
    hop: Option<Hop>,
    close: Option<Close>,
    refusal: Option<Refusal>,
}

impl CorePicker {
    pub fn open(cores: &'static [Core], seat: Core, now: Millis) -> Self {
        CorePicker {
            cores,
            row: false,
            seat,
            below: None,
            opened: now,
            started: None,
            hop: None,
            close: None,
            refusal: None,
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

    pub fn seat(&self) -> Core {
        self.seat
    }

    /// The board's cores, in its order.
    pub fn cores(&self) -> &'static [Core] {
        self.cores
    }

    /// One core, so only the board to look at.
    pub fn alone(&self) -> bool {
        self.cores.len() < 2
    }

    pub fn in_a_row(mut self) -> Self {
        self.row = true;
        self
    }

    pub fn triangle(&self) -> bool {
        self.cores.len() == 3 && !self.row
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

    /// Where a press sends the chip from `from`, or `None` with no socket that way.
    fn toward(&self, press: Press, from: Core) -> Option<Core> {
        let at = self.place(from);
        match press {
            Press::Left => at.checked_sub(1).map(|i| self.cores[i]),
            Press::Right => self.cores.get(at + 1).copied(),
            Press::Up if self.triangle() && at != 1 => Some(self.cores[1]),
            Press::Down if self.triangle() && at == 1 => Some(self.below.unwrap_or(self.cores[0])),
            _ => None,
        }
    }

    pub fn press(&mut self, press: Press, now: Millis) -> Outcome {
        if self.close.is_some() {
            return Outcome::Nothing;
        }
        if matches!(press, Press::Keep | Press::Back) {
            self.begin_close(now);
            return match press {
                Press::Keep => Outcome::Write(self.seat),
                _ => Outcome::Nothing,
            };
        }
        if self.waiting() || (matches!(press, Press::Up | Press::Down) && !self.triangle()) {
            return Outcome::Nothing;
        }
        let target = self.toward(press, self.seat);
        if let (Some(hop), Some(progress)) = (self.hop, self.hop_progress(now)) {
            // Mid-hop, only back the way it came turns it round, from where it is.
            if target != Some(hop.from) {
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
        let Some(target) = target else {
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

    pub fn chip(&self, now: Millis) -> Chip {
        let shake = self.refusal.map_or(0.0, |r| r.offset(now));
        let to = self.place(self.seat);
        match (self.hop, self.hop_progress(now)) {
            (Some(hop), Some(q)) => {
                let from = self.place(hop.from);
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
            _ => Chip {
                across: to as f32,
                from: to,
                to,
                along: 1.0,
                lift: 0.0,
                tip: 0.0,
                seated: Some(self.seat),
                shake,
            },
        }
    }

    fn place(&self, core: Core) -> usize {
        self.cores.iter().position(|c| *c == core).unwrap_or(0)
    }

    fn begin_close(&mut self, now: Millis) {
        self.close = Some(Close {
            started: now,
            from: self.openness(now),
        });
    }

    fn hop_progress(&self, now: Millis) -> Option<f32> {
        let hop = self.hop?;
        let q = now.saturating_sub(hop.started) as f32 / HOP_MS as f32;
        (q < 1.0).then_some(q)
    }
}
