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
    achievement_ram_size, copies_by_block, AchievementBlocks, AchievementMemory, AchievementRegion,
    LiveSpan, ACHIEVEMENT_BLOCK, ACHIEVEMENT_RAM_SIZE, DS_CONSOLE, N64_ACHIEVEMENT_RAM_SIZE,
    N64_CONSOLE, X32_ACHIEVEMENT_RAM_SIZE, X32_CONSOLE,
};
pub use core::{
    mask_for, AvInfo, ButtonMask, CoreError, Pointer, RetroCore, Throttle, WsLayout, GBA_H, GBA_W,
    LCD_HORIZONTAL, LCD_VERTICAL,
};
pub use dsperate::{ds_buttons, DsperateCore, DS_H, DS_W};
pub use ffi::{
    NETPACKET_BROADCAST, NETPACKET_FLUSH_HINT, NETPACKET_RELIABLE, NETPACKET_UNRELIABLE,
    NETPACKET_UNSEQUENCED,
};
pub use libretro::{LibretroCore, HANDHELD_TURN_OPTION};
pub use link::{Link, LinkChannel, LoopbackLink};
pub use mock::MockCore;
pub use rumble::Rumble;
