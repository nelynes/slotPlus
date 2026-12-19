//! slotPlus (GKD): the Genesis cartridge: its big label, board, stickers and colour.

use slot_store::{Cart, Platform};
use slot_ui::{
    cart_box, mould_for, mould_of, Mould, MD_LABEL_H, MD_LABEL_W, MD_LABEL_X, MD_LABEL_Y,
};

fn cart(platform: Platform, name: &str) -> Cart {
    Cart {
        platform,
        stem: name.rsplit_once('.').map_or(name, |(stem, _)| stem).into(),
        rom: format!("Games/Genesis/{name}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

#[test]
fn a_genesis_cart_is_drawn_from_its_own_mould_with_a_big_label() {
    let c = cart(Platform::Md, "Jungle Dash.md");
    assert_eq!(mould_of(&c), Mould::Md);
    assert_eq!(mould_for(Platform::Md), Mould::Md);
    // The box is as tall as the tallest Genesis cart; this one stands in its foot.
    assert_eq!(cart_box(Platform::Md), (274, 269));
    assert_eq!(slot_ui::mould_top(Mould::Md), 85);
    // The label well is the front's own (slot. for Android's), near the scans' 600x469.
    assert!((115..=130).contains(&(MD_LABEL_W * 100 / MD_LABEL_H)));
    // It runs over the cart's top edge, sits in the middle, and stops short of the foot.
    assert_eq!(MD_LABEL_Y, 85);
    assert_eq!(MD_LABEL_X + MD_LABEL_W, 274 - MD_LABEL_X);
    assert!(MD_LABEL_H < 172);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (274, 269));
}

#[test]
fn a_32x_cart_has_its_own_mould_with_a_rounded_label_clear_of_the_edges() {
    use slot_ui::{X32_LABEL_H, X32_LABEL_W, X32_LABEL_X, X32_LABEL_Y};
    let c = cart(Platform::Sega32x, "Star Drift.32x");
    assert_eq!(mould_of(&c), Mould::X32);
    assert_eq!(mould_for(Platform::Sega32x), Mould::X32);
    // The label scans are 600x354.
    assert_eq!(X32_LABEL_W * 354 / X32_LABEL_H, 598);
    assert!(X32_LABEL_Y > 97 + 8 && X32_LABEL_Y + X32_LABEL_H < 269 - 30);
    assert_eq!(X32_LABEL_X + X32_LABEL_W, 274 - X32_LABEL_X);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (274, 269));
    // Its stickers sit above its taller board, which starts 52 down.
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).expect("a play-time spot");
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).expect("an achievements spot");
    assert!(play.0 + slot_ui::shelf_life::STICKER_W + 8 <= gold.0);
    assert!(play.1 + slot_ui::shelf_life::STICKER_H <= 97 + 52);
    assert!(gold.1 + slot_ui::shelf_life::STICKER_H <= 97 + 52);
}

#[test]
fn the_cart_opens_and_is_black_inside_and_out() {
    assert!(slot_ui::shows_board_alone(Platform::Md));
    assert!(slot_ui::shows_board_alone(Platform::Sega32x));
    let c = cart(Platform::Md, "Jungle Dash.md");
    let shell = slot_ui::default_shell(&c).colour;
    assert!(shell.iter().all(|&v| v < 0x40), "a black cart: {shell:?}");
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (274, 269));
    let i = (((97 + 40) * back.w + 30) * 4) as usize;
    assert!(
        back.rgba[i..i + 3].iter().all(|&v| v < 0x60),
        "the inside is black too: {:?}",
        &back.rgba[i..i + 3]
    );
}

#[test]
fn both_stickers_fit_on_the_back_above_the_board() {
    let c = cart(Platform::Md, "Jungle Dash.md");
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).expect("a play-time spot");
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).expect("an achievements spot");
    assert!(play.0 + slot_ui::shelf_life::STICKER_W + 8 <= gold.0);
    // Above the board, which starts 80 down.
    let h = slot_ui::shelf_life::STICKER_H;
    assert!(play.1 + h <= 97 + 80 && gold.1 + h <= 97 + 80);
    assert!(play.1 >= 97 && gold.1 >= 97);
}

#[test]
fn a_japanese_game_comes_in_the_mega_drive_cart() {
    use slot_ui::{MDJ_LABEL_H, MDJ_LABEL_W, MDJ_LABEL_X, MDJ_LABEL_Y};
    let c = cart(Platform::Md, "Neon Courier (Japan).md");
    assert_eq!(mould_of(&c), Mould::Mdj);
    assert_eq!(
        mould_of(&cart(Platform::Md, "Neon Courier (USA, Europe).md")),
        Mould::Md
    );
    // The label scans are 600x450; the label runs over the top edge, in the middle.
    assert!((125..=140).contains(&(MDJ_LABEL_W * 100 / MDJ_LABEL_H)));
    assert_eq!(MDJ_LABEL_Y, 85);
    assert_eq!(MDJ_LABEL_X + MDJ_LABEL_W, 274 - MDJ_LABEL_X);
    // The same box and board as the Genesis cart.
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (274, 269));
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (274, 269));
}

#[test]
fn cart_studio_offers_both_shapes_and_the_choice_wins() {
    use slot_store::{Outline, ShellChoice};
    let mut c = cart(Platform::Md, "Neon Courier (Japan).md");
    assert_eq!(
        slot_ui::shape_choices(&c),
        Some(
            &[
                Outline::Genesis,
                Outline::MegaDrive,
                Outline::GenesisEa,
                Outline::GenesisAccolade,
                Outline::GenesisCodemasters,
                Outline::GenesisVr,
                Outline::GenesisSk,
            ][..]
        )
    );
    let auto = ShellChoice::parse("auto 242427 solid").expect("a shell");
    c.shell = Some(ShellChoice {
        outline: Outline::Genesis,
        ..auto
    });
    assert_eq!(mould_of(&c), Mould::Md);
    let mut us = cart(Platform::Md, "Neon Courier (USA).md");
    us.shell = Some(ShellChoice {
        outline: Outline::MegaDrive,
        ..auto
    });
    assert_eq!(mould_of(&us), Mould::Mdj);
    assert_eq!(
        slot_ui::shape_choices(&cart(Platform::Sega32x, "A.32x")),
        None
    );
}

#[test]
fn a_32x_cart_sits_on_the_genesis_shelf_and_docks_in_the_32x() {
    assert_eq!(Platform::Sega32x.shelf(), Platform::Md);
    assert_eq!(Platform::Md.shelf(), Platform::Md);
    // The two share a box, so the shelf shows both at one size.
    assert_eq!(cart_box(Platform::Sega32x), cart_box(Platform::Md));
    // Docked, the cart's lower part is behind the 32X, which is wider than the cart and
    // stands with its foot where the cart's was.
    let canvas = slot_gfx::Canvas { w: 800.0, h: 720.0 };
    let bx = [263.0, 400.0, 274.0, 172.0];
    let mut out = Vec::new();
    slot_ui::draw_docked_in(
        slot_ui::Dock::Sega32x,
        canvas,
        bx,
        slot_gfx::TexId::from_raw(1),
        slot_gfx::TexId::from_raw(2),
        1.0,
        1.0,
        &mut out,
    );
    let adapter = out
        .iter()
        .find_map(|d| match d {
            slot_gfx::Draw::Tex {
                x, y, w, h, tex, ..
            } if *tex == slot_gfx::TexId::from_raw(2) => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .expect("the 32X is drawn");
    assert!(adapter.2 > bx[2], "wider than the cart");
    assert!((adapter.0 + adapter.2 / 2.0 - (bx[0] + bx[2] / 2.0)).abs() < 0.01);
    assert!((adapter.1 + adapter.3 - (bx[1] + bx[3])).abs() < 0.01);
    // On the shelf nothing has moved and the 32X isn't there.
    let mut out = Vec::new();
    slot_ui::draw_docked_in(
        slot_ui::Dock::Sega32x,
        canvas,
        bx,
        slot_gfx::TexId::from_raw(1),
        slot_gfx::TexId::from_raw(2),
        0.0,
        1.0,
        &mut out,
    );
    assert!(out.iter().all(
        |d| !matches!(d, slot_gfx::Draw::Tex { tex, .. } if *tex == slot_gfx::TexId::from_raw(2))
    ));
}

/// Docked, only the 32X's stem goes into the console's slot: its head (and the cart in it)
/// are drawn again over the slot's front, and nothing of a Satellaview adapter is.
#[test]
fn only_the_32x_stem_goes_into_the_slot() {
    let canvas = slot_gfx::Canvas { w: 800.0, h: 720.0 };
    let bx = [263.0, 400.0, 274.0, 172.0];
    let (pack, adapter) = (slot_gfx::TexId::from_raw(1), slot_gfx::TexId::from_raw(2));
    let mut out = Vec::new();
    slot_ui::draw_docked_front(
        slot_ui::Dock::Sega32x,
        canvas,
        bx,
        pack,
        adapter,
        1.0,
        1.0,
        &mut out,
    );
    let head = out
        .iter()
        .find_map(|d| match d {
            slot_gfx::Draw::Part { tex, uv, .. } if *tex == adapter => Some(uv[3]),
            _ => None,
        })
        .expect("the 32X's head is drawn in front");
    let want = slot_ui::X32A_HEAD_FOOT as f32 / slot_ui::X32A_H as f32;
    assert!((head - want).abs() < 1e-4, "{head}");
    assert!(out
        .iter()
        .any(|d| matches!(d, slot_gfx::Draw::Part { tex, .. } if *tex == pack)));
    let mut out = Vec::new();
    slot_ui::draw_docked_front(
        slot_ui::Dock::Satellaview,
        canvas,
        bx,
        pack,
        adapter,
        1.0,
        1.0,
        &mut out,
    );
    assert!(out.is_empty());
}

/// The user (2026-12-16): the SNES, N64, Genesis and Master System carts looked small beside
/// the Game Boy's on their shelves; they are shown larger, the NES's and handhelds' as drawn.
#[test]
fn home_console_carts_are_shown_larger_on_their_shelves() {
    use slot_store::Platform;
    use slot_ui::{cart_box, shelf_boost};
    for p in [Platform::Gb, Platform::Gba, Platform::Nes, Platform::Tg16] {
        assert_eq!(shelf_boost(p), 1.0, "{p:?}");
    }
    let gb = cart_box(Platform::Gb);
    for p in [
        Platform::Snes,
        Platform::N64,
        Platform::Md,
        Platform::Sms,
        Platform::Sega32x,
    ] {
        let k = shelf_boost(p);
        assert!(k > 1.0, "{p:?}");
        let (w, h) = cart_box(p);
        // The cart itself (its box is as tall as its system's tallest) is still no taller
        // than a Game Boy pak, and no wider than about one and a half.
        let h = h - slot_ui::mould_top(slot_ui::mould_for(p));
        assert!(h as f32 * k < gb.1 as f32, "{p:?}");
        assert!(w as f32 * k < gb.0 as f32 * 1.35, "{p:?}");
    }
}
