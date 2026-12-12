mod common;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};
use slot_store::{Core, Platform};

fn fceumm() -> Option<std::path::PathBuf> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::Fceumm));
    if path.exists() {
        Some(path)
    } else {
        eprintln!("no fceumm dylib on this host, skipping");
        None
    }
}

/// An NROM cart that does nothing but spin: a 16-byte iNES header, 16 KB of program with
/// `jmp $8000` at its start and all three vectors pointing there, and 8 KB of blank tiles.
fn spinning_rom(dir: &std::path::Path) -> std::path::PathBuf {
    let mut rom = vec![0u8; 16 + 0x4000 + 0x2000];
    rom[..8].copy_from_slice(b"NES\x1a\x01\x01\x00\x00");
    rom[16..19].copy_from_slice(&[0x4c, 0x00, 0x80]);
    for vector in [0x3ffa, 0x3ffc, 0x3ffe] {
        rom[16 + vector] = 0x00;
        rom[16 + vector + 1] = 0x80;
    }
    let path = dir.join("Spin (USA).nes");
    std::fs::write(&path, rom).unwrap();
    path
}

fn opened(dir: &std::path::Path) -> Option<LibretroCore> {
    let path = fceumm()?;
    let mut core = LibretroCore::open_with(&path, dir, dir).expect("open fceumm");
    slot::core::apply_core_options(
        &mut core,
        Core::Fceumm,
        Platform::Nes,
        "",
        false,
        false,
        None,
    );
    let (w, h) = Platform::Nes.source_size();
    core.set_video_size(w, h);
    Some(core)
}

#[test]
fn an_nes_cart_boots_and_its_picture_fits_the_buffer() {
    let _g = common::core_lock();
    let d = tempfile::tempdir().unwrap();
    let Some(mut core) = opened(d.path()) else {
        return;
    };
    core.load(&spinning_rom(d.path()))
        .expect("fceumm refused the cart");
    for _ in 0..30 {
        core.run_frame(ButtonMask::default());
    }
    let (w, h) = core.frame_size();
    assert_eq!(w, 256, "{w}x{h}");
    assert!((224..=240).contains(&h), "{w}x{h}");
    let (bw, bh) = Platform::Nes.source_size();
    assert!(w <= bw && h <= bh);
    let fps = core.av_info().fps;
    assert!((59.0..61.0).contains(&fps), "{fps} frames a second");
    assert!(!core.take_audio().is_empty(), "no sound came out");
}

#[test]
fn an_nes_game_saves_and_restores_a_state() {
    let _g = common::core_lock();
    let d = tempfile::tempdir().unwrap();
    let Some(mut core) = opened(d.path()) else {
        return;
    };
    core.load(&spinning_rom(d.path()))
        .expect("fceumm refused the cart");
    for _ in 0..10 {
        core.run_frame(ButtonMask::default());
    }
    let state = core.serialize().expect("no state");
    assert!(!state.is_empty());
    core.unserialize(&state).expect("the state did not load");
}
