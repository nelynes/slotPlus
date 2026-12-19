//! slotPlus (GKD): the US SNES cart: its label well, board, sockets and stickers.

use slot_store::{Cart, Platform};
use slot_ui::{cart_box, mould_of, Mould, SFC_LABEL_H, SFC_LABEL_W, SNES_LABEL_H, SNES_LABEL_W, SNES_SEATS};

fn cart(name: &str) -> Cart {
    Cart {
        platform: Platform::Snes,
        stem: name.trim_end_matches(".sfc").into(),
        rom: format!("Games/SNES/{name}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

#[test]
fn an_snes_cart_is_drawn_from_its_own_mould_with_a_label_the_scans_shape() {
    let c = cart("Chrono Trigger (USA).sfc");
    assert_eq!(mould_of(&c), Mould::Snes);
    // The box is as tall as the Super Famicom cart, a little taller than this one.
    assert_eq!(cart_box(Platform::Snes), (304, 203));
    assert_eq!(slot_ui::mould_top(Mould::Snes), 8);
    // The label well is the front's own (slot. for Android's), near the US scans' 600x257.
    assert!((540..=610).contains(&(SNES_LABEL_W * 257 / SNES_LABEL_H)));
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (304, 203));
}

#[test]
fn the_snes_boards_two_sockets_sit_on_the_board_apart() {
    let board = slot_ui::board_face(&cart("Chrono Trigger (USA).sfc"));
    let (sw, sh) = SNES_SEATS.socket_size;
    let mut right = 0.0;
    for place in 0..2 {
        let (u, v) = SNES_SEATS.socket_uv(place, 2);
        assert!(u >= right + 4.0, "socket {place} overlaps the one before it");
        right = u + sw;
        // Every corner of the socket is on the green board, not the back plastic.
        for (x, y) in [(u, v), (u + sw - 1.0, v), (u, v + sh - 1.0), (u + sw - 1.0, v + sh - 1.0)] {
            let i = ((y as u32 * board.w + x as u32) * 4) as usize;
            let px = &board.rgba[i..i + 4];
            assert!(px[1] > px[0] + 20 && px[1] > px[2], "socket {place} corner {x},{y}: {px:?}");
        }
    }
}

#[test]
fn both_stickers_fit_on_the_back_above_the_board() {
    let c = cart("Chrono Trigger (USA).sfc");
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).expect("a play-time spot");
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).expect("an achievements spot");
    assert!(play.0 + slot_ui::shelf_life::STICKER_W + 8 <= gold.0);
    // Above the board, which starts 58 down.
    assert!(play.1 + 26 <= 11 + 58 && gold.1 + 26 <= 11 + 58);
}

#[test]
fn japan_and_europe_wear_the_rounded_super_famicom_cart_with_its_wider_label() {
    for name in [
        "Hoshi no Kirby - Super Deluxe (Japan).sfc",
        "International Superstar Soccer (Europe).sfc",
    ] {
        assert_eq!(mould_of(&cart(name)), Mould::Sfc, "{name}");
    }
    assert_eq!(mould_of(&cart("Super Metroid (Japan, USA) (En).sfc")), Mould::Snes);
    // Japan's and Europe's scans are 600x209.
    assert!((595..=612).contains(&(SFC_LABEL_W * 209 / SFC_LABEL_H)));
    let c = cart("Hoshi no Kirby - Super Deluxe (Japan).sfc");
    assert_eq!(slot_ui::house_label::size_for(&c).0 * 100 / slot_ui::house_label::size_for(&c).1, 291);
    let back = slot_ui::board_face(&c);
    assert!(slot_ui::shelf_life::sticker_at(&c, &back).is_some());
    assert_ne!(slot_ui::shell_for(&c), slot_ui::shell_for(&cart("Chrono Trigger (USA).sfc")));
}

#[test]
fn a_satellaview_game_wears_the_memory_pack_standing_in_the_foot_of_the_snes_canvas() {
    use slot_ui::{PACK_H, PACK_LABEL_H, PACK_LABEL_W, PACK_LABEL_X, PACK_LABEL_Y};
    let c = cart("BS Zelda no Densetsu (Japan).bs");
    assert_eq!(mould_of(&c), Mould::Pack);
    assert_eq!(Mould::Pack.size(), Mould::Snes.size());
    // The label is inside the pack, which stands 160 tall in the foot of the 192 canvas.
    let (w, h) = Mould::Pack.size();
    assert!(PACK_LABEL_Y >= h - PACK_H && PACK_LABEL_X + PACK_LABEL_W <= w);
    assert!(PACK_LABEL_Y + PACK_LABEL_H < h);
    // It goes in docked in the adapter cart, which fills the box's foot.
    // The box grew 11 rows at its top since; the pair seats where it did.
    assert!((slot_ui::seated_lift(&c) - 11.0 / 203.0).abs() < 1e-6);
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).unwrap();
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).unwrap();
    assert!(play.0 + 76 <= gold.0);
    // Its sockets sit inside the pack.
    let seats = slot_ui::seats_for_cart(&c, None);
    let (pack_x0, pack_x1) = ((w - 154) / 2, (w + 154) / 2);
    assert!(seats.socket_u[0] as u32 >= pack_x0);
    assert!(seats.socket_u[1] as u32 + slot_ui::SOCKET_W <= pack_x1);
    assert_ne!(slot_ui::shell_for(&c), slot_ui::shell_for(&cart("Hoshi no Kirby - Super Deluxe (Japan).sfc")));
}

#[test]
fn a_memory_pack_docks_down_into_the_adapter_cart_which_flies_in_to_its_place() {
    use slot_gfx::{Canvas, Draw, TexId};
    const PACK: TexId = TexId::from_raw(1);
    const ADAPTER: TexId = TexId::from_raw(2);
    let canvas = Canvas { w: 800.0, h: 720.0 };
    let bx = [300.0, 400.0, 304.0, 203.0];
    let draws = |dock: f32| {
        let mut out = Vec::new();
        slot_ui::draw_docked(canvas, bx, PACK, ADAPTER, dock, 1.0, &mut out);
        out
    };
    let ys = |out: &[Draw]| -> Vec<(TexId, f32, f32)> {
        out.iter()
            .filter_map(|d| match d {
                Draw::Part { y, tex, x, .. } | Draw::Tex { y, tex, x, .. } => Some((*tex, *x, *y)),
                _ => None,
            })
            .collect()
    };
    // On the shelf: only the pack, in two parts, where it stands.
    let start = ys(&draws(0.0));
    assert!(start.iter().all(|(t, x, _)| *t == PACK && *x == 300.0));
    // Docked: the adapter's foot is the box's foot.
    let end = draws(1.0);
    let (adapter_y, adapter_h) = end
        .iter()
        .find_map(|d| match d {
            Draw::Tex { tex, y, h, x, .. } if *tex == ADAPTER => {
                assert_eq!(*x, 300.0);
                Some((*y, *h))
            }
            _ => None,
        })
        .unwrap();
    assert!((adapter_y + adapter_h - 603.0).abs() < 0.01);
    // The pack is drawn over the adapter, down to the near lip of the slot in its top (52
    // rows down), the rest being in the slot: its head, down to row 106 of its picture, stands
    // out above the lip, its top a little above the adapter's.
    let (pack_at, pack_y, pack_h) = end
        .iter()
        .enumerate()
        .find_map(|(i, d)| match d {
            Draw::Part { tex, y, h, .. } if *tex == PACK => Some((i, *y, *h)),
            _ => None,
        })
        .unwrap();
    let adapter_at = end
        .iter()
        .position(|d| matches!(d, Draw::Tex { tex, .. } if *tex == ADAPTER))
        .unwrap();
    assert!(pack_at > adapter_at, "the pack is in front of the adapter");
    assert!((pack_y + pack_h - (adapter_y + 52.0)).abs() < 0.01);
    // (The pack's picture has 11 more empty rows above it than when this was drawn.)
    assert!((pack_y + 117.0 - (adapter_y + 52.0)).abs() < 0.01);
    assert!(pack_y + 56.0 < adapter_y);
    // Dropping, the pack goes out of sight at that lip, as it goes into the slot.
    let dropping = draws(0.85);
    let cut = dropping
        .iter()
        .find_map(|d| match d {
            Draw::Part { tex, y, h, .. } if *tex == PACK => Some(*y + *h),
            _ => None,
        })
        .unwrap();
    assert!((cut - (adapter_y + 52.0)).abs() < 0.01);
    // Half way, the adapter is still coming in from the right.
    let mid = ys(&draws(0.4));
    assert!(mid.iter().any(|(t, x, _)| *t == ADAPTER && *x > 300.0));
}

#[test]
fn a_shape_chosen_in_cart_studio_wins_and_leaves_off_a_label_made_for_the_other_shape() {
    use slot_store::{Outline, ShellChoice, ShellFinish};
    let dir = std::env::temp_dir().join(format!("slot-shape-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let us = dir.join("us.png");
    image_png(&us, 600, 257);
    let mut c = cart("Super Mario World (USA).sfc");
    c.label = Some(us.clone());
    assert_eq!(slot_ui::shape_choices(&c), Some(&[Outline::Snes, Outline::SuperFamicom][..]));
    // Automatic: the US cart, wearing its US label.
    assert!(slot_ui::label_art(&c, &us).is_some());
    let shaped = |outline| ShellChoice {
        outline,
        colour: [0x80, 0x80, 0x80],
        finish: ShellFinish::Solid,
        back: None,
    };
    // Chosen Super Famicom: that cart, its own grey, and no US label on it.
    c.shell = Some(shaped(Outline::SuperFamicom));
    assert_eq!(mould_of(&c), Mould::Sfc);
    assert!(slot_ui::label_art(&c, &us).is_none());
    let mut plain = c.clone();
    plain.shell = Some(shaped(Outline::SuperFamicom));
    assert_eq!(slot_ui::default_shell(&plain), slot_ui::default_shell(&cart("Hoshi no Kirby - Super Deluxe (Japan).sfc")));
    // Chosen US cart again: the label fits.
    c.shell = Some(shaped(Outline::Snes));
    assert!(slot_ui::label_art(&c, &us).is_some());
    // A memory pack has no choice.
    assert_eq!(slot_ui::shape_choices(&cart("BS Zelda no Densetsu (Japan).bs")), None);
    let _ = std::fs::remove_dir_all(&dir);
}

fn image_png(path: &std::path::Path, w: u32, h: u32) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&vec![200u8; (w * h * 3) as usize])
        .unwrap();
}
