macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod achievement_ui;

/// slotPlus: RetroAchievements. Switched off, the service never starts (an existing
/// `Config/retroachievements.toml` is left alone and unread), no game is tracked, and
/// Settings → RetroAchievements is greyed out and won't open.
pub const ACHIEVEMENTS: bool = true;

/// Whether RetroAchievements run: switched on, and not slotPlus Core, which leaves them out.
pub fn achievements_on() -> bool {
    ACHIEVEMENTS && !edition::is_core()
}

/// The RetroAchievements service, or one that does nothing while they're switched off.
pub(crate) fn achievement_service(root: &std::path::Path) -> slot_achievements::Service {
    match achievements_on() {
        true => slot_achievements::Service::start(root.to_path_buf()),
        false => slot_achievements::Service::off(),
    }
}
pub mod app;
pub mod art;
pub mod audio;
pub mod baseos;
pub mod music;
pub mod edition;
pub mod bezel;
pub mod ble;
pub mod boot_time;
pub mod bootlogo;
pub mod box_art;
pub mod build_info;
pub mod cable;
pub mod card_log;
pub mod cart_faces;
pub mod core;
pub mod core_picker;
pub mod cpu_governor;
#[cfg(unix)]
pub mod crash;
pub mod hold_picker;
#[cfg(not(unix))]
pub mod crash {
    pub fn install() {}
}
pub mod drc;
pub mod ds_tune;
pub mod ds_view;
pub mod editing;
pub mod emu;
pub mod face_builder;
pub mod fetch_art;
pub mod fetch_faces;
pub mod frames;
pub mod frontend;
pub mod input;
pub mod invite;
pub mod invite_card;
pub mod invite_find;
pub mod kid;
pub mod label_cache;
pub mod latency;
pub mod link_art_builder;
pub mod link_kind;
pub mod link_family;
pub mod link_net;
pub mod link_radio;
pub mod link_screen;
pub mod link_start;
pub mod link_state;
pub mod loading_mark;
pub mod monthly;
pub mod network_faces;
pub mod networks;
pub mod overlay;
pub mod pacer;
pub mod pico8_native;
pub mod pico8_sound;
pub mod pokedaisy;
pub mod panel_turn;
pub mod persist;
pub mod prefetch;
pub mod print_scene;
pub mod resample;
pub mod rewind;
pub mod retroshelf;
pub mod romm;
pub mod rom_patch;
pub mod root;
pub mod screen;
pub mod server;
pub mod session;
pub mod set_print;
pub mod shot_loader;
pub mod shot_writer;
pub mod state_writer;
pub mod studio;
pub mod studio_faces;
pub mod studio_view;
pub mod stylus;
pub mod thumb;
pub mod unwrap_scene;
pub mod update;
pub mod video_mode;
pub mod wallpaper;
pub mod wifi;
