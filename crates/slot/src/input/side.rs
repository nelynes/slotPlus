use slot_input::{Btn, RawEvent};
use slot_retro::ButtonMask;
use slot_store::Core;

/// The buttons that play a sideways game on a handheld turned counter-clockwise, where START and
/// SELECT come under the right thumb and R1 and R2 under the left index finger. They skip the
/// shortcuts, which would hold SELECT back to see whether it leads one. X and Y take over from
/// SELECT and START, and L1 from R2.
#[derive(Default)]
pub struct SidePad {
    /// Everything down, with what it was passed on as, or `None` for one of the game's.
    down: Vec<(Btn, Option<Btn>)>,
}

const PLAYED: [Btn; 4] = [Btn::Start, Btn::Select, Btn::R1, Btn::R2];

impl SidePad {
    /// The event slot should see in place of `ev`, if any. A button goes up as whatever it went
    /// down as, even when the game has been turned or left since.
    pub fn take(&mut self, ev: RawEvent, on_side: bool) -> Option<RawEvent> {
        match ev {
            RawEvent::Down(b) => {
                let seen = match self.down.iter().find(|(d, _)| *d == b) {
                    Some((_, seen)) => *seen,
                    None => {
                        let seen = if on_side { self.turned(b) } else { Some(b) };
                        self.down.push((b, seen));
                        seen
                    }
                };
                seen.map(RawEvent::Down)
            }
            RawEvent::Up(b) => match self.down.iter().position(|(d, _)| *d == b) {
                Some(at) => self.down.remove(at).1.map(RawEvent::Up),
                None => Some(ev),
            },
        }
    }

    /// While MENU or SELECT is held the other buttons are its shortcuts, so they keep their names.
    fn turned(&self, b: Btn) -> Option<Btn> {
        let leading = |led: Btn| self.down.iter().any(|(_, seen)| *seen == Some(led));
        if leading(Btn::Menu) || leading(Btn::Select) {
            return Some(b);
        }
        match b {
            b if PLAYED.contains(&b) => None,
            Btn::X => Some(Btn::Select),
            Btn::Y => Some(Btn::Start),
            Btn::L1 => Some(Btn::R2),
            b => Some(b),
        }
    }

    /// What the game's own buttons are holding. With the handheld turned, SELECT is where a right
    /// hand expects A and START where it expects B.
    ///
    /// The WonderSwan's X pad is its four action buttons, by where they are with it turned: X3 on
    /// the right, X4 at the bottom, X2 at the top and X1 on the left.
    pub fn mask(&self, core: Core) -> u16 {
        self.down
            .iter()
            .filter(|(_, seen)| seen.is_none())
            .fold(0, |mask, (b, _)| mask | played(core, *b))
    }
}

fn played(core: Core, b: Btn) -> u16 {
    match (core, b) {
        (Core::Cygne, Btn::Select) => ButtonMask::DOWN,
        (Core::Cygne, Btn::Start) => ButtonMask::LEFT,
        (Core::Cygne, Btn::R1) => ButtonMask::RIGHT,
        (Core::Cygne, Btn::R2) => ButtonMask::UP,
        (Core::Lynx, Btn::Select) => ButtonMask::A,
        (Core::Lynx, Btn::Start) => ButtonMask::B,
        (Core::Lynx, Btn::R1) => ButtonMask::L,
        (Core::Lynx, Btn::R2) => ButtonMask::R,
        _ => 0,
    }
}
