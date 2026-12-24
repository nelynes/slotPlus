use std::fmt;
use std::path::Path;

use crate::link::Link;
use crate::rumble::Rumble;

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
    /// slotPlus 4.0: the N64's C Up and C Right, which a core reads from the right stick: they
    /// have no button of the pad's (see `right_stick`).
    pub const C_UP: u16 = 1 << 14;
    pub const C_RIGHT: u16 = 1 << 15;

    /// slotPlus 4.0: the right stick's x or y (`axis` 0 or 1), pushed all the way by the C
    /// buttons above.
    pub fn right_stick(self, axis: u32) -> i16 {
        match axis {
            0 if self.0 & Self::C_RIGHT != 0 => i16::MAX,
            1 if self.0 & Self::C_UP != 0 => i16::MIN,
            _ => 0,
        }
    }

    /// The pad's own buttons, without the C buttons.
    pub fn pad(self) -> ButtonMask {
        ButtonMask(self.0 & !(Self::C_UP | Self::C_RIGHT))
    }

    /// The Lynx's Option 1 on L1 and Option 2 on R1. Beetle Lynx has them the other way round,
    /// whatever it calls them.
    pub fn lynx_options(self) -> ButtonMask {
        let mut out = self.0 & !(Self::L | Self::R);
        for (from, to) in [(Self::L, Self::R), (Self::R, Self::L)] {
            if self.0 & from != 0 {
                out |= to;
            }
        }
        ButtonMask(out)
    }

    /// The same buttons with SELECT let go, for a game that never sees it.
    pub fn without_select(self) -> ButtonMask {
        ButtonMask(self.0 & !Self::SELECT)
    }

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
/// The WonderSwan's horizontal icon (port 0x15, bit 2).
pub const LCD_HORIZONTAL: u8 = 1 << 2;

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

/// Where a touch screen is being pointed at, as libretro's pointer gives it:
/// -0x7fff to 0x7fff across and down the core's whole frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pointer {
    pub x: i16,
    pub y: i16,
    pub pressed: bool,
}

/// slotPlus: how the frontend is running the core.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Throttle {
    /// At the game's own speed.
    #[default]
    Normal,
    /// Fast forward, at about `rate` times the game's own speed.
    FastForward {
        rate: f32,
    },
    Rewinding,
    Paused,
}

pub trait RetroCore: Send {
    fn load(&mut self, rom: &Path) -> Result<(), CoreError>;
    /// The pointer for the next frames, or none at all. Only a core with a
    /// touch screen reads it.
    fn set_pointer(&mut self, _pointer: Option<Pointer>) {}
    /// slotPlus (GKD): the left stick, -32768 to 32767 each way, for a core that reads one.
    fn set_analog(&mut self, _x: i16, _y: i16) {}
    fn run_frame(&mut self, input: ButtonMask);
    fn reset(&mut self) {}
    fn run_frame_linked(&mut self, p1: ButtonMask, _p2: ButtonMask) {
        self.run_frame(p1);
    }
    fn set_option(&mut self, _key: &str, _value: &str) {}
    fn set_frame_skip(&mut self, _skip: bool) {}
    /// Copies memory into a buffer of `achievement_ram_size(console)`, indexed by RetroAchievements
    /// addresses for `console` (its RetroAchievements console ID, 0 when unknown), and
    /// returns the valid spans; absent memory is never treated as zero RAM.
    /// Called only on the emulator thread, between frames.
    fn achievement_memory(&self, _console: u32, _ram: &mut [u8]) -> crate::AchievementMemory {
        crate::AchievementMemory::default()
    }
    /// slotPlus (GKD): as `achievement_memory`, copying at least the blocks marked in
    /// `blocks` (`ACHIEVEMENT_BLOCK` bytes each). Copying the rest too is never wrong.
    fn achievement_memory_blocks(
        &self,
        console: u32,
        ram: &mut [u8],
        _blocks: &crate::AchievementBlocks,
    ) -> crate::AchievementMemory {
        self.achievement_memory(console, ram)
    }
    /// slotPlus 3.4: for a console whose memory is too big to copy every frame (the DS),
    /// where the core keeps each stretch of it, numbered as RetroAchievements numbers it.
    /// Valid until the game is unloaded, and read only on the emulator thread, between frames.
    fn achievement_spans(&self, _console: u32) -> Vec<crate::LiveSpan> {
        Vec::new()
    }
    fn set_touch(&mut self, _at: Option<(u8, u8)>) {}
    fn set_lid(&mut self, _shut: bool) {}
    /// slotPlus: how the frontend is running the core right now, for a core that asks
    /// (libretro's GET_THROTTLE_STATE and GET_FASTFORWARDING).
    fn set_throttle(&mut self, _throttle: Throttle) {}
    fn takes_xy(&self) -> bool {
        false
    }
    /// slotPlus: the LCD icons a WonderSwan game has lit (port 0x15), 0 for any
    /// other core. A game lights `LCD_VERTICAL` when it wants to be held on its
    /// side, as Klonoa does for some of its stages.
    fn lcd_icons(&self) -> u8 {
        0
    }
    fn video_xrgb8888(&self) -> &[u8];
    /// Width and height of the buffer `video_xrgb8888` returns.
    fn video_size(&self) -> (u32, u32) {
        (GBA_W, GBA_H)
    }
    /// Width and height of the picture the core last drew inside that buffer.
    fn frame_size(&self) -> (u32, u32) {
        self.video_size()
    }
    /// slotPlus 3.3: where the game's own picture is in that picture (x, y, w, h), for a core
    /// that draws more than the game around it and says so (PokeDaisy); None while it shows no
    /// game, or for a core that never says.
    fn game_rect(&self) -> Option<[u32; 4]> {
        None
    }
    fn take_audio(&mut self) -> Vec<i16>;
    fn serialize(&mut self) -> Result<Vec<u8>, CoreError>;
    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError>;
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
