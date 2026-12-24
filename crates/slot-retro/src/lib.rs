macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod achievement_memory;
mod core;
mod dsperate;
mod ffi;
mod libretro;
mod link;
mod mock;
pub mod rtc;
mod rumble;

pub use achievement_memory::{
    AchievementMemory, AchievementRegion, LiveSpan, ACHIEVEMENT_RAM_SIZE, DS_CONSOLE,
};
pub use core::{
    mask_for, AvInfo, ButtonMask, CoreError, RetroCore, WsLayout, GBA_H, GBA_W, LCD_VERTICAL,
};
pub use dsperate::{DsperateCore, DS_H, DS_W};
pub use ffi::{NETPACKET_BROADCAST, NETPACKET_RELIABLE};
pub use libretro::{LibretroCore, HALF_TURN_OPTION, HANDHELD_TURN_OPTION};
pub use link::{Link, LinkChannel, LoopbackLink};
pub use mock::MockCore;
pub use rumble::Rumble;
