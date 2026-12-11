use slot_store::{GbColors, GbPalette, SlotState};

#[test]
fn the_list_is_mgba_s_48_palettes_in_its_order() {
    let names: Vec<&str> = GbPalette::all().map(GbPalette::core_name).collect();
    assert_eq!(names.len(), GbPalette::COUNT);
    assert_eq!(GbPalette::COUNT, 48);
    assert_eq!(names[0], "Grayscale");
    assert_eq!(names[1], "DMG Green");
    assert_eq!(names[14], "GBC Dark Green →A");
    assert_eq!(names[16], "SGB 1-A");
    assert_eq!(names[47], "SGB 4-H");
}

#[test]
fn labels_drop_the_boot_combo_arrows_and_stay_unique() {
    let p = GbPalette::parse("GBC Dark Green →A").unwrap();
    assert_eq!(p.label(), "GBC Dark Green");
    assert_eq!(
        GbPalette::parse("GBC Brown ↑").unwrap().label(),
        "GBC Brown"
    );
    assert_eq!(GbPalette::parse("SGB 2-C").unwrap().label(), "SGB 2-C");
    let mut labels: Vec<&str> = GbPalette::all().map(GbPalette::label).collect();
    labels.sort();
    labels.dedup();
    assert_eq!(
        labels.len(),
        GbPalette::COUNT,
        "two palettes print the same name"
    );
    assert!(
        GbPalette::all().all(|p| !p.label().contains(['↑', '↓', '←', '→'])),
        "an arrow survived into a label"
    );
}

#[test]
fn next_walks_the_list_and_wraps() {
    assert_eq!(GbPalette::DEFAULT.core_name(), "DMG Green");
    assert_eq!(GbPalette::DEFAULT.next().core_name(), "GB Pocket");
    let last = GbPalette::all().last().unwrap();
    assert_eq!(last.next().core_name(), "Grayscale");
    assert_eq!(GbPalette::parse("not a palette"), None);
}

#[test]
fn prev_walks_back_and_wraps() {
    assert_eq!(GbPalette::DEFAULT.prev().core_name(), "Grayscale");
    let first = GbPalette::all().next().unwrap();
    assert_eq!(first.prev().core_name(), "SGB 4-H");
    for p in GbPalette::all() {
        assert_eq!(p.next().prev(), p);
    }
}

fn named(name: &str) -> GbPalette {
    GbPalette::parse(name).unwrap()
}

#[test]
fn colours_run_auto_then_every_palette_and_wrap() {
    let all: Vec<GbColors> = GbColors::all().collect();
    assert_eq!(all.len(), 50);
    assert_eq!(all[0], GbColors::Auto);
    // slotPlus 3.3: the Super Game Boy next to Auto.
    assert_eq!(all[1], GbColors::Sgb);
    assert_eq!(all[2], GbColors::Palette(named("Grayscale")));
    assert_eq!(GbColors::Auto.prev(), GbColors::Palette(named("SGB 4-H")));
    assert_eq!(GbColors::Palette(named("SGB 4-H")).next(), GbColors::Auto);
    assert_eq!(GbColors::Auto.next(), GbColors::Sgb);
    assert_eq!(GbColors::Sgb.next(), GbColors::Palette(named("Grayscale")));
    assert_eq!(GbColors::Sgb.prev(), GbColors::Auto);
    assert_eq!(GbColors::Sgb.label(), "Super Game Boy");
    assert_eq!(GbColors::Auto.label(), "Auto");
    assert_eq!(GbColors::Auto.core_name(), "Auto");
    assert_eq!(
        GbColors::Palette(named("GBC Dark Green →A")).label(),
        "GBC Dark Green"
    );
    for (i, c) in all.iter().enumerate() {
        assert_eq!(c.index(), i, "{c:?}");
    }
}

#[test]
fn palettes_off_reads_as_auto_and_auto_keeps_the_palette_underneath() {
    let off = SlotState {
        gb_palettes: false,
        gb_palette: named("DMG Green"),
        ..SlotState::default()
    };
    assert_eq!(off.gb_colors(), GbColors::Auto);

    let mut on = SlotState {
        gb_palettes: true,
        gb_palette: named("SGB 1-A"),
        ..SlotState::default()
    };
    assert_eq!(on.gb_colors(), GbColors::Palette(named("SGB 1-A")));
    on.set_gb_colors(GbColors::Auto);
    assert!(!on.gb_palettes);
    assert_eq!(on.gb_palette, named("SGB 1-A"));
    on.set_gb_colors(GbColors::Palette(named("GB Pocket")));
    assert!(on.gb_palettes);
    assert_eq!(on.gb_palette, named("GB Pocket"));
}

const GAMBATTE_PALETTES: [&str; 47] = [
    "GB - DMG",
    "GB - Pocket",
    "GB - Light",
    "GBC - Blue",
    "GBC - Brown",
    "GBC - Dark Blue",
    "GBC - Dark Brown",
    "GBC - Dark Green",
    "GBC - Grayscale",
    "GBC - Green",
    "GBC - Inverted",
    "GBC - Orange",
    "GBC - Pastel Mix",
    "GBC - Red",
    "GBC - Yellow",
    "SGB - 1A",
    "SGB - 1B",
    "SGB - 1C",
    "SGB - 1D",
    "SGB - 1E",
    "SGB - 1F",
    "SGB - 1G",
    "SGB - 1H",
    "SGB - 2A",
    "SGB - 2B",
    "SGB - 2C",
    "SGB - 2D",
    "SGB - 2E",
    "SGB - 2F",
    "SGB - 2G",
    "SGB - 2H",
    "SGB - 3A",
    "SGB - 3B",
    "SGB - 3C",
    "SGB - 3D",
    "SGB - 3E",
    "SGB - 3F",
    "SGB - 3G",
    "SGB - 3H",
    "SGB - 4A",
    "SGB - 4B",
    "SGB - 4C",
    "SGB - 4D",
    "SGB - 4E",
    "SGB - 4F",
    "SGB - 4G",
    "SGB - 4H",
];

#[test]
fn gambatte_palette_names() {
    for (slot, want) in [
        ("Grayscale", "GBC - Grayscale"),
        ("DMG Green", "GB - DMG"),
        ("GB Pocket", "GB - Pocket"),
        ("GB Light", "GB - Light"),
        ("GBC Reverse →B", "GBC - Inverted"),
        ("GBC Pale Yellow ↓", "GBC - Pastel Mix"),
        ("GBC Dark Green →A", "GBC - Dark Green"),
        ("SGB 1-A", "SGB - 1A"),
        ("SGB 4-H", "SGB - 4H"),
    ] {
        assert_eq!(named(slot).gambatte_name(), want, "{slot}");
    }
    for p in GbPalette::all() {
        assert!(
            GAMBATTE_PALETTES.contains(&p.gambatte_name()),
            "{} maps to {}, which the core does not declare",
            p.core_name(),
            p.gambatte_name()
        );
    }
}

/// slotPlus 3.3: armGBA shows Auto and the four original screens, and steps round those five.
#[test]
fn armgba_steps_round_its_five_looks() {
    let named = |n| GbColors::Palette(GbPalette::parse(n).unwrap());
    let five = [
        GbColors::Auto,
        named("Grayscale"),
        named("DMG Green"),
        named("GB Pocket"),
        named("GB Light"),
    ];
    for (i, colors) in five.iter().enumerate() {
        assert_eq!(colors.on_armgba(), *colors);
        assert_eq!(colors.step_on_armgba(true), five[(i + 1) % 5]);
        assert_eq!(colors.step_on_armgba(false), five[(i + 4) % 5]);
    }
    assert_eq!(named("SGB 2-C").on_armgba(), GbColors::Auto);
    assert_eq!(named("GBC Red ↑A").step_on_armgba(true), named("Grayscale"));
}

#[test]
fn the_super_game_boy_is_kept_over_the_palette_underneath() {
    let mut s = SlotState {
        gb_palettes: true,
        gb_palette: named("GB Pocket"),
        ..SlotState::default()
    };
    s.set_gb_colors(GbColors::Sgb);
    assert_eq!(s.gb_colors(), GbColors::Sgb);
    assert_eq!(s.gb_palette, named("GB Pocket"));
    s.set_gb_colors(GbColors::Auto);
    assert!(!s.gb_sgb && !s.gb_palettes);
}

#[test]
fn the_super_game_boy_survives_the_card() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    let mut s = SlotState::default();
    s.set_gb_colors(GbColors::Sgb);
    slot_store::write_slot_state(d.path(), &s).unwrap();
    let back = slot_store::read_slot_state(d.path());
    assert_eq!(back.gb_colors(), GbColors::Sgb);
    s.set_gb_colors(GbColors::Auto);
    slot_store::write_slot_state(d.path(), &s).unwrap();
    assert_eq!(
        slot_store::read_slot_state(d.path()).gb_colors(),
        GbColors::Auto
    );
}

#[test]
fn armgba_and_games_without_one_show_the_super_game_boy_as_auto() {
    assert_eq!(GbColors::Sgb.on_armgba(), GbColors::Auto);
    assert_eq!(GbColors::Sgb.without_sgb(), GbColors::Auto);
    assert_eq!(GbColors::Sgb.armgba_index(), 0);
    let pocket = GbColors::Palette(named("GB Pocket"));
    assert_eq!(pocket.on_armgba(), pocket);
    assert_eq!(pocket.armgba_index(), 3);
    assert_eq!(
        GbColors::Palette(named("GBC Brown ↑")).on_armgba(),
        GbColors::Auto
    );
    let mut seen = vec![GbColors::Auto];
    while seen.len() < 6 {
        seen.push(seen[seen.len() - 1].step_on_armgba(true));
    }
    assert_eq!(seen[5], GbColors::Auto, "armGBA's five go round");
    assert!(!seen.contains(&GbColors::Sgb));
}
