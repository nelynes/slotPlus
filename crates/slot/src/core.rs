use std::path::{Path, PathBuf};

use slot_retro::{LibretroCore, MockCore, RetroCore};
use slot_store::{Core, GbColors, Platform};

use crate::root;

pub use slot_store::SUNLIGHT_MAX;

const CORE_ENV: &str = "SLOT_CORE";

static CORE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn set_core_dir(dir: PathBuf) {
    let _ = CORE_DIR.set(dir);
}

pub const SUNLIGHT_OPTION: &str = "mgba_solar_sensor_level";
/// The option a core takes the sunlight on, 0 to 10 for both.
pub fn sunlight_option(which: Core) -> &'static str {
    match which {
        Core::Armgba => "armgba_solar_sensor",
        _ => SUNLIGHT_OPTION,
    }
}

const SUNLIGHT_NOON: i64 = 8;

pub fn dylib_name(core: Core) -> String {
    #[cfg(feature = "nds")]
    if core == Core::Dsperate {
        return format!("slot_ds.{}", std::env::consts::DLL_EXTENSION);
    }
    format!(
        "{}_libretro.{}",
        core.as_str(),
        std::env::consts::DLL_EXTENSION
    )
}

fn candidates(root: &Path, core: Core, core_dir: Option<&Path>) -> Vec<PathBuf> {
    if let Some(named) = std::env::var_os(CORE_ENV) {
        return vec![PathBuf::from(named)];
    }
    let name = dylib_name(core);
    let mut paths: Vec<PathBuf> = core_dir
        .map(|dir| dir.join(format!("lib{}_libretro.so", core.as_str())))
        .into_iter()
        .collect();
    paths.push(root.join("System").join(&name));
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        paths.push(dir.join(&name));
        paths.push(dir.join("vendor").join(&name));
    }
    paths.push(Path::new("vendor").join(&name));
    paths
}

pub struct Opened {
    pub core: Box<dyn RetroCore>,
    pub named: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn open_core(
    root: &Path,
    core: Core,
    platform: Platform,
    serial: &str,
    colour: bool,
    palette: Option<GbColors>,
    link: Option<u8>,
) -> Opened {
    let paths = candidates(root, core, CORE_DIR.get().map(PathBuf::as_path));
    #[cfg(feature = "nds")]
    if core == Core::Dsperate {
        return open_ds(root, &paths);
    }
    match open_named(root, core, platform, serial, colour, palette, link, &paths) {
        Some(core) => Opened { core, named: true },
        None => {
            report_missing(core, &paths);
            let (w, h) = platform.buffer();
            Opened {
                core: Box::new(MockCore::with_size(w, h)),
                named: false,
            }
        }
    }
}

#[cfg(feature = "nds")]
fn open_ds(root: &Path, paths: &[PathBuf]) -> Opened {
    let bios = root::bios_dir(root);
    for path in paths.iter().filter(|p| p.exists()) {
        match slot_retro::DsperateCore::open(path, &bios) {
            Ok(core) => {
                eprintln!("slot: core {}", path.display());
                return Opened {
                    core: Box::new(core),
                    named: true,
                };
            }
            Err(e) => eprintln!("slot: {}: {e}", path.display()),
        }
    }
    report_missing(Core::Dsperate, paths);
    Opened {
        core: Box::new(MockCore::with_size(slot_retro::DS_W, slot_retro::DS_H)),
        named: false,
    }
}

pub fn open_core_for(
    root: &Path,
    core: Core,
    serial: &str,
    colour: bool,
    paths: &[PathBuf],
) -> Box<dyn RetroCore> {
    open_core_for_palette(root, core, Platform::Gba, serial, colour, None, paths)
}

pub fn open_core_for_palette(
    root: &Path,
    core: Core,
    platform: Platform,
    serial: &str,
    colour: bool,
    palette: Option<GbColors>,
    paths: &[PathBuf],
) -> Box<dyn RetroCore> {
    open_named(root, core, platform, serial, colour, palette, None, paths).unwrap_or_else(|| {
        report_missing(core, paths);
        Box::new(MockCore::new())
    })
}

#[allow(clippy::too_many_arguments)]
fn open_named(
    root: &Path,
    core: Core,
    platform: Platform,
    serial: &str,
    colour: bool,
    palette: Option<GbColors>,
    link: Option<u8>,
    paths: &[PathBuf],
) -> Option<Box<dyn RetroCore>> {
    let bios = root::bios_dir(root);
    let saves = root::saves_dir(root);
    for path in paths {
        if !path.exists() {
            continue;
        }
        match LibretroCore::open_preset(path, &bios, &saves, init_options(core)) {
            Ok(mut opened) => {
                let (w, h) = platform.buffer();
                if opened.video_size() != (w, h) {
                    opened.set_video_size(w, h);
                }
                apply_core_options(
                    &mut opened,
                    core,
                    platform,
                    serial,
                    root::has_real_bios(root),
                    colour,
                    palette,
                );
                apply_blending_off(&mut opened, core);
                if let Some(player) = link {
                    apply_link_options(&mut opened, core, player);
                }
                eprintln!("slot: core {}", path.display());
                return Some(Box::new(opened));
            }
            Err(e) => eprintln!("slot: {}: {e}", path.display()),
        }
    }
    None
}

pub const LYNX_ROTATION_FILE: &str = "Config/lynx_rotation.txt";

/// Lynx games made to be held on their side, with the turn that stands each upright. The core knows
/// them by checksum, so it misses some dumps, a "(World)" Klax among them. Titles catch them all.
const LYNX_SIDEWAYS: [(&str, &str); 4] = [
    ("klax", "270"),
    ("gauntlet - the third encounter", "270"),
    ("lexis", "90"),
    ("nfl football", "90"),
];

/// How a Lynx game's picture is turned to stand upright, in degrees anticlockwise. `auto` lets the
/// core go by the cart. `Config/lynx_rotation.txt` can say otherwise for a game by name.
pub fn lynx_rotation(root: &Path, stem: &str) -> &'static str {
    const CHOICES: [&str; 5] = ["auto", "0", "90", "180", "270"];
    if let Some(asked) = slot_store::ini::value(root, LYNX_ROTATION_FILE, stem) {
        match CHOICES
            .iter()
            .find(|c| c.eq_ignore_ascii_case(asked.trim()))
        {
            Some(choice) => return choice,
            None => {
                eprintln!("slot: {LYNX_ROTATION_FILE}: {asked:?} for {stem} is not in {CHOICES:?}")
            }
        }
    }
    let title = stem.split(['(', '[']).next().unwrap_or(stem).trim();
    LYNX_SIDEWAYS
        .iter()
        .find(|(name, _)| title.eq_ignore_ascii_case(name))
        .map_or("auto", |(_, turn)| *turn)
}

pub fn palette_for(
    core: Core,
    chosen: GbColors,
    platform: Platform,
    rom: &Path,
    link: Option<u8>,
) -> Option<GbColors> {
    (link.is_none()
        && matches!(platform, Platform::Gb | Platform::Gbc)
        && slot_store::gb::is_dmg_only(rom))
    .then(|| match core {
        Core::Armgba => chosen.on_armgba(),
        _ => chosen,
    })
}

fn report_missing(core: Core, paths: &[PathBuf]) {
    eprintln!(
        "slot: no {} core found, running the mock test pattern instead. Looked in: {}",
        core.as_str(),
        paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
}

pub fn colour_option(
    which: Core,
    platform: Platform,
    on: bool,
) -> Option<(&'static str, &'static str)> {
    match which {
        #[cfg(feature = "nds")]
        Core::Dsperate => None,
        Core::Mgba => Some((
            "mgba_color_correction",
            if on && platform == Platform::Gb {
                "GBC"
            } else if on {
                "Auto"
            } else {
                "OFF"
            },
        )),
        Core::Cygne | Core::Pokemini | Core::Lynx => None,
        Core::Gpsp => Some((
            "gpsp_color_correction",
            if on { "enabled" } else { "disabled" },
        )),
        Core::Armgba => Some((
            match platform {
                Platform::Gb | Platform::Gbc => "armgba_gb_color_correction",
                _ => "armgba_color_correction",
            },
            if on { "enabled" } else { "disabled" },
        )),
        Core::Gambatte => Some((
            "gambatte_gbc_color_correction",
            if !on {
                "disabled"
            } else if platform == Platform::Gb {
                "always"
            } else {
                "GBC only"
            },
        )),
    }
}

pub fn game_boy_player(platform: Platform, rom: &Path) -> bool {
    platform == Platform::Gba
        && !slot_store::header_code(rom).is_some_and(|code| code.starts_with('M'))
}

pub fn apply_game_boy_player(
    core: &mut dyn RetroCore,
    which: Core,
    platform: Platform,
    rom: &Path,
) {
    if which == Core::Mgba {
        let on = game_boy_player(platform, rom);
        core.set_option("mgba_force_gbp", if on { "ON" } else { "OFF" });
    }
}

pub fn sunlight_at(local_secs: i64) -> u8 {
    let from_noon = (local_secs.rem_euclid(86_400) / 60 - 720).abs();
    (SUNLIGHT_NOON * (360 - from_noon) / 360).max(0) as u8
}

pub fn blending_off(which: Core) -> Option<(&'static str, &'static str)> {
    match which {
        Core::Mgba => Some(("mgba_interframe_blending", "OFF")),
        Core::Gpsp => Some(("gpsp_frame_mixing", "disabled")),
        Core::Armgba => Some(("armgba_lcd_ghosting", "disabled")),
        Core::Gambatte => Some(("gambatte_mix_frames", "disabled")),
        Core::Cygne | Core::Pokemini | Core::Lynx => None,
        #[cfg(feature = "nds")]
        Core::Dsperate => Some(("dsperate_blending", "off")),
    }
}

pub fn apply_blending_off(core: &mut LibretroCore, which: Core) {
    if let Some((key, value)) = blending_off(which) {
        core.set_option(key, value);
    }
}

pub fn apply_link_options(core: &mut LibretroCore, which: Core, player: u8) {
    if which != Core::Mgba {
        return;
    }
    core.set_option("mgba_link", "on");
    core.set_option("mgba_link_player", &player.to_string());
    eprintln!("slot: core: link mode on, player {player}");
}

pub fn palette_options(which: Core, colors: GbColors) -> Vec<(&'static str, &'static str)> {
    match (which, colors) {
        (Core::Armgba, _) => armgba_palette(colors),
        (Core::Gambatte, GbColors::Palette(p)) => vec![
            ("gambatte_gb_colorization", "internal"),
            ("gambatte_gb_internal_palette", p.gambatte_name()),
        ],
        (Core::Gambatte, GbColors::Auto) => vec![("gambatte_gb_colorization", "GBC")],
        _ => vec![("mgba_gb_colors", colors.core_name())],
    }
}

/// An original Game Boy game on armGBA. Auto runs it on a Game Boy Color, which colours it. The
/// others run it on an original Game Boy or Pocket with that screen's shades. The screen changes at
/// once, the console only when the game is reset.
fn armgba_palette(colors: GbColors) -> Vec<(&'static str, &'static str)> {
    let (model, screen) = match colors.on_armgba().index() {
        1 => ("Game Boy", "grayscale"),
        2 => ("Game Boy", "measured"),
        3 => ("Game Boy Pocket", "pocket measured"),
        4 => ("Game Boy Pocket", "light"),
        _ => return vec![("armgba_gb_model", "Game Boy Color")],
    };
    vec![("armgba_gb_model", model), ("armgba_gb_screen", screen)]
}

/// Whether armGBA runs a Game Boy game on a Game Boy Color with these colours.
pub fn armgba_colours_it(colors: GbColors) -> bool {
    colors.on_armgba() == GbColors::Auto
}

/// armGBA's own settings. It starts through Nintendo's BIOS when the card has it, else straight in
/// on its own. Drawing stays on one thread with no HD backgrounds, which would change the picture's
/// size mid-game, and slot does the fast forward.
fn armgba_options(bios: bool) -> [(&'static str, &'static str); 10] {
    [
        ("armgba_gb_model", "Game Boy Color"),
        ("armgba_gb_boot_rom", "enabled"),
        ("armgba_frame_skip", "auto"),
        ("armgba_fast_forward_skip", "disabled"),
        ("armgba_threaded_video", "disabled"),
        ("armgba_hd_affine", "disabled"),
        ("armgba_clock_source", "real"),
        ("armgba_link_mode", "off"),
        ("armgba_bios", if bios { "nintendo" } else { "open-source" }),
        (
            "armgba_skip_bios",
            if bios { "disabled" } else { "enabled" },
        ),
    ]
}

fn init_options(core: Core) -> &'static [(&'static str, &'static str)] {
    match core {
        Core::Gambatte => &[
            ("gambatte_gb_bootloader", "enabled"),
            ("gambatte_rumble_level", "10"),
        ],
        _ => &[],
    }
}

/// The prefix on a core's option keys. Cygne is built from beetle-wswan.
fn option_prefix(which: Core) -> &'static str {
    match which {
        Core::Cygne => "wswan",
        _ => which.as_str(),
    }
}

pub fn apply_core_options(
    core: &mut LibretroCore,
    which: Core,
    platform: Platform,
    serial: &str,
    bios: bool,
    colour: bool,
    palette: Option<GbColors>,
) {
    if !matches!(
        which,
        Core::Gambatte | Core::Pokemini | Core::Lynx | Core::Armgba
    ) {
        core.set_option(&format!("{}_frameskip", option_prefix(which)), "auto");
    }
    if which == Core::Pokemini {
        // The core draws 72 pictures a second. Its 60 Hz mode drops one in six, which suits the
        // panel. Its greys are the LCD's ghosting, and slot scales and shades the picture itself.
        core.set_option("pokemini_60hz_mode", "enabled");
        core.set_option("pokemini_lcdmode", "analog");
        core.set_option("pokemini_lcdfilter", "none");
        core.set_option("pokemini_video_scale", "1x");
        core.set_option("pokemini_screen_shake_lv", "0");
        core.set_option("pokemini_rumble_lv", "10");
    }
    if which == Core::Lynx {
        // A game made to be held on its side is drawn as it is, so it fills the screen.
        core.set_option(slot_retro::HANDHELD_TURN_OPTION, "native");
        core.set_option("lynx_rot_screen", "auto");
    }
    if which == Core::Cygne {
        // The session maps the buttons for each way up, so the core always reads the same map.
        core.set_option("wswan_rotate_keymap", "disabled");
    }
    if which == Core::Mgba {
        core.set_option("mgba_sgb_borders", "OFF");
        match palette {
            Some(p) => {
                core.set_option("mgba_gb_model", "Game Boy");
                core.set_option("mgba_gb_colors_preset", "0");
                core.set_option("mgba_gb_colors", p.core_name());
            }
            None => {
                core.set_option("mgba_gb_model", "Autodetect");
                core.set_option("mgba_gb_colors_preset", "1");
                core.set_option("mgba_gb_colors", "GBC Dark Green →A");
            }
        }
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
    }
    if which == Core::Gambatte {
        core.set_option("gambatte_gb_hwmode", "Auto");
        for (key, value) in palette_options(which, palette.unwrap_or(GbColors::Auto)) {
            core.set_option(key, value);
        }
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
    }
    if which == Core::Armgba {
        for (key, value) in armgba_options(bios) {
            core.set_option(key, value);
        }
        for (key, value) in palette.map(armgba_palette).unwrap_or_default() {
            core.set_option(key, value);
        }
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
    }
    if which == Core::Gpsp {
        core.set_option("gpsp_serial", serial);
        core.set_option("gpsp_rtc_time_source", "system");
        if bios {
            core.set_option("gpsp_boot_mode", "bios");
        }
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn palette_options_are_spelled_per_core() {
        let p = slot_store::GbPalette::parse("SGB 1-A").unwrap();
        assert_eq!(
            palette_options(Core::Mgba, GbColors::Palette(p)),
            vec![("mgba_gb_colors", "SGB 1-A")]
        );
        assert_eq!(
            palette_options(Core::Mgba, GbColors::Auto),
            vec![("mgba_gb_colors", "Auto")]
        );
        assert_eq!(
            palette_options(Core::Gambatte, GbColors::Palette(p)),
            vec![
                ("gambatte_gb_colorization", "internal"),
                ("gambatte_gb_internal_palette", "SGB - 1A")
            ]
        );
        assert_eq!(
            palette_options(Core::Gambatte, GbColors::Auto),
            vec![("gambatte_gb_colorization", "GBC")]
        );
    }

    #[test]
    fn gambatte_spells_blending_off_and_color_correction() {
        assert_eq!(
            blending_off(Core::Gambatte),
            Some(("gambatte_mix_frames", "disabled"))
        );
        assert_eq!(
            colour_option(Core::Gambatte, Platform::Gbc, true),
            Some(("gambatte_gbc_color_correction", "GBC only"))
        );
        assert_eq!(
            colour_option(Core::Gambatte, Platform::Gb, true),
            Some(("gambatte_gbc_color_correction", "always"))
        );
        assert_eq!(
            colour_option(Core::Gambatte, Platform::Gb, false),
            Some(("gambatte_gbc_color_correction", "disabled"))
        );
    }

    #[test]
    fn each_core_spells_frame_blending_off_its_own_way() {
        assert_eq!(
            blending_off(Core::Mgba),
            Some(("mgba_interframe_blending", "OFF"))
        );
        assert_eq!(
            blending_off(Core::Gpsp),
            Some(("gpsp_frame_mixing", "disabled"))
        );
        assert_eq!(blending_off(Core::Cygne), None);
    }

    #[test]
    fn each_core_spells_colour_correction_its_own_way() {
        assert_eq!(
            colour_option(Core::Mgba, Platform::Gba, true),
            Some(("mgba_color_correction", "Auto"))
        );
        assert_eq!(
            colour_option(Core::Mgba, Platform::Gba, false),
            Some(("mgba_color_correction", "OFF"))
        );
        assert_eq!(
            colour_option(Core::Gpsp, Platform::Gba, true),
            Some(("gpsp_color_correction", "enabled"))
        );
        assert_eq!(
            colour_option(Core::Gpsp, Platform::Gba, false),
            Some(("gpsp_color_correction", "disabled"))
        );
    }

    #[test]
    fn mgba_uses_gbc_correction_for_game_boy_games() {
        assert_eq!(
            colour_option(Core::Mgba, Platform::Gb, true),
            Some(("mgba_color_correction", "GBC"))
        );
    }

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn candidates_try_the_core_dir_first() {
        let _g = lock();
        std::env::remove_var(CORE_ENV);
        let dir = PathBuf::from("/data/app/cfw.slot/lib/arm64");
        let found = candidates(Path::new("/root"), Core::Gpsp, Some(&dir));
        assert_eq!(found[0], dir.join("libgpsp_libretro.so"));
    }

    #[test]
    fn candidates_search_the_named_cores_own_filename_only() {
        let _g = lock();
        std::env::remove_var(CORE_ENV);

        let root = Path::new("/root");
        let mgba = candidates(root, Core::Mgba, None);
        let gpsp = candidates(root, Core::Gpsp, None);
        assert_ne!(mgba, gpsp, "the two cores searched the same paths");
        assert!(!mgba.is_empty());
        assert!(!gpsp.is_empty());
        for path in &mgba {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(name.starts_with("mgba_libretro"), "{name} is not mGBA's");
        }
        for path in &gpsp {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(name.starts_with("gpsp_libretro"), "{name} is not gpSP's");
        }
    }

    #[test]
    fn candidates_search_the_roots_own_system_directory() {
        let _g = lock();
        std::env::remove_var(CORE_ENV);
        let root = Path::new("/some/content/root");
        assert_eq!(
            candidates(root, Core::Gpsp, None)[0],
            root.join("System").join(dylib_name(Core::Gpsp)),
        );
    }

    #[test]
    fn the_env_override_ignores_which_core_was_asked_for() {
        let _g = lock();
        std::env::set_var(CORE_ENV, "/dev/null/named-core");
        let root = Path::new("/root");
        let mgba = candidates(root, Core::Mgba, None);
        let gpsp = candidates(root, Core::Gpsp, None);
        std::env::remove_var(CORE_ENV);
        assert_eq!(mgba, vec![PathBuf::from("/dev/null/named-core")]);
        assert_eq!(
            mgba, gpsp,
            "the override stopped winning for one of the cores"
        );
    }
}
