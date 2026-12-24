//! slotPlus (GKD): the makers' own cart shapes (from slot. for Android), each standing in its
//! system's box with that system's board.

use slot_store::{Cart, Outline, Platform, ShellChoice};
use slot_ui::{cart_box, cart_face, mould_of, mould_top, shape_choices, Mould};

fn cart(platform: Platform, dir: &str, name: &str) -> Cart {
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    Cart {
        platform,
        stem: stem.into(),
        rom: format!("Games/{dir}/{name}").into(),
        label: None,
        code: String::new(),
        shell: None,
        title: stem.into(),
        tags: Vec::new(),
    }
}

#[test]
fn a_game_comes_in_its_makers_own_cart() {
    let md = |n: &str| mould_of(&cart(Platform::Md, "Genesis", n));
    assert_eq!(md("Battle Squadron (USA, Europe).md"), Mould::MdEa);
    assert_eq!(
        md("Al Michaels Announces HardBall III (USA).md"),
        Mould::MdAccolade
    );
    assert_eq!(md("Brian Lara Cricket (Europe).md"), Mould::MdCodemasters);
    assert_eq!(md("Virtua Racing (USA).md"), Mould::MdVr);
    assert_eq!(md("Sonic & Knuckles (World).md"), Mould::MdSk);
    assert_eq!(md("Sonic The Hedgehog (USA, Europe).md"), Mould::Md);
    // Japan's games came in the Mega Drive cart whoever made them.
    assert_eq!(md("Virtua Racing (Japan).md"), Mould::Mdj);
    let gg = |n: &str| mould_of(&cart(Platform::Gg, "GG", n));
    assert_eq!(gg("CJ Elephant Fugitive (Europe).gg"), Mould::GgCodemasters);
    assert_eq!(gg("Sonic Chaos (USA, Europe).gg"), Mould::Gg);
    let sms = |n: &str| mould_of(&cart(Platform::Sms, "SMS", n));
    assert_eq!(sms("Hokuto no Ken (Japan).sms"), Mould::SmsJp);
    assert_eq!(sms("Black Belt (USA, Europe).sms"), Mould::Sms);
}

#[test]
fn tengens_games_come_in_its_own_black_cart_unless_they_were_licensed() {
    let nes = |n: &str| cart(Platform::Nes, "NES", n);
    for name in [
        "Shinobi (USA) (Unl).nes",
        "Fantasy Zone (USA).nes",
        "Super Sprint (USA) (Unl).nes",
        "Toobin' (USA) (Unl).nes",
        "Skull & Crossbones (USA) (Unl).nes",
        "R.B.I. Baseball 2 (USA) (Unl).nes",
        "Gauntlet (USA) (Unl).nes",
        "Pac-Man (USA) (Tengen) (Unl).nes",
        "Tetris (USA) (Tengen) (Unl).nes",
        "Tetris (USA) (Tengen).nes",
        "Tetris - The Soviet Mind Game (USA).nes",
        "Ms. Pac-Man (USA) (Tengen, Unl).nes",
    ] {
        let c = nes(name);
        assert_eq!(mould_of(&c), Mould::Tengen, "{name}");
        let colour = slot_ui::shell_for(&c).colour;
        assert!(colour.iter().all(|&v| v < 0x38), "{name} is not black: {colour:?}");
    }
    for name in [
        "Gauntlet (USA).nes",
        "Pac-Man (USA) (Tengen).nes",
        "Pac-Man (USA) (Namco).nes",
        "Ms. Pac-Man (USA).nes",
        "R.B.I. Baseball (USA).nes",
        "Tetris (USA).nes",
        "Micro Machines (USA) (Unl).nes",
    ] {
        assert_eq!(mould_of(&nes(name)), Mould::Nes, "{name}");
    }
    // The licensed one is the usual grey pak.
    assert_eq!(
        slot_ui::shell_for(&nes("Gauntlet (USA).nes")).colour,
        slot_ui::shell_for(&nes("Mega Man 2 (USA).nes")).colour
    );
    // Japan's own releases of the same games came in cassettes.
    assert_ne!(mould_of(&nes("Rolling Thunder (Japan).nes")), Mould::Tengen);
    // Any NES game can be given the shape in Cart Studio, or an ordinary pak's instead.
    let mut c = nes("Gauntlet (USA).nes");
    assert!(shape_choices(&c).unwrap().contains(&Outline::Tengen));
    c.shell = ShellChoice::parse("tengen 292c30 solid");
    assert_eq!(mould_of(&c), Mould::Tengen);
    let mut c = nes("Shinobi (USA) (Unl).nes");
    c.shell = ShellChoice::parse("nes 8c8c8e solid");
    assert_eq!(mould_of(&c), Mould::Nes);
}

#[test]
fn bandais_famicom_games_come_in_its_own_cassette() {
    let nes = |n: &str| cart(Platform::Nes, "NES", n);
    for name in [
        "Dragon Ball - Daimaou Fukkatsu (Japan).nes",
        "Akuma-kun - Makai no Wana (Japan).nes",
        "SD Gundam Gaiden - Knight Gundam Monogatari 2 - Hikari no Knight (Japan).nes",
        "Gegege no Kitarou - Youkai Daimakyou (Japan).nes",
        "Family Trainer 1 - Athletic World (Japan).nes",
        "Dragon Ball Z II - Gekishin Freeza!! (Japan) (Rev 1).nes",
    ] {
        assert_eq!(mould_of(&nes(name)), Mould::FcBandai, "{name}");
    }
    // In the colour the lists have for it.
    assert_eq!(
        slot_ui::shell_for(&nes("Dragon Ball - Shen Long no Nazo (Japan).nes")).colour,
        [0x3d, 0x7b, 0xbf]
    );
    // Namco's stay Namco's, and the ones Nintendo made for Bandai are Nintendo's.
    assert_eq!(mould_of(&nes("Wagyan Land (Japan).nes")), Mould::FcNamco);
    for name in [
        "Famicom Jump - Eiyuu Retsuden (Japan).nes",
        "SD Gundam - Gachapon Senshi 2 - Capsule Senki (Japan).nes",
    ] {
        assert_eq!(mould_of(&nes(name)), Mould::Fc, "{name}");
    }
    // The West's games of the same names came in Game Paks.
    assert_eq!(mould_of(&nes("Rolling Thunder (Europe).nes")), Mould::Tengen);
    assert_eq!(mould_of(&nes("Athletic World (USA).nes")), Mould::Nes);
    // Any NES game can be given it in Cart Studio, or another in its place.
    let mut c = nes("Rockman 2 - Dr. Wily no Nazo (Japan).nes");
    assert!(shape_choices(&c).unwrap().contains(&Outline::FamicomBandai));
    c.shell = ShellChoice::parse("famicombandai 1a1a1a solid");
    assert_eq!(mould_of(&c), Mould::FcBandai);
    assert!(c.shell.unwrap().to_value().starts_with("famicombandai"));
    let mut c = nes("Kamen Rider Club (Japan).nes");
    c.shell = ShellChoice::parse("famicom 1a1a1a solid");
    assert_eq!(mould_of(&c), Mould::Fc);
}

#[test]
fn a_scan_near_a_box_in_shape_is_pulled_to_it_and_another_is_not() {
    let well = (218, 93);
    for size in [(600, 289), (246, 121), (600, 258)] {
        assert!(slot_ui::near_shape(size, well), "{size:?}");
    }
    for size in [(600, 600), (188, 140), (600, 150), (0, 0)] {
        assert!(!slot_ui::near_shape(size, well), "{size:?}");
    }
}

#[test]
fn each_shape_stands_in_its_systems_box_with_a_label_on_it() {
    for (platform, dir, name, mould) in [
        (
            Platform::Md,
            "Genesis",
            "Battle Squadron (USA, Europe).md",
            Mould::MdEa,
        ),
        (
            Platform::Md,
            "Genesis",
            "Virtua Racing (USA).md",
            Mould::MdVr,
        ),
        (
            Platform::Nes,
            "NES",
            "Shinobi (USA) (Unl).nes",
            Mould::Tengen,
        ),
        (
            Platform::Nes,
            "NES",
            "Kamen Rider Club (Japan).nes",
            Mould::FcBandai,
        ),
        (
            Platform::Md,
            "Genesis",
            "Sonic & Knuckles (World).md",
            Mould::MdSk,
        ),
        (
            Platform::Sms,
            "SMS",
            "Hokuto no Ken (Japan).sms",
            Mould::SmsJp,
        ),
        (
            Platform::Gg,
            "GG",
            "CJ Elephant Fugitive (Europe).gg",
            Mould::GgCodemasters,
        ),
    ] {
        let c = cart(platform, dir, name);
        assert_eq!(mould_of(&c), mould);
        let (w, h) = cart_box(platform);
        assert_eq!(mould.size(), (w, h), "{mould:?}");
        let f = cart_face(&c);
        assert_eq!((f.w, f.h), (w, h));
        // Nothing above its top, something on its foot, and the label inside it.
        let row = |y: u32| (0..f.w).any(|x| f.rgba[((y * f.w + x) * 4 + 3) as usize] > 128);
        let top = mould_top(mould);
        assert!(
            top == 0 || !row(top.saturating_sub(3)),
            "{mould:?} above its top"
        );
        assert!(row(top + 4) && row(h - 2), "{mould:?}");
        let (lw, lh) = slot_ui::label_size(&c);
        assert!(
            lw > 100 && lw < w && lh >= 20 && lh < h - top,
            "{mould:?} {lw}x{lh}"
        );
        let back = slot_ui::board_face(&c);
        assert_eq!((back.w, back.h), (w, h));
    }
}

#[test]
fn cart_studio_offers_every_shape_of_a_system() {
    let mut c = cart(Platform::Md, "Genesis", "Jungle Dash.md");
    let shapes = shape_choices(&c).unwrap();
    assert_eq!(shapes.len(), 7);
    for (word, mould) in [
        ("genesisea", Mould::MdEa),
        ("genesisaccolade", Mould::MdAccolade),
        ("genesiscodemasters", Mould::MdCodemasters),
        ("genesisvr", Mould::MdVr),
        ("genesissk", Mould::MdSk),
    ] {
        c.shell = ShellChoice::parse(&format!("{word} 242427 solid"));
        assert!(shapes.contains(&c.shell.unwrap().outline));
        assert_eq!(mould_of(&c), mould);
    }
    let gg = cart(Platform::Gg, "GG", "Sonic Chaos (USA, Europe).gg");
    assert_eq!(
        shape_choices(&gg),
        Some(&[Outline::GameGear, Outline::GameGearCodemasters][..])
    );
}

#[test]
fn a_game_whose_cart_had_its_own_colour_is_drawn_in_it() {
    use slot_ui::shapes::own_colour;
    use slot_ui::Mould;
    // A Famicom cassette's, whichever of the three cassettes it is drawn as.
    assert_eq!(
        own_colour(Mould::Fc, "Rockman 2 - Dr. Wily no Nazo (Japan)"),
        Some(([0x89, 0x22, 0x22], false))
    );
    assert_eq!(own_colour(Mould::Fc, "Some Unlisted Game (Japan)"), None);
    // The red carts, and the gold one that glitters.
    assert_eq!(
        own_colour(Mould::Snes, "Doom (USA)"),
        Some(([0xc9, 0x2b, 0x2b], false))
    );
    assert_eq!(
        own_colour(Mould::Md, "Spider-Man & Venom - Maximum Carnage (USA)"),
        Some(([0xea, 0x03, 0x03], false))
    );
    assert_eq!(
        own_colour(Mould::Nes, "Nintendo World Championships 1990 (USA)"),
        Some(([0x9e, 0x85, 0x36], true))
    );
    // By region: Micro Machines was Camerica's in the USA only.
    assert!(own_colour(Mould::Nes, "Micro Machines (USA)").is_some());
    assert_ne!(
        own_colour(Mould::Nes, "Micro Machines (Europe)"),
        own_colour(Mould::Nes, "Micro Machines (USA)")
    );
    // A black Sega cart is left to the system's own black; a black NES one is not.
    assert_eq!(
        own_colour(Mould::MdEa, "Battle Squadron (USA, Europe)"),
        None
    );
    assert!(own_colour(Mould::Nes, "Action 52 (USA)").is_some());
    // Only in the shape the game came in.
    assert_eq!(own_colour(Mould::Sfc, "Doom (USA)"), None);
    assert_eq!(own_colour(Mould::N64, "Doom (USA)"), None);
}

#[test]
fn a_fan_translation_that_names_no_region_is_the_famicom_game_it_is() {
    let shape = |name: &str| mould_of(&cart(Platform::Nes, "NES", name));
    assert_eq!(shape("Metal Max (English v1.0).nes"), Mould::Fc);
    // A name with a region goes by it, and an untranslated one stays a Game Pak.
    assert_eq!(shape("Metal Max (USA) (English v1.0).nes"), Mould::Nes);
    assert_eq!(shape("Metal Max.nes"), Mould::Nes);
    assert_eq!(shape("Some Unlisted Game (English v1.0).nes"), Mould::Nes);
}
