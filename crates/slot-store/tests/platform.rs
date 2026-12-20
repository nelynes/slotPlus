use slot_store::Platform;

#[cfg(not(feature = "nds"))]
#[test]
fn every_platform_has_a_directory() {
    let names: Vec<&str> = Platform::ALL.iter().map(|p| p.dir_name()).collect();
    assert_eq!(
        names,
        vec![
            "GBA",
            "GBAV",
            "GBC",
            "GB",
            "WS",
            "Lynx",
            "GG",
            "NGP",
            "TG16",
            "NES",
            "SNES",
            "N64",
            "SMS",
            "Genesis",
            "32X",
            "NDS",
            "PokeMini",
            "PokeDaisy",
            "PokeDaisy",
            "PokeDaisy",
            "PokeDaisy",
            "PICO8"
        ]
    );
}

#[cfg(not(feature = "nds"))]
#[test]
fn every_platform_is_a_shelf_of_its_own() {
    assert_eq!(
        Platform::ALL,
        [
            Platform::Gba,
            Platform::Gbav,
            Platform::Gbc,
            Platform::Gb,
            Platform::Ws,
            Platform::Lynx,
            Platform::Gg,
            Platform::Ngp,
            Platform::Tg16,
            Platform::Nes,
            Platform::Snes,
            Platform::N64,
            Platform::Sms,
            Platform::Md,
            Platform::Sega32x,
            Platform::Nds,
            Platform::Pm,
            Platform::PdGba,
            Platform::PdGb,
            Platform::PdGbc,
            Platform::PdNds,
            Platform::Pico8
        ]
    );
    for (i, p) in Platform::ALL.iter().enumerate() {
        assert!(
            !Platform::ALL[..i].contains(p),
            "{p:?} is named twice in the ring, so two shelves would hold one platform"
        );
    }
}

#[test]
fn each_platform_takes_only_its_own_extensions() {
    assert!(Platform::Gba.accepts(std::path::Path::new("Metroid Fusion.gba")));
    assert!(!Platform::Gba.accepts(std::path::Path::new("Tetris.gb")));
    assert!(Platform::Gb.accepts(std::path::Path::new("Tetris.gb")));
    assert!(Platform::Gb.accepts(std::path::Path::new("Tetris.gbc")));
    assert!(!Platform::Gb.accepts(std::path::Path::new("Metroid Fusion.gba")));
    assert!(Platform::Gba.accepts(std::path::Path::new("Shrek.GBA")));
    assert!(Platform::Lynx.accepts(std::path::Path::new("California Games.lnx")));
    assert!(Platform::Lynx.accepts(std::path::Path::new("Klax.LYX")));
    assert!(!Platform::Lynx.accepts(std::path::Path::new("Tetris.gb")));
    assert!(!Platform::Ws.accepts(std::path::Path::new("Klax.lnx")));
    assert!(Platform::Gg.accepts(std::path::Path::new("Sonic Chaos.gg")));
    assert!(Platform::Gg.accepts(std::path::Path::new("Shinobi.GG")));
    assert!(!Platform::Gg.accepts(std::path::Path::new("Tetris.gb")));
    assert!(!Platform::Gg.accepts(std::path::Path::new("Alex Kidd.sms")));
    assert!(!Platform::Gb.accepts(std::path::Path::new("Sonic Chaos.gg")));
    assert!(Platform::Gbav.accepts(std::path::Path::new("Shrek.gba")));
    assert!(!Platform::Gbav.accepts(std::path::Path::new("Tetris.gb")));
}

#[test]
fn a_game_gear_picture_is_the_size_of_a_game_boy_one() {
    assert_eq!(Platform::Gg.picture(), (160, 144));
    assert_eq!(Platform::Gg.picture(), Platform::Gb.picture());
    assert_eq!(Platform::Gg.name(), "Game Gear");
    assert!(
        !Platform::Gg.turns(),
        "no Game Gear game is held on its side"
    );
}

#[test]
fn only_wonderswan_and_turbografx_get_a_bigger_video_buffer() {
    for p in [
        Platform::Gba,
        Platform::Gbav,
        Platform::Gb,
        Platform::Gbc,
        Platform::Lynx,
        Platform::Gg,
        Platform::Ngp,
    ] {
        assert_eq!(p.source_size(), (240, 160), "{p:?} must keep its buffer");
    }
    let (w, h) = Platform::Ws.source_size();
    let (pw, ph) = Platform::Ws.picture();
    assert!(
        w >= ph.max(pw) && h >= ph.max(pw),
        "a turned frame must fit"
    );
    assert_eq!((w * 2, h * 2), (720, 480), "the buffer is the canvas at 2x");
}

fn ws_rom(dir: &std::path::Path, name: &str, len: usize, flags: u8) -> std::path::PathBuf {
    let mut rom = vec![0u8; len];
    rom[len - 4] = flags;
    let path = dir.join(name);
    std::fs::write(&path, rom).unwrap();
    path
}

#[test]
fn the_rom_footer_says_whether_a_game_is_vertical() {
    let d = tempfile::tempdir().unwrap();
    let vertical = ws_rom(d.path(), "Tetris.wsc", 128 * 1024, 0x05);
    let horizontal = ws_rom(d.path(), "Klonoa.wsc", 128 * 1024, 0x04);
    assert!(slot_store::ws_vertical(&vertical));
    assert!(!slot_store::ws_vertical(&horizontal));
}

#[test]
fn a_rom_that_is_too_small_or_missing_is_not_vertical() {
    let d = tempfile::tempdir().unwrap();
    let tiny = ws_rom(d.path(), "Tiny.ws", 1024, 0x01);
    assert!(!slot_store::ws_vertical(&tiny));
    assert!(!slot_store::ws_vertical(&d.path().join("Missing.ws")));
}

#[test]
fn neogeo_pocket_and_pocket_color_games_share_one_shelf() {
    for name in [
        "Metal Slug.ngp",
        "SNK vs Capcom.ngc",
        "Sonic.NGPC",
        "Pac-Man.NGP",
    ] {
        assert!(Platform::Ngp.accepts(std::path::Path::new(name)), "{name}");
    }
    assert!(!Platform::Ngp.accepts(std::path::Path::new("Sonic Chaos.gg")));
    assert!(!Platform::Gg.accepts(std::path::Path::new("Metal Slug.ngp")));
    assert_eq!(Platform::Ngp.name(), "NeoGeo Pocket");
    assert_eq!(Platform::Ngp.dir_name(), "NGP");
}

#[test]
fn turbografx_hucards_take_pce_files_only() {
    assert!(Platform::Tg16.accepts(std::path::Path::new("Bonk's Adventure.pce")));
    assert!(Platform::Tg16.accepts(std::path::Path::new("R-Type.PCE")));
    // CD games are not HuCards, and there is no SuperGrafx support.
    for name in ["Ys.cue", "Ys.chd", "Ghouls.sgx"] {
        assert!(
            !Platform::Tg16.accepts(std::path::Path::new(name)),
            "{name}"
        );
    }
    assert_eq!(Platform::Tg16.name(), "TurboGrafx-16");
    assert_eq!(Platform::Tg16.dir_name(), "TG16");
    assert!(!Platform::Tg16.turns());
}

#[test]
fn a_turbografx_buffer_holds_a_512_wide_picture_and_lands_on_the_canvas_at_2x_down() {
    let (w, h) = Platform::Tg16.source_size();
    assert!(w >= 512, "room for the high resolution mode");
    assert_eq!((w, h * 2), (720, 480), "1x across, 2x down on the canvas");
    assert_eq!(Platform::Tg16.picture(), (256, 240));
    assert_eq!(Platform::Tg16.actual_window(), (360, 240), "2x both ways");
}

#[test]
fn a_neogeo_pocket_picture_fits_the_shared_buffer_at_3x() {
    assert_eq!(Platform::Ngp.picture(), (160, 152));
    assert_eq!(Platform::Ngp.source_size(), (240, 160));
    let (w, h) = Platform::Ngp.picture();
    assert!(w * 3 <= 720 && h * 3 <= 480, "160x152 at 3x is 480x456");
    assert!(!Platform::Ngp.turns());
}

#[test]
fn gba_video_runs_on_gba_hardware() {
    assert_eq!(Platform::Gbav.hardware(), Platform::Gba);
    assert_eq!(Platform::Gbav.picture(), Platform::Gba.picture());
    for p in [Platform::Gba, Platform::Gb, Platform::Gbc] {
        assert_eq!(p.hardware(), p);
    }
}

#[test]
fn ds_games_take_nds_files_and_keep_both_screens_in_a_canvas_sized_buffer() {
    assert!(Platform::Nds.accepts(std::path::Path::new("Mario Kart DS.nds")));
    assert!(Platform::Nds.accepts(std::path::Path::new("Contra 4.NDS")));
    assert!(!Platform::Nds.accepts(std::path::Path::new("Pokemon.gba")));
    assert_eq!(Platform::Nds.name(), "Nintendo DS");
    assert_eq!(Platform::Nds.dir_name(), "NDS");
    assert_eq!(Platform::Nds.picture(), (256, 384), "both screens, stacked");
    assert_eq!(Platform::Nds.source_size(), (720, 480), "the canvas at 1x");
    assert!(!Platform::Nds.turns(), "taller than wide, but never turned");
    assert_eq!(
        slot_store::Core::default_for(Platform::Nds),
        slot_store::Core::Dsperate
    );
}

/// slotPlus (GKD): the NES shelf holds carts and disks, and is offered only where home
/// consoles are turned on (the GKD); the H700 passes its folder over.
#[test]
fn the_nes_shelf_is_offered_only_where_home_consoles_are() {
    let d = tempfile::tempdir().unwrap();
    let games = d.path().join("Games").join("NES");
    std::fs::create_dir_all(&games).unwrap();
    for name in [
        "Mega Man 2 (USA).nes",
        "Zelda no Densetsu (Japan).fds",
        "notes.txt",
    ] {
        std::fs::write(games.join(name), [0u8; 32]).unwrap();
    }
    assert!(!Platform::Nes.offered());
    assert!(slot_store::scan_platform(d.path(), Platform::Nes)
        .unwrap()
        .is_empty());
    slot_store::set_home_consoles(true);
    let carts = slot_store::scan_platform(d.path(), Platform::Nes).unwrap();
    slot_store::set_home_consoles(false);
    let stems: Vec<&str> = carts.iter().map(|c| c.stem.as_str()).collect();
    assert_eq!(stems, ["Mega Man 2 (USA)", "Zelda no Densetsu (Japan)"]);
    assert_eq!(Platform::Nes.picture(), (256, 240));
    assert_eq!(
        slot_store::Core::default_for(Platform::Nes),
        slot_store::Core::Fceumm
    );
    // slotPlus (GKD): the SNES shelf likewise, with carts and Satellaview memory packs, and
    // snes9x and snes9x2010 on its board (in the same test: the switch is global).
    let snes = d.path().join("Games").join("SNES");
    std::fs::create_dir_all(&snes).unwrap();
    for name in [
        "Super Metroid (Japan, USA) (En).sfc",
        "BS Zelda (Japan).bs",
        "F-Zero.smc",
        "a.txt",
    ] {
        std::fs::write(snes.join(name), [0u8; 32]).unwrap();
    }
    assert!(!Platform::Snes.offered());
    assert!(slot_store::scan_platform(d.path(), Platform::Snes)
        .unwrap()
        .is_empty());
    slot_store::set_home_consoles(true);
    let carts = slot_store::scan_platform(d.path(), Platform::Snes).unwrap();
    slot_store::set_home_consoles(false);
    assert_eq!(carts.len(), 3);
    assert_eq!(
        slot_store::Core::board(Platform::Snes),
        [slot_store::Core::Snes9x, slot_store::Core::Snes9x2010]
    );
    assert_eq!(
        slot_store::Core::default_for(Platform::Snes),
        slot_store::Core::Snes9x
    );
}

/// slotPlus 3.4: a DS game in `Games/PokeDaisy/` is a PokeDaisy cart, on its shelf, played on
/// PokeDaisy's DS core, its save kept with the DS shelf's.
#[test]
fn a_ds_game_on_the_pokedaisy_shelf_plays_on_pokedaisys_ds_core() {
    use slot_store::Core;
    let d = tempfile::tempdir().unwrap();
    let pd = d.path().join("Games/PokeDaisy");
    std::fs::create_dir_all(&pd).unwrap();
    std::fs::write(pd.join("Pokemon Platinum.nds"), vec![0u8; 0x200]).unwrap();
    std::fs::write(pd.join("Pokemon Emerald.gba"), vec![0u8; 0x200]).unwrap();
    let carts = slot_store::scan_shelf(d.path(), Platform::PdGba).unwrap();
    let ds = carts
        .iter()
        .find(|c| c.stem == "Pokemon Platinum")
        .expect("the DS game");
    assert_eq!(ds.platform, Platform::PdNds);
    assert_eq!(carts.len(), 2, "beside the GBA game");
    assert!(Platform::PdNds.is_pokedaisy());
    assert_eq!(Platform::PdNds.shelf(), Platform::PdGba);
    assert_eq!(Platform::PdNds.hardware(), Platform::Nds);
    assert_eq!(Platform::PdNds.save_dir_name(), "NDS");
    assert_eq!(Core::default_for(Platform::PdNds), Core::PokedaisyNds);
    assert_eq!(Core::choices(Platform::PdNds), vec![Core::PokedaisyNds]);
    assert_eq!(Core::parse("pokedaisy_ds"), Some(Core::PokedaisyNds));
    assert!(Core::PokedaisyNds.is_dsperate() && Core::Dsperate.is_dsperate());
    assert!(!slot_store::scan_shelf(d.path(), Platform::Nds)
        .unwrap()
        .iter()
        .any(|c| c.stem == "Pokemon Platinum"));
}
