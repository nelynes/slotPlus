use slot_input::{Action, Btn};
use slot_retro::ButtonMask;
use slot_store::{Controls, GameButton, Modifier};

use super::bind::device_btn;

#[derive(Default)]
pub struct Pad {
    held: Vec<Btn>,
    chorded: Vec<Btn>,
}

impl Pad {
    pub fn apply(&mut self, action: Action) {
        let (list, b, down) = match action {
            Action::GbaDown(b) => (&mut self.held, b, true),
            Action::GbaUp(b) => (&mut self.held, b, false),
            Action::MenuChordDown(b) => (&mut self.chorded, b, true),
            Action::MenuChordUp(b) => (&mut self.chorded, b, false),
            _ => return,
        };
        list.retain(|x| *x != b);
        if down {
            list.push(b);
        }
    }

    pub fn mask(&self, controls: &Controls) -> ButtonMask {
        let bits = GameButton::ALL
            .into_iter()
            .filter(|g| {
                controls.game(*g).is_some_and(|binding| {
                    let b = device_btn(binding.button);
                    match binding.modifier {
                        None => self.held.contains(&b),
                        Some(Modifier::Menu) => self.chorded.contains(&b),
                        Some(Modifier::Select | Modifier::Button(_)) => false,
                    }
                })
            })
            .fold(0, |bits, g| bits | bit(g));
        ButtonMask(bits)
    }

    /// slotPlus: `mask` for a core with X and Y buttons of its own (PokeDaisy, the DS). There X
    /// and Y are the game's own buttons, so the handheld's X and Y press them even when the
    /// card has unbound the turbo buttons they press elsewhere, unless they're bound to
    /// another of the game's buttons.
    pub fn mask_with_own_xy(&self, controls: &Controls) -> ButtonMask {
        let bound = |b: Btn| {
            GameButton::ALL.into_iter().any(|g| {
                controls
                    .game(g)
                    .is_some_and(|x| x.modifier.is_none() && device_btn(x.button) == b)
            })
        };
        let own = [(Btn::X, ButtonMask::X), (Btn::Y, ButtonMask::Y)]
            .into_iter()
            .filter(|(b, _)| self.held.contains(b) && !bound(*b))
            .fold(0, |bits, (_, bit)| bits | bit);
        ButtonMask(self.mask(controls).0 | own)
    }

    /// slotPlus (GKD): `mask_with_own_xy` for a core that also takes L2 and R2 as its own
    /// buttons (arqN64: Z, and the C buttons on the face buttons while held).
    pub fn mask_with_own_xy_and_triggers(&self, controls: &Controls) -> ButtonMask {
        let triggers = [(Btn::L2, ButtonMask::L2), (Btn::R2, ButtonMask::R2)]
            .into_iter()
            .filter(|(b, _)| self.held.contains(b))
            .fold(0, |bits, (_, bit)| bits | bit);
        ButtonMask(self.mask_with_own_xy(controls).0 | triggers)
    }

    /// Whether `b` is held, for a core's own button no game button names (PokeDaisy DS's L2).
    pub fn holds(&self, b: Btn) -> bool {
        self.held.contains(&b)
    }

    pub fn clear(&mut self) {
        self.held.clear();
        self.chorded.clear();
    }
}

fn bit(g: GameButton) -> u16 {
    match g {
        GameButton::Up => ButtonMask::UP,
        GameButton::Down => ButtonMask::DOWN,
        GameButton::Left => ButtonMask::LEFT,
        GameButton::Right => ButtonMask::RIGHT,
        GameButton::A => ButtonMask::A,
        GameButton::B => ButtonMask::B,
        GameButton::Select => ButtonMask::SELECT,
        GameButton::Start => ButtonMask::START,
        GameButton::L => ButtonMask::L,
        GameButton::R => ButtonMask::R,
        GameButton::TurboA => ButtonMask::X,
        GameButton::TurboB => ButtonMask::Y,
    }
}
