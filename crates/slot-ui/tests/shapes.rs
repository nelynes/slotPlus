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
