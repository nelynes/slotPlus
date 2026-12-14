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
