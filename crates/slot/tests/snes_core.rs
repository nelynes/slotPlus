//! slotPlus (GKD): the SNES cores, snes9x, snes9x2010 and arqSNES, in slot's own loader.

mod common;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};
use slot_store::{Core, Platform};

fn dylib(core: Core) -> Option<std::path::PathBuf> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(core));
    if path.exists() {
        Some(path)
    } else {
        eprintln!("no {} dylib on this host, skipping", core.as_str());
        None
    }
}

/// A LoROM cart that does nothing but spin: 32 KB, `jmp $8000` at its start, a header
/// at 0x7fc0 (title, LoROM, no RAM, a checksum and its complement that agree), and every
/// vector pointing at the loop.
fn spinning_rom(dir: &std::path::Path) -> std::path::PathBuf {
    let mut rom = vec![0u8; 0x8000];
    rom[..3].copy_from_slice(&[0x4c, 0x00, 0x80]);
    let header = 0x7fc0;
    rom[header..header + 21].copy_from_slice(b"SLOTPLUS SPIN        ");
    rom[header + 0x15] = 0x20; // LoROM, slow
    rom[header + 0x16] = 0x00; // ROM only
    rom[header + 0x17] = 0x08; // 256 KB, as the header counts
    rom[header + 0x19] = 0x01; // North America
    for v in (0x7fe4..0x8000).step_by(2) {
        rom[v] = 0x00;
        rom[v + 1] = 0x80;
    }
    // The checksum over the whole cart, with its complement in place of 0xffff 0x0000.
    rom[header + 0x1c..header + 0x20].copy_from_slice(&[0xff, 0xff, 0x00, 0x00]);
    let sum: u32 = rom.iter().map(|&b| b as u32).sum::<u32>() * 8; // mirrored to 256 KB
    let sum = (sum & 0xffff) as u16;
    rom[header + 0x1c..header + 0x1e].copy_from_slice(&(!sum).to_le_bytes());
    rom[header + 0x1e..header + 0x20].copy_from_slice(&sum.to_le_bytes());
    let path = dir.join("Spin (USA).sfc");
    std::fs::write(&path, rom).unwrap();
    path
}

fn opened(core: Core, dir: &std::path::Path) -> Option<LibretroCore> {
    let path = dylib(core)?;
    let mut opened = LibretroCore::open_with(&path, dir, dir).expect("open the core");
    slot::core::apply_core_options(&mut opened, core, Platform::Snes, "", false, false, None);
    let (w, h) = Platform::Snes.source_size();
    opened.set_video_size(w, h);
    Some(opened)
}

#[test]
fn an_snes_cart_boots_on_both_cores_and_its_picture_fits_the_buffer() {
    let _g = common::core_lock();
    for core in [Core::Snes9x, Core::Snes9x2010, Core::ArqSnes] {
        let d = tempfile::tempdir().unwrap();
        let Some(mut opened) = opened(core, d.path()) else {
            continue;
        };
        opened
            .load(&spinning_rom(d.path()))
            .unwrap_or_else(|e| panic!("{core:?} refused the cart: {e:?}"));
        for _ in 0..30 {
            opened.run_frame(ButtonMask::default());
        }
        let (w, h) = opened.frame_size();
        assert_eq!(w, 256, "{core:?} {w}x{h}");
        assert!((224..=239).contains(&h), "{core:?} {w}x{h}");
        let (bw, bh) = Platform::Snes.source_size();
        assert!(w <= bw && h <= bh);
        let fps = opened.av_info().fps;
        assert!(
            (59.0..61.0).contains(&fps),
            "{core:?} {fps} frames a second"
        );
        assert!(
            !opened.take_audio().is_empty(),
            "{core:?}: no sound came out"
        );
        let state = opened.serialize().expect("no state");
        opened.unserialize(&state).expect("the state did not load");
    }
}

/// The SNES pad's X and Y reach the game as themselves, not as turbo A and B.
#[test]
fn an_snes_core_takes_x_and_y_as_its_own() {
    let _g = common::core_lock();
    for core in [Core::Snes9x, Core::Snes9x2010, Core::ArqSnes] {
        let Some(path) = dylib(core) else {
            continue;
        };
        let d = tempfile::tempdir().unwrap();
        let opened = slot::core::open_core_for_palette(
            d.path(),
            core,
            Platform::Snes,
            "",
            false,
            None,
            &[path],
        );
        assert!(opened.takes_xy(), "{core:?}");
    }
}

/// Achievements read the SNES's 128 KB of work RAM from address 0, as RetroAchievements
/// numbers it (console 3), on both cores.
#[test]
fn an_snes_cores_work_ram_is_where_achievements_look() {
    let _g = common::core_lock();
    for core in [Core::Snes9x, Core::Snes9x2010, Core::ArqSnes] {
        let d = tempfile::tempdir().unwrap();
        let Some(mut opened) = opened(core, d.path()) else {
            continue;
        };
        opened.load(&spinning_rom(d.path())).unwrap();
        opened.run_frame(ButtonMask::default());
        let mut ram = vec![0u8; slot_retro::ACHIEVEMENT_RAM_SIZE];
        let valid = opened.achievement_memory(3, &mut ram);
        let spans: Vec<_> = valid.regions().iter().map(|r| (r.start, r.len)).collect();
        assert_eq!(spans.first(), Some(&(0, 0x20000)), "{core:?}: {spans:?}");
    }
}

/// slotPlus (GKD): a cart with a DSP chip and no firmware in the BIOS folder: arqSNES refuses
/// it and names the file, which is what slot's prompt reads; Snes9x plays it without.
#[test]
fn arqsnes_names_the_firmware_a_dsp_cart_wants() {
    let _g = common::core_lock();
    let d = tempfile::tempdir().unwrap();
    let plain = spinning_rom(d.path());
    let mut rom = std::fs::read(&plain).unwrap();
    rom[0x7fc0 + 0x16] = 0x03; // ROM and a DSP
    let path = d.path().join("Kart (USA).sfc");
    std::fs::write(&path, rom).unwrap();
    if let Some(mut arq) = opened(Core::ArqSnes, d.path()) {
        let why = arq
            .load(&path)
            .expect_err("no firmware, no game")
            .to_string();
        assert_eq!(
            slot::app::missing_firmware(&why).as_deref(),
            Some("dsp1b.rom"),
            "{why}"
        );
    }
    if let Some(mut snes9x) = opened(Core::Snes9x, d.path()) {
        snes9x.load(&path).expect("Snes9x needs no firmware");
    }
}
