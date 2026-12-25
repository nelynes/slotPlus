use std::ffi::CString;
use std::fmt;
use std::path::Path;

use crate::link::Link;
use crate::rumble::Rumble;

pub(crate) fn c_path(path: &Path) -> Result<CString, CoreError> {
    CString::new(path.as_os_str().as_encoded_bytes())
        .map_err(|_| CoreError::Load(format!("{} contains a nul", path.display())))
}

pub const GBA_W: u32 = 240;
pub const GBA_H: u32 = 160;

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub struct ButtonMask(pub u16);

impl ButtonMask {
    pub const B: u16 = 1 << 0;
    pub const Y: u16 = 1 << 1;
    pub const SELECT: u16 = 1 << 2;
    pub const START: u16 = 1 << 3;
    pub const UP: u16 = 1 << 4;
    pub const DOWN: u16 = 1 << 5;
    pub const LEFT: u16 = 1 << 6;
    pub const RIGHT: u16 = 1 << 7;
    pub const A: u16 = 1 << 8;
    pub const X: u16 = 1 << 9;
    pub const L: u16 = 1 << 10;
    pub const R: u16 = 1 << 11;
    pub const L2: u16 = 1 << 12;
    pub const R2: u16 = 1 << 13;

    /// WonderSwan has two four-way pads. The X pad is the D-pad as usual; the
    /// Y pad is reached through a shoulder-button modifier, because the SP has
    /// no spare buttons for it. Cygne reads the Y pad as R2 (up), R (right),
    /// L2 (down) and L (left).
    ///
    /// - L held: the D-pad drives the Y pad instead of the X pad.
    /// - R held: the face diamond (X up, A right, B down, Y left) drives the Y
    ///   pad instead of acting as A, B and the turbo buttons.
    ///
    /// L and R are modifiers only and never reach the core as themselves.
    pub fn wonderswan(self) -> ButtonMask {
        let held = |bit: u16| self.0 & bit != 0;
        let mut out = self.0 & !(Self::L | Self::R);
        if held(Self::L) {
            out &= !(Self::UP | Self::DOWN | Self::LEFT | Self::RIGHT);
            for (from, to) in [
                (Self::UP, Self::R2),
                (Self::RIGHT, Self::R),
                (Self::DOWN, Self::L2),
                (Self::LEFT, Self::L),
            ] {
                if held(from) {
                    out |= to;
                }
            }
        }
        if held(Self::R) {
            out &= !(Self::X | Self::A | Self::B | Self::Y);
            for (from, to) in [
                (Self::X, Self::R2),
                (Self::A, Self::R),
                (Self::B, Self::L2),
                (Self::Y, Self::L),
            ] {
                if held(from) {
                    out |= to;
                }
            }
        }
        ButtonMask(out)
    }

    /// The WonderSwan remap for a game laid out `layout`. Horizontal games
    /// use the shoulder-modifier scheme above; SELECT passes through so the
    /// core can turn the picture upright for the vertical stages some of them
    /// have (Klonoa), and the session then lays them out `Upright`. Vertical
    /// layouts drop the modifiers: the D-pad is the Y pad, the face diamond is the X pad and
    /// the shoulders are A (L) and B (R), as in the core's own portrait map.
    /// The core is told to read the landscape map, so this is the only mapping.
    pub fn wonderswan_for(self, layout: WsLayout) -> ButtonMask {
        let held = |bit: u16| self.0 & bit != 0;
        let sideways = match layout {
            WsLayout::Horizontal => return self.wonderswan(),
            WsLayout::Upright => false,
            WsLayout::Sideways => true,
            WsLayout::SidewaysLeft => {
                return self
                    .moved(&[(Self::A, Self::L), (Self::B, Self::R)])
                    .wonderswan_for(WsLayout::Sideways)
            }
            WsLayout::SidewaysRight => {
                return self.half_turned().wonderswan_for(WsLayout::Sideways)
            }
        };
        let mut out = self.0 & (Self::SELECT | Self::START);
        // Y pad is R2 (up), R (right), L2 (down), L (left) as the core sees it.
        // Turned upright, the game's up is the hardware's Y-right, and so on.
        let (dpad, face) = if sideways {
            (
                [
                    (Self::UP, Self::R2),
                    (Self::RIGHT, Self::R),
                    (Self::DOWN, Self::L2),
                    (Self::LEFT, Self::L),
                ],
                [
                    (Self::X, Self::UP),
                    (Self::A, Self::RIGHT),
                    (Self::B, Self::DOWN),
                    (Self::Y, Self::LEFT),
                ],
            )
        } else {
            (
                [
                    (Self::UP, Self::R),
                    (Self::RIGHT, Self::L2),
                    (Self::DOWN, Self::L),
                    (Self::LEFT, Self::R2),
                ],
                [
                    (Self::X, Self::RIGHT),
                    (Self::A, Self::DOWN),
                    (Self::B, Self::LEFT),
                    (Self::Y, Self::UP),
                ],
            )
        };
        for (from, to) in dpad.into_iter().chain(face) {
            if held(from) {
                out |= to;
            }
        }
        if held(Self::L) {
            out |= Self::A;
        }
        if held(Self::R) {
            out |= Self::B;
        }
        ButtonMask(out)
    }

    /// The D-pad and the face diamond, each turned half way round.
    fn half_turned(self) -> ButtonMask {
        self.moved(&[
            (Self::UP, Self::DOWN),
            (Self::DOWN, Self::UP),
            (Self::LEFT, Self::RIGHT),
            (Self::RIGHT, Self::LEFT),
            (Self::X, Self::B),
            (Self::B, Self::X),
            (Self::Y, Self::A),
            (Self::A, Self::Y),
        ])
    }

    /// The face diamond of a handheld turned a quarter clockwise, named by where each button has
    /// ended up: X is on the right, so it is A, and A is at the bottom, so it is B.
    pub fn face_turned_right(self) -> ButtonMask {
        self.moved(&[
            (Self::X, Self::A),
            (Self::A, Self::B),
            (Self::B, Self::Y),
            (Self::Y, Self::X),
        ])
    }

    fn moved(self, moves: &[(u16, u16)]) -> ButtonMask {
        let from = moves.iter().fold(0, |all, (from, _)| all | from);
        ButtonMask(
            moves
                .iter()
                .filter(|(from, _)| self.0 & from != 0)
                .fold(self.0 & !from, |out, (_, to)| out | to),
        )
    }

    /// The Lynx's Option 1 on L1 and Option 2 on R1. Beetle Lynx has them the other way round,
    /// whatever it calls them.
    pub fn lynx(self) -> ButtonMask {
        self.moved(&[(Self::L, Self::R), (Self::R, Self::L)])
    }

    pub fn without_turbo(self) -> ButtonMask {
        ButtonMask(self.0 & !(Self::X | Self::Y))
    }

    pub fn turbo(self, frame: u32) -> ButtonMask {
        let mut mask = self.0 & !(Self::X | Self::Y);
        if (frame / 3).is_multiple_of(2) {
            if self.0 & Self::X != 0 {
                mask |= Self::A;
            }
            if self.0 & Self::Y != 0 {
                mask |= Self::B;
            }
        }
        ButtonMask(mask)
    }
}

/// The WonderSwan's vertical icon (port 0x15, bit 1): the game wants the
/// handheld held on its side.
pub const LCD_VERTICAL: u8 = 1 << 1;

/// How a WonderSwan game wants to be played.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum WsLayout {
    /// A horizontal game, or its picture as it was made to be shown.
    Horizontal,
    /// A vertical game, or a horizontal game turned with SELECT for its
    /// vertical stages, shown upright on a device that stays upright.
    Upright,
    /// A vertical game shown sideways on a device turned 90 degrees
    /// counter-clockwise.
    Sideways,
    /// The same, with START, SELECT, R1 and R2 as the X pad. The session reads those itself, which
    /// leaves the console's A and B on the buttons of that name.
    SidewaysLeft,
    /// The same on a device turned 90 degrees clockwise, with the picture turned half way round.
    SidewaysRight,
}

pub fn mask_for(core_takes_xy: bool, mask: ButtonMask, frame: u32) -> ButtonMask {
    match core_takes_xy {
        true => mask,
        false => mask.turbo(frame),
    }
}

#[derive(Copy, Clone, Debug)]
pub struct AvInfo {
    pub fps: f64,
    pub sample_rate: f64,
}

#[derive(Debug)]
pub enum CoreError {
    Io(std::io::Error),
    Load(String),
    Unsupported(String),
    State(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::Io(e) => write!(f, "io: {e}"),
            CoreError::Load(m) => write!(f, "load: {m}"),
            CoreError::Unsupported(m) => write!(f, "unsupported: {m}"),
            CoreError::State(m) => write!(f, "state: {m}"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        CoreError::Io(e)
    }
}

pub trait RetroCore: Send {
    fn load(&mut self, rom: &Path) -> Result<(), CoreError>;
    fn run_frame(&mut self, input: ButtonMask);
    fn reset(&mut self) {}
    fn run_frame_linked(&mut self, p1: ButtonMask, _p2: ButtonMask) {
        self.run_frame(p1);
    }
    fn set_option(&mut self, _key: &str, _value: &str) {}
    fn set_frame_skip(&mut self, _skip: bool) {}
    fn video_size(&self) -> (u32, u32) {
        (GBA_W, GBA_H)
    }
    /// The size of the picture the core last drew, centred in the buffer.
    fn frame_size(&self) -> (u32, u32) {
        self.video_size()
    }
    /// The LCD icons a WonderSwan game has lit (port 0x15). A game lights `LCD_VERTICAL` when it
    /// wants to be held on its side, as Klonoa does for some stages. A core that asks for its
    /// picture to be turned a quarter has it lit while the picture is left on its side.
    fn lcd_icons(&self) -> u8 {
        0
    }
    /// Copies memory into a buffer of ACHIEVEMENT_RAM_SIZE, indexed by RetroAchievements
    /// addresses for `console` (its RetroAchievements console ID, 0 when unknown), and
    /// returns the valid spans; absent memory is never treated as zero RAM.
    /// Called only on the emulator thread, between frames.
    fn achievement_memory(&self, _console: u32, _ram: &mut [u8]) -> crate::AchievementMemory {
        crate::AchievementMemory::default()
    }
    /// For a console whose memory is too big to copy every frame (the DS), where the core keeps
    /// each stretch of it, numbered as RetroAchievements numbers it. Valid until the game is
    /// unloaded, and read only on the emulator thread, between frames.
    fn achievement_spans(&self, _console: u32) -> Vec<crate::LiveSpan> {
        Vec::new()
    }
    fn set_touch(&mut self, _at: Option<(u8, u8)>) {}
    fn set_lid(&mut self, _shut: bool) {}
    fn takes_xy(&self) -> bool {
        false
    }
    fn video_xrgb8888(&self) -> &[u8];
    fn take_audio(&mut self) -> Vec<i16>;
    fn serialize(&mut self) -> Result<Vec<u8>, CoreError>;
    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError>;
    /// How much work RAM the console in play has, which tells a Game Boy Color from a Game Boy. 0
    /// from a core that doesn't say.
    fn system_ram_len(&self) -> usize {
        0
    }

    fn save_ram(&self) -> Option<Vec<u8>>;
    fn load_save_ram(&mut self, data: &[u8]) -> Result<(), CoreError>;
    fn av_info(&self) -> AvInfo;
    fn rumble(&self) -> Rumble {
        Rumble::default()
    }
    fn net(&self) -> Link {
        Link::default()
    }
    fn start_link(&mut self, _client_id: u16) {}
    fn pump_link(&mut self) {}
    fn stop_link(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder(Vec<ButtonMask>);

    impl RetroCore for Recorder {
        fn load(&mut self, _rom: &Path) -> Result<(), CoreError> {
            Ok(())
        }
        fn run_frame(&mut self, input: ButtonMask) {
            self.0.push(input);
        }
        fn video_xrgb8888(&self) -> &[u8] {
            &[]
        }
        fn take_audio(&mut self) -> Vec<i16> {
            Vec::new()
        }
        fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
            Ok(Vec::new())
        }
        fn unserialize(&mut self, _data: &[u8]) -> Result<(), CoreError> {
            Ok(())
        }
        fn save_ram(&self) -> Option<Vec<u8>> {
            None
        }
        fn load_save_ram(&mut self, _data: &[u8]) -> Result<(), CoreError> {
            Ok(())
        }
        fn av_info(&self) -> AvInfo {
            AvInfo {
                fps: 60.0,
                sample_rate: 48_000.0,
            }
        }
    }

    #[test]
    fn a_core_without_link_mode_runs_player_1_alone() {
        let mut core = Recorder::default();
        core.run_frame_linked(ButtonMask(ButtonMask::A), ButtonMask(ButtonMask::B));
        assert_eq!(core.0, vec![ButtonMask(ButtonMask::A)]);
    }
}
