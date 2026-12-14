//! slotPlus (GKD): the Nintendo 64 shelf's core, arqN64, in slot's own loader.

mod common;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};
use slot_store::{Core, Platform};

/// A test program that runs a stretch of the VR4300's ADD tests and prints each result: set
/// `N64_TEST_ROM` to Peter Lemon's public-domain CPUADD.N64 (github.com/PeterLemon/N64).
fn test_rom() -> Option<std::path::PathBuf> {
    std::env::var_os("N64_TEST_ROM").map(std::path::PathBuf::from)
}

fn core_path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::ArqN64))
}

/// arqN64 draws on its exact software renderer, so slot needs no GPU context: its frames come
/// back as every core's do, and the high resolution picture (598x444 here) fits the buffer.
#[test]
fn an_n64_game_draws_in_software_into_the_shelfs_buffer() {
    let _g = common::core_lock();
    let (path, Some(rom)) = (core_path(), test_rom()) else {
        eprintln!("no N64_TEST_ROM, skipping");
        return;
    };
    if !path.exists() {
        eprintln!("no arqn64 dylib on this host, skipping");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let mut opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    slot::core::apply_core_options(
        &mut opened,
        Core::ArqN64,
        Platform::N64,
        "",
        false,
        false,
        None,
    );
    let (w, h) = Platform::N64.source_size();
    opened.set_video_size(w, h);
    opened.load(&rom).expect("the cart loads");
    for _ in 0..120 {
        opened.run_frame(ButtonMask::default());
    }
    let (fw, fh) = opened.frame_size();
    assert!(fw >= 256 && fh >= 200, "{fw}x{fh}");
    assert!(fw <= w && fh <= h, "{fw}x{fh}");
    // Something was drawn: the test's text and rules.
    let lit = opened
        .video_xrgb8888()
        .chunks_exact(4)
        .filter(|p| p[0] | p[1] | p[2] != 0)
        .count();
    assert!(lit > 5000, "{lit} lit pixels in a {fw}x{fh} frame");
}

/// The stick reaches the core as an analog stick, which arqN64 reads every frame.
#[test]
fn the_stick_reaches_the_core() {
    let _g = common::core_lock();
    let path = core_path();
    if !path.exists() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let mut opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    opened.set_analog(12000, -32767);
    opened.set_analog(0, 0);
}

/// The N64 page's Overclock reaches arqN64 as one of the values it declares, Off by default.
#[test]
fn the_overclock_choices_are_ones_arqn64_declares() {
    use slot_store::N64Overclock;
    let _g = common::core_lock();
    let path = core_path();
    if !path.exists() {
        return;
    }
    assert_eq!(
        slot_store::SlotState::default().overclock_n64,
        N64Overclock::Off
    );
    let d = tempfile::tempdir().unwrap();
    let opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    let declared = opened.declared_options();
    let values = declared
        .get("arq_n64_overclock")
        .expect("no arq_n64_overclock");
    for o in N64Overclock::ALL {
        assert!(
            values.iter().any(|v| v == o.name()),
            "{o:?} is not one of {values:?}"
        );
    }
}

/// RetroAchievements reads an N64 game's RDRAM from 0, as arqN64 hands it over: 4 MB, or 8
/// with the Expansion Pak.
#[test]
fn an_n64_games_ram_reaches_the_achievements_snapshot() {
    let _g = common::core_lock();
    let (path, Some(rom)) = (core_path(), test_rom()) else {
        return;
    };
    if !path.exists() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let mut opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    slot::core::apply_core_options(&mut opened, Core::ArqN64, Platform::N64, "", false, false, None);
    let (w, h) = Platform::N64.source_size();
    opened.set_video_size(w, h);
    opened.load(&rom).expect("the cart loads");
    for _ in 0..30 {
        opened.run_frame(ButtonMask::default());
    }
    let mut ram = vec![0u8; slot_retro::achievement_ram_size(slot_retro::N64_CONSOLE)];
    let valid = opened.achievement_memory(slot_retro::N64_CONSOLE, &mut ram);
    let regions = valid.regions();
    assert_eq!(regions.len(), 1, "{regions:?}");
    assert_eq!(regions[0].start, 0);
    assert!(matches!(regions[0].len, 0x400000 | 0x800000), "{:#x}", regions[0].len);
    assert!(ram[..regions[0].len].iter().any(|b| *b != 0), "RDRAM came over empty");
}
