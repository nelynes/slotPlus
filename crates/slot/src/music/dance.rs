//! slotPlus 3.4: Yan-chan's dancing in Play-On.
//!
//! While a song plays and he stands on its step he dances a sixteen-beat phrase rather than
//! only swinging his arms: he sways and bobs, steps side to side, throws his arms up, hops,
//! goes double time and holds a cheer. Every so often he does something more: spins round
//! twice, leaps with a flip, or drops a pair of shades on and strikes a few poses. Those come
//! between thirty seconds and two minutes of playback apart, each under five seconds.

use super::screen::{Pose, Screen};

/// A beat of his dance, in frames; the phrase is sixteen of them.
const BEAT: u64 = 20;
const PHRASE: u64 = 16 * BEAT;
/// The extras come this much playback apart, at least and at most.
pub const EXTRA_LEAST: u64 = 30 * 60;
pub const EXTRA_MOST_GAP: u64 = 2 * 60 * 60;
/// And none runs longer than this.
pub const EXTRA_LONGEST: u64 = 5 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Spin,
    Leap,
    Shades,
}

impl Extra {
    const ALL: [Extra; 3] = [Extra::Spin, Extra::Leap, Extra::Shades];

    pub fn frames(self) -> u64 {
        match self {
            Extra::Spin => 110,
            Extra::Leap => 130,
            Extra::Shades => 220,
        }
    }
}

/// What's drawn over him: which way he faces, or what he wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    None,
    /// Turned away: his label can't be seen.
    Back,
    SideLeft,
    SideRight,
    /// His shades, this many rows above his eyes (0: on), glinting or not.
    Shades(i32, bool),
    /// Sparkles round him as he lands.
    Sparkle(bool),
}

/// How he's drawn this frame: moved from his spot, in a pose, with something over him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub dx: i32,
    pub dy: i32,
    pub pose: Pose,
    pub over: Over,
}

pub struct Dance {
    extra: Option<(Extra, u64)>,
    last: Option<Extra>,
    /// Frames of playback until the next extra.
    wait: u64,
    rng: u64,
}

impl Default for Dance {
    fn default() -> Self {
        Dance::new()
    }
}

impl Dance {
    pub fn new() -> Dance {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x51ed_270b, |d| d.as_nanos() as u64);
        Dance::seeded(seed)
    }

    pub fn seeded(seed: u64) -> Dance {
        let mut d = Dance {
            extra: None,
            last: None,
            wait: 0,
            rng: seed | 1,
        };
        d.wait = d.next_wait();
        d
    }

    fn random(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn next_wait(&mut self) -> u64 {
        EXTRA_LEAST + self.random() % (EXTRA_MOST_GAP - EXTRA_LEAST + 1)
    }

    pub fn extra(&self) -> Option<Extra> {
        self.extra.map(|(e, _)| e)
    }

    /// Once a frame: `sounding` while a song plays, `dancing` while he's on its step.
    pub fn tick(&mut self, frame: u64, sounding: bool, dancing: bool) {
        if let Some((e, at)) = self.extra {
            // Hopping off the step, or a pause, cuts it short.
            if frame >= at + e.frames() || !dancing {
                self.extra = None;
                self.wait = self.next_wait();
            }
            return;
        }
        if !sounding {
            return;
        }
        self.wait = self.wait.saturating_sub(1);
        if self.wait == 0 && dancing {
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

    /// How he's drawn at `frame`.
    pub fn step(&self, frame: u64) -> Step {
        match self.extra {
            Some((e, at)) => extra_step(e, frame.saturating_sub(at)),
            None => phrase_step(frame % PHRASE),
        }
    }
}

fn plain(dx: i32, dy: i32, pose: Pose) -> Step {
    Step {
        dx,
        dy,
        pose,
        over: Over::None,
    }
}

/// The dance itself: where in its sixteen beats `t` is.
fn phrase_step(t: u64) -> Step {
    let (beat, p) = (t / BEAT, t % BEAT);
    let half = p < BEAT / 2;
    // A bob at the start of each half beat.
    let bob = -((p % (BEAT / 2) < 4) as i32);
    match beat {
        // Sway, arms swinging.
        0..=3 => match half {
            true => plain(0, bob, Pose::DanceLeft),
            false => plain(0, bob, Pose::DanceRight),
        },
        // A step to each side, legs apart.
        4 => plain(-1, bob, Pose::Split),
        5 => plain(1, bob, Pose::Split),
        // Arms up with a little jump, and down.
        6 => match half {
            true => plain(0, -2, Pose::Cheer),
            false => plain(0, 0, Pose::Stand),
        },
        7 => match half {
            true => plain(0, 0, Pose::Split),
            false => plain(0, -1, Pose::Cheer),
        },
        // Sway again, leaning into it.
        8..=11 => match half {
            true => plain(1, bob, Pose::DanceRight),
            false => plain(-1, bob, Pose::DanceLeft),
        },
        // Double time.
        12 | 13 => match (p / 5) % 2 {
            0 => plain(0, 0, Pose::DanceLeft),
            _ => plain(0, -1, Pose::DanceRight),
        },
        // A hop.
        14 => {
            let k = p as f32 / BEAT as f32;
            let up = (std::f32::consts::PI * k).sin() * 4.0;
            plain(0, -(up.round() as i32), Pose::Hop)
        }
        // And a cheer, held.
        _ => plain(0, bob, Pose::Cheer),
    }
}

fn extra_step(e: Extra, k: u64) -> Step {
    match e {
        Extra::Spin => match k {
            // Round twice, a quarter turn every six frames.
            0..=47 => {
                let over = match (k / 6) % 4 {
                    0 => Over::SideRight,
                    1 => Over::Back,
                    2 => Over::SideLeft,
                    _ => Over::None,
                };
                Step {
                    dx: 0,
                    dy: 0,
                    pose: Pose::Split,
                    over,
                }
            }
            // And out of it with his arms up.
            48..=59 => plain(0, -3, Pose::Cheer),
            60..=89 => plain(0, -((k / 8 % 2) as i32), Pose::Cheer),
            _ => plain(0, 0, Pose::Stand),
        },
        Extra::Leap => match k {
            // Down, then up and over.
            0..=15 => plain(0, 1, Pose::Split),
            16..=65 => {
                let p = (k - 16) as f32 / 50.0;
                let up = (std::f32::consts::PI * p).sin() * 11.0;
                let over = match k {
                    30..=37 => Over::SideRight,
                    38..=45 => Over::Back,
                    46..=53 => Over::SideLeft,
                    _ => Over::None,
                };
                Step {
                    dx: 0,
                    dy: -(up.round() as i32),
                    pose: Pose::Cheer,
                    over,
                }
            }
            // Landed: a crouch, then a bow to the sparkles.
            66..=77 => plain(0, 1, Pose::Split),
            _ => Step {
                dx: 0,
                dy: 0,
                pose: Pose::Cheer,
                over: Over::Sparkle((k / 6).is_multiple_of(2)),
            },
        },
        Extra::Shades => {
            let shades = |rows: i32, glint: bool| Over::Shades(rows, glint);
            let glint = (k / 10).is_multiple_of(3);
            match k {
                // Down from above his head onto his eyes.
                0..=29 => Step {
                    dx: 0,
                    dy: 0,
                    pose: Pose::Stand,
                    over: shades(12 - (k as i32 * 12 / 29), false),
                },
                // A pose to each side, then both arms up, then cool and still.
                30..=64 => Step {
                    dx: -1,
                    dy: 0,
                    pose: Pose::DanceLeft,
                    over: shades(0, glint),
                },
                65..=99 => Step {
                    dx: 1,
                    dy: 0,
                    pose: Pose::DanceRight,
                    over: shades(0, glint),
                },
                100..=134 => Step {
                    dx: 0,
                    dy: -1,
                    pose: Pose::Cheer,
                    over: shades(0, glint),
                },
                135..=194 => Step {
                    dx: 0,
                    dy: 0,
                    pose: Pose::Split,
                    over: shades(0, glint),
                },
                // And they lift away.
                _ => Step {
                    dx: 0,
                    dy: 0,
                    pose: Pose::Stand,
                    over: shades((k as i32 - 195) * 12 / 24, false),
                },
            }
        }
    }
}

/// Him, dancing: his feet at (`x`, `floor`) before the step moves him.
pub fn draw(s: &mut Screen, x: i32, floor: i32, shown: i32, step: Step) {
    let (x, y) = (x + step.dx, floor + step.dy);
    s.guide(x, y, step.pose, shown);
    let (body, face, back, note) = (s.pal.body, s.pal.face, s.pal.back, s.pal.note);
    match step.over {
        Over::None => {}
        Over::Back => s.rect(x + 3, y - 13, 5, 6, body),
        Over::SideRight => {
            s.rect(x + 3, y - 13, 5, 6, body);
            s.rect(x + 6, y - 13, 2, 6, face);
            s.put(x + 7, y - 11, body);
        }
        Over::SideLeft => {
            s.rect(x + 3, y - 13, 5, 6, body);
            s.rect(x + 3, y - 13, 2, 6, face);
            s.put(x + 3, y - 11, body);
        }
        Over::Shades(rows, glint) => {
            let sy = y - 11 - rows;
            s.hline(x + 2, x + 8, sy, back);
            s.rect(x + 3, sy, 2, 2, back);
            s.rect(x + 6, sy, 2, 2, back);
            if glint && rows == 0 {
                s.put(x + 3, sy, body);
            }
        }
        Over::Sparkle(on) => {
            let spots: [(i32, i32); 4] = match on {
                true => [(-4, -14), (14, -16), (-2, -4), (13, -5)],
                false => [(-3, -17), (15, -12), (-5, -8), (12, -19)],
            };
            for (dx, dy) in spots {
                s.put(x + dx, y + dy, note);
                if on {
                    s.put(x + dx - 1, y + dy, note);
                    s.put(x + dx + 1, y + dy, note);
                    s.put(x + dx, y + dy - 1, note);
                    s.put(x + dx, y + dy + 1, note);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The user asked for more than arms and legs: the phrase moves him, and uses many poses.
    #[test]
    fn the_dance_moves_him_about_and_uses_many_poses() {
        let d = Dance::seeded(1);
        let steps: Vec<Step> = (0..PHRASE).map(|f| d.step(f)).collect();
        let mut poses: Vec<Pose> = Vec::new();
        for s in &steps {
            if !poses.contains(&s.pose) {
                poses.push(s.pose);
            }
        }
        assert!(poses.len() >= 6, "{poses:?}");
        assert!(steps.iter().any(|s| s.dx < 0) && steps.iter().any(|s| s.dx > 0));
        assert!(steps.iter().any(|s| s.dy <= -3), "he hops");
        assert_eq!(d.step(PHRASE + 7), d.step(7), "and round again");
    }

    /// The user's rule: an extra between each 30 seconds and 2 minutes of playback.
    #[test]
    fn extras_come_thirty_seconds_to_two_minutes_of_playback_apart() {
        for seed in [2u64, 77, 987_654_321] {
            let mut d = Dance::seeded(seed);
            let mut s = Screen::default();
            let (mut began, mut last_end, mut seen) = (None::<u64>, 0u64, Vec::new());
            for f in 0..30 * 60 * 60 {
                d.tick(f, true, true);
                draw(&mut s, 100, 100, 17, d.step(f));
                match (d.extra(), began) {
                    (Some(e), None) => {
                        let gap = f - last_end;
                        assert!(gap >= EXTRA_LEAST, "{e:?} after only {gap}");
                        assert!(gap <= EXTRA_MOST_GAP + 1, "{e:?} after {gap}");
                        began = Some(f);
                        seen.push(e);
                    }
                    (None, Some(from)) => {
                        assert!(f - from <= EXTRA_LONGEST);
                        began = None;
                        last_end = f;
                    }
                    _ => {}
                }
            }
            assert!(
                seen.len() >= 14,
                "half an hour has at least fourteen: {}",
                seen.len()
            );
            assert!(seen.windows(2).all(|w| w[0] != w[1]));
            for e in Extra::ALL {
                assert!(seen.contains(&e), "{e:?} never came");
            }
        }
    }

    #[test]
    fn a_pause_or_a_hop_away_holds_the_extras_back() {
        let mut d = Dance::seeded(9);
        for f in 0..3 * EXTRA_MOST_GAP {
            d.tick(f, false, false);
        }
        assert_eq!(d.extra(), None, "nothing while paused");
        for f in 0..3 * EXTRA_MOST_GAP {
            d.tick(f, true, false);
        }
        assert_eq!(d.extra(), None, "nothing while he's off the song's step");
        d.tick(0, true, true);
        assert!(d.extra().is_some(), "then one as soon as he's back");
        d.tick(1, true, false);
        assert_eq!(d.extra(), None, "and hopping away cuts it short");
    }
}
