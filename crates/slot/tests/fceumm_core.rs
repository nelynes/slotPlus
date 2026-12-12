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

/// slotPlus (GKD): RetroAchievements reads an NES game's memory at the CPU's own addresses
/// (rcheevos' NES map): RAM at 0x0000, the cart's work RAM at 0x6000. (FCEUmm maps no ROM
/// pages for this little cart; sets read RAM.)
#[test]
fn an_nes_games_memory_is_read_at_the_cpus_addresses() {
    let _g = common::core_lock();
    let d = tempfile::tempdir().unwrap();
    let Some(mut core) = opened(d.path()) else {
        return;
    };
    // LDA #$42; STA $10; LDA #$99; STA $6000; JMP (here). A battery cart, so it has work RAM.
    let mut rom = vec![0u8; 16 + 0x4000 + 0x2000];
    rom[..8].copy_from_slice(b"NES\x1a\x01\x01\x02\x00");
    rom[16..28].copy_from_slice(&[
        0xa9, 0x42, 0x85, 0x10, 0xa9, 0x99, 0x8d, 0x00, 0x60, 0x4c, 0x09, 0x80,
    ]);
    for vector in [0x3ffa, 0x3ffc, 0x3ffe] {
        rom[16 + vector] = 0x00;
        rom[16 + vector + 1] = 0x80;
    }
    let path = d.path().join("Writes (USA).nes");
    std::fs::write(&path, rom).unwrap();
    core.load(&path).expect("fceumm refused the cart");
    for _ in 0..5 {
        core.run_frame(ButtonMask::default());
    }
    let mut ram = vec![0u8; slot_retro::ACHIEVEMENT_RAM_SIZE];
    for console in [7, 81] {
        ram.fill(0);
        core.achievement_memory(console, &mut ram);
        assert_eq!(ram[0x10], 0x42, "console {console}: RAM");
        assert_eq!(ram[0x6000], 0x99, "console {console}: work RAM");
    }
}
