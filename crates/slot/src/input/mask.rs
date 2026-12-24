use slot_input::{Action, Btn};
use slot_retro::ButtonMask;
use slot_store::{Binding, Controls, GameButton, Modifier, Platform};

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

    /// Whether the button, or both of a pair, is held. MENU's are told apart by the gestures.
    fn pressed(&self, binding: Binding) -> bool {
        let b = device_btn(binding.button);
        match binding.modifier {
            None => self.held.contains(&b),
            Some(Modifier::Menu) => self.chorded.contains(&b),
            Some(Modifier::Select) => self.holds(Btn::Select) && self.holds(b),
            Some(Modifier::Button(first)) => self.holds(device_btn(first)) && self.holds(b),
        }
    }

    /// slotPlus 4.0: the system's buttons held down. A pair held presses only what it's set to,
    /// not what either of its buttons presses alone.
    pub fn buttons(&self, system: Platform, controls: &Controls) -> Vec<GameButton> {
        let bound = || {
            GameButton::of(system)
                .iter()
                .filter_map(|g| Some((*g, controls.game(*g)?)))
        };
        let paired: Vec<Btn> = bound()
            .filter(|(_, b)| self.pressed(*b))
            .flat_map(|(_, b)| match b.modifier {
                Some(Modifier::Select) => vec![Btn::Select, device_btn(b.button)],
                Some(Modifier::Button(first)) => vec![device_btn(first), device_btn(b.button)],
                _ => Vec::new(),
            })
            .collect();
        bound()
            .filter(|(_, b)| {
                self.pressed(*b)
                    && (b.modifier.is_some() || !paired.contains(&device_btn(b.button)))
            })
            .map(|(g, _)| g)
            .collect()
    }

    pub fn mask(&self, system: Platform, controls: &Controls) -> ButtonMask {
        let mut bits = self
            .buttons(system, controls)
            .into_iter()
            .fold(0, |bits, g| bits | bit(g));
        // arqN64 held R2 to make the face buttons the C buttons in their places. C Up and C
        // Right still start there, and while they stay, B and Y beside them do too.
        let stock = |g| controls.game(g) == Controls::default_for(system).game(g);
        if system == Platform::N64
            && self.holds(Btn::R2)
            && stock(GameButton::CUp)
            && stock(GameButton::CRight)
        {
            for (from, to) in [
                (ButtonMask::B, ButtonMask::A),
                (ButtonMask::Y, ButtonMask::X),
            ] {
                if bits & from != 0 {
                    bits = bits & !from | to;
                }
            }
        }
        ButtonMask(bits)
    }

    /// slotPlus 4.0: the WonderSwan's Y pad set to buttons of its own, as Cygne reads it (see
    /// `ButtonMask::wonderswan`).
    pub fn y_pad(&self, controls: &Controls) -> u16 {
        self.buttons(Platform::Ws, controls)
            .into_iter()
            .fold(0, |bits, g| {
                bits | match g {
                    GameButton::YUp => ButtonMask::R2,
                    GameButton::YRight => ButtonMask::R,
                    GameButton::YDown => ButtonMask::L2,
                    GameButton::YLeft => ButtonMask::L,
                    _ => 0,
                }
            })
    }

    /// slotPlus: `mask` for the music player, whose X and Y are its own: the handheld's X and Y
    /// press them even when the card has unbound the turbo buttons they press in games, unless
    /// they're bound to another button.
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
        ButtonMask(self.mask(Platform::Gba, controls).0 | own)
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
        GameButton::Z => ButtonMask::L2,
        GameButton::CUp => ButtonMask::C_UP,
        GameButton::CRight => ButtonMask::C_RIGHT,
        // Only once the pad is laid out for the game (`y_pad`).
        GameButton::YUp | GameButton::YRight | GameButton::YDown | GameButton::YLeft => 0,
    }
}
