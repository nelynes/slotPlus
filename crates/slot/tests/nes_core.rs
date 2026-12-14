//! slotPlus (GKD): the NES shelf's core, FCEUmm, in slot's own loader.

mod common;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};
use slot_store::{Core, Platform};

/// An NROM cart that does nothing but spin: 16 KB of program at 0xc000 (`jmp $c000`, every
/// vector pointing there) and 8 KB of blank pictures.
fn spinning_rom(dir: &std::path::Path) -> std::path::PathBuf {
    let mut rom = b"NES\x1a\x01\x01".to_vec();
    rom.resize(16, 0);
    let mut prg = vec![0u8; 0x4000];
    prg[..3].copy_from_slice(&[0x4c, 0x00, 0xc0]);
    for v in [0x3ffa, 0x3ffc, 0x3ffe] {
        prg[v] = 0x00;
        prg[v + 1] = 0xc0;
    }
    rom.extend_from_slice(&prg);
    rom.extend_from_slice(&[0u8; 0x2000]);
    let path = dir.join("Spin (USA).nes");
    std::fs::write(&path, rom).unwrap();
    path
}

/// A TV's picture: FCEUmm cuts the top and bottom eight lines, so a game's leftovers along
/// its top (Zelda II's scrolling, for one) stay out of sight.
#[test]
fn an_nes_game_shows_a_tvs_256_by_224_picture() {
    let _g = common::core_lock();
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::Fceumm));
    if !path.exists() {
        eprintln!("no fceumm dylib on this host, skipping");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let mut opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    slot::core::apply_core_options(&mut opened, Core::Fceumm, Platform::Nes, "", false, false, None);
    let (w, h) = Platform::Nes.source_size();
    opened.set_video_size(w, h);
    opened.load(&spinning_rom(d.path())).expect("the cart loads");
    for _ in 0..10 {
        opened.run_frame(ButtonMask::default());
    }
    assert_eq!(opened.frame_size(), (256, 224));
}
