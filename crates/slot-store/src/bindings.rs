use std::path::Path;

use crate::atomic::atomic_write;
use crate::platform::Platform;

const CONTROLS_FILE: &str = "controls.txt";
const CAROUSEL_FILE: &str = "carousel.txt";
const SHORTCUTS_FILE: &str = "shortcuts.txt";

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Device {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    /// slotPlus: the GKD 350H Ultra's Home button, its shortcuts' modifier.
    Home,
}

/// slotPlus (GKD): whether the shortcuts' modifier is Home, not SELECT. Set once at start-up
/// where there is a Home button (the user, 2026-12-13: SELECT then always reaches the game).
static HOME_MODIFIER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_home_modifier(on: bool) {
    HOME_MODIFIER.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn home_modifier() -> bool {
    HOME_MODIFIER.load(std::sync::atomic::Ordering::Relaxed)
}

impl Device {
    fn is_shoulder(self) -> bool {
        matches!(self, Device::L1 | Device::R1 | Device::L2 | Device::R2)
    }

    pub fn leads(self) -> bool {
        // slotPlus (GKD): Home leads its chords, as SELECT does.
        matches!(self, Device::Select | Device::Start | Device::Home)
    }

    pub const ALL: [Device; 15] = [
        Device::Up,
        Device::Down,
        Device::Left,
        Device::Right,
        Device::A,
        Device::B,
        Device::X,
        Device::Y,
        Device::L1,
        Device::R1,
        Device::L2,
        Device::R2,
        Device::Select,
        Device::Start,
        Device::Home,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Device::Up => "up",
            Device::Down => "down",
            Device::Left => "left",
            Device::Right => "right",
            Device::A => "a",
            Device::B => "b",
            Device::X => "x",
            Device::Y => "y",
            Device::L1 => "l1",
            Device::R1 => "r1",
            Device::L2 => "l2",
            Device::R2 => "r2",
            Device::Select => "select",
            Device::Start => "start",
            Device::Home => "home",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Device::Up => "UP",
            Device::Down => "DOWN",
            Device::Left => "LEFT",
            Device::Right => "RIGHT",
            Device::A => "A",
            Device::B => "B",
            Device::X => "X",
            Device::Y => "Y",
            Device::L1 => "L1",
            Device::R1 => "R1",
            Device::L2 => "L2",
            Device::R2 => "R2",
            Device::Select => "SELECT",
            Device::Start => "START",
            Device::Home => "HOME",
        }
    }

    fn parse(key: &str) -> Option<Device> {
        Device::ALL
            .into_iter()
            .find(|d| d.key().eq_ignore_ascii_case(key.trim()))
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Modifier {
    Select,
    Menu,
    Button(Device),
}

impl Modifier {
    fn key(self) -> &'static str {
        match self {
            Modifier::Select => "select",
            Modifier::Menu => "menu",
            Modifier::Button(d) => d.key(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Modifier::Select => "SEL",
            Modifier::Menu => "MENU",
            Modifier::Button(d) => d.label(),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Binding {
    pub modifier: Option<Modifier>,
    pub button: Device,
}

impl Binding {
    pub fn plain(button: Device) -> Option<Binding> {
        Some(Binding {
            modifier: None,
            button,
        })
    }

    pub fn with(modifier: Modifier, button: Device) -> Option<Binding> {
        Some(Binding {
            modifier: Some(modifier),
            button,
        })
    }

    pub fn pair(first: Device, second: Device) -> Option<Binding> {
        match (first, second) {
            _ if first == second => Binding::plain(first),
            (Device::Select, other) | (other, Device::Select) => {
                Binding::with(Modifier::Select, other)
            }
            // slotPlus (GKD): Home leads whatever it is held with.
            (Device::Home, other) | (other, Device::Home) => {
                Binding::with(Modifier::Button(Device::Home), other)
            }
            (Device::Start, other) | (other, Device::Start) => {
                Binding::with(Modifier::Button(Device::Start), other)
            }
            _ if (first as usize) < (second as usize) => {
                Binding::with(Modifier::Button(first), second)
            }
            _ => Binding::with(Modifier::Button(second), first),
        }
    }

    pub fn text(binding: Option<Binding>) -> String {
        match binding {
            None => "NONE".to_string(),
            Some(Binding {
                modifier: None,
                button,
            }) => button.label().to_string(),
            // The shoulder button of a pair is the one held, so it's said first.
            Some(Binding {
                modifier: Some(Modifier::Button(first)),
                button,
            }) if button.is_shoulder() && !first.is_shoulder() && !first.leads() => {
                format!("{}+{}", button.label(), first.label())
            }
            Some(Binding {
                modifier: Some(m),
                button,
            }) => format!("{}+{}", m.label(), button.label()),
        }
    }

    fn key(binding: Option<Binding>) -> String {
        match binding {
            None => "none".to_string(),
            Some(Binding {
                modifier: None,
                button,
            }) => button.key().to_string(),
            Some(Binding {
                modifier: Some(m),
                button,
            }) => format!("{}+{}", m.key(), button.key()),
        }
    }

    fn parse(value: &str) -> Option<Option<Binding>> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("none") {
            return Some(None);
        }
        let Some((m, b)) = value.split_once('+') else {
            return Some(Binding::plain(Device::parse(value)?));
        };
        let button = Device::parse(b)?;
        if m.trim().eq_ignore_ascii_case(Modifier::Menu.key()) {
            return Some(Binding::with(Modifier::Menu, button));
        }
        Some(Binding::pair(Device::parse(m)?, button))
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GameButton {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Select,
    Start,
    L,
    R,
    TurboA,
    TurboB,
    /// slotPlus 4.0: the Nintendo 64's Z, and the two C buttons with no face button of their
    /// own (C Down and C Left are `A` and `TurboA`, see `name`).
    Z,
    CUp,
    CRight,
    /// slotPlus 4.0: the WonderSwan's Y pad, a button at a time. L and R held turn the D-pad
    /// and the face buttons into it anyway, so these start with nothing.
    YUp,
    YRight,
    YDown,
    YLeft,
}

/// slotPlus 4.0: how many buttons there are in all, `GameButton::ALL` and the systems' own.
const GAME_BUTTONS: usize = 19;

impl GameButton {
    /// The buttons every system was set by together, before 4.0.
    pub const ALL: [GameButton; 12] = [
        GameButton::Up,
        GameButton::Down,
        GameButton::Left,
        GameButton::Right,
        GameButton::A,
        GameButton::B,
        GameButton::Select,
        GameButton::Start,
        GameButton::L,
        GameButton::R,
        GameButton::TurboA,
        GameButton::TurboB,
    ];

    const OWN: [GameButton; 7] = [
        GameButton::Z,
        GameButton::CUp,
        GameButton::CRight,
        GameButton::YUp,
        GameButton::YRight,
        GameButton::YDown,
        GameButton::YLeft,
    ];

    fn every() -> impl Iterator<Item = GameButton> {
        GameButton::ALL.into_iter().chain(GameButton::OWN)
    }

    /// The buttons a system's games have, in the order its Controls page lists them: the face
    /// buttons as the system names them, then the D-pad.
    pub fn of(platform: Platform) -> &'static [GameButton] {
        use GameButton::*;
        match platform {
            // slotPlus (GKD): FCEUmm turns a Disk System disk over on L and ejects it on R.
            // PokeDaisy takes X (its companion) and Y (its quick menu) from the turbo buttons.
            Platform::Gba
            | Platform::Gbav
            | Platform::Nes
            | Platform::Lynx
            | Platform::PdGba
            | Platform::PdGb
            | Platform::PdGbc => &[
                A, B, L, R, Select, Start, TurboA, TurboB, Up, Down, Left, Right,
            ],
            // The pad's X and Y are the turbo buttons'.
            Platform::Snes | Platform::Nds | Platform::PdNds => &[
                A, B, TurboA, TurboB, L, R, Select, Start, Up, Down, Left, Right,
            ],
            // arqN64 has A and B on the pad's B and Y, and C Down and C Left on its A and X.
            Platform::N64 => &[
                B, TurboB, Z, CUp, A, TurboA, CRight, L, R, Start, Up, Down, Left, Right,
            ],
            // A six-button Genesis pad: A, B and C on the face's bottom row (PicoDrive's Y, B
            // and A), X and Z on L1 and R1, Y on X, Mode on SELECT.
            Platform::Md | Platform::Sega32x => &[
                TurboB, B, A, L, TurboA, R, Start, Select, Up, Down, Left, Right,
            ],
            // L and R held turn the D-pad and the face buttons into the Y pad.
            Platform::Ws => &[
                A, B, TurboA, TurboB, L, R, YUp, YDown, YLeft, YRight, Select, Start, Up, Down,
                Left, Right,
            ],
            // These have no L or R, so L1 and R1 stay slot's, to stretch the picture.
            Platform::Gb | Platform::Gbc | Platform::Tg16 | Platform::Pico8 => {
                &[A, B, Select, Start, TurboA, TurboB, Up, Down, Left, Right]
            }
            // Their first button is the pad's B, and none has a Select.
            Platform::Gg | Platform::Ngp | Platform::Sms => {
                &[B, A, Start, TurboB, TurboA, Up, Down, Left, Right]
            }
            // The Pokémon mini: A, B and C (R), Power (Select) and Shake (L). No Start.
            Platform::Pm => &[A, B, R, L, Select, TurboA, TurboB, Up, Down, Left, Right],
        }
    }

    /// slotPlus 4.0: what the button is called on the system itself, in English.
    pub fn name(self, platform: Platform) -> &'static str {
        use GameButton::*;
        match (platform, self) {
            (Platform::Snes | Platform::Nds | Platform::PdNds | Platform::Ws, TurboA) => "X Button",
            (Platform::Snes | Platform::Nds | Platform::PdNds | Platform::Ws, TurboB) => "Y Button",
            (Platform::PdGba | Platform::PdGb | Platform::PdGbc, TurboA) => "Companion",
            (Platform::PdGba | Platform::PdGb | Platform::PdGbc, TurboB) => "Quick Menu",
            (Platform::N64, B) => "A Button",
            (Platform::N64, TurboB) => "B Button",
            (Platform::N64, A) => "C Down",
            (Platform::N64, TurboA) => "C Left",
            (Platform::Md | Platform::Sega32x, TurboB) => "A Button",
            (Platform::Md | Platform::Sega32x, A) => "C Button",
            (Platform::Md | Platform::Sega32x, L) => "X Button",
            (Platform::Md | Platform::Sega32x, TurboA) => "Y Button",
            (Platform::Md | Platform::Sega32x, R) => "Z Button",
            (Platform::Md | Platform::Sega32x, Select) => "Mode",
            (Platform::Ngp, B) => "A Button",
            (Platform::Ngp, A) => "B Button",
            (Platform::Ngp, TurboB) => "Turbo A",
            (Platform::Ngp, TurboA) => "Turbo B",
            (Platform::Ngp, Start) => "Option",
            (Platform::Gg | Platform::Sms, B) => "Button 1",
            (Platform::Gg | Platform::Sms, A) => "Button 2",
            (Platform::Gg | Platform::Sms, TurboB) => "Turbo 1",
            (Platform::Gg | Platform::Sms, TurboA) => "Turbo 2",
            (Platform::Sms, Start) => "Pause",
            (Platform::Tg16, A) => "Button I",
            (Platform::Tg16, B) => "Button II",
            (Platform::Tg16, TurboA) => "Turbo I",
            (Platform::Tg16, TurboB) => "Turbo II",
            (Platform::Tg16, Start) => "Run",
            (Platform::Lynx, L) => "Option 1",
            (Platform::Lynx, R) => "Option 2",
            (Platform::Lynx, Start) => "Pause",
            (Platform::Lynx | Platform::Ws, Select) => "Turn Picture",
            (Platform::Ws, L) => "Y Pad (D-Pad)",
            (Platform::Ws, R) => "Y Pad (Buttons)",
            (Platform::Nes, L) => "Flip Disk",
            (Platform::Nes, R) => "Eject Disk",
            (Platform::Pm, L) => "Shake",
            (Platform::Pm, R) => "C Button",
            (Platform::Pm, Select) => "Power",
            (Platform::Pico8, A) => "X Button",
            (Platform::Pico8, B) => "O Button",
            (Platform::Pico8, TurboA) => "Turbo X",
            (Platform::Pico8, TurboB) => "Turbo O",
            (Platform::Pico8, Start) => "Pause",
            _ => self.label(),
        }
    }

    /// slotPlus 4.0: a turbo button: it presses another over and over. False where the
    /// system's own X and Y are in its place.
    pub fn is_turbo(self, platform: Platform) -> bool {
        self.name(platform).starts_with("Turbo ")
    }

    pub fn label(self) -> &'static str {
        match self {
            GameButton::Up => "Up",
            GameButton::Down => "Down",
            GameButton::Left => "Left",
            GameButton::Right => "Right",
            GameButton::A => "A Button",
            GameButton::B => "B Button",
            GameButton::Select => "Select",
            GameButton::Start => "Start",
            GameButton::L => "L Button",
            GameButton::R => "R Button",
            GameButton::TurboA => "Turbo A",
            GameButton::TurboB => "Turbo B",
            GameButton::Z => "Z Trigger",
            GameButton::CUp => "C Up",
            GameButton::CRight => "C Right",
            GameButton::YUp => "Y Up",
            GameButton::YRight => "Y Right",
            GameButton::YDown => "Y Down",
            GameButton::YLeft => "Y Left",
        }
    }

    fn key(self) -> &'static str {
        match self {
            GameButton::Up => "up",
            GameButton::Down => "down",
            GameButton::Left => "left",
            GameButton::Right => "right",
            GameButton::A => "a",
            GameButton::B => "b",
            GameButton::Select => "select",
            GameButton::Start => "start",
            GameButton::L => "l",
            GameButton::R => "r",
            GameButton::TurboA => "turbo_a",
            GameButton::TurboB => "turbo_b",
            GameButton::Z => "z",
            GameButton::CUp => "c_up",
            GameButton::CRight => "c_right",
            GameButton::YUp => "y_up",
            GameButton::YRight => "y_right",
            GameButton::YDown => "y_down",
            GameButton::YLeft => "y_left",
        }
    }

    fn default_binding(self) -> Option<Binding> {
        let device = match self {
            GameButton::Up => Device::Up,
            GameButton::Down => Device::Down,
            GameButton::Left => Device::Left,
            GameButton::Right => Device::Right,
            GameButton::A => Device::A,
            GameButton::B => Device::B,
            GameButton::Select => Device::Select,
            GameButton::Start => Device::Start,
            GameButton::L => Device::L1,
            GameButton::R => Device::R1,
            GameButton::TurboA => Device::X,
            GameButton::TurboB => Device::Y,
            GameButton::Z => Device::L2,
            // As arqN64 has them: R2 held makes the face buttons the C buttons in their places.
            GameButton::CUp => return Binding::pair(Device::R2, Device::X),
            GameButton::CRight => return Binding::pair(Device::R2, Device::A),
            GameButton::YUp | GameButton::YRight | GameButton::YDown | GameButton::YLeft => {
                return None
            }
        };
        Binding::plain(device)
    }

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shortcut {
    SaveState,
    LoadState,
    Screenshot,
    BrightnessUp,
    BrightnessDown,
    BlueLightDown,
    BlueLightUp,
    ColorCorrection,
    PaletteBack,
    PaletteNext,
    ShaderNext,
    ShaderBack,
    FastForward,
    FastForwardToggle,
    Rewind,
    SunlightUp,
    SunlightDown,
    Reset,
    Guide,
    /// slotPlus: press it, then a button (A, B, X, Y, L or R), to turn that button's turbo on
    /// or off until the game is left.
    Turbo,
}

impl Shortcut {
    pub const ALL: [Shortcut; 20] = [
        Shortcut::SaveState,
        Shortcut::LoadState,
        Shortcut::Screenshot,
        Shortcut::BrightnessUp,
        Shortcut::BrightnessDown,
        Shortcut::BlueLightDown,
        Shortcut::BlueLightUp,
        Shortcut::ColorCorrection,
        Shortcut::PaletteBack,
        Shortcut::PaletteNext,
        Shortcut::ShaderNext,
        Shortcut::ShaderBack,
        Shortcut::FastForward,
        Shortcut::FastForwardToggle,
        Shortcut::Rewind,
        Shortcut::SunlightUp,
        Shortcut::SunlightDown,
        Shortcut::Reset,
        Shortcut::Guide,
        Shortcut::Turbo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Shortcut::SaveState => "Save State",
            Shortcut::LoadState => "Load State",
            Shortcut::Screenshot => "Screenshot",
            Shortcut::BrightnessUp => "Brightness Up",
            Shortcut::BrightnessDown => "Brightness Down",
            Shortcut::BlueLightDown => "Blue Light Down",
            Shortcut::BlueLightUp => "Blue Light Up",
            Shortcut::ColorCorrection => "Color Correction",
            Shortcut::PaletteBack => "Palette Back",
            Shortcut::PaletteNext => "Palette Next",
            Shortcut::ShaderNext => "Shader Next",
            Shortcut::ShaderBack => "Shader Back",
            Shortcut::FastForward => "Fast Forward",
            Shortcut::FastForwardToggle => "FF Toggle",
            Shortcut::Rewind => "Rewind",
            Shortcut::SunlightUp => "Sunlight Up",
            Shortcut::SunlightDown => "Sunlight Down",
            Shortcut::Reset => "Reset Game",
            Shortcut::Guide => "Guide",
            Shortcut::Turbo => "Turbo",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Shortcut::SaveState => "save_state",
            Shortcut::LoadState => "load_state",
            Shortcut::Screenshot => "screenshot",
            Shortcut::BrightnessUp => "brightness_up",
            Shortcut::BrightnessDown => "brightness_down",
            Shortcut::BlueLightDown => "blue_light_down",
            Shortcut::BlueLightUp => "blue_light_up",
            Shortcut::ColorCorrection => "color_correction",
            Shortcut::PaletteBack => "palette_back",
            Shortcut::PaletteNext => "palette_next",
            Shortcut::ShaderNext => "shader_next",
            Shortcut::ShaderBack => "shader_back",
            Shortcut::FastForward => "fast_forward",
            Shortcut::FastForwardToggle => "fast_forward_toggle",
            Shortcut::Rewind => "rewind",
            Shortcut::SunlightUp => "sunlight_up",
            Shortcut::SunlightDown => "sunlight_down",
            Shortcut::Reset => "reset",
            Shortcut::Guide => "guide",
            Shortcut::Turbo => "turbo",
        }
    }

    fn default_binding(self) -> Option<Binding> {
        let select = |b| match home_modifier() {
            true => Binding::with(Modifier::Button(Device::Home), b),
            false => Binding::with(Modifier::Select, b),
        };
        self.default_with(select)
    }

    /// The default as it was with SELECT as the modifier.
    fn select_default(self) -> Option<Binding> {
        self.default_with(|b| Binding::with(Modifier::Select, b))
    }

    fn default_with(self, select: impl Fn(Device) -> Option<Binding>) -> Option<Binding> {
        match self {
            Shortcut::SaveState => select(Device::R1),
            Shortcut::LoadState => select(Device::L1),
            Shortcut::Screenshot => select(Device::X),
            Shortcut::BrightnessUp => select(Device::Up),
            Shortcut::BrightnessDown => select(Device::Down),
            Shortcut::BlueLightDown => select(Device::Left),
            Shortcut::BlueLightUp => select(Device::Right),
            Shortcut::ColorCorrection => select(Device::Y),
            Shortcut::PaletteBack => select(Device::L2),
            Shortcut::PaletteNext => select(Device::R2),
            Shortcut::ShaderNext => select(Device::A),
            Shortcut::ShaderBack => select(Device::B),
            Shortcut::FastForward => Binding::plain(Device::R2),
            Shortcut::FastForwardToggle => None,
            Shortcut::Rewind => Binding::plain(Device::L2),
            Shortcut::Turbo => select(Device::Start),
            Shortcut::SunlightUp | Shortcut::SunlightDown | Shortcut::Reset | Shortcut::Guide => {
                None
            }
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Which of the handheld's buttons press one system's.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Controls {
    game: [Option<Binding>; GAME_BUTTONS],
}

impl Default for Controls {
    fn default() -> Self {
        Controls::of(&GameButton::ALL)
    }
}

impl Controls {
    fn of(buttons: &[GameButton]) -> Controls {
        let mut c = Controls {
            game: [None; GAME_BUTTONS],
        };
        for g in buttons {
            c.set_game(*g, g.default_binding());
        }
        c
    }

    /// slotPlus 4.0: the layout a system starts with.
    pub fn default_for(platform: Platform) -> Controls {
        Controls::of(GameButton::of(platform))
    }

    pub fn game(&self, button: GameButton) -> Option<Binding> {
        self.game[button.index()]
    }

    pub fn set_game(&mut self, button: GameButton, binding: Option<Binding>) {
        self.game[button.index()] = binding;
    }

    /// slotPlus 4.0: whether `device` is held to change what the others press.
    pub fn holds(&self, device: Device) -> bool {
        self.game.iter().flatten().any(|b| match b.modifier {
            Some(Modifier::Button(d)) => d == device || b.button == device,
            Some(Modifier::Select) => device == Device::Select || b.button == device,
            _ => false,
        })
    }

    /// The game's button a binding presses.
    pub fn pressed_by(&self, binding: Option<Binding>) -> Option<GameButton> {
        let binding = Some(binding?);
        GameButton::every().find(|g| self.game(*g) == binding)
    }

    /// Whether `device` presses one of the game's buttons by itself.
    pub fn presses(&self, device: Device) -> bool {
        self.game.contains(&Binding::plain(device))
    }

    /// The layout every system shared before 4.0, as this one plays by it.
    fn carried_to(&self, platform: Platform) -> Controls {
        let mut c = Controls::default_for(platform);
        for g in GameButton::of(platform) {
            if !GameButton::ALL.contains(g) {
                continue;
            }
            // Turbo switched off, where it's a button the system can't do without.
            let missing = self.game(*g).is_none()
                && matches!(g, GameButton::TurboA | GameButton::TurboB)
                && !g.is_turbo(platform);
            let binding = match (missing, g.default_binding()) {
                (true, Some(own)) if !self.presses(own.button) => Some(own),
                _ => self.game(*g),
            };
            c.set_game(*g, binding);
        }
        c
    }

    fn text(&self, buttons: &[GameButton], before: &str) -> String {
        buttons
            .iter()
            .map(|g| format!("{before}{}={}\n", g.key(), Binding::key(self.game(*g))))
            .collect()
    }

    fn take(&mut self, key: &str, value: &str) {
        let game = GameButton::every().find(|g| g.key().eq_ignore_ascii_case(key.trim()));
        if let (Some(g), Some(binding)) = (game, Binding::parse(value)) {
            self.set_game(g, binding);
        }
    }
}

/// slotPlus 4.0: every system's buttons. A system not set yet plays by the layout they all
/// shared before, so a card's own changes carry over; `controls.txt` still opens with it, and
/// each system set since follows with its name before each button (`snes.a=b`).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ControlSet {
    shared: Controls,
    own: Vec<(Platform, Controls)>,
}

impl From<Controls> for ControlSet {
    fn from(shared: Controls) -> ControlSet {
        ControlSet {
            shared,
            own: Vec::new(),
        }
    }
}

impl ControlSet {
    pub fn system(&self, platform: Platform) -> Controls {
        self.own
            .iter()
            .find(|(p, _)| *p == platform)
            .map_or_else(|| self.shared.carried_to(platform), |(_, c)| *c)
    }

    pub fn set_system(&mut self, platform: Platform, controls: Controls) {
        match self.own.iter_mut().find(|(p, _)| *p == platform) {
            Some((_, c)) => *c = controls,
            None => self.own.push((platform, controls)),
        }
    }

    /// Turbo A and Turbo B set to nothing in the layout the systems shared, for a card that
    /// had turbo switched off.
    pub fn unbind_turbo(&mut self) {
        self.shared.set_game(GameButton::TurboA, None);
        self.shared.set_game(GameButton::TurboB, None);
    }

    /// The layout the systems share until they're set, for what no one system's buttons press
    /// (the music player).
    pub fn shared(&self) -> Controls {
        self.shared
    }

    fn text(&self) -> String {
        let mut text = self.shared.text(&GameButton::ALL, "");
        for (p, c) in &self.own {
            text.push_str(&c.text(GameButton::of(*p), &format!("{}.", p.key())));
        }
        text
    }

    fn parse(text: &str) -> ControlSet {
        let mut set = ControlSet::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some((system, button)) = key.split_once('.') else {
                set.shared.take(key, value);
                continue;
            };
            let system = system.trim();
            let Some(p) = Platform::ALL
                .into_iter()
                .find(|p| p.key().eq_ignore_ascii_case(system))
            else {
                continue;
            };
            let mut c = match set.own.iter().find(|(q, _)| *q == p) {
                Some((_, c)) => *c,
                None => Controls::default_for(p),
            };
            c.take(button, value);
            set.set_system(p, c);
        }
        set
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ShortcutKeys {
    keys: [Option<Binding>; 20],
}

impl Default for ShortcutKeys {
    fn default() -> Self {
        ShortcutKeys {
            keys: Shortcut::ALL.map(Shortcut::default_binding),
        }
    }
}

impl ShortcutKeys {
    pub fn get(&self, shortcut: Shortcut) -> Option<Binding> {
        self.keys[shortcut.index()]
    }

    pub fn set(&mut self, shortcut: Shortcut, binding: Option<Binding>) {
        self.keys[shortcut.index()] = binding;
        let rival = match shortcut {
            Shortcut::FastForward => Shortcut::FastForwardToggle,
            Shortcut::FastForwardToggle => Shortcut::FastForward,
            _ => return,
        };
        if binding.is_some() && self.get(rival) == binding {
            self.keys[rival.index()] = None;
        }
    }
}

pub fn read_shortcuts(root: &Path) -> ShortcutKeys {
    let mut keys = ShortcutKeys::default();
    let Ok(text) = std::fs::read_to_string(root.join("Config").join(SHORTCUTS_FILE)) else {
        return keys;
    };
    for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
        let shortcut = Shortcut::ALL
            .into_iter()
            .find(|s| s.key().eq_ignore_ascii_case(key.trim()));
        if let (Some(shortcut), Some(binding)) = (shortcut, Binding::parse(value)) {
            // slotPlus (GKD): a shortcut still on its SELECT default moves to Home's; one the
            // player set themselves stays.
            let binding = match home_modifier() && binding == shortcut.select_default() {
                true => shortcut.default_binding(),
                false => binding,
            };
            keys.set(shortcut, binding);
        }
    }
    keys
}

pub fn write_shortcuts(root: &Path, keys: &ShortcutKeys) -> std::io::Result<()> {
    let text: String = Shortcut::ALL
        .iter()
        .map(|s| format!("{}={}\n", s.key(), Binding::key(keys.get(*s))))
        .collect();
    write(&root.join("Config").join(SHORTCUTS_FILE), &text)
}

fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    atomic_write(path, text.as_bytes())
}

pub fn read_controls(root: &Path) -> ControlSet {
    std::fs::read_to_string(root.join("Config").join(CONTROLS_FILE))
        .map_or_else(|_| ControlSet::default(), |text| ControlSet::parse(&text))
}

pub fn write_controls(root: &Path, c: &ControlSet) -> std::io::Result<()> {
    write(&root.join("Config").join(CONTROLS_FILE), &c.text())
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum CarouselAction {
    PreviousShelf,
    NextShelf,
    Favorite,
    ForgetRecent,
    PreviousCollection,
    NextCollection,
}

impl CarouselAction {
    pub const ALL: [CarouselAction; 6] = [
        CarouselAction::PreviousShelf,
        CarouselAction::NextShelf,
        CarouselAction::Favorite,
        CarouselAction::ForgetRecent,
        CarouselAction::PreviousCollection,
        CarouselAction::NextCollection,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CarouselAction::PreviousShelf => "Previous Shelf",
            CarouselAction::NextShelf => "Next Shelf",
            CarouselAction::Favorite => "Favorite",
            CarouselAction::ForgetRecent => "Remove Recent",
            CarouselAction::PreviousCollection => "Previous",
            CarouselAction::NextCollection => "Next",
        }
    }

    fn key(self) -> &'static str {
        match self {
            CarouselAction::PreviousShelf => "previous_shelf",
            CarouselAction::NextShelf => "next_shelf",
            CarouselAction::Favorite => "favorite",
            CarouselAction::ForgetRecent => "remove_recent",
            CarouselAction::PreviousCollection => "previous_collection",
            CarouselAction::NextCollection => "next_collection",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct CarouselKeys {
    keys: [Option<Binding>; 6],
}

impl Default for CarouselKeys {
    fn default() -> Self {
        CarouselKeys {
            keys: [
                Binding::plain(Device::L1),
                Binding::plain(Device::R1),
                Binding::plain(Device::Y),
                Binding::plain(Device::X),
                Binding::plain(Device::L2),
                Binding::plain(Device::R2),
            ],
        }
    }
}

impl CarouselKeys {
    pub fn get(&self, action: CarouselAction) -> Option<Binding> {
        self.keys[action.index()]
    }

    pub fn set(&mut self, action: CarouselAction, binding: Option<Binding>) {
        self.keys[action.index()] = binding;
    }
}

pub const SHELF_ACTIONS: [CarouselAction; 4] = [
    CarouselAction::PreviousShelf,
    CarouselAction::NextShelf,
    CarouselAction::Favorite,
    CarouselAction::ForgetRecent,
];

pub const COLLECTION_ACTIONS: [CarouselAction; 2] = [
    CarouselAction::PreviousCollection,
    CarouselAction::NextCollection,
];

pub fn read_carousel(root: &Path) -> CarouselKeys {
    let mut keys = CarouselKeys::default();
    let Ok(text) = std::fs::read_to_string(root.join("Config").join(CAROUSEL_FILE)) else {
        return keys;
    };
    for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
        let action = CarouselAction::ALL
            .into_iter()
            .find(|a| a.key().eq_ignore_ascii_case(key.trim()));
        if let (Some(action), Some(binding)) = (action, Binding::parse(value)) {
            keys.set(action, binding);
        }
    }
    keys
}

pub fn write_carousel(root: &Path, keys: &CarouselKeys) -> std::io::Result<()> {
    let text: String = CarouselAction::ALL
        .iter()
        .map(|a| format!("{}={}\n", a.key(), Binding::key(keys.get(*a))))
        .collect();
    write(&root.join("Config").join(CAROUSEL_FILE), &text)
}
