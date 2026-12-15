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
    assert_eq!(cart_box(Platform::Md), (274, 172));
    // The label scans are 600x469.
    assert_eq!(MD_LABEL_W * 469 / MD_LABEL_H, 599);
    // It runs over the top edge, sits in the middle, and stops short of the foot.
    assert_eq!(MD_LABEL_Y, 0);
    assert_eq!(MD_LABEL_X + MD_LABEL_W, 274 - MD_LABEL_X);
    assert!(MD_LABEL_H < 172);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (274, 172));
}

#[test]
fn a_32x_cart_wears_the_genesis_cart_for_now() {
    let c = cart(Platform::Sega32x, "Star Drift.32x");
    assert_eq!(mould_of(&c), Mould::Md);
    assert_eq!(mould_for(Platform::Sega32x), Mould::Md);
}

#[test]
fn the_cart_opens_and_is_black_inside_and_out() {
    assert!(slot_ui::shows_board_alone(Platform::Md));
    assert!(slot_ui::shows_board_alone(Platform::Sega32x));
    let c = cart(Platform::Md, "Jungle Dash.md");
    let shell = slot_ui::default_shell(&c).colour;
    assert!(shell.iter().all(|&v| v < 0x40), "a black cart: {shell:?}");
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (274, 172));
    let i = ((40 * back.w + 30) * 4) as usize;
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
    assert!(play.1 + h <= 80 && gold.1 + h <= 80);
}
