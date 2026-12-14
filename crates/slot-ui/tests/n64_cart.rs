//! slotPlus (GKD): the N64 Game Pak: its label well, board, stickers and colours.

use slot_store::{Cart, Platform};
use slot_ui::{cart_box, mould_of, Mould, N64_LABEL_H, N64_LABEL_W, N64_LABEL_X, N64_LABEL_Y};

fn cart(name: &str) -> Cart {
    Cart {
        platform: Platform::N64,
        stem: name.trim_end_matches(".z64").into(),
        rom: format!("Games/N64/{name}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

#[test]
fn an_n64_cart_is_drawn_from_its_own_mould_with_a_tall_label() {
    let c = cart("Super Mario 64 (USA).z64");
    assert_eq!(mould_of(&c), Mould::N64);
    assert_eq!(cart_box(Platform::N64), (304, 196));
    assert!(N64_LABEL_H > N64_LABEL_W, "the label is taller than wide");
    // The label scans are 522x600.
    assert_eq!(N64_LABEL_W * 600 / N64_LABEL_H, 521);
    // The label sits on the raised middle, clear of the seams either side (70 and 234).
    assert!(N64_LABEL_X > 70 && N64_LABEL_X + N64_LABEL_W < 234);
    assert!(N64_LABEL_Y + N64_LABEL_H < 196);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (304, 196));
}

#[test]
fn both_stickers_fit_on_the_back_above_the_board() {
    let c = cart("Super Mario 64 (USA).z64");
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).expect("a play-time spot");
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).expect("an achievements spot");
    assert!(play.0 + slot_ui::shelf_life::STICKER_W + 8 <= gold.0);
    // Above the board, which starts 72 down.
    assert!(play.1 + 26 <= 72 && gold.1 + 26 <= 72);
}

#[test]
fn most_carts_are_grey_and_a_few_games_have_their_own_colour() {
    let grey = slot_ui::default_shell(&cart("Super Mario 64 (USA).z64")).colour;
    let zelda =
        slot_ui::default_shell(&cart("Legend of Zelda, The - Ocarina of Time (USA).z64")).colour;
    let turok = slot_ui::default_shell(&cart("Turok 2 - Seeds of Evil (USA).z64")).colour;
    assert!(
        grey[0].abs_diff(grey[2]) < 16,
        "the usual cart is grey: {grey:?}"
    );
    assert!(zelda[0] > zelda[2] + 60, "Zelda's cart is gold: {zelda:?}");
    assert!(turok[0] < 0x40, "Turok 2's cart is black: {turok:?}");
}
