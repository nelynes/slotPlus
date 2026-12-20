use slot_store::{core_for_platform, read_selected_cores, write_selected_core, Core, Platform};
use tempfile::tempdir;

fn core_for(root: &std::path::Path, stem: &str) -> Core {
    core_for_platform(root, stem, Platform::Gba, Core::Mgba)
}

fn root_with(ini: Option<&str>) -> tempfile::TempDir {
    let d = tempdir().unwrap();
    std::fs::create_dir(d.path().join("Config")).unwrap();
    if let Some(text) = ini {
        std::fs::write(d.path().join("Config/selected_core.txt"), text).unwrap();
    }
    d
}

#[test]
fn absent_file_means_everything_defaults() {
    let d = root_with(None);
    assert!(read_selected_cores(d.path()).is_empty());
    assert_eq!(core_for(d.path(), "Emerald"), Core::Mgba);
}

#[test]
fn a_listed_stem_gets_its_core() {
    let d = root_with(Some("Pokemon - Emerald Version (USA, Europe) = gpsp\n"));
    assert_eq!(
        core_for(d.path(), "Pokemon - Emerald Version (USA, Europe)"),
        Core::Gpsp
    );
}

#[test]
fn an_unlisted_stem_defaults_to_mgba() {
    let d = root_with(Some("Emerald = gpsp\n"));
    assert_eq!(core_for(d.path(), "Metroid Fusion"), Core::Mgba);
}

#[test]
fn malformed_lines_are_ignored_rather_than_fatal() {
    let d = root_with(Some(concat!(
        "\n",
        "# a comment\n",
        "; another comment\n",
        "[cores]\n",
        "no equals sign here\n",
        "Emerald = notacore\n",
        "  Spaced Out   =   gpsp  \n",
        "= gpsp\n",
        "Trailing =\n",
    )));
    let map = read_selected_cores(d.path());
    assert_eq!(
        map.get("Spaced Out"),
        Some(&Core::Gpsp),
        "whitespace not trimmed"
    );
    assert_eq!(
        map.get("Emerald"),
        None,
        "an unknown core name must not be stored"
    );
    assert_eq!(core_for(d.path(), "Emerald"), Core::Mgba);
    assert_eq!(map.len(), 1, "only the one good line should survive");
}

#[test]
fn a_later_duplicate_wins() {
    let d = root_with(Some("Emerald = mgba\nEmerald = gpsp\n"));
    assert_eq!(core_for(d.path(), "Emerald"), Core::Gpsp);
}

#[test]
fn the_last_line_for_a_cart_wins_even_when_it_is_the_typo() {
    let d = root_with(Some("Emerald = gpsp\nEmerald = notacore\n"));
    assert_eq!(
        core_for(d.path(), "Emerald"),
        Core::Mgba,
        "a line the later one superseded is still in force"
    );
    assert_eq!(
        read_selected_cores(d.path()).get("Emerald"),
        None,
        "the map and core_for read the same two lines differently"
    );

    let d = root_with(Some("Emerald = notacore\nEmerald = gpsp\n"));
    assert_eq!(core_for(d.path(), "Emerald"), Core::Gpsp);
    assert_eq!(
        read_selected_cores(d.path()).get("Emerald"),
        Some(&Core::Gpsp)
    );
}

#[test]
fn core_names_round_trip() {
    for c in Core::ALL {
        assert_eq!(Core::parse(c.as_str()), Some(c));
    }
    assert_eq!(
        Core::parse("MGBA"),
        Some(Core::Mgba),
        "case is not the user's problem"
    );
    assert_eq!(Core::parse("nonsense"), None);
    assert_eq!(Core::default(), Core::Mgba);
}

#[test]
fn writing_a_core_creates_the_file_when_absent() {
    let d = root_with(None);
    slot_store::write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();
    assert_eq!(core_for(d.path(), "Emerald"), Core::Gpsp);
}

#[test]
fn writing_a_core_replaces_that_carts_line_and_leaves_the_rest_alone() {
    let d = root_with(Some(concat!(
        "# my notes\n",
        "\n",
        "Emerald = mgba\n",
        "Metroid Fusion = gpsp\n",
    )));
    slot_store::write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();

    let text = std::fs::read_to_string(d.path().join("Config/selected_core.txt")).unwrap();
    assert!(
        text.contains("# my notes"),
        "a hand-written comment was destroyed"
    );
    assert!(
        text.contains("Metroid Fusion = gpsp"),
        "another cart's entry was lost"
    );
    assert_eq!(core_for(d.path(), "Emerald"), Core::Gpsp);
    assert_eq!(core_for(d.path(), "Metroid Fusion"), Core::Gpsp);
    assert_eq!(
        text.matches("Emerald").count(),
        1,
        "the old line was left behind"
    );
}

#[test]
fn writing_a_core_appends_a_cart_the_file_has_never_seen() {
    let d = root_with(Some("Emerald = gpsp\n"));
    slot_store::write_selected_core(d.path(), Platform::Gba, "Drill Dozer", Core::Gpsp).unwrap();
    assert_eq!(core_for(d.path(), "Emerald"), Core::Gpsp);
    assert_eq!(core_for(d.path(), "Drill Dozer"), Core::Gpsp);
}

#[test]
fn writing_the_default_still_records_it() {
    let d = root_with(Some("Emerald = gpsp\n"));
    slot_store::write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Mgba).unwrap();
    assert_eq!(core_for(d.path(), "Emerald"), Core::Mgba);
    let text = std::fs::read_to_string(d.path().join("Config/selected_core.txt")).unwrap();
    assert!(text.contains("Emerald = mgba"));
}

#[test]
fn an_unlisted_gb_stem_takes_the_card_default() {
    let d = tempdir().unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gb, Core::Gambatte),
        Core::Gambatte
    );
    assert_eq!(
        core_for_platform(d.path(), "Tetris Chromatic", Platform::Gbc, Core::Gambatte),
        Core::Gambatte
    );
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gb, Core::Mgba),
        Core::Mgba
    );
}

#[test]
fn an_unlisted_gba_stem_stays_mgba() {
    let d = tempdir().unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Emerald", Platform::Gba, Core::Gambatte),
        Core::Mgba
    );
    assert_eq!(
        core_for_platform(d.path(), "Emerald", Platform::Gbav, Core::Gambatte),
        Core::Mgba
    );
}

#[test]
fn a_gb_stem_listed_gpsp_takes_the_card_default() {
    let d = tempdir().unwrap();
    write_selected_core(d.path(), Platform::Gb, "Tetris", Core::Gpsp).unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gb, Core::Gambatte),
        Core::Gambatte
    );
}

#[test]
fn a_gb_stem_listed_mgba_keeps_mgba() {
    let d = tempdir().unwrap();
    write_selected_core(d.path(), Platform::Gb, "Tetris", Core::Mgba).unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gb, Core::Gambatte),
        Core::Mgba
    );
}

#[test]
fn gambatte_round_trips() {
    let d = root_with(None);
    write_selected_core(d.path(), Platform::Gb, "Tetris", Core::Gambatte).unwrap();
    assert_eq!(
        read_selected_cores(d.path()).get("GB/Tetris"),
        Some(&Core::Gambatte)
    );
    assert_eq!(Core::parse("gambatte"), Some(Core::Gambatte));
    assert_eq!(Core::Gambatte.as_str(), "gambatte");
    assert_eq!(Core::Gambatte.text(), "Gambatte");
    assert!(Core::Gambatte.runs(Platform::Gb));
    assert!(Core::Gambatte.runs(Platform::Gbc));
    assert!(!Core::Gambatte.runs(Platform::Gba));
    assert!(!Core::Gambatte.runs(Platform::Gbav));
}

#[test]
fn pairs_by_platform() {
    assert_eq!(Core::pair(Platform::Gba), [Core::Mgba, Core::Gpsp]);
    assert_eq!(Core::pair(Platform::Gbav), [Core::Mgba, Core::Gpsp]);
    assert_eq!(Core::pair(Platform::Gb), [Core::Mgba, Core::Gambatte]);
    assert_eq!(Core::pair(Platform::Gbc), [Core::Mgba, Core::Gambatte]);
}

#[test]
fn a_cart_can_ask_for_a_non_default_core_by_hand() {
    let d = tempfile::tempdir().unwrap();
    write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();
    assert_ne!(Core::Mgba, Core::Gpsp);
    assert_eq!(
        core_for_platform(d.path(), "Emerald", Platform::Gba, Core::Mgba),
        Core::Gpsp
    );
}

#[test]
fn a_line_naming_a_core_the_platform_cannot_run_is_dropped() {
    let d = root_with(Some("Tetris = gpsp\n"));
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gb, Core::Mgba),
        Core::Mgba
    );
    assert_eq!(
        core_for_platform(d.path(), "Tetris", Platform::Gbc, Core::Mgba),
        Core::Mgba
    );
}

#[test]
fn same_named_games_on_two_systems_keep_their_own_cores() {
    let d = root_with(None);
    write_selected_core(d.path(), Platform::Gba, "Harry Potter", Core::Gpsp).unwrap();
    write_selected_core(d.path(), Platform::Gbc, "Harry Potter", Core::Mgba).unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Harry Potter", Platform::Gba, Core::Gambatte),
        Core::Gpsp
    );
    assert_eq!(
        core_for_platform(d.path(), "Harry Potter", Platform::Gbc, Core::Gambatte),
        Core::Mgba
    );
}

#[test]
fn a_line_without_a_system_still_counts_for_every_system() {
    let d = root_with(Some("Harry Potter = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Harry Potter", Platform::Gba, Core::Gambatte),
        Core::Mgba
    );
    assert_eq!(
        core_for_platform(d.path(), "Harry Potter", Platform::Gbc, Core::Gambatte),
        Core::Mgba
    );
}

#[test]
fn a_line_with_a_system_wins_over_one_without() {
    let d = root_with(Some("GBC/Harry Potter = gambatte\nHarry Potter = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Harry Potter", Platform::Gbc, Core::Mgba),
        Core::Gambatte
    );
}

#[test]
fn writing_a_core_moves_a_line_without_a_system_onto_one_with() {
    let d = root_with(Some("Emerald = mgba\n"));
    write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/selected_core.txt")).unwrap();
    assert_eq!(text, "GBA/Emerald = gpsp\n");
}

#[test]
fn the_core_list_has_twenty_two_entries() {
    // slotPlus: Slot's three and armGBA (3.3), then slotPlus's six, then the experiment, then
    // PokeDaisy's two, then fake-08 and the player's own PICO-8 (3.3), FCEUmm (GKD), and
    // snes9x and snes9x2010 (GKD), arqN64 (GKD), PicoDrive (GKD) and arqSNES (GKD).
    // 3.4 adds PokeDaisy's DS core.
    assert_eq!(Core::ALL.len(), 22);
    assert_eq!(Core::choices(Platform::Nes), vec![Core::Fceumm]);
    assert_eq!(Core::parse("fceumm"), Some(Core::Fceumm));
    assert_eq!(Core::BY_INDEX[Core::Fceumm.index()], Core::Fceumm);
    assert_eq!(
        Core::choices(Platform::Snes),
        vec![Core::Snes9x, Core::Snes9x2010]
    );
    // arqSNES is still known by name, though it is backlogged and runs nothing.
    assert!(!Core::ArqSnes.runs(Platform::Snes));
    assert_eq!(Core::ArqSnes.as_str(), "arqsnes");
    assert_eq!(Core::ArqSnes.text(), "arqSNES");
    for core in [Core::Snes9x, Core::Snes9x2010, Core::ArqSnes] {
        assert_eq!(Core::parse(core.as_str()), Some(core));
        assert_eq!(Core::BY_INDEX[core.index()], core);
    }
    assert_eq!(Core::choices(Platform::N64), vec![Core::ArqN64]);
    assert_eq!(Core::parse("arqn64"), Some(Core::ArqN64));
    assert_eq!(Core::BY_INDEX[Core::ArqN64.index()], Core::ArqN64);
    assert_eq!(Core::parse("picodrive"), Some(Core::PicoDrive));
    assert_eq!(Core::BY_INDEX[Core::PicoDrive.index()], Core::PicoDrive);
}

#[test]
fn pico8_plays_on_fake08_or_the_players_own() {
    assert_eq!(
        Core::choices(Platform::Pico8),
        vec![Core::Fake08, Core::Pico8]
    );
    assert_eq!(
        Core::board(Platform::Pico8),
        vec![Core::Fake08, Core::Pico8]
    );
    assert_eq!(Core::default_for(Platform::Pico8), Core::Fake08);
    assert_eq!(Core::parse("fake08"), Some(Core::Fake08));
    assert_eq!(Core::parse("pico8"), Some(Core::Pico8));
    assert_eq!(Core::BY_INDEX[Core::Fake08.index()], Core::Fake08);
    assert_eq!(Core::BY_INDEX[Core::Pico8.index()], Core::Pico8);
    assert!(!Core::Pico8.keeps_states());
}

#[test]
fn a_cart_left_on_the_players_pico8_plays_on_fake08_once_that_is_gone() {
    let d = tempdir().unwrap();
    write_selected_core(d.path(), Platform::Pico8, "celeste", Core::Pico8).unwrap();
    let gb = Core::Mgba;
    assert_eq!(
        core_for_platform(d.path(), "celeste", Platform::Pico8, gb),
        Core::Fake08
    );
    std::fs::create_dir_all(d.path().join("Bios")).unwrap();
    std::fs::write(d.path().join("Bios/pico8_64"), b"").unwrap();
    std::fs::write(d.path().join("Bios/pico8.dat"), b"").unwrap();
    assert_eq!(
        core_for_platform(d.path(), "celeste", Platform::Pico8, gb),
        Core::Pico8
    );
}

#[test]
fn slotplus_systems_have_one_core_each() {
    assert_eq!(
        Core::choices(Platform::Gba),
        vec![Core::Mgba, Core::Gpsp, Core::Armgba]
    );
    assert_eq!(
        Core::choices(Platform::Gb),
        vec![Core::Mgba, Core::Armgba, Core::Gambatte]
    );
    assert_eq!(Core::choices(Platform::Ws), vec![Core::Cygne]);
    assert_eq!(Core::choices(Platform::Lynx), vec![Core::Lynx]);
    assert_eq!(Core::choices(Platform::Gg), vec![Core::Gearsystem]);
    assert_eq!(Core::pair(Platform::Ws), [Core::Cygne, Core::Cygne]);
}

#[test]
fn a_lynx_cart_always_gets_beetle_lynx_whatever_the_card_says() {
    let d = root_with(Some("Chips Challenge = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Chips Challenge", Platform::Lynx, Core::Gambatte),
        Core::Lynx
    );
    assert_eq!(Core::default_for(Platform::Lynx), Core::Lynx);
    assert!(!Core::Mgba.runs(Platform::Lynx));
    assert!(!Core::Gambatte.runs(Platform::Ws));
    assert!(!Core::Lynx.runs(Platform::Gba));
}

#[test]
fn a_game_gear_cart_always_gets_gearsystem_whatever_the_card_says() {
    let d = root_with(Some("Sonic Chaos = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Sonic Chaos", Platform::Gg, Core::Gambatte),
        Core::Gearsystem
    );
    assert_eq!(Core::default_for(Platform::Gg), Core::Gearsystem);
    assert!(!Core::Mgba.runs(Platform::Gg));
    assert!(!Core::Gearsystem.runs(Platform::Gb));
    assert!(!Core::Gearsystem.runs(Platform::Gba));
}

#[test]
fn gearsystem_is_named_and_parsed_the_way_its_library_is() {
    assert_eq!(Core::Gearsystem.as_str(), "gearsystem");
    assert_eq!(Core::parse("Gearsystem"), Some(Core::Gearsystem));
    assert_eq!(Core::Gearsystem.text(), "Gearsystem");
    assert_eq!(Core::BY_INDEX[Core::Gearsystem.index()], Core::Gearsystem);
}

#[test]
fn a_hucard_always_gets_beetle_pce_fast() {
    let d = root_with(Some("Bonk = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Bonk", Platform::Tg16, Core::Gambatte),
        Core::Pce
    );
    assert_eq!(Core::default_for(Platform::Tg16), Core::Pce);
    assert_eq!(Core::choices(Platform::Tg16), vec![Core::Pce]);
    assert!(!Core::Pce.runs(Platform::Gba));
    assert_eq!(Core::Pce.as_str(), "pce");
    assert_eq!(Core::parse("PCE"), Some(Core::Pce));
    assert_eq!(Core::Pce.text(), "Beetle PCE Fast");
    assert_eq!(Core::BY_INDEX[Core::Pce.index()], Core::Pce);
}

#[test]
fn a_neogeo_pocket_cart_always_gets_beetle_neopop() {
    let d = root_with(Some("Metal Slug = mgba\n"));
    assert_eq!(
        core_for_platform(d.path(), "Metal Slug", Platform::Ngp, Core::Gambatte),
        Core::Ngp
    );
    assert_eq!(Core::default_for(Platform::Ngp), Core::Ngp);
    assert_eq!(Core::choices(Platform::Ngp), vec![Core::Ngp]);
    assert!(!Core::Ngp.runs(Platform::Gg));
    assert!(!Core::Gearsystem.runs(Platform::Ngp));
    assert_eq!(Core::Ngp.as_str(), "ngp");
    assert_eq!(Core::parse("NGP"), Some(Core::Ngp));
    assert_eq!(Core::Ngp.text(), "Beetle NeoPop");
    assert_eq!(Core::BY_INDEX[Core::Ngp.index()], Core::Ngp);
}

/// slotPlus 3.3: one core for a whole system. Every cart of it switches, picked one at a time
/// or not, and so does a cart that arrives later; other systems keep theirs; a cart can still
/// be changed on its own afterwards.
#[test]
fn a_systems_default_core_moves_every_cart_of_it_now_and_later() {
    let d = tempfile::tempdir().unwrap();
    write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();
    write_selected_core(d.path(), Platform::Gba, "Ruby", Core::Mgba).unwrap();
    write_selected_core(d.path(), Platform::Gbc, "Crystal", Core::Mgba).unwrap();
    assert_eq!(slot_store::default_core(d.path(), Platform::Gba), None);

    slot_store::write_default_core(d.path(), Platform::Gba, Core::Armgba, &["Emerald", "Ruby"])
        .unwrap();
    assert_eq!(
        slot_store::default_core(d.path(), Platform::Gba),
        Some(Core::Armgba)
    );
    for stem in ["Emerald", "Ruby", "Arrived Later"] {
        assert_eq!(
            core_for_platform(d.path(), stem, Platform::Gba, Core::Gambatte),
            Core::Armgba,
            "{stem}"
        );
    }
    assert_eq!(
        core_for_platform(d.path(), "Crystal", Platform::Gbc, Core::Gambatte),
        Core::Mgba,
        "another system's cart moved"
    );
    assert!(!read_selected_cores(d.path())
        .keys()
        .any(|k| k.ends_with('*')));

    write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Emerald", Platform::Gba, Core::Gambatte),
        Core::Gpsp
    );
    assert_eq!(
        core_for_platform(d.path(), "Ruby", Platform::Gba, Core::Gambatte),
        Core::Armgba
    );
}

/// A Game Boy default goes ahead of the old hidden `gb_core` setting.
#[test]
fn a_game_boy_default_goes_ahead_of_gb_core() {
    let d = tempfile::tempdir().unwrap();
    slot_store::write_default_core(d.path(), Platform::Gb, Core::Armgba, &[]).unwrap();
    assert_eq!(
        core_for_platform(d.path(), "Red", Platform::Gb, Core::Mgba),
        Core::Armgba
    );
    assert_eq!(
        core_for_platform(d.path(), "Gold", Platform::Gbc, Core::Mgba),
        Core::Mgba
    );
}

/// slotPlus (GKD): a Satellaview memory pack plays on Snes9x whatever is chosen: arqSNES
/// starts the BS-X cartridge, not the pack's game.
#[test]
fn a_memory_pack_always_plays_on_snes9x() {
    let d = tempfile::tempdir().unwrap();
    let games = d.path().join("Games").join("SNES");
    std::fs::create_dir_all(&games).unwrap();
    std::fs::write(games.join("BS Zelda (Japan).bs"), [0u8; 8]).unwrap();
    std::fs::write(games.join("Star Fox (USA).sfc"), [0u8; 8]).unwrap();
    for stem in ["BS Zelda (Japan)", "Star Fox (USA)"] {
        slot_store::write_selected_core(d.path(), Platform::Snes, stem, Core::ArqSnes).unwrap();
    }
    assert!(slot_store::is_memory_pack(
        d.path(),
        "BS Zelda (Japan)",
        Platform::Snes
    ));
    assert!(!slot_store::is_memory_pack(
        d.path(),
        "Star Fox (USA)",
        Platform::Snes
    ));
    assert_eq!(
        slot_store::core_for_platform(d.path(), "BS Zelda (Japan)", Platform::Snes, Core::Gambatte),
        Core::Snes9x
    );
    assert_eq!(
        slot_store::core_for_platform(d.path(), "Star Fox (USA)", Platform::Snes, Core::Gambatte),
        // arqSNES is backlogged: a game set to it plays on the default too.
        Core::Snes9x
    );
}
