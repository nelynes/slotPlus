//! slotPlus (GKD): the NES Game Pak, drawn after the user's reference photographs
//! (2026-12-12): taller than wide, stepping in at the foot, a tall label right of a ribbed
//! column, and a board that takes 60% of the shell.

use slot_store::{Cart, Platform, ShellChoice};
use slot_ui::{
    board_face, cart_box, cart_face, cart_interior, is_clear, label_size, mould_of, shell_for,
    CartFace, Mould, DISK_CARD_H, DISK_LABEL_H, DISK_LABEL_W, DISK_LABEL_Y, FC_LABEL_H, FC_LABEL_W,
    FC_LABEL_X, FC_LABEL_Y, FC_ROM_Y, NES_LABEL_H, NES_LABEL_W, NES_LABEL_X, NES_LABEL_Y,
    NES_ROM_H, NES_ROM_W, NES_ROM_X, NES_ROM_Y,
};

fn pak(name: &str) -> Cart {
    Cart {
        platform: Platform::Nes,
        stem: name.rsplit_once('.').map_or(name, |(stem, _)| stem).into(),
        rom: format!("Games/NES/{name}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

fn at(face: &CartFace, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * face.w + x) * 4) as usize;
    [
        face.rgba[i],
        face.rgba[i + 1],
        face.rgba[i + 2],
        face.rgba[i + 3],
    ]
}

fn save(face: &CartFace, name: &str) {
    let Ok(dir) = std::env::var("NES_PREVIEW") else {
        return;
    };
    let path = std::path::Path::new(&dir).join(name);
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(file, face.w, face.h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&face.rgba)
        .unwrap();
}

#[test]
fn the_pak_is_taller_than_wide_with_a_tall_label_and_steps_in_at_the_foot() {
    let cart = pak("Super Mario Bros. (World).nes");
    assert_eq!(mould_of(&cart), Mould::Nes);
    let (w, h) = cart_box(Platform::Nes);
    assert!(w * 100 >= h * 86 && w * 100 <= h * 94, "{w}x{h}");
    // Real labels are about two thirds as wide as tall, and reach the top edge.
    // The art set's scans are 365x600; the well is that shape, so a label shows whole.
    assert!((360..=368).contains(&(NES_LABEL_W * 600 / NES_LABEL_H)));
    assert!(NES_LABEL_Y <= 4);
    assert!(
        NES_LABEL_X > w * 3 / 8,
        "the label sits right of the ribbed column"
    );
    let f = cart_face(&cart);
    save(&f, "nes_grey.png");
    let width = |y: u32| (0..f.w).filter(|&x| at(&f, x, y)[3] > 128).count();
    assert!(
        width(f.h - 20) + 24 < width(f.h / 2),
        "no step in at the foot"
    );
}

#[test]
fn the_two_zeldas_are_gold_and_the_rest_grey() {
    let grey = shell_for(&pak("Super Mario Bros. (World).nes"));
    let gold = shell_for(&pak("Legend of Zelda, The (USA).nes"));
    assert_ne!(grey, gold);
    assert!(gold.colour[0] > gold.colour[2] + 80, "{:?}", gold.colour);
    let f = cart_face(&pak("Zelda II - The Adventure of Link (USA).nes"));
    save(&f, "nes_gold.png");
    let [r, _, b, _] = at(&f, 20, 150);
    assert!(r > b + 50, "the gold pak's plastic is not gold: {r} {b}");
}

#[test]
fn a_clear_pak_shows_a_board_that_takes_three_fifths_of_it() {
    let cart = Cart {
        shell: ShellChoice::parse("auto 9fd0e8 clear"),
        ..pak("Mega Man 2 (USA).nes")
    };
    assert!(is_clear(&cart));
    save(&cart_face(&cart), "nes_clear.png");
    save(&cart_interior(&cart), "nes_clear_interior.png");
    let back = board_face(&cart);
    save(&back, "nes_back.png");
    let green = |px: [u8; 4]| px[1] > px[0].saturating_add(30) && px[1] > px[2].saturating_add(30);
    let rows: Vec<u32> = (0..back.h)
        .filter(|&y| (0..back.w).filter(|&x| green(at(&back, x, y))).count() > back.w as usize / 4)
        .collect();
    let (top, foot) = (rows[0], *rows.last().unwrap());
    let share = (back.h - top) * 100 / back.h;
    assert!(
        (56..=62).contains(&share),
        "the board takes {share}% of the pak"
    );
    assert!(foot > back.h - 12);
    // The game's name is printed on the program ROM, inside the board.
    assert!(NES_ROM_Y > top && NES_ROM_Y + NES_ROM_H < foot);
    assert!(NES_ROM_X + NES_ROM_W < back.w / 2 + 10);
    // Above the board the back half's plastic shows.
    assert_eq!(at(&back, back.w / 2, 60)[3], 255);
    assert!(!green(at(&back, back.w / 2, 60)));
}

/// A Famicom game wears the Famicom cassette: on the pak's canvas, standing on its foot, at
/// nine tenths of the pak's width and about half its height, with a wide label.
#[test]
fn a_famicom_game_wears_the_smaller_cassette_with_a_wide_label() {
    let cart = pak("Rockman 2 - Dr. Wily no Nazo (Japan).nes");
    assert_eq!(mould_of(&cart), Mould::Fc);
    assert_eq!(mould_of(&pak("Mega Man 2 (USA).nes")), Mould::Nes);
    let f = cart_face(&cart);
    save(&f, "fc_usual.png");
    assert_eq!((f.w, f.h), cart_box(Platform::Nes), "one box for the shelf");
    let solid = |x: u32, y: u32| at(&f, x, y)[3] > 128;
    let rows: Vec<u32> = (0..f.h)
        .filter(|&y| (0..f.w).any(|x| solid(x, y)))
        .collect();
    let cols: Vec<u32> = (0..f.w)
        .filter(|&x| (0..f.h).any(|y| solid(x, y)))
        .collect();
    assert_eq!(*rows.last().unwrap(), f.h - 1, "it stands on the shelf");
    let (w, h) = (cols.len() as u32, rows.len() as u32);
    assert_eq!((w * 100 / f.w, h * 100 / f.h), (90, 53), "{w}x{h}");
    assert_eq!(label_size(&cart), (FC_LABEL_W, FC_LABEL_H));
    // The label well is the front's own (slot. for Android's): about twice as wide as tall.
    assert!(FC_LABEL_W * 10 >= FC_LABEL_H * 19 && FC_LABEL_W * 10 <= FC_LABEL_H * 27);
    assert!(FC_LABEL_Y > rows[0] && FC_LABEL_X > cols[0]);
}

#[test]
fn famicom_cassettes_known_by_name_come_in_their_own_colour() {
    let colour = |name: &str| shell_for(&pak(name)).colour;
    // With no colour of its own a cassette is Super Mario Bros. 3's yellow (the user's pick).
    let usual = colour("Some Unlisted Game (Japan).nes");
    assert_eq!(usual, [0xf2, 0xa9, 0x1c]);
    // One the lists know is its own: Rockman 2's dark red.
    assert_eq!(
        colour("Rockman 2 - Dr. Wily no Nazo (Japan).nes"),
        [0x89, 0x22, 0x22]
    );
    assert_eq!(colour("Super Mario Bros. 3 (Japan).nes"), usual);
    let mario = colour("Super Mario Bros. (Japan).nes");
    let zelda = colour("Zelda no Densetsu 1 - The Hyrule Fantasy (Japan).nes");
    let fortress = colour("Air Fortress (Japan).nes");
    assert!(
        mario[0] > 200 && mario[1] > 150 && mario[2] < 90,
        "yellow: {mario:?}"
    );
    assert_ne!(mario, usual);
    assert!(zelda[1] > zelda[0] + 60, "green: {zelda:?}");
    assert!(fortress[2] > fortress[0] + 100, "blue: {fortress:?}");
    // The same game outside Japan is a grey pak.
    assert_ne!(colour("Super Mario Bros. (World).nes"), mario);
    save(
        &cart_face(&pak("Super Mario Bros. 3 (Japan).nes")),
        "fc_yellow.png",
    );
    save(
        &cart_face(&pak("Zelda no Densetsu 1 - The Hyrule Fantasy (Japan).nes")),
        "fc_green.png",
    );
}

#[test]
fn a_famicom_board_fills_nine_tenths_of_the_cassette() {
    let cart = Cart {
        shell: ShellChoice::parse("auto e8e4da clear"),
        ..pak("Gimmick! (Japan).nes")
    };
    save(&cart_face(&cart), "fc_clear.png");
    let back = board_face(&cart);
    save(&back, "fc_back.png");
    let green = |px: [u8; 4]| px[1] > px[0].saturating_add(30) && px[1] > px[2].saturating_add(30);
    let rows: Vec<u32> = (0..back.h)
        .filter(|&y| (0..back.w).filter(|&x| green(at(&back, x, y))).count() > 40)
        .collect();
    let tall = rows.last().unwrap() - rows[0] + 1;
    let share = tall * 100 / 172;
    assert!(
        (88..=92).contains(&share),
        "the board takes {share}% of the cassette"
    );
    assert!(FC_ROM_Y > rows[0]);
}

/// A disk card: small and upright on the pak's canvas, its label low, yellow but for the
/// five games that came on blue (the user, 2026-12-12).
#[test]
fn a_disk_game_wears_the_disk_card_yellow_or_blue() {
    let disk = pak("Metroid (Japan).fds");
    assert_eq!(mould_of(&disk), Mould::Disk);
    let f = cart_face(&disk);
    save(&f, "disk_yellow.png");
    assert_eq!((f.w, f.h), cart_box(Platform::Nes));
    let solid = |x: u32, y: u32| at(&f, x, y)[3] > 128;
    let rows: Vec<u32> = (0..f.h)
        .filter(|&y| (0..f.w).any(|x| solid(x, y)))
        .collect();
    let cols: Vec<u32> = (0..f.w)
        .filter(|&x| (0..f.h).any(|y| solid(x, y)))
        .collect();
    assert_eq!(rows.len() as u32, DISK_CARD_H);
    assert_eq!(*rows.last().unwrap(), f.h - 1, "it stands on the shelf");
    // 76 mm by 90 against the pak's 120 by 133.
    assert_eq!(cols.len() as u32 * 100 / f.w, 63);
    assert_eq!(label_size(&disk), (DISK_LABEL_W, DISK_LABEL_H));
    assert!(
        DISK_LABEL_Y > f.h - DISK_CARD_H / 2,
        "the label is in the lower half"
    );
    // The pale hub keeps its own colour on a yellow card.
    let hub = at(&f, 55 + 97 - 10, 110 + 94);
    assert!(hub[2] > 180, "the hub is tinted: {hub:?}");

    let yellow = shell_for(&disk).colour;
    assert!(yellow[0] > 200 && yellow[2] < 80, "{yellow:?}");
    for blue in [
        "Golf - Japan Course (Japan).fds",
        "Golf - US Course (Japan).fds",
        "Famicom Grand Prix - F1 Race (Japan).fds",
        "Famicom Grand Prix II - 3D Hot Rally (Japan).fds",
        "Nakayama Miho no Tokimeki High School (Japan).fds",
    ] {
        let c = shell_for(&pak(blue)).colour;
        assert!(c[2] > c[0] + 100, "{blue}: {c:?}");
    }
    assert_eq!(shell_for(&pak("Golf (Japan).fds")).colour, yellow);
    save(
        &cart_face(&pak("Golf - US Course (Japan).fds")),
        "disk_blue.png",
    );
    let back = board_face(&disk);
    save(&back, "disk_back.png");
    assert_eq!((back.w, back.h), (f.w, f.h));
}

/// The play-time and achievements stickers inside each of the three: both on the cart's
/// back, side by side, clear of the game's name and (on the boards) of the contacts.
#[test]
fn the_stickers_inside_each_cart_sit_on_it_side_by_side() {
    use slot_ui::shelf_life::{self, STICKER_H, STICKER_W};
    for (name, file) in [
        ("Mega Man 2 (USA).nes", "nes_stickers.png"),
        ("Gimmick! (Japan).nes", "fc_stickers.png"),
        ("Metroid (Japan).fds", "disk_stickers.png"),
        ("Shinobi (USA) (Unl).nes", "tengen_stickers.png"),
        ("Kamen Rider Club (Japan).nes", "bandai_stickers.png"),
        ("Bee 52 (USA) (Unl).nes", "camerica_stickers.png"),
        ("Family Trainer 2 - Running Stadium (Japan).nes", "tall_stickers.png"),
    ] {
        let cart = pak(name);
        let mut back = board_face(&cart);
        let play = shelf_life::sticker_at(&cart, &back).expect(name);
        let gold = shelf_life::gold_sticker_at(&cart, &back).expect(name);
        assert_eq!(play.1, gold.1, "{name}: on one line");
        assert!(
            play.0 + STICKER_W + 4 <= gold.0,
            "{name}: {play:?} and {gold:?} overlap"
        );
        for (x, y) in [play, gold] {
            for (cx, cy) in [
                (x, y),
                (x + STICKER_W - 1, y),
                (x, y + STICKER_H - 1),
                (x + STICKER_W - 1, y + STICKER_H - 1),
            ] {
                assert_eq!(
                    at(&back, cx, cy)[3],
                    255,
                    "{name}: a corner at {cx},{cy} is off the cart"
                );
            }
        }
        // Clear of where the game's name is written, and of the contacts along the foot.
        let (nx, ny, nw, nh) = match mould_of(&cart) {
            Mould::Fc | Mould::FcBandai | Mould::FcTall => (
                slot_ui::FC_ROM_X,
                FC_ROM_Y,
                slot_ui::FC_ROM_W,
                slot_ui::FC_ROM_H,
            ),
            Mould::Disk => (85, 252, 134, 40),
            Mould::Tengen | Mould::Camerica => (
                slot_ui::TENGEN_ROM_X,
                slot_ui::TENGEN_ROM_Y,
                NES_ROM_W,
                NES_ROM_H,
            ),
            _ => (NES_ROM_X, NES_ROM_Y, NES_ROM_W, NES_ROM_H),
        };
        for (x, y) in [play, gold] {
            let apart = x + STICKER_W <= nx || x >= nx + nw || y + STICKER_H <= ny || y >= ny + nh;
            assert!(apart, "{name}: a sticker at {x},{y} covers the name");
            assert!(
                y + STICKER_H <= back.h - 8,
                "{name}: a sticker hangs over the foot"
            );
        }
        shelf_life::play_sticker(&mut back, &cart, "12h 30m");
        shelf_life::achievement_sticker(&mut back, &cart, "12 / 34");
        save(&back, file);
    }
}

/// A shrink-wrapped cart's price tag keeps to the cart itself, however small the cart is in
/// its box.
#[test]
fn a_price_tag_keeps_to_the_cart_it_is_on() {
    use slot_ui::shelf_life::{self, Look};
    let look = Look {
        wrap: true,
        dust: 0,
        wear: 0,
        stamp: None,
    };
    for (i, name) in [
        "Metroid (Japan).fds",
        "Golf - US Course (Japan).fds",
        "Zelda no Densetsu (Japan).fds",
        "Akumajou Dracula (Japan).fds",
        "Super Mario Bros. 3 (Japan).nes",
        "Gimmick! (Japan).nes",
        "Rockman 2 - Dr. Wily no Nazo (Japan).nes",
        "Mega Man 2 (USA).nes",
    ]
    .into_iter()
    .enumerate()
    {
        let cart = pak(name);
        let bare = cart_face(&cart);
        let [bx, by, bw, bh] = shelf_life::drawn_box(&bare);
        let mut face = cart_face(&cart);
        shelf_life::apply_look(&mut face, &look, shelf_life::seed_of(&cart));
        save(&face, &format!("wrapped_{i}.png"));
        // Nothing is drawn outside the cart's own outline, bar the film's slack.
        let slack = 8;
        for y in 0..face.h {
            for x in 0..face.w {
                let inside = x + slack >= bx
                    && x < bx + bw + slack
                    && y + slack >= by
                    && y < by + bh + slack;
                assert!(
                    inside || at(&face, x, y)[3] == 0,
                    "{name}: ink at {x},{y}, outside the cart"
                );
            }
        }
    }
    assert_eq!(
        shelf_life::drawn_box(&cart_face(&pak("Metroid (Japan).fds")))[2..],
        [194, 228]
    );
}

// slotPlus: a disk card's B side is the same card with slotPlus's own label, and the
// player's name written on it.
#[test]
fn a_disk_cards_b_side_is_the_same_card_with_the_owners_label() {
    let cart = pak("Metroid (Japan).fds");
    let front = slot_ui::cart_face(&cart);
    let blank = slot_ui::disk_back_face(&cart, "");
    let named = slot_ui::disk_back_face(&cart, "Nelson");
    assert_eq!((blank.w, blank.h), (front.w, front.h));
    let (lx, ly, lw, lh) = (
        slot_ui::DISK_LABEL_X,
        slot_ui::DISK_LABEL_Y,
        slot_ui::DISK_LABEL_W,
        slot_ui::DISK_LABEL_H,
    );
    let in_label = |x: u32, y: u32| x >= lx && x < lx + lw && y >= ly && y < ly + lh;
    let (mut outside, mut written) = (0, 0);
    for y in 0..front.h {
        for x in 0..front.w {
            let i = ((y * front.w + x) * 4) as usize;
            if !in_label(x, y) && front.rgba[i..i + 4] != blank.rgba[i..i + 4] {
                outside += 1;
            }
            if blank.rgba[i..i + 4] != named.rgba[i..i + 4] {
                assert!(in_label(x, y), "the name stays on the label: {x},{y}");
                written += 1;
            }
        }
    }
    assert_eq!(outside, 0, "the plastic is the front's");
    assert!(written > 40, "the name is written: {written}");
}
