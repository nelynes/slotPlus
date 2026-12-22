use std::path::{Path, PathBuf};

use crate::atomic::atomic_write;
use crate::core::Core;
use crate::gb_palette::{GbColors, GbPalette};
use crate::platform::Platform;
use crate::zone::Zone;

pub const BRIGHTNESS_MAX: u8 = 9;
pub const DIM_MAX: u8 = 6;
pub const BLUE_LIGHT_MAX: u8 = 9;
pub const SATURATION_MAX: u8 = 9;
pub const CONTRAST_MAX: u8 = 9;
pub const SUNLIGHT_MAX: u8 = 10;
pub const VOLUME_MAX: u8 = 100;

const UTC_OFFSET_MIN: i16 = -720;
const UTC_OFFSET_MAX: i16 = 840;

pub const FF_SPEEDS: [u8; 6] = [0, 6, 8, 12, 16, 24];

const FF_SPEED_TEXT: [&str; 6] = ["0", "1.5", "2", "3", "4", "6"];

pub const LID_OFF_MIN: [u8; 6] = [1, 3, 5, 10, 15, 30];

pub const FF_SPEED_DEFAULT: u8 = 24;

pub const RECENTS_MAX: usize = 10;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recent {
    pub platform: Platform,
    pub stem: String,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum ShelfMode {
    #[default]
    All,
    Collections,
}

impl ShelfMode {
    pub fn key(self) -> &'static str {
        match self {
            ShelfMode::All => "all",
            ShelfMode::Collections => "collections",
        }
    }

    pub fn parse(value: &str) -> Option<ShelfMode> {
        match value {
            "all" => Some(ShelfMode::All),
            "collections" => Some(ShelfMode::Collections),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum KidMode {
    #[default]
    Off,
    OneShelf,
    Shelves,
}

impl KidMode {
    pub fn key(self) -> &'static str {
        match self {
            KidMode::Off => "off",
            KidMode::OneShelf => "one",
            KidMode::Shelves => "shelves",
        }
    }

    pub fn parse(value: &str) -> Option<KidMode> {
        match value {
            "off" => Some(KidMode::Off),
            "one" => Some(KidMode::OneShelf),
            "shelves" => Some(KidMode::Shelves),
            _ => None,
        }
    }
}

pub const KID_SHELF_ALL: &str = "all";

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

impl Appearance {
    pub fn light(self) -> bool {
        matches!(self, Appearance::Light)
    }

    pub fn name(self) -> &'static str {
        match self {
            Appearance::Dark => "dark",
            Appearance::Light => "light",
        }
    }

    pub fn parse(name: &str) -> Option<Appearance> {
        match name {
            "dark" => Some(Appearance::Dark),
            "light" => Some(Appearance::Light),
            _ => None,
        }
    }

    pub fn toggle(self) -> Appearance {
        match self {
            Appearance::Dark => Appearance::Light,
            Appearance::Light => Appearance::Dark,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum WallpaperTint {
    #[default]
    Off,
    Low,
    Medium,
    High,
}

impl WallpaperTint {
    pub const ALL: [WallpaperTint; 4] = [
        WallpaperTint::Off,
        WallpaperTint::Low,
        WallpaperTint::Medium,
        WallpaperTint::High,
    ];

    pub fn key(self) -> &'static str {
        match self {
            WallpaperTint::Off => "off",
            WallpaperTint::Low => "low",
            WallpaperTint::Medium => "medium",
            WallpaperTint::High => "high",
        }
    }

    pub fn parse(value: &str) -> Option<WallpaperTint> {
        WallpaperTint::ALL.into_iter().find(|t| t.key() == value)
    }

    pub fn step(self, right: bool) -> WallpaperTint {
        let n = WallpaperTint::ALL.len();
        let at = WallpaperTint::ALL
            .iter()
            .position(|t| *t == self)
            .unwrap_or(0);
        WallpaperTint::ALL[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }
}

/// slotPlus Shelf Life: what holding B to wipe a cart takes off it.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum CleanResets {
    /// The dust and the wear.
    #[default]
    Both,
    /// Only the wear; the dust stays.
    Wear,
    /// Only the dust; the wear stays.
    Dust,
    /// Nothing: holding B doesn't wipe.
    Disabled,
}

impl CleanResets {
    pub const ALL: [CleanResets; 4] = [
        CleanResets::Wear,
        CleanResets::Dust,
        CleanResets::Both,
        CleanResets::Disabled,
    ];

    pub fn key(self) -> &'static str {
        match self {
            CleanResets::Both => "both",
            CleanResets::Wear => "wear",
            CleanResets::Dust => "dust",
            CleanResets::Disabled => "off",
        }
    }

    pub fn parse(value: &str) -> Option<CleanResets> {
        CleanResets::ALL.into_iter().find(|c| c.key() == value)
    }

    /// Whether a wipe takes off the dust.
    pub fn dust(self) -> bool {
        matches!(self, CleanResets::Both | CleanResets::Dust)
    }

    /// Whether a wipe takes off the wear.
    pub fn wear(self) -> bool {
        matches!(self, CleanResets::Both | CleanResets::Wear)
    }

    pub fn step(self, right: bool) -> CleanResets {
        let n = CleanResets::ALL.len();
        let at = CleanResets::ALL
            .iter()
            .position(|c| *c == self)
            .unwrap_or(0);
        CleanResets::ALL[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum BatteryDisplay {
    #[default]
    Both,
    Icon,
    Percent,
}

impl BatteryDisplay {
    pub const ALL: [BatteryDisplay; 3] = [
        BatteryDisplay::Both,
        BatteryDisplay::Icon,
        BatteryDisplay::Percent,
    ];

    pub fn key(self) -> &'static str {
        match self {
            BatteryDisplay::Both => "both",
            BatteryDisplay::Icon => "icon",
            BatteryDisplay::Percent => "percent",
        }
    }

    pub fn parse(value: &str) -> Option<BatteryDisplay> {
        BatteryDisplay::ALL.into_iter().find(|d| d.key() == value)
    }

    pub fn icon(self) -> bool {
        self != BatteryDisplay::Percent
    }

    pub fn percent(self) -> bool {
        self != BatteryDisplay::Icon
    }

    pub fn step(self, right: bool) -> BatteryDisplay {
        let n = BatteryDisplay::ALL.len();
        let at = BatteryDisplay::ALL
            .iter()
            .position(|d| *d == self)
            .unwrap_or(0);
        BatteryDisplay::ALL[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum WallpaperPick {
    None,
    Random,
    Shelf,
    #[default]
    Default,
    Blur,
    File(String),
}

impl WallpaperPick {
    pub fn key(&self) -> String {
        match self {
            WallpaperPick::None => "none".to_string(),
            WallpaperPick::Random => "random".to_string(),
            WallpaperPick::Shelf => "shelf".to_string(),
            WallpaperPick::Default => "default".to_string(),
            WallpaperPick::Blur => "default_blur".to_string(),
            WallpaperPick::File(name) => name.clone(),
        }
    }

    pub fn label(&self) -> String {
        match self {
            WallpaperPick::None => "None".to_string(),
            WallpaperPick::Random => "Random".to_string(),
            WallpaperPick::Shelf => "Per Shelf".to_string(),
            WallpaperPick::Default => "Slot".to_string(),
            WallpaperPick::Blur => "Slot Blur".to_string(),
            WallpaperPick::File(name) => name
                .rsplit_once('.')
                .map(|(stem, _)| stem)
                .unwrap_or(name)
                .to_string(),
        }
    }

    pub fn parse(value: &str) -> WallpaperPick {
        match value {
            "none" => WallpaperPick::None,
            "random" => WallpaperPick::Random,
            "shelf" => WallpaperPick::Shelf,
            "" | "default" => WallpaperPick::Default,
            "default_blur" => WallpaperPick::Blur,
            other => WallpaperPick::File(other.to_string()),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum BezelPick {
    None,
    Default,
    #[default]
    Ags102,
    /// One of the bezels slotPlus bundles for a platform under a name of its
    /// own, such as the TurboGrafx-16's TG16 and PCE.
    Bundled(String),
    File(String),
}

/// How a bundled bezel is written in slot.state, ahead of its name. A colon
/// cannot start a file name a card would hold, so it never reads as a file.
const BUNDLED: &str = "bundled:";

impl BezelPick {
    pub fn key(&self) -> String {
        match self {
            BezelPick::None => "none".to_string(),
            BezelPick::Default => "default".to_string(),
            BezelPick::Ags102 => "ags-102".to_string(),
            BezelPick::Bundled(name) => format!("{BUNDLED}{name}"),
            BezelPick::File(name) => name.clone(),
        }
    }

    pub fn label(&self) -> String {
        match self {
            BezelPick::None => "None".to_string(),
            BezelPick::Default => "Default".to_string(),
            BezelPick::Ags102 => "AGS-102".to_string(),
            BezelPick::Bundled(name) => name.clone(),
            BezelPick::File(name) => {
                let stem = name
                    .rsplit_once('.')
                    .map_or(name.as_str(), |(stem, _)| stem);
                match bezel_scale(name) {
                    Some(scale) => stem[..stem.len() - scale.bezel_suffix().len()].to_string(),
                    None => stem.to_string(),
                }
            }
        }
    }

    pub fn parse(value: &str) -> BezelPick {
        match value {
            "none" => BezelPick::None,
            "default" => BezelPick::Default,
            "" | "ags-102" => BezelPick::Ags102,
            other => match other.strip_prefix(BUNDLED) {
                Some(name) => BezelPick::Bundled(name.to_string()),
                None => BezelPick::File(other.to_string()),
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Scale {
    #[default]
    SpFrame,
    Integer,
    Fit,
    FullScreen,
    /// The GKD's GBA: one whole size past Integer, its edges off the screen.
    IntegerPlus,
}

pub fn bezel_scale(name: &str) -> Option<Scale> {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let stem = stem.to_ascii_lowercase();
    [Scale::SpFrame, Scale::Integer, Scale::Fit]
        .into_iter()
        .find(|scale| stem.ends_with(scale.bezel_suffix()))
}

pub fn bezel_for_scale(name: &str, scale: Scale) -> Option<String> {
    let from = bezel_scale(name)?;
    let (stem, ext) = name.rsplit_once('.')?;
    let base = &stem[..stem.len() - from.bezel_suffix().len()];
    Some(format!("{base}{}.{ext}", scale.bezel_suffix()))
}

impl Scale {
    pub fn bezel_suffix(self) -> &'static str {
        match self {
            Scale::SpFrame => "_spscreen",
            Scale::Integer => "_integer",
            Scale::Fit => "_fit",
            Scale::FullScreen => "_fullscreen",
            Scale::IntegerPlus => "_integerplus",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Scale::SpFrame => "sp-frame",
            Scale::Integer => "integer",
            Scale::Fit => "fit",
            Scale::FullScreen => "full-screen",
            Scale::IntegerPlus => "integer-plus",
        }
    }

    pub fn parse(name: &str) -> Option<Scale> {
        match name {
            "sp-frame" => Some(Scale::SpFrame),
            "integer" => Some(Scale::Integer),
            "fit" => Some(Scale::Fit),
            "full-screen" => Some(Scale::FullScreen),
            "integer-plus" => Some(Scale::IntegerPlus),
            _ => None,
        }
    }
}

/// slotPlus (GKD): how much faster arqN64 runs the N64's CPU and RCP, for less slowdown in
/// the game itself. Off is the console's own speed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum N64Overclock {
    #[default]
    Off,
    X1_5,
    X2,
}

impl N64Overclock {
    pub const ALL: [N64Overclock; 3] = [N64Overclock::Off, N64Overclock::X1_5, N64Overclock::X2];

    /// The word in slot.state, which is also arqN64's `arq_n64_overclock` value.
    pub fn name(self) -> &'static str {
        match self {
            N64Overclock::Off => "1",
            N64Overclock::X1_5 => "1.5",
            N64Overclock::X2 => "2",
        }
    }

    pub fn parse(s: &str) -> Option<N64Overclock> {
        N64Overclock::ALL.into_iter().find(|o| o.name() == s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stretch {
    #[default]
    Classic,
    FullScreen,
}

impl Stretch {
    pub fn name(self) -> &'static str {
        match self {
            Stretch::Classic => "classic",
            Stretch::FullScreen => "full-screen",
        }
    }

    pub fn parse(name: &str) -> Option<Stretch> {
        match name {
            "classic" => Some(Stretch::Classic),
            "full-screen" => Some(Stretch::FullScreen),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Blending {
    #[default]
    Off,
    Mix,
    Ghosting,
}

impl Blending {
    pub const ALL: [Blending; 3] = [Blending::Off, Blending::Mix, Blending::Ghosting];

    pub fn choices(core: Core) -> &'static [Blending] {
        match core {
            Core::Mgba | Core::Gpsp | Core::Armgba | Core::Gambatte => &Blending::ALL,
            #[cfg(feature = "nds")]
            Core::Dsperate => &[Blending::Off],
            // slotPlus's other cores have no frame blending of their own.
            _ => &[Blending::Off],
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Blending::Off => "off",
            Blending::Mix => "mix",
            Blending::Ghosting => "ghosting",
        }
    }

    pub fn parse(value: &str) -> Option<Blending> {
        Blending::ALL.into_iter().find(|b| b.key() == value)
    }

    pub fn step(self, choices: &[Blending], right: bool) -> Blending {
        let n = choices.len();
        let at = choices.iter().position(|&b| b == self).unwrap_or(0);
        choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }
}

/// slotPlus (GKD): a system's own Play settings (Settings → Play → the system). A system
/// with none of its own plays on the card's (`SlotState`'s `ff_speed` and the rest), so a
/// card from before starts every system where it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlayPrefs {
    pub ff_speed: u8,
    pub ff_sound: bool,
    pub rewind: bool,
    pub rumble: bool,
    pub left_stick_dpad: bool,
    pub resume_insert: bool,
    pub resume_power_on: bool,
}

impl PlayPrefs {
    fn line(self) -> String {
        let b = |v: bool| v as u8;
        format!(
            "{},{},{},{},{},{},{}",
            ff_speed_text(self.ff_speed),
            b(self.ff_sound),
            b(self.rewind),
            b(self.rumble),
            b(self.left_stick_dpad),
            b(self.resume_insert),
            b(self.resume_power_on)
        )
    }

    fn parse(value: &str) -> Option<PlayPrefs> {
        let v: Vec<&str> = value.split(',').map(str::trim).collect();
        let [ff, sound, rewind, rumble, stick, insert, power] = v[..] else {
            return None;
        };
        let flag = |s: &str| match s {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        Some(PlayPrefs {
            ff_speed: ff_speed_value(ff)?,
            ff_sound: flag(sound)?,
            rewind: flag(rewind)?,
            rumble: flag(rumble)?,
            left_stick_dpad: flag(stick)?,
            resume_insert: flag(insert)?,
            resume_power_on: flag(power)?,
        })
    }
}

/// The word a system's own Play settings are kept under in slot.state: `play_n64`, `play_gba`.
fn play_key(p: Platform) -> String {
    format!("play_{}", format!("{p:?}").to_ascii_lowercase())
}

impl SlotState {
    /// slotPlus (GKD): a system's Play settings: its own, else the card's.
    pub fn play_for(&self, p: Platform) -> PlayPrefs {
        self.play
            .iter()
            .find(|(q, _)| *q == p)
            .map(|(_, prefs)| *prefs)
            .unwrap_or(PlayPrefs {
                ff_speed: self.ff_speed,
                ff_sound: self.ff_sound,
                rewind: self.rewind,
                // The DS's rumble is DSperate's Rumble Pak in slot 2, which costs games that
                // poll the slot real time: only where it's asked for on the DS's own page.
                rumble: self.rumble && p != Platform::Nds,
                left_stick_dpad: self.left_stick_dpad,
                resume_insert: self.resume_insert,
                resume_power_on: self.resume_power_on,
            })
    }

    /// slotPlus (GKD): gives a system Play settings of its own.
    pub fn set_play(&mut self, p: Platform, prefs: PlayPrefs) {
        match self.play.iter_mut().find(|(q, _)| *q == p) {
            Some((_, kept)) => *kept = prefs,
            None => self.play.push((p, prefs)),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SlotState {
    pub cart: Option<String>,
    pub cart_platform: Option<Platform>,
    pub brightness: u8,
    pub dim: u8,
    pub blue_light: u8,
    pub saturation: u8,
    pub contrast: u8,
    pub volume: u8,
    pub volume_hp: u8,
    pub muted: bool,
    pub muted_hp: bool,
    pub clock_set: bool,
    pub zone: Zone,
    pub clock_24h: bool,
    pub network_time: bool,
    pub rumble: bool,
    pub ff_speed: u8,
    pub ff_sound: bool,
    pub colour_correction_gba: bool,
    pub colour_correction_gb: bool,
    pub colour_correction_gbc: bool,
    pub shader_gba: Shader,
    pub shader_gb: Shader,
    pub shader_gbc: Shader,
    pub shader_ws: Shader,
    pub shader_lynx: Shader,
    pub shader_gg: Shader,
    pub shader_ngp: Shader,
    pub shader_tg16: Shader,
    pub shader_nds: Shader,
    pub shader_pm: Shader,
    /// slotPlus 3.3: PICO-8's, Off or Shimmerless.
    pub shader_pico8: Shader,
    pub shader_nes: Shader,
    /// slotPlus (GKD): the SNES shelf's shader, from `Shader::NES`'s list.
    pub shader_snes: Shader,
    /// slotPlus (GKD): the Nintendo 64 shelf's, from the NES and SNES's list.
    pub shader_n64: Shader,
    pub shader_sms: Shader,
    pub shader_md: Shader,
    pub shader_32x: Shader,
    /// A Pokémon mini game fills the screen (7.5x) instead of sitting at 6x.
    pub pm_full_screen: bool,
    /// slotPlus 3.4: a PICO-8 game not yet sized with L1 or R1 starts filling the screen's
    /// height (square), as L1 does.
    pub pico8_fill: bool,
    /// slotPlus 3.4: run the panel at the playing game's own refresh rate (BaseOS 1.6). On to
    /// start with (the user, 2026-12-17, after it worked on the handheld).
    pub match_refresh: bool,
    /// slotPlus 3.4: the motor's strength, 0 Low, 1 Medium, 2 High (BaseOS 1.6).
    pub rumble_level: u8,
    pub resume_insert: bool,
    pub resume_power_on: bool,
    pub rewind: bool,
    pub gb_palettes: bool,
    pub gb_palette: GbPalette,
    /// slotPlus 3.3: the Palette row's Super Game Boy: a game made for it runs on mGBA's Super
    /// Game Boy, which colours it as the game asks. Over `gb_palettes`, which it leaves alone.
    pub gb_sgb: bool,
    pub appearance: Appearance,
    pub wallpaper: WallpaperPick,
    pub wallpaper_tint: WallpaperTint,
    pub wallpapers_given: bool,
    pub show_recents: bool,
    pub show_titles: bool,
    /// Each system with a cart slot of its own shows it on its shelf, in place
    /// of Slot's.
    pub bespoke_slot: bool,
    pub battery_display: BatteryDisplay,
    /// slotPlus Shelf Life: games never played come shrink-wrapped.
    pub shrink_wrap: bool,
    /// slotPlus Shelf Life: carts left on the shelf gather dust.
    pub dust: bool,
    /// slotPlus Shelf Life: well-played carts show their wear.
    pub wear: bool,
    /// slotPlus Shelf Life: a stamp on the front of carts whose game is beaten or mastered
    /// (RetroAchievements).
    pub stamps: bool,
    /// slotPlus: print last month's play at the start of each month.
    pub monthly: bool,
    /// slotPlus: a wired controller's A/B and X/Y swapped (never the built-in buttons').
    pub pad_swap: bool,
    /// slotPlus: the month ("2026-11") the monthly summary last looked at, so it prints
    /// once a month; empty before it first has.
    pub monthly_seen: String,
    /// slotPlus Shelf Life: what holding B to wipe a cart takes off it.
    pub clean_resets: CleanResets,
    pub wifi_off: bool,
    pub nickname: String,
    /// slotPlus 3.4: the language slot speaks, by its own name ("Español"), from a file in
    /// `Languages/`; empty for English.
    pub language: String,
    pub gb_core: Core,
    /// slotPlus 3.3: Splore draws PICO-8's screen at the panel's full height, not 3x.
    pub splore_fill: bool,
    pub left_stick_dpad: bool,
    pub lid_off_min: Option<u8>,
    pub bezel_gba: BezelPick,
    pub bezel_gb: BezelPick,
    pub bezel_gbc: BezelPick,
    pub bezel_ws: BezelPick,
    pub bezel_lynx: BezelPick,
    pub bezel_gg: BezelPick,
    pub bezel_ngp: BezelPick,
    pub bezel_tg16: BezelPick,
    pub bezel_nds: BezelPick,
    pub bezel_pm: BezelPick,
    pub overlay_gba: Option<String>,
    pub overlay_gb: Option<String>,
    pub overlay_gbc: Option<String>,
    #[cfg(feature = "nds")]
    pub overlay_nds: Option<String>,
    pub scale_gba: Scale,
    pub scale_gb: Scale,
    pub scale_gbc: Scale,
    /// slotPlus (GKD): Scale for the WonderSwan, Lynx, NeoGeo Pocket and TurboGrafx-16.
    pub scale_ws: Scale,
    pub scale_lynx: Scale,
    pub scale_ngp: Scale,
    pub scale_nes: Scale,
    /// slotPlus (GKD): NES games shown in a TV's 4:3 (Aspect: 4:3) and not as their pixels
    /// fall (Uncorrected, 8:7).
    pub nes_tv_aspect: bool,
    /// slotPlus (GKD): the SNES shelf's Scale and Aspect, as the NES's.
    pub scale_snes: Scale,
    pub scale_n64: Scale,
    pub scale_sms: Scale,
    pub scale_md: Scale,
    pub scale_32x: Scale,
    pub overclock_n64: N64Overclock,
    /// slotPlus (GKD): arqN64's Frame Skip on Auto, drawing fewer frames only when it falls
    /// behind (the N64's Play page). Off by default.
    pub frameskip_n64: bool,
    /// slotPlus (GKD): the systems with Play settings of their own (see `play_for`).
    pub play: Vec<(Platform, PlayPrefs)>,
    pub snes_tv_aspect: bool,
    pub scale_tg16: Scale,
    pub stretch_gb: Stretch,
    pub stretch_gbc: Stretch,
    pub blending_gba: Blending,
    pub blending_gb: Blending,
    pub blending_gbc: Blending,
    pub recents: Vec<Recent>,
    pub favorites: Vec<Recent>,
    pub shelf: Option<String>,
    pub shelf_cart: Option<Recent>,
    pub shelf_mode: ShelfMode,
    pub collection: Option<String>,
    pub gba_video: bool,
    pub kid_mode: KidMode,
    pub kid_shelf: String,
    /// slotPlus: minutes of play a locked Kid Mode allows each day; 0 is no limit.
    pub kid_allowance: u16,
    /// slotPlus: the local day (days since 1970) `kid_used` counts, and the seconds
    /// played on it in a locked Kid Mode.
    pub kid_day: i64,
    pub kid_used: u32,
    /// slotPlus 3.4: the loudest a locked Kid Mode lets the volume go, in percent; 0 is no
    /// limit.
    pub kid_volume_cap: u8,
    /// slotPlus 3.4: when a locked Kid Mode stops play, in minutes after midnight; None is no
    /// bedtime. Play starts again at `kid_wake`.
    pub kid_bedtime: Option<u16>,
    pub kid_wake: u16,
    /// slotPlus 3.4: both ears hear the same sound (Settings > System), for one earbud or one
    /// good ear.
    pub mono: bool,
    /// slotPlus 3.4: X renames the cart in front (a tap) or deletes it (held, then asked).
    pub edit_carts: bool,
    /// slotPlus 3.4: a double tap of MENU in a game opens States, as before 3.4, rather than
    /// the cart switcher.
    pub double_tap_states: bool,
}

impl SlotState {
    pub fn gb_colors(&self) -> GbColors {
        match (self.gb_sgb, self.gb_palettes) {
            (true, _) => GbColors::Sgb,
            (false, true) => GbColors::Palette(self.gb_palette),
            (false, false) => GbColors::Auto,
        }
    }

    pub fn set_gb_colors(&mut self, to: GbColors) {
        self.gb_sgb = to == GbColors::Sgb;
        match to {
            GbColors::Auto => self.gb_palettes = false,
            GbColors::Sgb => {}
            GbColors::Palette(p) => {
                self.gb_palettes = true;
                self.gb_palette = p;
            }
        }
    }

    pub fn played(&mut self, platform: Platform, stem: &str) {
        self.recents
            .retain(|r| !(r.platform == platform && r.stem == stem));
        self.recents.insert(
            0,
            Recent {
                platform,
                stem: stem.to_string(),
            },
        );
        self.recents.truncate(RECENTS_MAX);
    }

    pub fn forget(&mut self, platform: Platform, stem: &str) {
        self.recents
            .retain(|r| !(r.platform == platform && r.stem == stem));
    }

    pub fn is_favorite(&self, platform: Platform, stem: &str) -> bool {
        self.favorites
            .iter()
            .any(|f| f.platform == platform && f.stem == stem)
    }

    pub fn toggle_favorite(&mut self, platform: Platform, stem: &str) -> bool {
        if self.is_favorite(platform, stem) {
            self.favorites
                .retain(|f| !(f.platform == platform && f.stem == stem));
            return false;
        }
        self.favorites.push(Recent {
            platform,
            stem: stem.to_string(),
        });
        true
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shader {
    Off,
    Lcd3x,
    Grid,
    Dot,
    Simpletex,
    Shimmerless,
    Transparent,
    /// slotPlus (GKD): the NES and SNES shelves' TV looks: RetroArch's classic scanlines,
    /// zfast CRT, and a curved CRT after Cannoli's.
    Scanlines,
    Crt,
    CurvedCrt,
}

impl Shader {
    pub const GBA: [Shader; 5] = [
        Shader::Off,
        Shader::Lcd3x,
        Shader::Grid,
        Shader::Dot,
        Shader::Shimmerless,
    ];
    pub const GBA_3_2: [Shader; 4] = [Shader::Off, Shader::Lcd3x, Shader::Grid, Shader::Dot];
    /// The Game Boy and Game Boy Color list, Transparent among them.
    pub const GB: [Shader; 6] = [
        Shader::Off,
        Shader::Lcd3x,
        Shader::Grid,
        Shader::Simpletex,
        Shader::Shimmerless,
        Shader::Transparent,
    ];
    /// slotPlus 3.3: a PokeDaisy Game Boy game's: the Game Boy's LCD ones, as #43 asked
    /// (colour correction and the LCD grid on the PokeDaisy shelf, not its screen textures).
    pub const POKEDAISY_GB: [Shader; 4] = [
        Shader::Off,
        Shader::Lcd3x,
        Shader::Grid,
        Shader::Shimmerless,
    ];
    /// The WonderSwan picks from the Game Boy's filters bar Transparent, which
    /// is made for the Game Boy's unlit screen, and the Lynx from the GBA's.
    pub const WS: [Shader; 5] = [
        Shader::Off,
        Shader::Lcd3x,
        Shader::Grid,
        Shader::Simpletex,
        Shader::Shimmerless,
    ];
    pub const LYNX: [Shader; 5] = Shader::GBA;
    /// The Game Gear's 160x144 screen sits at 3x like the Game Boy's, so it
    /// picks from the WonderSwan's list: the Game Boy's filters bar Transparent.
    pub const GG: [Shader; 5] = Shader::WS;
    /// The NeoGeo Pocket's 160x152 screen sits at 3x like the Game Boy's, so
    /// it picks from the same list as the Game Gear.
    pub const NGP: [Shader; 5] = Shader::WS;
    /// The TurboExpress's colour LCD picks from the same list as the Lynx's, and slotPlus (GKD):
    /// the TurboGrafx-16 was a TV's console too, so it has the TV looks after them.
    pub const TG16: [Shader; 8] = [
        Shader::Off,
        Shader::Lcd3x,
        Shader::Grid,
        Shader::Dot,
        Shader::Shimmerless,
        Shader::Scanlines,
        Shader::Crt,
        Shader::CurvedCrt,
    ];
    /// The DS's two screens pick from the GBA's list, as the TurboExpress does.
    pub const NDS: [Shader; 5] = Shader::GBA;
    /// The Pokémon mini's unlit screen picks from the Game Boy's list, Transparent among them.
    pub const PM: [Shader; 6] = Shader::GB;
    /// slotPlus 3.3: PICO-8 had no LCD to imitate: Off, or Shimmerless to keep its pixels even
    /// when the picture fills the screen's height (3.75x). slotPlus 3.4: LCD too, for the look.
    pub const PICO8: [Shader; 3] = [Shader::Off, Shader::Lcd3x, Shader::Shimmerless];
    pub const NES: [Shader; 6] = [
        Shader::Off,
        Shader::Shimmerless,
        Shader::Simpletex,
        Shader::Scanlines,
        Shader::Crt,
        Shader::CurvedCrt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Shader::Off => "off",
            Shader::Lcd3x => "lcd3x",
            Shader::Grid => "grid",
            Shader::Dot => "dot",
            Shader::Simpletex => "simpletex",
            Shader::Shimmerless => "shimmerless",
            Shader::Transparent => "transparent",
            Shader::Scanlines => "scanlines",
            Shader::Crt => "crt",
            Shader::CurvedCrt => "curved_crt",
        }
    }

    pub fn parse(name: &str) -> Option<Shader> {
        [
            Shader::Off,
            Shader::Lcd3x,
            Shader::Grid,
            Shader::Dot,
            Shader::Simpletex,
            Shader::Shimmerless,
            Shader::Transparent,
            Shader::Scanlines,
            Shader::Crt,
            Shader::CurvedCrt,
        ]
        .into_iter()
        .find(|s| s.name() == name)
    }

    pub fn step(self, choices: &[Shader], right: bool) -> Shader {
        let n = choices.len();
        let at = choices.iter().position(|&s| s == self).unwrap_or(0);
        choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
    }
}

impl Default for SlotState {
    fn default() -> Self {
        SlotState {
            cart: None,
            cart_platform: None,
            brightness: 5,
            dim: 0,
            blue_light: 0,
            saturation: 0,
            contrast: 0,
            volume: 60,
            volume_hp: 60,
            muted: false,
            muted_hp: false,
            clock_set: false,
            zone: Zone::default(),
            clock_24h: true,
            network_time: false,
            rumble: true,
            ff_speed: FF_SPEED_DEFAULT,
            ff_sound: false,
            colour_correction_gba: false,
            colour_correction_gb: false,
            colour_correction_gbc: false,
            // slotPlus (GKD): each handheld starts on its own screen's look (the user,
            // 2026-12-22). A card with settings keeps its own.
            shader_gba: Shader::Lcd3x,
            shader_gb: Shader::Transparent,
            shader_gbc: Shader::Transparent,
            shader_ws: Shader::Lcd3x,
            shader_lynx: Shader::Lcd3x,
            shader_gg: Shader::Lcd3x,
            shader_ngp: Shader::Lcd3x,
            shader_tg16: Shader::Shimmerless,
            shader_nds: Shader::Lcd3x,
            shader_pm: Shader::Lcd3x,
            shader_pico8: Shader::Shimmerless,
            shader_nes: Shader::Shimmerless,
            shader_snes: Shader::Shimmerless,
            shader_n64: Shader::Shimmerless,
            shader_sms: Shader::Shimmerless,
            shader_md: Shader::Shimmerless,
            shader_32x: Shader::Shimmerless,
            pm_full_screen: false,
            pico8_fill: false,
            match_refresh: true,
            rumble_level: 1,
            resume_insert: true,
            resume_power_on: true,
            rewind: true,
            gb_palettes: false,
            gb_palette: GbPalette::DEFAULT,
            gb_sgb: false,
            appearance: Appearance::Dark,
            wallpaper: WallpaperPick::Default,
            wallpaper_tint: WallpaperTint::Off,
            wallpapers_given: false,
            show_recents: false,
            show_titles: false,
            bespoke_slot: false,
            battery_display: BatteryDisplay::Both,
            shrink_wrap: true,
            dust: true,
            wear: true,
            stamps: true,
            monthly: true,
            pad_swap: false,
            monthly_seen: String::new(),
            clean_resets: CleanResets::Both,
            wifi_off: false,
            nickname: String::new(),
            language: String::new(),
            gb_core: Core::Gambatte,
            splore_fill: false,
            left_stick_dpad: true,
            lid_off_min: None,
            bezel_gba: BezelPick::Ags102,
            bezel_gb: BezelPick::Ags102,
            bezel_gbc: BezelPick::Ags102,
            bezel_ws: BezelPick::None,
            bezel_lynx: BezelPick::None,
            bezel_gg: BezelPick::None,
            bezel_ngp: BezelPick::None,
            bezel_tg16: BezelPick::None,
            // nelynes's DS Lite set, bundled in slot-ui (slot_ui::DS_LITE_BEZEL).
            bezel_nds: BezelPick::Bundled(String::from("DS Lite")),
            bezel_pm: BezelPick::None,
            overlay_gba: None,
            overlay_gb: None,
            overlay_gbc: None,
            #[cfg(feature = "nds")]
            overlay_nds: None,
            scale_gba: Scale::Fit,
            scale_gb: Scale::SpFrame,
            scale_gbc: Scale::SpFrame,
            scale_ws: Scale::Integer,
            scale_lynx: Scale::Integer,
            scale_ngp: Scale::Integer,
            scale_nes: Scale::Integer,
            nes_tv_aspect: false,
            scale_snes: Scale::Integer,
            scale_n64: Scale::Integer,
            scale_sms: Scale::Integer,
            scale_md: Scale::Integer,
            scale_32x: Scale::Integer,
            overclock_n64: N64Overclock::Off,
            frameskip_n64: false,
            play: Vec::new(),
            snes_tv_aspect: false,
            scale_tg16: Scale::Integer,
            stretch_gb: Stretch::Classic,
            stretch_gbc: Stretch::Classic,
            blending_gba: Blending::Off,
            blending_gb: Blending::Off,
            blending_gbc: Blending::Off,
            recents: Vec::new(),
            favorites: Vec::new(),
            shelf: None,
            shelf_cart: None,
            shelf_mode: ShelfMode::All,
            collection: None,
            gba_video: false,
            kid_mode: KidMode::Off,
            kid_shelf: KID_SHELF_ALL.to_string(),
            kid_allowance: 0,
            kid_day: 0,
            kid_used: 0,
            kid_volume_cap: 0,
            kid_bedtime: None,
            kid_wake: 7 * 60,
            mono: false,
            edit_carts: false,
            double_tap_states: false,
        }
    }
}

fn state_path(root: &Path) -> PathBuf {
    root.join("Config").join("slot.state")
}

pub fn legacy_turbo_off(root: &Path) -> bool {
    std::fs::read_to_string(state_path(root)).is_ok_and(|text| {
        text.lines()
            .filter_map(|l| l.split_once('='))
            .any(|(key, value)| key.trim() == "turbo" && flag(value.trim()) == Some(false))
    })
}

const RECENTS_FILE: &str = "recents.txt";
const FAVORITES_FILE: &str = "favorites.txt";

fn list_path(root: &Path, name: &str) -> PathBuf {
    root.join("Config").join(name)
}

pub fn read_slot_state(root: &Path) -> SlotState {
    let mut s: SlotState = std::fs::read(state_path(root))
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| parse(&s))
        .unwrap_or_default();
    s.recents = read_list(root, RECENTS_FILE);
    s.recents.truncate(RECENTS_MAX);
    s.favorites = read_list(root, FAVORITES_FILE);
    s
}

fn read_list(root: &Path, name: &str) -> Vec<Recent> {
    let text = std::fs::read_to_string(list_path(root, name)).unwrap_or_default();
    let mut list: Vec<Recent> = Vec::new();
    for r in text.lines().filter_map(recent_value) {
        if !list.contains(&r) {
            list.push(r);
        }
    }
    list
}

fn write_list(root: &Path, name: &str, list: &[Recent]) -> std::io::Result<()> {
    let text: String = list
        .iter()
        .map(|r| format!("{}/{}\n", platform_key(r.platform), r.stem))
        .collect();
    let path = list_path(root, name);
    if std::fs::read(&path).map_or(text.is_empty(), |old| old == text.as_bytes()) {
        return Ok(());
    }
    atomic_write(&path, text.as_bytes())
}

pub fn write_slot_state(root: &Path, s: &SlotState) -> std::io::Result<()> {
    atomic_write(&state_path(root), state_text(s).as_bytes())?;
    write_list(root, RECENTS_FILE, &s.recents)?;
    write_list(root, FAVORITES_FILE, &s.favorites)
}

/// slotPlus: the settings that shape one system's picture, by their keys in the state file:
/// what a game's own screen settings hold (Settings → Screen in a game, hold SELECT).
/// Brightness, blue light, saturation and contrast are the handheld's, never a game's.
/// slotPlus 3.4: the loudest Kid Mode lets the volume go when it's on (and locked, which slot
/// checks): its limit, or all the way when it has none.
pub fn volume_cap(state: &SlotState) -> u8 {
    match (state.kid_mode, state.kid_volume_cap) {
        (KidMode::Off, _) | (_, 0) => VOLUME_MAX,
        (_, cap) => cap.min(VOLUME_MAX),
    }
}

pub fn screen_keys(platform: Platform) -> Vec<String> {
    let system = match platform.hardware() {
        Platform::Gba | Platform::Gbav => "gba",
        Platform::Gb => "gb",
        Platform::Gbc => "gbc",
        Platform::Ws => "ws",
        Platform::Lynx => "lynx",
        Platform::Gg => "gg",
        Platform::Ngp => "ngp",
        Platform::Tg16 => "tg16",
        Platform::Nds => "nds",
        Platform::Pm => "pm",
        Platform::Pico8 => "pico8",
        Platform::Nes => "nes",
        Platform::Snes => "snes",
        Platform::N64 => "n64",
        Platform::Sms => "sms",
        Platform::Md => "md",
        Platform::Sega32x => "32x",
        _ => return Vec::new(),
    };
    let mut keys: Vec<String> = [
        "shader",
        "scale",
        "stretch",
        "bezel",
        "overlay",
        "blending",
        "colour_correction",
    ]
    .iter()
    .map(|k| format!("{k}_{system}"))
    .collect();
    keys.extend(
        match system {
            "gb" => &["gb_palette", "gb_palettes"][..],
            "pm" => &["pm_full_screen"],
            "nes" => &["nes_tv_aspect"],
            "snes" => &["snes_tv_aspect"],
            _ => &[],
        }
        .iter()
        .map(|k| k.to_string()),
    );
    keys
}

/// slotPlus: the lines of a state that `keys` name, as the state file writes them.
pub fn state_lines(s: &SlotState, keys: &[String]) -> Vec<(String, String)> {
    state_text(s)
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(k, _)| keys.iter().any(|want| want == k))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// slotPlus: a state with some of its lines replaced. A key the state file doesn't have, or
/// a value it can't read, leaves the state's own.
pub fn with_state_lines(s: &SlotState, lines: &[(String, String)]) -> SlotState {
    let text: String = state_text(s)
        .lines()
        .map(|line| {
            let key = line.split_once('=').map_or(line, |(k, _)| k);
            match lines.iter().find(|(k, _)| k == key) {
                Some((k, v)) => format!("{k}={v}\n"),
                None => format!("{line}\n"),
            }
        })
        .collect();
    let mut out = parse(&text).unwrap_or_else(|| s.clone());
    out.recents = s.recents.clone();
    out.favorites = s.favorites.clone();
    out
}

fn state_text(s: &SlotState) -> String {
    let mut text = format!(
        "cart={}\ncart_platform={}\nbrightness={}\nblue_light={}\nvolume={}\nvolume_hp={}\nmuted={}\nmuted_hp={}\nclock_set={}\nzone={}\nclock_24h={}\nnetwork_time={}\nrumble={}\nff_speed={}\nff_sound={}\ncolour_correction_gba={}\ncolour_correction_gb={}\nshader_gba={}\nshader_gb={}\nrewind={}\ngb_palettes={}\ngb_palette={}\nappearance={}\nwallpaper={}\n",
        s.cart.as_deref().unwrap_or(""),
        s.cart_platform.map_or(String::new(), platform_key),
        s.brightness,
        s.blue_light,
        s.volume,
        s.volume_hp,
        s.muted as u8,
        s.muted_hp as u8,
        s.clock_set as u8,
        s.zone.id(),
        s.clock_24h as u8,
        s.network_time as u8,
        s.rumble as u8,
        ff_speed_text(s.ff_speed),
        s.ff_sound as u8,
        s.colour_correction_gba as u8,
        s.colour_correction_gb as u8,
        s.shader_gba.name(),
        s.shader_gb.name(),
        s.rewind as u8,
        s.gb_palettes as u8,
        s.gb_palette.core_name(),
        s.appearance.name(),
        s.wallpaper.key()
    );
    text.push_str(&format!(
        "colour_correction_gbc={}\n",
        s.colour_correction_gbc as u8
    ));
    text.push_str(&format!("shader_gbc={}\n", s.shader_gbc.name()));
    text.push_str(&format!("dim={}\n", s.dim));
    text.push_str(&format!("shader_ws={}\n", s.shader_ws.name()));
    text.push_str(&format!("shader_lynx={}\n", s.shader_lynx.name()));
    text.push_str(&format!("shader_gg={}\n", s.shader_gg.name()));
    text.push_str(&format!("shader_ngp={}\n", s.shader_ngp.name()));
    text.push_str(&format!("shader_tg16={}\n", s.shader_tg16.name()));
    text.push_str(&format!("shader_nds={}\n", s.shader_nds.name()));
    text.push_str(&format!("shader_pm={}\n", s.shader_pm.name()));
    text.push_str(&format!("shader_pico8={}\n", s.shader_pico8.name()));
    text.push_str(&format!("shader_nes={}\n", s.shader_nes.name()));
    text.push_str(&format!("shader_snes={}\n", s.shader_snes.name()));
    text.push_str(&format!("shader_n64={}\n", s.shader_n64.name()));
    text.push_str(&format!("shader_sms={}\n", s.shader_sms.name()));
    text.push_str(&format!("shader_md={}\n", s.shader_md.name()));
    text.push_str(&format!("shader_32x={}\n", s.shader_32x.name()));
    text.push_str(&format!("pm_full_screen={}\n", u8::from(s.pm_full_screen)));
    text.push_str(&format!("pico8_fill={}\n", u8::from(s.pico8_fill)));
    text.push_str(&format!("match_refresh={}\n", u8::from(s.match_refresh)));
    text.push_str(&format!("rumble_level={}\n", s.rumble_level));
    if s.gb_sgb {
        text.push_str("gb_sgb=1\n");
    }
    text.push_str(&format!("saturation={}\n", s.saturation));
    text.push_str(&format!("contrast={}\n", s.contrast));
    text.push_str(&format!("wallpaper_tint={}\n", s.wallpaper_tint.key()));
    text.push_str(&format!("wallpapers_given={}\n", s.wallpapers_given as u8));
    text.push_str(&format!("show_recents={}\n", s.show_recents as u8));
    text.push_str(&format!("show_titles={}\n", s.show_titles as u8));
    text.push_str(&format!("bespoke_slot={}\n", s.bespoke_slot as u8));
    text.push_str(&format!("battery_display={}\n", s.battery_display.key()));
    text.push_str(&format!("shrink_wrap={}\n", s.shrink_wrap as u8));
    text.push_str(&format!("dust={}\n", s.dust as u8));
    text.push_str(&format!("clean_resets={}\n", s.clean_resets.key()));
    text.push_str(&format!("wear={}\n", s.wear as u8));
    text.push_str(&format!("stamps={}\n", s.stamps as u8));
    text.push_str(&format!("monthly={}\n", s.monthly as u8));
    text.push_str(&format!("pad_swap={}\n", s.pad_swap as u8));
    if !s.monthly_seen.is_empty() {
        text.push_str(&format!("monthly_seen={}\n", s.monthly_seen));
    }
    if s.wifi_off {
        text.push_str("wifi_off=1\n");
    }
    if !s.nickname.is_empty() {
        text.push_str(&format!("nickname={}\n", s.nickname));
    }
    if !s.language.is_empty() {
        text.push_str(&format!("language={}\n", s.language));
    }
    text.push_str(&format!("gb_core={}\n", s.gb_core.as_str()));
    if s.splore_fill {
        text.push_str("splore_fill=1\n");
    }
    text.push_str(&format!("left_stick_dpad={}\n", s.left_stick_dpad as u8));
    text.push_str(&format!("resume_insert={}\n", s.resume_insert as u8));
    text.push_str(&format!("resume_power_on={}\n", s.resume_power_on as u8));
    if let Some(min) = s.lid_off_min {
        text.push_str(&format!("lid_off_min={min}\n"));
    }
    text.push_str(&format!("bezel_gba={}\n", s.bezel_gba.key()));
    text.push_str(&format!("bezel_gb={}\n", s.bezel_gb.key()));
    text.push_str(&format!("bezel_gbc={}\n", s.bezel_gbc.key()));
    text.push_str(&format!("bezel_ws={}\n", s.bezel_ws.key()));
    text.push_str(&format!("bezel_lynx={}\n", s.bezel_lynx.key()));
    text.push_str(&format!("bezel_gg={}\n", s.bezel_gg.key()));
    text.push_str(&format!("bezel_ngp={}\n", s.bezel_ngp.key()));
    text.push_str(&format!("bezel_tg16={}\n", s.bezel_tg16.key()));
    text.push_str(&format!("bezel_nds={}\n", s.bezel_nds.key()));
    text.push_str(&format!("bezel_pm={}\n", s.bezel_pm.key()));
    text.push_str(&format!(
        "overlay_gba={}\n",
        s.overlay_gba.as_deref().unwrap_or_default()
    ));
    text.push_str(&format!(
        "overlay_gb={}\n",
        s.overlay_gb.as_deref().unwrap_or_default()
    ));
    text.push_str(&format!(
        "overlay_gbc={}\n",
        s.overlay_gbc.as_deref().unwrap_or_default()
    ));
    #[cfg(feature = "nds")]
    text.push_str(&format!(
        "overlay_nds={}\n",
        s.overlay_nds.as_deref().unwrap_or_default()
    ));
    text.push_str(&format!("scale_gba={}\n", s.scale_gba.name()));
    text.push_str(&format!("scale_gb={}\n", s.scale_gb.name()));
    text.push_str(&format!("scale_gbc={}\n", s.scale_gbc.name()));
    text.push_str(&format!("scale_ws={}\n", s.scale_ws.name()));
    text.push_str(&format!("scale_lynx={}\n", s.scale_lynx.name()));
    text.push_str(&format!("scale_ngp={}\n", s.scale_ngp.name()));
    text.push_str(&format!("scale_nes={}\n", s.scale_nes.name()));
    text.push_str(&format!("nes_tv_aspect={}\n", u8::from(s.nes_tv_aspect)));
    text.push_str(&format!("scale_snes={}\n", s.scale_snes.name()));
    text.push_str(&format!("scale_n64={}\n", s.scale_n64.name()));
    text.push_str(&format!("scale_sms={}\n", s.scale_sms.name()));
    text.push_str(&format!("scale_md={}\n", s.scale_md.name()));
    text.push_str(&format!("scale_32x={}\n", s.scale_32x.name()));
    text.push_str(&format!("overclock_n64={}\n", s.overclock_n64.name()));
    text.push_str(&format!("frameskip_n64={}\n", u8::from(s.frameskip_n64)));
    for (p, prefs) in &s.play {
        text.push_str(&format!("{}={}\n", play_key(*p), prefs.line()));
    }
    text.push_str(&format!("snes_tv_aspect={}\n", u8::from(s.snes_tv_aspect)));
    text.push_str(&format!("scale_tg16={}\n", s.scale_tg16.name()));
    text.push_str(&format!("stretch_gb={}\n", s.stretch_gb.name()));
    text.push_str(&format!("stretch_gbc={}\n", s.stretch_gbc.name()));
    text.push_str(&format!("blending_gba={}\n", s.blending_gba.key()));
    text.push_str(&format!("blending_gb={}\n", s.blending_gb.key()));
    text.push_str(&format!("blending_gbc={}\n", s.blending_gbc.key()));
    text.push_str(&format!("shelf={}\n", s.shelf.as_deref().unwrap_or("")));
    text.push_str(&format!(
        "shelf_cart={}\n",
        s.shelf_cart.as_ref().map_or(String::new(), |r| format!(
            "{}/{}",
            platform_key(r.platform),
            r.stem
        ))
    ));
    text.push_str(&format!("shelf_mode={}\n", s.shelf_mode.key()));
    text.push_str(&format!("kid_mode={}\n", s.kid_mode.key()));
    text.push_str(&format!("kid_shelf={}\n", s.kid_shelf));
    text.push_str(&format!("kid_allowance={}\n", s.kid_allowance));
    text.push_str(&format!("kid_day={}\n", s.kid_day));
    text.push_str(&format!("kid_used={}\n", s.kid_used));
    text.push_str(&format!("kid_volume_cap={}\n", s.kid_volume_cap));
    match s.kid_bedtime {
        Some(at) => text.push_str(&format!("kid_bedtime={at}\n")),
        None => text.push_str("kid_bedtime=off\n"),
    }
    text.push_str(&format!("kid_wake={}\n", s.kid_wake));
    text.push_str(&format!("mono={}\n", s.mono as u8));
    text.push_str(&format!("edit_carts={}\n", s.edit_carts as u8));
    text.push_str(&format!("double_tap_states={}\n", s.double_tap_states as u8));
    text.push_str(&format!(
        "collection={}\n",
        s.collection.as_deref().unwrap_or("")
    ));
    text.push_str(&format!("gba_video={}\n", s.gba_video as u8));
    text
}

fn auto_load_value(value: &str) -> Option<(bool, bool)> {
    match value {
        "1" => Some((true, true)),
        "power" => Some((false, true)),
        "0" => Some((false, false)),
        _ => None,
    }
}

fn parse(text: &str) -> Option<SlotState> {
    let mut cart = None;
    let mut cart_platform = None;
    let mut brightness = None;
    let mut blue_light = None;
    let mut dim = None;
    let mut saturation = None;
    let mut contrast = None;
    let mut volume = None;
    let mut volume_hp = None;
    let mut muted = None;
    let mut muted_hp = None;
    let mut clock_set = None;
    let mut utc_offset_min = None;
    let mut zone = None;
    let mut clock_24h = None;
    let mut network_time = None;
    let mut rumble = None;
    let mut ff_speed = None;
    let mut ff_sound = None;
    let mut colour_correction = None;
    let mut colour_correction_gba = None;
    let mut colour_correction_gb = None;
    let mut colour_correction_gbc = None;
    let mut shader_gba = None;
    let mut shader_gb = None;
    let mut shader_gbc = None;
    let mut shader_ws = None;
    let mut shader_lynx = None;
    let mut shader_gg = None;
    let mut shader_ngp = None;
    let mut shader_tg16 = None;
    let mut shader_nds = None;
    let mut shader_pm = None;
    let mut shader_pico8 = None;
    let mut shader_nes = None;
    let mut shader_snes = None;
    let mut shader_n64 = None;
    let mut shader_sms = None;
    let mut shader_md = None;
    let mut shader_32x = None;
    let mut pm_full_screen = None;
    let mut pico8_fill = None;
    let mut match_refresh = None;
    let mut rumble_level = None;
    let mut gb_sgb = None;
    let mut auto_load = None;
    let mut resume_insert = None;
    let mut resume_power_on = None;
    let mut wallpapers_given = None;
    let mut rewind = None;
    let mut gb_palettes = None;
    let mut gb_palette = None;
    let mut appearance = None;
    let mut wallpaper = None;
    let mut wallpaper_tint = None;
    let mut show_recents = None;
    let mut show_titles = None;
    let mut bespoke_slot = None;
    let mut battery_display = None;
    let mut shrink_wrap = None;
    let mut dust = None;
    let mut wear = None;
    let mut stamps = None;
    let mut monthly = None;
    let mut pad_swap = None;
    let mut monthly_seen = None;
    let mut clean_resets = None;
    let mut wifi_off = None;
    let mut nickname = None;
    let mut language = None;
    let mut gb_core = None;
    let mut splore_fill = None;
    let mut left_stick_dpad = None;
    let mut lid_off_min = None;
    let mut bezel_gba = None;
    let mut bezel_gb = None;
    let mut bezel_gbc = None;
    let mut bezel_ws = None;
    let mut bezel_lynx = None;
    let mut bezel_gg = None;
    let mut bezel_ngp = None;
    let mut bezel_tg16 = None;
    let mut bezel_nds = None;
    let mut bezel_pm = None;
    let mut overlay_gba = None;
    let mut overlay_gb = None;
    let mut overlay_gbc = None;
    #[cfg(feature = "nds")]
    let mut overlay_nds = None;
    let mut scale_gba = None;
    let mut scale_gb = None;
    let mut scale_gbc = None;
    let mut scale_ws = None;
    let mut scale_lynx = None;
    let mut scale_ngp = None;
    let mut scale_nes = None;
    let mut nes_tv_aspect = None;
    let mut scale_snes = None;
    let mut scale_n64 = None;
    let mut scale_sms = None;
    let mut scale_md = None;
    let mut scale_32x = None;
    let mut overclock_n64 = None;
    let mut frameskip_n64 = None;
    let mut play: Vec<(Platform, PlayPrefs)> = Vec::new();
    let mut snes_tv_aspect = None;
    let mut scale_tg16 = None;
    let mut stretch_gb = None;
    let mut stretch_gbc = None;
    let mut blending_gba = None;
    let mut blending_gb = None;
    let mut blending_gbc = None;
    let mut shelf = None;
    let mut shelf_cart = None;
    let mut shelf_mode = None;
    let mut kid_mode = None;
    let mut kid_shelf = None;
    let mut kid_allowance = None;
    let mut kid_day = None;
    let mut kid_used = None;
    let mut kid_volume_cap = None;
    let mut kid_bedtime = None;
    let mut kid_wake = None;
    let mut mono = None;
    let mut edit_carts = None;
    let mut double_tap_states = None;
    let mut collection = None;
    let mut gba_video = None;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "cart" => cart = Some(value.to_string()),
            "cart_platform" => cart_platform = platform_value(value),
            "brightness" => brightness = Some(level(value, BRIGHTNESS_MAX)?),
            "blue_light" => blue_light = Some(level(value, BLUE_LIGHT_MAX)?),
            "dim" => dim = level(value, DIM_MAX),
            "saturation" => saturation = level(value, SATURATION_MAX),
            "contrast" => contrast = level(value, CONTRAST_MAX),
            "volume" => volume = Some(level(value, VOLUME_MAX)?),
            "volume_hp" => volume_hp = Some(level(value, VOLUME_MAX)?),
            "muted" => muted = Some(level(value, 1)? == 1),
            "muted_hp" => muted_hp = Some(level(value, 1)? == 1),
            "clock_set" => clock_set = Some(level(value, 1)? == 1),
            "utc_offset_min" => utc_offset_min = Some(offset(value)?),
            "zone" => zone = Zone::parse(value),
            "clock_24h" => clock_24h = flag(value),
            "network_time" => network_time = flag(value),
            "rumble" => rumble = flag(value),
            "ff_speed" => ff_speed = ff_speed_value(value),
            "ff_sound" => ff_sound = flag(value),
            "colour_correction" => colour_correction = flag(value),
            "colour_correction_gba" => colour_correction_gba = flag(value),
            "colour_correction_gb" => colour_correction_gb = flag(value),
            "colour_correction_gbc" => colour_correction_gbc = flag(value),
            "shader_gba" => shader_gba = Shader::parse(value).filter(|s| Shader::GBA.contains(s)),
            "auto_load" => auto_load = auto_load_value(value),
            "resume_insert" => resume_insert = flag(value),
            "resume_power_on" => resume_power_on = flag(value),
            "wallpapers_given" => wallpapers_given = flag(value),
            "rewind" => rewind = flag(value),
            "gb_palettes" => gb_palettes = flag(value),
            "gb_palette" => gb_palette = GbPalette::parse(value),
            "appearance" => appearance = Appearance::parse(value),
            "wallpaper" => wallpaper = Some(WallpaperPick::parse(value)),
            "wallpaper_tint" => wallpaper_tint = WallpaperTint::parse(value),
            "show_recents" => show_recents = flag(value),
            "show_titles" => show_titles = flag(value),
            "bespoke_slot" => bespoke_slot = flag(value),
            "battery_display" => battery_display = BatteryDisplay::parse(value),
            "shrink_wrap" => shrink_wrap = flag(value),
            "dust" => dust = flag(value),
            "wear" => wear = flag(value),
            "stamps" => stamps = flag(value),
            "monthly" => monthly = flag(value),
            "pad_swap" => pad_swap = flag(value),
            "monthly_seen" => monthly_seen = Some(value.to_string()),
            "clean_resets" => clean_resets = CleanResets::parse(value),
            "wifi_off" => wifi_off = flag(value),
            "nickname" => nickname = Some(value.to_string()),
            "language" => language = Some(value.to_string()),
            "gb_core" => gb_core = Core::parse(value).filter(|c| c.runs(Platform::Gb)),
            "splore_fill" => splore_fill = flag(value),
            "left_stick_dpad" => left_stick_dpad = flag(value),
            "lid_off_min" => lid_off_min = value.parse().ok().filter(|m| LID_OFF_MIN.contains(m)),
            "bezel_gba" => bezel_gba = Some(BezelPick::parse(value)),
            "bezel_gb" => bezel_gb = Some(BezelPick::parse(value)),
            "bezel_gbc" => bezel_gbc = Some(BezelPick::parse(value)),
            "bezel_ws" => bezel_ws = Some(BezelPick::parse(value)),
            "bezel_lynx" => bezel_lynx = Some(BezelPick::parse(value)),
            "bezel_gg" => bezel_gg = Some(BezelPick::parse(value)),
            "bezel_ngp" => bezel_ngp = Some(BezelPick::parse(value)),
            "bezel_tg16" => bezel_tg16 = Some(BezelPick::parse(value)),
            "bezel_nds" => bezel_nds = Some(BezelPick::parse(value)),
            "bezel_pm" => bezel_pm = Some(BezelPick::parse(value)),
            "overlay_gba" => overlay_gba = overlay_name(value),
            "overlay_gb" => overlay_gb = overlay_name(value),
            "overlay_gbc" => overlay_gbc = overlay_name(value),
            #[cfg(feature = "nds")]
            "overlay_nds" => overlay_nds = overlay_name(value),
            "scale_gba" => scale_gba = Scale::parse(value),
            "scale_gb" => scale_gb = Scale::parse(value),
            "scale_gbc" => scale_gbc = Scale::parse(value),
            "scale_ws" => scale_ws = Scale::parse(value),
            "scale_lynx" => scale_lynx = Scale::parse(value),
            "scale_ngp" => scale_ngp = Scale::parse(value),
            "scale_nes" => scale_nes = Scale::parse(value),
            "nes_tv_aspect" => nes_tv_aspect = flag(value),
            "scale_snes" => scale_snes = Scale::parse(value),
            "scale_n64" => scale_n64 = Scale::parse(value),
            "scale_sms" => scale_sms = Scale::parse(value),
            "scale_md" => scale_md = Scale::parse(value),
            "scale_32x" => scale_32x = Scale::parse(value),
            "overclock_n64" => overclock_n64 = N64Overclock::parse(value),
            "frameskip_n64" => frameskip_n64 = flag(value),
            key if key.starts_with("play_") => {
                let system = Platform::ALL.into_iter().find(|p| play_key(*p) == key);
                if let (Some(p), Some(prefs)) = (system, PlayPrefs::parse(value)) {
                    play.retain(|(q, _)| *q != p);
                    play.push((p, prefs));
                }
            }
            "snes_tv_aspect" => snes_tv_aspect = flag(value),
            "scale_tg16" => scale_tg16 = Scale::parse(value),
            "stretch_gb" => stretch_gb = Stretch::parse(value),
            "stretch_gbc" => stretch_gbc = Stretch::parse(value),
            "blending_gba" => blending_gba = Blending::parse(value),
            "blending_gb" => blending_gb = Blending::parse(value),
            "blending_gbc" => blending_gbc = Blending::parse(value),
            "shelf" => shelf = Some(value.to_string()).filter(|v| !v.is_empty()),
            "shelf_cart" => shelf_cart = recent_value(value),
            "shelf_mode" => shelf_mode = ShelfMode::parse(value),
            "kid_mode" => kid_mode = KidMode::parse(value),
            "kid_shelf" => kid_shelf = Some(value.to_string()).filter(|v| !v.is_empty()),
            "kid_allowance" => kid_allowance = value.parse().ok(),
            "kid_day" => kid_day = value.parse().ok(),
            "kid_used" => kid_used = value.parse().ok(),
            "kid_volume_cap" => kid_volume_cap = value.parse::<u8>().ok().filter(|v| *v <= 100),
            "kid_bedtime" => {
                kid_bedtime = match value {
                    "off" => Some(None),
                    v => v.parse::<u16>().ok().filter(|m| *m < 24 * 60).map(Some),
                }
            }
            "kid_wake" => kid_wake = value.parse::<u16>().ok().filter(|m| *m < 24 * 60),
            "mono" => mono = flag(value),
            "edit_carts" => edit_carts = flag(value),
            "double_tap_states" => double_tap_states = flag(value),
            "collection" => collection = Some(value.to_string()).filter(|v| !v.is_empty()),
            "gba_video" => gba_video = flag(value),
            "shader_gb" => shader_gb = Shader::parse(value).filter(|s| Shader::GB.contains(s)),
            "shader_gbc" => shader_gbc = Shader::parse(value).filter(|s| Shader::GB.contains(s)),
            "shader_ws" => shader_ws = Shader::parse(value).filter(|s| Shader::WS.contains(s)),
            "shader_gg" => shader_gg = Shader::parse(value).filter(|s| Shader::GG.contains(s)),
            "shader_ngp" => shader_ngp = Shader::parse(value).filter(|s| Shader::NGP.contains(s)),
            "shader_tg16" => {
                shader_tg16 = Shader::parse(value).filter(|s| Shader::TG16.contains(s))
            }
            "shader_nds" => shader_nds = Shader::parse(value).filter(|s| Shader::NDS.contains(s)),
            "shader_pm" => shader_pm = Shader::parse(value).filter(|s| Shader::PM.contains(s)),
            "shader_pico8" => {
                shader_pico8 = Shader::parse(value).filter(|s| Shader::PICO8.contains(s))
            }
            "shader_nes" => shader_nes = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "shader_n64" => shader_n64 = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "shader_sms" => shader_sms = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "shader_md" => shader_md = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "shader_32x" => shader_32x = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "shader_snes" => shader_snes = Shader::parse(value).filter(|s| Shader::NES.contains(s)),
            "pm_full_screen" => pm_full_screen = flag(value),
            "pico8_fill" => pico8_fill = flag(value),
            "match_refresh" => match_refresh = flag(value),
            "rumble_level" => rumble_level = value.parse::<u8>().ok().filter(|l| *l <= 2),
            "gb_sgb" => gb_sgb = flag(value),
            "shader_lynx" => {
                shader_lynx = Shader::parse(value).filter(|s| Shader::LYNX.contains(s))
            }
            _ => {}
        }
    }
    let cart = cart?;
    let fallback = SlotState::default();
    Some(SlotState {
        cart: (!cart.is_empty()).then_some(cart),
        cart_platform,
        brightness: brightness?,
        dim: dim.unwrap_or(fallback.dim),
        blue_light: blue_light?,
        saturation: saturation.unwrap_or(fallback.saturation),
        contrast: contrast.unwrap_or(fallback.contrast),
        volume: volume?,
        volume_hp: volume_hp.or(volume)?,
        muted: muted?,
        muted_hp: muted_hp.or(muted)?,
        clock_set: clock_set?,
        zone: zone.or_else(|| utc_offset_min.map(|m| Zone::for_offset(i64::from(m), now())))?,
        clock_24h: clock_24h.unwrap_or(fallback.clock_24h),
        network_time: network_time.unwrap_or(fallback.network_time),
        rumble: rumble.unwrap_or(fallback.rumble),
        ff_speed: ff_speed.unwrap_or(fallback.ff_speed),
        ff_sound: ff_sound.unwrap_or(fallback.ff_sound),
        colour_correction_gba: colour_correction_gba
            .or(colour_correction)
            .unwrap_or(fallback.colour_correction_gba),
        colour_correction_gb: colour_correction_gb
            .or(colour_correction)
            .unwrap_or(fallback.colour_correction_gb),
        colour_correction_gbc: colour_correction_gbc
            .or(colour_correction_gb)
            .or(colour_correction)
            .unwrap_or(fallback.colour_correction_gbc),
        shader_gba: shader_gba.unwrap_or(fallback.shader_gba),
        shader_gb: shader_gb.unwrap_or(fallback.shader_gb),
        shader_gbc: shader_gbc.or(shader_gb).unwrap_or(fallback.shader_gbc),
        // A card from before the WonderSwan and Lynx had shaders of their own
        // keeps what they used: the Game Boy's and the GBA's.
        shader_ws: shader_ws
            .or(shader_gb.filter(|s| Shader::WS.contains(s)))
            .unwrap_or(fallback.shader_ws),
        shader_lynx: shader_lynx.or(shader_gba).unwrap_or(fallback.shader_lynx),
        // The Game Gear shared the Game Boy's shader before it had its own.
        shader_gg: shader_gg
            .or(shader_gb.filter(|s| Shader::GG.contains(s)))
            .unwrap_or(fallback.shader_gg),
        // A card from before the NeoGeo Pocket starts it on the Game Boy's
        // shader, if that is one the Pocket has.
        shader_ngp: shader_ngp
            .or(shader_gb.filter(|s| Shader::NGP.contains(s)))
            .unwrap_or(fallback.shader_ngp),
        shader_tg16: shader_tg16.unwrap_or(fallback.shader_tg16),
        shader_nds: shader_nds.unwrap_or(fallback.shader_nds),
        shader_pm: shader_pm.unwrap_or(fallback.shader_pm),
        shader_pico8: shader_pico8.unwrap_or(fallback.shader_pico8),
        shader_nes: shader_nes.unwrap_or(fallback.shader_nes),
        shader_snes: shader_snes.unwrap_or(fallback.shader_snes),
        shader_n64: shader_n64.unwrap_or(fallback.shader_n64),
        shader_sms: shader_sms.unwrap_or(fallback.shader_sms),
        shader_md: shader_md.unwrap_or(fallback.shader_md),
        shader_32x: shader_32x.unwrap_or(fallback.shader_32x),
        pm_full_screen: pm_full_screen.unwrap_or(fallback.pm_full_screen),
        pico8_fill: pico8_fill.unwrap_or(fallback.pico8_fill),
        match_refresh: match_refresh.unwrap_or(fallback.match_refresh),
        rumble_level: rumble_level.unwrap_or(fallback.rumble_level),
        resume_insert: resume_insert
            .or(auto_load.map(|(insert, _)| insert))
            .unwrap_or(fallback.resume_insert),
        resume_power_on: resume_power_on
            .or(auto_load.map(|(_, power_on)| power_on))
            .unwrap_or(fallback.resume_power_on),
        rewind: rewind.unwrap_or(fallback.rewind),
        gb_palettes: gb_palettes.unwrap_or(fallback.gb_palettes),
        gb_palette: gb_palette.unwrap_or(fallback.gb_palette),
        gb_sgb: gb_sgb.unwrap_or(fallback.gb_sgb),
        appearance: appearance.unwrap_or(fallback.appearance),
        wallpaper: wallpaper.unwrap_or(fallback.wallpaper),
        wallpaper_tint: wallpaper_tint.unwrap_or(fallback.wallpaper_tint),
        wallpapers_given: wallpapers_given.unwrap_or(fallback.wallpapers_given),
        show_recents: show_recents.unwrap_or(fallback.show_recents),
        show_titles: show_titles.unwrap_or(fallback.show_titles),
        bespoke_slot: bespoke_slot.unwrap_or(fallback.bespoke_slot),
        battery_display: battery_display.unwrap_or(fallback.battery_display),
        shrink_wrap: shrink_wrap.unwrap_or(fallback.shrink_wrap),
        dust: dust.unwrap_or(fallback.dust),
        wear: wear.unwrap_or(fallback.wear),
        stamps: stamps.unwrap_or(fallback.stamps),
        monthly: monthly.unwrap_or(fallback.monthly),
        pad_swap: pad_swap.unwrap_or(fallback.pad_swap),
        monthly_seen: monthly_seen.unwrap_or_else(|| fallback.monthly_seen.clone()),
        clean_resets: clean_resets.unwrap_or(fallback.clean_resets),
        wifi_off: wifi_off.unwrap_or(fallback.wifi_off),
        nickname: nickname.unwrap_or_default(),
        language: language.unwrap_or_default(),
        gb_core: gb_core.unwrap_or(Core::Mgba),
        splore_fill: splore_fill.unwrap_or(fallback.splore_fill),
        left_stick_dpad: left_stick_dpad.unwrap_or(fallback.left_stick_dpad),
        lid_off_min,
        bezel_gba: bezel_gba.unwrap_or(fallback.bezel_gba),
        bezel_gb: bezel_gb.unwrap_or(fallback.bezel_gb),
        bezel_gbc: bezel_gbc.unwrap_or(fallback.bezel_gbc),
        bezel_ws: bezel_ws.unwrap_or(fallback.bezel_ws),
        bezel_lynx: bezel_lynx.unwrap_or(fallback.bezel_lynx),
        bezel_gg: bezel_gg.unwrap_or(fallback.bezel_gg),
        bezel_ngp: bezel_ngp.unwrap_or(fallback.bezel_ngp),
        bezel_tg16: bezel_tg16.unwrap_or(fallback.bezel_tg16),
        bezel_nds: bezel_nds.unwrap_or(fallback.bezel_nds),
        bezel_pm: bezel_pm.unwrap_or(fallback.bezel_pm),
        overlay_gba,
        overlay_gb,
        overlay_gbc,
        #[cfg(feature = "nds")]
        overlay_nds,
        scale_gba: scale_gba.unwrap_or(fallback.scale_gba),
        scale_gb: scale_gb.unwrap_or(fallback.scale_gb),
        scale_gbc: scale_gbc.unwrap_or(fallback.scale_gbc),
        scale_ws: scale_ws.unwrap_or(fallback.scale_ws),
        scale_lynx: scale_lynx.unwrap_or(fallback.scale_lynx),
        scale_ngp: scale_ngp.unwrap_or(fallback.scale_ngp),
        scale_nes: scale_nes.unwrap_or(fallback.scale_nes),
        nes_tv_aspect: nes_tv_aspect.unwrap_or(fallback.nes_tv_aspect),
        scale_snes: scale_snes.unwrap_or(fallback.scale_snes),
        scale_n64: scale_n64.unwrap_or(fallback.scale_n64),
        scale_sms: scale_sms.unwrap_or(fallback.scale_sms),
        scale_md: scale_md.unwrap_or(fallback.scale_md),
        scale_32x: scale_32x.unwrap_or(fallback.scale_32x),
        overclock_n64: overclock_n64.unwrap_or(fallback.overclock_n64),
        frameskip_n64: frameskip_n64.unwrap_or(fallback.frameskip_n64),
        play,
        snes_tv_aspect: snes_tv_aspect.unwrap_or(fallback.snes_tv_aspect),
        scale_tg16: scale_tg16.unwrap_or(fallback.scale_tg16),
        stretch_gb: stretch_gb.unwrap_or(fallback.stretch_gb),
        stretch_gbc: stretch_gbc.unwrap_or(fallback.stretch_gbc),
        blending_gba: blending_gba.unwrap_or(fallback.blending_gba),
        blending_gb: blending_gb.unwrap_or(fallback.blending_gb),
        blending_gbc: blending_gbc.unwrap_or(fallback.blending_gbc),
        recents: Vec::new(),
        favorites: Vec::new(),
        shelf,
        shelf_cart,
        shelf_mode: shelf_mode.unwrap_or(fallback.shelf_mode),
        kid_mode: kid_mode.unwrap_or(KidMode::Off),
        kid_shelf: kid_shelf.unwrap_or_else(|| KID_SHELF_ALL.to_string()),
        kid_allowance: kid_allowance.unwrap_or(fallback.kid_allowance),
        kid_day: kid_day.unwrap_or(fallback.kid_day),
        kid_used: kid_used.unwrap_or(fallback.kid_used),
        kid_volume_cap: kid_volume_cap.unwrap_or(fallback.kid_volume_cap),
        kid_bedtime: kid_bedtime.unwrap_or(fallback.kid_bedtime),
        kid_wake: kid_wake.unwrap_or(fallback.kid_wake),
        mono: mono.unwrap_or(fallback.mono),
        edit_carts: edit_carts.unwrap_or(fallback.edit_carts),
        double_tap_states: double_tap_states.unwrap_or(fallback.double_tap_states),
        collection,
        gba_video: gba_video.unwrap_or(false),
    })
}

pub(crate) fn platform_key(platform: Platform) -> String {
    platform.key()
}

pub(crate) fn recent_value(value: &str) -> Option<Recent> {
    let (platform, stem) = value.split_once('/')?;
    Some(Recent {
        platform: platform_value(platform)?,
        stem: stem.to_string(),
    })
    .filter(|r| !r.stem.is_empty())
}

fn platform_value(value: &str) -> Option<Platform> {
    Platform::ALL
        .into_iter()
        .find(|p| value.eq_ignore_ascii_case(&p.key()))
}

fn offset(value: &str) -> Option<i16> {
    value
        .parse()
        .ok()
        .filter(|n| (UTC_OFFSET_MIN..=UTC_OFFSET_MAX).contains(n))
}

fn ff_speed_value(value: &str) -> Option<u8> {
    FF_SPEED_TEXT
        .iter()
        .position(|t| *t == value)
        .map(|i| FF_SPEEDS[i])
}

fn ff_speed_text(speed: u8) -> &'static str {
    let at = |speed| FF_SPEEDS.iter().position(|s| *s == speed);
    FF_SPEED_TEXT[at(speed).or(at(FF_SPEED_DEFAULT)).unwrap_or(0)]
}

fn level(value: &str, max: u8) -> Option<u8> {
    value.parse().ok().filter(|n| *n <= max)
}

fn overlay_name(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

fn flag(value: &str) -> Option<bool> {
    level(value, 1).map(|n| n == 1)
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}
