//! slotPlus (GKD): the Master System, Genesis and 32X shelves' core, PicoDrive, in slot's own
//! loader, and Gearsystem for the Master System. The programs are written here: each turns its
//! console's display on and paints the backdrop white, so a frame of the right size comes back
//! lit.

mod common;

use slot_retro::{ButtonMask, LibretroCore, RetroCore};
use slot_store::{Core, Platform};

fn core_path(core: Core) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(core))
}

/// A Genesis cart: the 68000's vectors, the "SEGA" header, then code that puts the VDP in its
/// 320-wide mode with the display on, makes colour 0 white and the backdrop colour 0, and waits.
fn genesis_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 0x20000];
    rom[0..4].copy_from_slice(&0x00FF_FE00u32.to_be_bytes()); // stack
    rom[4..8].copy_from_slice(&0x0000_0200u32.to_be_bytes()); // reset
    rom[0x100..0x110].copy_from_slice(b"SEGA MEGA DRIVE ");
    rom[0x1F0..0x1F3].copy_from_slice(b"JUE");
    let code: &[u16] = &[
        0x46FC, 0x2700, // move.w #$2700,sr
        0x41F9, 0x00C0, 0x0004, // lea $C00004,a0 (VDP control)
        0x43F9, 0x00C0, 0x0000, // lea $C00000,a1 (VDP data)
        0x30BC, 0x8004, // reg 0
        0x30BC, 0x8144, // reg 1: display on, mode 5
        0x30BC, 0x8C81, // reg 12: 320 wide
        0x30BC, 0x8700, // reg 7: backdrop is colour 0
        0x20BC, 0xC000, 0x0000, // CRAM write at 0
        0x32BC, 0x0EEE, // white
        0x60FE, // bra.s *
    ];
    for (i, w) in code.iter().enumerate() {
        rom[0x200 + i * 2..0x202 + i * 2].copy_from_slice(&w.to_be_bytes());
    }
    rom
}

/// A Master System cart: Z80 code that puts the VDP in mode 4, turns the display on, makes background colour 0 (what
/// the blank tiles that cover the screen are drawn in) white, and waits. 32 KB with the "TMR SEGA" header.
fn master_system_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 0x8000];
    let code: &[u8] = &[
        0xF3, // di
        0x3E, 0x04, 0xD3, 0xBF, 0x3E, 0x80, 0xD3, 0xBF, // reg 0 = mode 4, the Master System's
        0x3E, 0x40, 0xD3, 0xBF, 0x3E, 0x81, 0xD3, 0xBF, // reg 1 = display on
        0x3E, 0x00, 0xD3, 0xBF, 0x3E, 0x87, 0xD3, 0xBF, // reg 7 = backdrop colour 0
        0x3E, 0x00, 0xD3, 0xBF, 0x3E, 0xC0, 0xD3,
        0xBF, // CRAM write at 0 (the blank tiles' colour)
        0x3E, 0x3F, 0xD3, 0xBE, // white
        0x18, 0xFE, // jr $
    ];
    rom[..code.len()].copy_from_slice(code);
    rom[0x7FF0..0x7FF8].copy_from_slice(b"TMR SEGA");
    rom
}

/// Opens `core` for `platform` as slot does, runs a second of `rom`, and returns the frame's
/// size and how many of its pixels are lit; None when the core isn't built on this host.
fn run(core: Core, platform: Platform, name: &str, rom: &[u8]) -> Option<((u32, u32), usize)> {
    let (_d, opened) = played(core, platform, name, rom)?;
    let (w, h) = platform.source_size();
    let (fw, fh) = opened.frame_size();
    assert!(fw <= w && fh <= h, "{fw}x{fh} past the {w}x{h} buffer");
    let lit = opened
        .video_xrgb8888()
        .chunks_exact(4)
        .filter(|p| p[0] > 0x80 && p[1] > 0x80 && p[2] > 0x80)
        .count();
    Some(((fw, fh), lit))
}

/// Opens `core` for `platform` as slot does and runs a second of `rom`; None when the core
/// isn't built on this host. The folder the cart is in comes back with it.
fn played(
    core: Core,
    platform: Platform,
    name: &str,
    rom: &[u8],
) -> Option<(tempfile::TempDir, LibretroCore)> {
    let path = core_path(core);
    if !path.exists() {
        eprintln!("no {} dylib on this host, skipping", core.as_str());
        return None;
    }
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join(name);
    std::fs::write(&file, rom).unwrap();
    let mut opened = LibretroCore::open_with(&path, d.path(), d.path()).expect("open the core");
    slot::core::apply_core_options(&mut opened, core, platform, "", false, false, None);
    let (w, h) = platform.source_size();
    opened.set_video_size(w, h);
    opened.load(&file).expect("the cart loads");
    for _ in 0..60 {
        opened.run_frame(ButtonMask::default());
    }
    Some((d, opened))
}

/// A Genesis cart whose 68000 runs `code` from 0x200 (after the vectors and header), then
/// waits.
fn genesis_running(code: &[u16]) -> Vec<u8> {
    let mut rom = vec![0u8; 0x20000];
    rom[0..4].copy_from_slice(&0x00FF_FE00u32.to_be_bytes());
    rom[4..8].copy_from_slice(&0x0000_0200u32.to_be_bytes());
    rom[0x100..0x110].copy_from_slice(b"SEGA MEGA DRIVE ");
    rom[0x1F0..0x1F3].copy_from_slice(b"JUE");
    let code: Vec<u16> = [&[0x46FCu16, 0x2700][..], code, &[0x60FE]].concat();
    for (i, w) in code.iter().enumerate() {
        rom[0x200 + i * 2..0x202 + i * 2].copy_from_slice(&w.to_be_bytes());
    }
    rom
}

/// The spans an achievements snapshot of `console` holds, and the snapshot.
fn snapshot(opened: &LibretroCore, console: u32) -> (Vec<(usize, usize)>, Vec<u8>) {
    let mut ram = vec![0u8; slot_retro::achievement_ram_size(console)];
    let valid = opened.achievement_memory(console, &mut ram);
    let spans = valid.regions().iter().map(|r| (r.start, r.len)).collect();
    (spans, ram)
}

/// Achievements read a Genesis game's 64 KB of 68000 RAM from 0 (console 1), in the byte
/// order the sets are written for: each 16-bit word as the host holds it.
#[test]
fn a_genesis_games_ram_is_where_achievements_look() {
    let _g = common::core_lock();
    // move.w #$1234,$FF0010
    let rom = genesis_running(&[0x33FC, 0x1234, 0x00FF, 0x0010]);
    let Some((_d, opened)) = played(Core::PicoDrive, Platform::Md, "Test.md", &rom) else {
        return;
    };
    let (spans, ram) = snapshot(&opened, 1);
    assert_eq!(spans.first(), Some(&(0, 0x10000)), "{spans:?}");
    assert_eq!(u16::from_ne_bytes([ram[0x10], ram[0x11]]), 0x1234);
}

/// A 32X game's: the 68000's RAM from 0 and the 32X's 256 KB of SDRAM from 0x10000 (console
/// 10), once the game has switched the 32X on.
#[test]
fn a_32x_games_ram_and_sdram_are_where_achievements_look() {
    let _g = common::core_lock();
    // move.w #1,$A15100 (the 32X on); move.w #$1234,$FF0010
    let rom = genesis_running(&[
        0x33FC, 0x0001, 0x00A1, 0x5100, 0x33FC, 0x1234, 0x00FF, 0x0010,
    ]);
    let Some((_d, opened)) = played(Core::PicoDrive, Platform::Sega32x, "Test.32x", &rom) else {
        return;
    };
    let (spans, ram) = snapshot(&opened, slot_retro::X32_CONSOLE);
    assert_eq!(&spans[..2], [(0, 0x10000), (0x10000, 0x40000)], "{spans:?}");
    assert_eq!(u16::from_ne_bytes([ram[0x10], ram[0x11]]), 0x1234);
}

/// A Master System game's 8 KB of RAM from 0 (console 11), on both its cores.
#[test]
fn a_master_system_games_ram_is_where_achievements_look() {
    let _g = common::core_lock();
    let mut rom = vec![0u8; 0x8000];
    // di; ld a,$5A; ld ($C010),a; jr $
    let code = [0xF3, 0x3E, 0x5A, 0x32, 0x10, 0xC0, 0x18, 0xFE];
    rom[..code.len()].copy_from_slice(&code);
    rom[0x7FF0..0x7FF8].copy_from_slice(b"TMR SEGA");
    for core in [Core::PicoDrive, Core::Gearsystem] {
        let Some((_d, opened)) = played(core, Platform::Sms, "Test.sms", &rom) else {
            continue;
        };
        let (spans, ram) = snapshot(&opened, 11);
        assert_eq!(spans.first(), Some(&(0, 0x2000)), "{core:?}: {spans:?}");
        assert_eq!(ram[0x10], 0x5A, "{core:?}");
    }
}

#[test]
fn a_genesis_game_draws_320_wide_on_picodrive() {
    let _g = common::core_lock();
    let Some(((w, h), lit)) = run(Core::PicoDrive, Platform::Md, "Test.md", &genesis_rom()) else {
        return;
    };
    assert_eq!(w, 320, "{w}x{h}");
    assert!((224..=240).contains(&h), "{w}x{h}");
    assert!(lit > 320 * 200, "{lit} white pixels in {w}x{h}");
}

#[test]
fn a_master_system_game_draws_on_picodrive_and_gearsystem() {
    let _g = common::core_lock();
    for core in [Core::PicoDrive, Core::Gearsystem] {
        let Some(((w, h), lit)) = run(core, Platform::Sms, "Test.sms", &master_system_rom()) else {
            continue;
        };
        assert!(
            (248..=256).contains(&w) && (192..=240).contains(&h),
            "{core:?}: {w}x{h}"
        );
        assert!(lit > 240 * 180, "{core:?}: {lit} white pixels in {w}x{h}");
    }
}

/// The Master System offers both cores, PicoDrive first (as plorpOS has it); the Genesis and
/// 32X have PicoDrive alone, and the Game Gear keeps Gearsystem alone.
#[test]
fn the_master_system_offers_picodrive_and_gearsystem() {
    assert_eq!(
        Core::pair(Platform::Sms),
        [Core::PicoDrive, Core::Gearsystem]
    );
    assert_eq!(
        Core::choices(Platform::Sms),
        [Core::Gearsystem, Core::PicoDrive]
    );
    assert_eq!(Core::default_for(Platform::Sms), Core::PicoDrive);
    for p in [Platform::Md, Platform::Sega32x] {
        assert_eq!(Core::choices(p), [Core::PicoDrive]);
    }
    assert_eq!(Core::choices(Platform::Gg), [Core::Gearsystem]);
}
