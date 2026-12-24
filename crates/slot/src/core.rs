use std::path::{Path, PathBuf};

use slot_retro::{LibretroCore, MockCore, RetroCore};
use slot_store::{Core, GbColors, Platform};

use crate::root;

pub use slot_store::SUNLIGHT_MAX;

const CORE_ENV: &str = "SLOT_CORE";

/// slotPlus 3.3: DSperate 4.4.2, which plays DS games unless Config/ds_tune.txt asks for 4.6
/// (`dsperate_libretro.so` from 3.4, 3.4.1 before; kept beside it, and the one used if this file
/// is missing).
const NEXT_DSPERATE: &str = "dsperate_next_libretro.so";

pub const SUNLIGHT_OPTION: &str = "mgba_solar_sensor_level";

/// slotPlus 3.3: the option a core takes the sunlight on, 0 to 10 for both.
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

fn candidates(root: &Path, core: Core) -> Vec<PathBuf> {
    if let Some(named) = std::env::var_os(CORE_ENV) {
        return vec![PathBuf::from(named)];
    }
    let name = dylib_name(core);
    let mut paths = vec![root.join("System").join(&name)];
    // slotPlus 3.3: DSperate 4.4.2 first, unless Config/ds_tune.txt asks for 4.6.
    if core == Core::Dsperate && crate::ds_tune::wants_next() {
        paths.insert(0, root.join("System").join(NEXT_DSPERATE));
    }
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
    // slotPlus: the music cart's player is built in: there's no library to find.
    if core == Core::Music {
        return Opened {
            core: Box::new(crate::music::AudioCart::new()),
            named: true,
        };
    }
    #[cfg(feature = "nds")]
    if core == Core::Dsperate {
        return open_ds(root, &candidates(root, core));
    }
    // slotPlus 3.3: DSperate's thread layout and knobs, set before it loads.
    crate::ds_tune::prepare(root, core.is_dsperate());
    // slotPlus (GKD): PokeDaisy's quick menu opens as a grid; its ring overlaps at 800x720.
    if crate::baseos::is_gkd() && matches!(core, Core::PokedaisyGba | Core::PokedaisyGbc) {
        crate::pokedaisy::grid_quick_menu_unless_chosen(root);
    }
    let paths = candidates(root, core);
    match open_named(root, core, platform, serial, colour, palette, link, &paths) {
        Some(core) => Opened { core, named: true },
        None => {
            report_missing(core, &paths);
            Opened {
                core: Box::new(MockCore::new()),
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
    let saves = save_dir_for(root, core);
    // slotPlus 3.3: a core given a folder of its own makes files in it, not the folder.
    let _ = std::fs::create_dir_all(&saves);
    for path in paths {
        if !path.exists() {
            continue;
        }
        match LibretroCore::open_preset(path, &bios, &saves, init_options(core)) {
            Ok(mut opened) => {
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
                if core == Core::Dsperate {
                    apply_ds_console(&mut opened, root);
                }
                if core == Core::ArqN64 {
                    apply_n64_overclock(&mut opened, root);
                }
                if let Some(player) = link {
                    apply_link_options(&mut opened, core, player);
                }
                // Bigger than the 240x160 default: a WonderSwan picture has
                // room to turn at 2x, a TurboGrafx-16 one to be 512 wide, and
                // the DS's two screens to stand one over the other.
                let big = match core {
                    Core::Cygne => Some(Platform::Ws),
                    Core::Pce => Some(Platform::Tg16),
                    Core::Fceumm => Some(Platform::Nes),
                    Core::Snes9x | Core::Snes9x2010 | Core::ArqSnes => Some(Platform::Snes),
                    Core::ArqN64 => Some(Platform::N64),
                    // slotPlus (GKD): a Genesis, 32X or Master System frame (to 320x240), and a
                    // Master System one on Gearsystem (256x192, more than a Game Gear's buffer).
                    Core::PicoDrive => Some(Platform::Md),
                    Core::Gearsystem if platform == Platform::Sms => Some(Platform::Sms),
                    Core::Dsperate => Some(Platform::Nds),
                    _ => None,
                };
                if let Some(big) = big {
                    let (w, h) = big.source_size();
                    opened.set_video_size(w, h);
                }
                if matches!(
                    core,
                    Core::PokedaisyGba | Core::PokedaisyGbc | Core::PokedaisyNds
                ) {
                    apply_pokedaisy(&mut opened, platform);
                }
                // slotPlus 3.4: room for the Super Game Boy's border.
                if core == Core::Mgba && sgb_bordered(palette) {
                    opened.set_video_size(SGB_FRAME.0, SGB_FRAME.1);
                }
                // slotPlus (GKD): the SNES pad has X and Y of its own: they reach the game as
                // themselves, not as turbo A and B.
                // slotPlus (GKD): and the N64's face buttons are A, B and two C buttons.
                if matches!(
                    core,
                    Core::Snes9x | Core::Snes9x2010 | Core::ArqSnes | Core::ArqN64
                ) {
                    opened.set_takes_xy(true);
                }
                // slotPlus (GKD): a six-button Genesis pad's A (PicoDrive's Y) and Y (its X).
                if core == Core::PicoDrive && matches!(platform, Platform::Md | Platform::Sega32x) {
                    opened.set_takes_xy(true);
                }
                eprintln!("slot: core {}", path.display());
                return Some(Box::new(opened));
            }
            Err(e) => eprintln!("slot: {}: {e}", path.display()),
        }
    }
    None
}

/// slotPlus: the screen PokeDaisy draws for: the 720x480 canvas, so it sizes its companion and
/// menus to fill it at a whole scale. Its frames land in a buffer big enough for its largest
/// canvas, and X and Y reach it as buttons.
pub const POKEDAISY_PANEL: &str = "720x480";

/// slotPlus: the GKD's canvas, 800x720, for PokeDaisy to fit its companion and menus to the
/// near-square screen rather than letterbox the H700's 3:2.
pub const GKD_POKEDAISY_PANEL: &str = "800x720";

fn apply_pokedaisy(core: &mut LibretroCore, platform: Platform) {
    let panel = if crate::baseos::is_gkd() {
        GKD_POKEDAISY_PANEL
    } else {
        POKEDAISY_PANEL
    };
    core.set_option("pokedaisy_panel", panel);
    // slotPlus 3.4: its DS core's stage, 512x384, needs the bigger buffer.
    let (w, h) = match platform {
        Platform::PdNds => Platform::PdNds.source_size(),
        _ => Platform::PdGba.source_size(),
    };
    core.set_video_size(w, h);
    core.set_takes_xy(true);
}

pub fn palette_for(
    core: Core,
    chosen: GbColors,
    platform: Platform,
    rom: &Path,
    link: Option<u8>,
) -> Option<GbColors> {
    // Only a Game Boy game takes a palette: slotPlus's other systems aren't GBA either.
    // slotPlus 3.3: on armGBA, only Auto and the original screens (`GbColors::on_armgba`); the
    // Super Game Boy only on mGBA, for a game made for it (`takes_sgb`).
    (link.is_none() && matches!(platform.hardware(), Platform::Gb | Platform::Gbc) && dmg_only(rom))
        .then(|| match core {
            Core::Armgba => chosen.on_armgba(),
            _ if chosen == GbColors::Sgb && !takes_sgb(core, rom) => GbColors::Auto,
            _ => chosen,
        })
}

/// slotPlus 3.4: whether a Super Game Boy game wears its border: only with the picture on a TV,
/// where the 256x224 frame has room (set by the session before a game opens).
static SGB_BORDERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// slotPlus 3.4: the Super Game Boy's whole picture, border and all, with the Game Boy's
/// 160x144 in its middle.
pub const SGB_FRAME: (u32, u32) = (256, 224);

pub fn set_sgb_borders(on: bool) {
    SGB_BORDERS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// slotPlus 3.4: whether a game opening with this palette wears the Super Game Boy's border.
pub fn sgb_bordered(palette: Option<GbColors>) -> bool {
    palette == Some(GbColors::Sgb) && SGB_BORDERS.load(std::sync::atomic::Ordering::Relaxed)
}

/// slotPlus 3.3: whether this game runs on a Super Game Boy on this core: one made for it (its
/// header says so, as the Super Game Boy itself checks), on mGBA, the one core with one.
pub fn takes_sgb(core: Core, rom: &Path) -> bool {
    use std::io::Read;
    let mut header = [0u8; 0x150];
    core == Core::Mgba
        && std::fs::File::open(rom)
            .and_then(|mut f| f.read_exact(&mut header))
            .is_ok_and(|_| sgb_header(&header))
}

/// A cartridge header made for the Super Game Boy: its SGB flag, and the new licensee code.
pub fn sgb_header(header: &[u8]) -> bool {
    header.len() >= 0x14C && header[0x146] == 0x03 && header[0x14B] == 0x33
}

pub fn dmg_only(rom: &Path) -> bool {
    use std::io::Read;
    let mut header = [0u8; 0x150];
    std::fs::File::open(rom)
        .and_then(|mut f| f.read_exact(&mut header))
        .is_ok_and(|_| header[0x143] & 0x80 == 0)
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
        Core::Cygne
        | Core::Lynx
        | Core::Gearsystem
        | Core::Ngp
        | Core::Pce
        | Core::Fceumm
        | Core::Snes9x
        | Core::Snes9x2010
        | Core::ArqSnes
        | Core::ArqN64
        | Core::PicoDrive
        | Core::Dsperate
        | Core::Pokemini
        | Core::Fake08
        | Core::Pico8
        | Core::PokedaisyNds
        | Core::Music => None,
        Core::Gpsp => Some((
            "gpsp_color_correction",
            if on { "enabled" } else { "disabled" },
        )),
        // slotPlus 3.3: PokeDaisy's GBA core is armGBA underneath, and takes its option. From
        // 3.4 slotPlus's patch has PokeDaisy correct instead, as the game's pixels go into its
        // canvas: the game and EXPAND's map round it alike, the HUD and companion untouched.
        Core::PokedaisyGba => Some((
            "armgba_color_correction",
            if on { "enabled" } else { "disabled" },
        )),
        // slotPlus 3.3: PokeDaisy's Game Boy core has one from slotPlus's patch
        // (`cores/pokedaisy`): libretro mGBA's GBC table over the game's picture only.
        Core::PokedaisyGbc => Some((
            "pokedaisy_gb_color_correction",
            if on { "enabled" } else { "disabled" },
        )),
        // slotPlus 3.3: its Game Boy side has an option of its own.
        Core::Armgba => Some((
            match platform.hardware() {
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

/// The core option that turns a core's own frame blending off: Slot blends
/// on the GPU under every core now. slotPlus's other cores have none.
pub fn blending_off(which: Core) -> Option<(&'static str, &'static str)> {
    Some(match which {
        Core::Mgba => ("mgba_interframe_blending", "OFF"),
        Core::Gpsp => ("gpsp_frame_mixing", "disabled"),
        Core::Armgba => ("armgba_lcd_ghosting", "disabled"),
        Core::Gambatte => ("gambatte_mix_frames", "disabled"),
        #[cfg(feature = "nds")]
        Core::Dsperate => ("dsperate_blending", "off"),
        _ => return None,
    })
}

pub fn apply_blending_off(core: &mut LibretroCore, which: Core) {
    if let Some((key, value)) = blending_off(which) {
        core.set_option(key, value);
    }
}

/// The DS firmware holds up to ten characters of nickname.
pub const NDS_NAME_MAX: usize = 10;

/// slotPlus: the DS's console name and its clock, as DSperate's options. The name
/// is Slot's own Nickname (Settings > System), cut to the firmware's ten
/// characters; with none set DSperate keeps its own ("DSperate"), and a dumped
/// firmware.bin keeps whatever it holds. DSperate seeds the DS clock from the
/// system's local time, but the handheld's system clock is UTC with no time zone,
/// so Slot hands over its own zone's offset at `utc` (cores/dsperate/
/// 0001-rtc-utc-offset.patch and wrapper-0002-console-name-and-clock.patch).
pub fn ds_console_options(
    nickname: &str,
    zone: slot_store::Zone,
    utc: i64,
) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let name: String = nickname.trim().chars().take(NDS_NAME_MAX).collect();
    if !name.is_empty() {
        out.push(("dsperate_nickname", name));
    }
    out.push(("dsperate_utc_offset", zone.offset_min(utc).to_string()));
    out
}

fn apply_ds_console(core: &mut LibretroCore, root: &Path) {
    let state = slot_store::read_slot_state(root);
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    for (key, value) in ds_console_options(&state.nickname, state.zone, utc) {
        core.set_option(key, &value);
    }
    // slotPlus (GKD): the DS's Rumble (Settings → Play → Nintendo DS) puts DSperate's Rumble
    // Pak in slot 2 when no GBA game is there. Off unless asked for: the pak costs games
    // that poll the slot real time.
    let pak = state.play_for(slot_store::Platform::Nds).rumble;
    core.set_option("dsperate_slot2", if pak { "rumble pak" } else { "empty" });
    if pak {
        eprintln!("slot: core: DS Rumble Pak in slot 2");
    }
}

/// slotPlus (GKD): the N64 page's Overclock and Frame Skip, read from the card as the game
/// opens.
fn apply_n64_overclock(core: &mut LibretroCore, root: &Path) {
    let state = slot_store::read_slot_state(root);
    let overclock = state.overclock_n64;
    core.set_option("arq_n64_overclock", overclock.name());
    let skip = if state.frameskip_n64 {
        "auto"
    } else {
        "disabled"
    };
    core.set_option("arq_n64_frameskip", skip);
    eprintln!(
        "slot: core: N64 overclock {}x, frame skip {skip}",
        overclock.name()
    );
}

pub fn apply_link_options(core: &mut LibretroCore, which: Core, player: u8) {
    if which != Core::Mgba {
        return;
    }
    core.set_option("mgba_link", "on");
    core.set_option("mgba_link_player", &player.to_string());
    eprintln!("slot: core: link mode on, player {player}");
}

/// The prefix a core puts on its option keys. It is not always the core's own
/// name: Cygne is built from beetle-wswan, whose keys all start `wswan_`, and
/// Beetle PCE Fast's all start `pce_fast_`.
pub fn option_prefix(which: Core) -> &'static str {
    match which {
        Core::Cygne => "wswan",
        Core::Pce => "pce_fast",
        // slotPlus (GKD): arqN64's keys start `arq_n64_`, snes9x2010's `snes9x_2010_`.
        Core::ArqN64 => "arq_n64",
        Core::Snes9x2010 => "snes9x_2010",
        Core::ArqSnes => "arq_snes",
        // slotPlus 3.4: PokeDaisy's DS core takes the wrapper's options, `dsperate_*`.
        Core::PokedaisyNds => "dsperate",
        other => other.as_str(),
    }
}

/// Whether the core has a `<prefix>_frameskip` option to set. Beetle Lynx
/// Gearsystem and Beetle NeoPop do not: they are cheap to run and have no
/// frameskip setting. DSperate's libretro wrapper has its own: `auto` skips
/// the frames the frontend flags as late, `slotplus` the whole display periods
/// our old patch onto the wrapper did.
fn has_frameskip(which: Core) -> bool {
    !matches!(
        which,
        Core::Lynx
            | Core::Gearsystem
            | Core::Ngp
            | Core::Gambatte
            | Core::Pokemini
            | Core::Music
            // slotPlus 3.3: armGBA's is `armgba_frame_skip`, set with its other options.
            | Core::Armgba
            // slotPlus (GKD): FCEUmm and today's snes9x have none; arqN64's is set with its
            // other options.
            | Core::Fceumm
            | Core::Snes9x
            | Core::ArqN64
            // slotPlus (GKD): arqSNES's is `arq_snes_frame_skip`, set with its other options.
            | Core::ArqSnes
            // slotPlus (GKD): PicoDrive runs every frame; no frame skip asked of it.
            | Core::PicoDrive
            // slotPlus 3.3: fake-08 has none, and the player's own PICO-8 isn't a core.
            | Core::Fake08
            | Core::Pico8
    )
}

/// Whether the core writes its own save file rather than handing Slot its
/// save memory. Beetle NeoPop writes a game's flash save to `<name>.flash`
/// in the save directory when the game is unloaded, so the core has to be
/// stopped before the handheld powers off.
pub fn writes_own_saves(which: Core) -> bool {
    // slotPlus 3.3: fake-08 writes a PICO-8 game's cart data (`cdata/<id>.p8d.txt`) when the
    // game is unloaded.
    matches!(which, Core::Ngp | Core::Fake08)
}

/// The directory a core is told to save in. A core that writes its own save
/// files is given its platform's folder under `Saves/`, beside the saves Slot
/// writes for every other platform; the rest are given `Saves/` itself.
pub fn save_dir_for(root: &Path, which: Core) -> PathBuf {
    match which {
        Core::Ngp => root::saves_dir(root).join(Platform::Ngp.dir_name()),
        // slotPlus 3.3: fake-08 keeps its cart data, settings and log here, not loose in Saves/.
        Core::Fake08 => root::saves_dir(root).join(Platform::Pico8.dir_name()),
        _ => root::saves_dir(root),
    }
}

pub const LYNX_ROTATION_FILE: &str = "Config/lynx_rotation.txt";

/// Lynx games made to be held on their side, by title, with the turn Beetle
/// Lynx asks for (270 is a cart flagged right, 90 one flagged left). The
/// core finds these from its own list of checksums, which knows only some
/// dumps of each: a "(World)" Klax is not on it, so the core would not turn
/// it. Matching on the title catches every dump of the same game. A game
/// that is turned is drawn for a handheld held turned a quarter anticlockwise.
const LYNX_SIDEWAYS: [(&str, &str); 4] = [
    ("klax", "270"),
    ("gauntlet - the third encounter", "270"),
    ("lexis", "90"),
    ("nfl football", "90"),
];

fn lynx_title(stem: &str) -> String {
    let cut = stem
        .find(" (")
        .into_iter()
        .chain(stem.find(" ["))
        .min()
        .unwrap_or(stem.len());
    stem[..cut].trim().to_ascii_lowercase()
}

/// What to give Beetle Lynx's `lynx_rot_screen` for a game: `auto` lets the
/// core decide from the cart, `0`, `90`, `180` and `270` say how far the game
/// is made to be turned (anticlockwise), and `manual` turns it a quarter each
/// time SELECT is pressed. `Config/lynx_rotation.txt` can set any of these for
/// a game by name; without an entry, a game known to be played on its side is
/// turned and everything else is left to the core.
///
/// The core turns the picture upright for a handheld held the usual way. Slot
/// tells the host the handheld is held turned a quarter anticlockwise, which
/// draws a turned game one quarter less (so it fills the screen) and turns
/// the pad to match.
pub fn lynx_rotation(root: &Path, stem: &str) -> &'static str {
    const CHOICES: [&str; 6] = ["auto", "manual", "0", "90", "180", "270"];
    if let Some(asked) = slot_store::ini::value(root, LYNX_ROTATION_FILE, stem) {
        let asked = asked.trim().to_ascii_lowercase();
        if let Some(choice) = CHOICES.iter().find(|c| **c == asked) {
            return choice;
        }
        eprintln!(
            "slot: lynx: {LYNX_ROTATION_FILE}: {asked:?} for {stem} is not one of {CHOICES:?}"
        );
    }
    let title = lynx_title(stem);
    LYNX_SIDEWAYS
        .iter()
        .find(|(name, _)| *name == title)
        .map_or("auto", |(_, turn)| *turn)
}

/// Whether SELECT flips a Lynx game between the turned and the upright layout.
/// With `manual` the core owns SELECT: each press steps its picture a quarter.
pub fn lynx_select_toggles(turn: &str) -> bool {
    turn != "manual"
}

pub fn palette_options(which: Core, colors: GbColors) -> Vec<(&'static str, &'static str)> {
    if which == Core::Armgba {
        return armgba_palette(colors);
    }
    match (which, colors) {
        (Core::Gambatte, GbColors::Palette(p)) => vec![
            ("gambatte_gb_colorization", "internal"),
            ("gambatte_gb_internal_palette", p.gambatte_name()),
        ],
        (Core::Gambatte, GbColors::Auto | GbColors::Sgb) => {
            vec![("gambatte_gb_colorization", "GBC")]
        }
        _ => vec![("mgba_gb_colors", colors.core_name())],
    }
}

/// slotPlus 3.3: an original Game Boy game on armGBA. Auto runs it on a Game Boy Color, which
/// colours it; the others on an original Game Boy or Pocket, with that screen's shades. The
/// screen changes at once; the console only when the game next starts (`armgba_colours_it`).
fn armgba_palette(colors: GbColors) -> Vec<(&'static str, &'static str)> {
    let (model, screen) = match colors.armgba_index() {
        1 => ("Game Boy", "grayscale"),
        2 => ("Game Boy", "measured"),
        3 => ("Game Boy Pocket", "pocket measured"),
        4 => ("Game Boy Pocket", "light"),
        _ => return vec![("armgba_gb_model", "Game Boy Color")],
    };
    vec![("armgba_gb_model", model), ("armgba_gb_screen", screen)]
}

/// slotPlus 3.3: whether armGBA would run a Game Boy game on a Game Boy Color with these colours.
pub fn armgba_colours_it(colors: GbColors) -> bool {
    colors.on_armgba() == GbColors::Auto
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

/// slotPlus 3.3: armGBA's options. Frame skip as the others; the real BIOS's intro when the
/// card has one, as on gpSP, else straight into the game on armGBA's own BIOS. Its drawing
/// stays on one thread with no HD backgrounds, which would change the picture's size mid-game,
/// and slot does fast forward and turbo, so its L2/R2 aren't sent and its own skip stays off.
///
/// Game Boy games run on a Game Boy Color (an original Game Boy game is coloured by it, as
/// slot's Auto palette does on the other cores), with Nintendo's boot ROM from `BIOS/`
/// (`gb_bios.bin`, `gbc_bios.bin`) when it's there, else armGBA's own.
fn armgba_options(core: &mut dyn RetroCore, bios: bool) {
    let options: [(&str, &str); 9] = [
        ("armgba_gb_model", "Game Boy Color"),
        ("armgba_gb_boot_rom", "enabled"),
        ("armgba_frame_skip", "auto"),
        ("armgba_fast_forward_skip", "disabled"),
        ("armgba_threaded_video", "disabled"),
        ("armgba_hd_affine", "disabled"),
        ("armgba_clock_source", "real"),
        ("armgba_bios", if bios { "nintendo" } else { "open-source" }),
        (
            "armgba_skip_bios",
            if bios { "disabled" } else { "enabled" },
        ),
    ];
    for (key, value) in options {
        core.set_option(key, value);
    }
}

/// slotPlus 3.3 (#44): armGBA's link. Off, unless the game loads for a link (`serial` is
/// `armgba_cable` or `armgba_wireless`): then its Separate link, where each handheld runs only
/// its own game and save, on the cable or the Wireless Adapter. A Game Boy's cable is exact:
/// each transfer goes at once rather than at the other's next look, which on slot's own Wi-Fi
/// moves bytes many times faster.
pub fn armgba_link_options(serial: &str) -> [(&'static str, &'static str); 3] {
    let (mode, port) = match serial {
        "armgba_cable" => ("separate", "cable"),
        "armgba_wireless" => ("separate", "wireless"),
        _ => ("off", "cable"),
    };
    [
        ("armgba_link_mode", mode),
        ("armgba_link_port", port),
        ("armgba_gb_link_timing", "exact"),
    ]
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
    if has_frameskip(which) {
        core.set_option(&format!("{}_frameskip", option_prefix(which)), "auto");
    }
    if which == Core::Mgba {
        // slotPlus 3.4: a Super Game Boy game's border shows on a TV; on the handheld it stays
        // off, so the picture is the Game Boy's.
        let borders = match sgb_bordered(palette) {
            true => "ON",
            false => "OFF",
        };
        core.set_option("mgba_sgb_borders", borders);
        match palette {
            // slotPlus 3.3: a game made for the Super Game Boy, on one.
            Some(GbColors::Sgb) => {
                core.set_option("mgba_gb_model", "Super Game Boy");
                core.set_option("mgba_gb_colors_preset", "0");
                core.set_option("mgba_gb_colors", GbColors::Sgb.core_name());
            }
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
    if which.is_dsperate() {
        // The recompiler is what makes the DS fast enough on the H700.
        core.set_option("dsperate_jit", "enabled");
        if let Some(timing) = crate::ds_tune::timing() {
            core.set_option("dsperate_timing", &timing);
        }
        if let Some(skip) = crate::ds_tune::frameskip() {
            core.set_option("dsperate_frameskip", &skip);
        }
        // slotPlus 3.4: DSperate 4.6's wrapper lays its threads out itself, on slot's DS_PIN;
        // `pin = off` frees them there too. Older wrappers have no such option.
        let threads = match crate::ds_tune::pinned() {
            true => "layout",
            false => "free",
        };
        core.set_option("dsperate_threads", threads);
    }
    if which == Core::Cygne {
        // Slot does all the button mapping, so the core must always read the
        // landscape map whatever way up it draws the picture.
        core.set_option("wswan_rotate_keymap", "disabled");
    }
    if which == Core::Lynx {
        // The core turns the picture itself to the way the cart was made to be
        // held, and asks Slot to draw it that way; it also turns the D-pad to
        // match. The session sets each game's own turn when it starts, from
        // the rotation chosen for it. SELECT is left unused so nothing else
        // can fight it.
        core.set_option("lynx_rot_screen", "auto");
    }
    if which == Core::Gearsystem {
        // No BIOS: Game Gear games boot straight in, and Gearsystem never
        // looks for bios.gg.
        core.set_option("gearsystem_bios_gg", "Disabled");
        core.set_option("gearsystem_bios_sms", "Disabled");
        // The bare 160x144 Game Gear screen at square pixels, the same picture
        // a Game Boy draws, so it lands at 3x like one.
        core.set_option("gearsystem_overscan", "Disabled");
        core.set_option("gearsystem_aspect_ratio", "1:1 PAR");
        // One game on one screen: Slot does not drive the core's two-console
        // link mode.
        core.set_option("gearsystem_link_enable", "Disabled");
    }
    if which == Core::Fceumm {
        // slotPlus (GKD): the picture a TV showed: the top and bottom eight lines cut, as
        // FCEUmm's own defaults have it (slot answers only the options it sets, so without
        // these the core drew all 240 lines, with the scrolling's leftovers along the top
        // that a TV hid). 256x224, as an SNES game's. The sides stay whole.
        core.set_option("fceumm_overscan_v_top", "8");
        core.set_option("fceumm_overscan_v_bottom", "8");
        core.set_option("fceumm_overscan_h_left", "0");
        core.set_option("fceumm_overscan_h_right", "0");
    }
    if which == Core::PicoDrive {
        // slotPlus (GKD): slot answers only the options it sets, so the ones that matter are
        // set here. A six-button pad (PicoDrive's own default is three, which leaves X, Y, Z and
        // Mode dead in the games that use them); its accurate renderer; its recompiler for the
        // 32X's SH-2s; 44.1 kHz sound; region, Master System type and mapper found per game.
        core.set_option("picodrive_input1", "6 button pad");
        core.set_option("picodrive_input2", "None");
        core.set_option("picodrive_renderer", "accurate");
        core.set_option("picodrive_drc", "enabled");
        core.set_option("picodrive_sound_rate", "44100");
        core.set_option("picodrive_region", "Auto");
        core.set_option("picodrive_smstype", "Auto");
        core.set_option("picodrive_smsmapper", "Auto");
        core.set_option("picodrive_ramcart", "disabled");
        core.set_option("picodrive_frameskip", "disabled");
    }
    // slotPlus (GKD): arqSNES as slot uses it: its Fast mode (its own default, with its line
    // renderer on a thread of its own; built without its GPU renderer, so it draws on the CPU), every
    // frame drawn, the console's own picture (no HD Mode 7, widescreen or TV filter: slot's
    // shaders do that), and the right stick and left stick left to slot's own controls.
    if which == Core::ArqSnes {
        core.set_option("arq_snes_mode", "Fast");
        core.set_option("arq_snes_threads", "All");
        core.set_option("arq_snes_frame_skip", "Off");
        core.set_option("arq_snes_hd_mode7", "Off");
        core.set_option("arq_snes_widescreen", "Off");
        core.set_option("arq_snes_filter", "Off");
        core.set_option("arq_snes_overscan", "Hidden");
        core.set_option("arq_snes_turbo_buttons", "Off");
        core.set_option("arq_snes_turbo_stick", "Off");
        core.set_option("arq_snes_left_stick_dpad", "Off");
    }
    if which == Core::ArqN64 {
        // slotPlus (GKD): the exact software renderer arqN64 recommends for handhelds, whose
        // frames slot shows as every core's (slot offers no GPU context), at its default Fast
        // accuracy. R2 held makes the face buttons the C buttons. No frame skip, so the Pace
        // line tells how fast it really runs.
        // Drawing on up to three more cores (Auto), the RSP on the emulator's thread: as in
        // the first device test, which ran well; a threaded RSP with two renderers was tried
        // and taken back with N64 achievements (2026-12-15).
        core.set_option("arq_n64_renderer", "cpu");
        core.set_option("arq_n64_accuracy", "hle");
        core.set_option("arq_n64_rsp_thread", "disabled");
        core.set_option("arq_n64_rdp_threads", "auto");
        core.set_option("arq_n64_frameskip", "disabled");
        // slotPlus 4.0: slot has the C buttons on R2 and the face buttons itself, so they can
        // be set (`Pad::mask`).
        core.set_option("arq_n64_face_c", "disabled");
        // No Control Swap, and no Start + D-pad hotkeys for it: held, START would hold the d-pad
        // back and reach the game only as a short press.
        core.set_option("arq_n64_control_swap", "disabled");
        core.set_option("arq_n64_swap_hotkeys", "disabled");
        core.set_option("arq_n64_expansion", "auto");
    }
    if which == Core::Ngp {
        // Games that speak both languages run in English.
        core.set_option("ngp_language", "english");
    }
    if which == Core::Pce {
        // The TurboExpress pad: two buttons, I and II, with Select and Run.
        // A six-button pad confuses games made for two.
        core.set_option("pce_fast_default_joypad_type_p1", "2 Buttons");
    }
    if which == Core::Pokemini {
        // Slot scales and filters the 96x64 picture itself, at 60 frames a
        // second like the panel: PokeMini drops one frame in six of its 72.
        // The grey shades come from its LCD's ghosting, so it stays analog.
        core.set_option("pokemini_video_scale", "1x");
        core.set_option("pokemini_lcdfilter", "none");
        core.set_option("pokemini_60hz_mode", "enabled");
        core.set_option("pokemini_lcdmode", "analog");
        // The handheld's motor does the shaking, so the picture stays still.
        core.set_option("pokemini_screen_shake_lv", "0");
        core.set_option("pokemini_rumble_lv", "10");
    }
    if which == Core::Fake08 {
        // Slot scales the 128x128 picture itself.
        core.set_option("fake08_video_scale", "1x");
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
        armgba_options(core, bios);
        // An original Game Boy game: Auto's Game Boy Color, or a Game Boy's screen.
        if let Some(colors) = palette {
            for (key, value) in armgba_palette(colors) {
                core.set_option(key, value);
            }
        }
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
        for (key, value) in armgba_link_options(serial) {
            core.set_option(key, value);
        }
    }
    if matches!(which, Core::PokedaisyGba | Core::PokedaisyGbc) {
        if let Some((key, value)) = colour_option(which, platform, colour) {
            core.set_option(key, value);
        }
    }
    if which == Core::Gpsp {
        core.set_option("gpsp_serial", serial);
        core.set_option("gpsp_rtc_time_source", "system");
        // slotPlus: gpSP's default became 32768 Hz (libretro/gpsp 8d268a6), and at that rate
        // its PSG envelope, sweep and length clock (`gbc_sound_tick_step`) still steps as if
        // it were 65536, so they run at half speed. Keep the rate gpSP was built around.
        core.set_option("gpsp_sound_rate", "65536");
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

    #[test]
    fn the_ds_gets_slots_nickname_cut_to_ten_and_the_zones_offset() {
        let tokyo = slot_store::Zone::parse("Asia/Tokyo").unwrap();
        let opts = ds_console_options("  Marigold Rosalind ", tokyo, 1_800_000_000);
        assert_eq!(
            opts,
            vec![
                ("dsperate_nickname", "Marigold R".to_string()),
                ("dsperate_utc_offset", "540".to_string()),
            ]
        );
    }

    #[test]
    fn with_no_nickname_the_ds_keeps_its_own_but_still_gets_the_time() {
        let london = slot_store::Zone::parse("Europe/London").unwrap();
        // 2026-07-01 12:00 UTC: British Summer Time.
        let opts = ds_console_options("   ", london, 1_782_907_200);
        assert_eq!(opts, vec![("dsperate_utc_offset", "60".to_string())]);
    }

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn a_lynx_game_known_to_be_played_on_its_side_is_turned_whatever_its_dump() {
        let root = tempfile::tempdir().unwrap();
        for stem in [
            "Klax (World)",
            "Klax (USA, Europe)",
            "Klax",
            "Gauntlet - The Third Encounter (World)",
            "KLAX (World) [!]",
        ] {
            assert_eq!(lynx_rotation(root.path(), stem), "270", "{stem}");
        }
        for stem in ["Lexis (USA)", "NFL Football (USA, Europe)"] {
            assert_eq!(lynx_rotation(root.path(), stem), "90", "{stem}");
        }
    }

    #[test]
    fn other_lynx_games_are_left_to_the_core() {
        let root = tempfile::tempdir().unwrap();
        for stem in [
            "Double Dragon (USA, Europe)",
            "Klaxon (World)",
            "Super Klax (World)",
            "Gauntlet (World)",
        ] {
            assert_eq!(lynx_rotation(root.path(), stem), "auto", "{stem}");
        }
    }

    #[test]
    fn select_flips_the_layout_unless_the_core_was_given_it_to_turn_the_picture() {
        for turn in ["auto", "0", "90", "180", "270"] {
            assert!(lynx_select_toggles(turn), "{turn}");
        }
        assert!(!lynx_select_toggles("manual"));
    }

    #[test]
    fn a_game_named_in_the_rotation_file_gets_what_the_file_says() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("Config")).unwrap();
        std::fs::write(
            root.path().join(LYNX_ROTATION_FILE),
            "Klax (World) = auto\nDouble Dragon (USA, Europe) = 90\nLexis (USA) = Manual\nRaiden = sideways\n",
        )
        .unwrap();
        assert_eq!(lynx_rotation(root.path(), "Klax (World)"), "auto");
        assert_eq!(
            lynx_rotation(root.path(), "Double Dragon (USA, Europe)"),
            "90"
        );
        assert_eq!(lynx_rotation(root.path(), "Lexis (USA)"), "manual");
        assert_eq!(lynx_rotation(root.path(), "Raiden"), "auto");
    }

    #[test]
    fn beetle_neopop_and_fake08_write_their_own_saves_in_folders_of_their_own() {
        for which in Core::ALL {
            let own = matches!(which, Core::Ngp | Core::Fake08);
            assert_eq!(writes_own_saves(which), own, "{which:?}");
        }
        let root = Path::new("/sd");
        assert_eq!(save_dir_for(root, Core::Ngp), Path::new("/sd/Saves/NGP"));
        assert_eq!(
            save_dir_for(root, Core::Fake08),
            Path::new("/sd/Saves/PICO8")
        );
        assert_eq!(save_dir_for(root, Core::Mgba), Path::new("/sd/Saves"));
        assert_eq!(save_dir_for(root, Core::Gearsystem), Path::new("/sd/Saves"));
    }

    #[test]
    fn beetle_lynx_and_gearsystem_have_no_frameskip_option() {
        assert!(has_frameskip(Core::Mgba));
        assert!(has_frameskip(Core::Gpsp));
        assert!(has_frameskip(Core::Cygne));
        assert!(!has_frameskip(Core::Lynx));
        assert!(!has_frameskip(Core::Gearsystem));
        assert!(!has_frameskip(Core::Ngp));
        assert!(
            has_frameskip(Core::Dsperate),
            "our wrapper patch gives it one"
        );
        assert_eq!(option_prefix(Core::Dsperate), "dsperate");
    }

    #[test]
    fn slotplus_s_other_cores_have_no_frame_blending() {
        for which in [Core::Cygne, Core::Lynx] {
            assert_eq!(blending_off(which), None, "{which:?}");
        }
    }

    #[test]
    fn each_core_prefixes_its_option_keys_the_way_its_source_does() {
        assert_eq!(option_prefix(Core::Mgba), "mgba");
        assert_eq!(option_prefix(Core::Gpsp), "gpsp");
        // beetle-wswan names every key wswan_*, not cygne_*, and a key it does
        // not know is dropped without a word.
        assert_eq!(option_prefix(Core::Cygne), "wswan");
        assert_eq!(option_prefix(Core::Lynx), "lynx");
        assert_eq!(option_prefix(Core::Gearsystem), "gearsystem");
        // beetle-ngp names its one option ngp_language.
        assert_eq!(option_prefix(Core::Ngp), "ngp");
        // beetle-pce-fast's keys start pce_fast_, not the core's own name.
        assert_eq!(option_prefix(Core::Pce), "pce_fast");
        assert!(has_frameskip(Core::Pce));
    }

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
    fn pokedaisys_gba_core_takes_armgbas_colour_correction() {
        assert_eq!(
            colour_option(Core::PokedaisyGba, Platform::PdGba, true),
            Some(("armgba_color_correction", "enabled"))
        );
        assert_eq!(
            colour_option(Core::PokedaisyGba, Platform::PdGba, false),
            Some(("armgba_color_correction", "disabled"))
        );
    }

    /// slotPlus 3.3: PokeDaisy's Game Boy core takes the option slotPlus's patch gives it, for
    /// Game Boy and Game Boy Color games alike.
    #[test]
    fn pokedaisys_game_boy_core_takes_its_patchs_colour_correction() {
        for platform in [Platform::PdGb, Platform::PdGbc] {
            assert_eq!(
                colour_option(Core::PokedaisyGbc, platform, true),
                Some(("pokedaisy_gb_color_correction", "enabled"))
            );
            assert_eq!(
                colour_option(Core::PokedaisyGbc, platform, false),
                Some(("pokedaisy_gb_color_correction", "disabled"))
            );
        }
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
    fn candidates_search_the_named_cores_own_filename_only() {
        let _g = lock();
        std::env::remove_var(CORE_ENV);

        let root = Path::new("/root");
        let mgba = candidates(root, Core::Mgba);
        let gpsp = candidates(root, Core::Gpsp);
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
            candidates(root, Core::Gpsp)[0],
            root.join("System").join(dylib_name(Core::Gpsp)),
        );
    }

    #[test]
    fn the_env_override_ignores_which_core_was_asked_for() {
        let _g = lock();
        std::env::set_var(CORE_ENV, "/dev/null/named-core");
        let root = Path::new("/root");
        let mgba = candidates(root, Core::Mgba);
        let gpsp = candidates(root, Core::Gpsp);
        std::env::remove_var(CORE_ENV);
        assert_eq!(mgba, vec![PathBuf::from("/dev/null/named-core")]);
        assert_eq!(
            mgba, gpsp,
            "the override stopped winning for one of the cores"
        );
    }
}
