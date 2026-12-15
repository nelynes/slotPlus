//! slotPlus (GKD): the Master System cartridge: its label strip, board, sockets and stickers.

use slot_store::{Cart, Platform};
use slot_ui::{
    cart_box, mould_for, mould_of, Mould, SMS_LABEL_H, SMS_LABEL_W, SMS_LABEL_X, SMS_LABEL_Y,
    SMS_SEATS,
};

fn cart(name: &str) -> Cart {
    Cart {
        platform: Platform::Sms,
        stem: name.trim_end_matches(".sms").into(),
        rom: format!("Games/SMS/{name}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

#[test]
fn a_master_system_cart_is_drawn_from_its_own_mould_with_a_strip_label() {
    let c = cart("Forest Quest.sms");
    assert_eq!(mould_of(&c), Mould::Sms);
    assert_eq!(mould_for(Platform::Sms), Mould::Sms);
    assert_eq!(cart_box(Platform::Sms), (272, 178));
    // The label scans are 600x87.
    assert_eq!(SMS_LABEL_W * 87 / SMS_LABEL_H, 601);
    // A strip along the top edge, inside the cart's sides, above the ridges (46 down).
    assert!(SMS_LABEL_X + SMS_LABEL_W <= 272 - SMS_LABEL_X);
    assert!(SMS_LABEL_Y + SMS_LABEL_H < 46);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (272, 178));
}

#[test]
fn the_cart_is_black_inside_and_out() {
    let c = cart("Forest Quest.sms");
    let shell = slot_ui::default_shell(&c).colour;
    assert!(shell.iter().all(|&v| v < 0x40), "a black cart: {shell:?}");
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (272, 178));
    // The back plastic above the board, between the wall and the first sticker.
    let i = ((24 * back.w + 30) * 4) as usize;
    assert!(
        back.rgba[i..i + 3].iter().all(|&v| v < 0x60),
        "the inside is black too: {:?}",
        &back.rgba[i..i + 3]
    );
}

#[test]
fn both_sockets_sit_on_the_board_under_the_rom() {
    let (sw, sh) = SMS_SEATS.socket_size;
    let mut last = 0.0;
    for place in 0..2 {
        let (u, v) = SMS_SEATS.socket_uv(place, 2);
        // The board runs from 30 to 242 across; the ROM's legs end 88 down and the contacts
        // start 158 down.
        assert!(
            u >= 30.0 && u + sw <= 242.0,
            "socket {place} is on the board"
        );
        assert!(
            v >= 88.0 && v + sh <= 158.0,
            "socket {place} clears the ROM and contacts"
        );
        assert!(u >= last, "the sockets don't overlap");
        last = u + sw;
    }
}

#[test]
fn both_stickers_fit_on_the_back_above_the_board() {
    let c = cart("Forest Quest.sms");
    let back = slot_ui::board_face(&c);
    let play = slot_ui::shelf_life::sticker_at(&c, &back).expect("a play-time spot");
    let gold = slot_ui::shelf_life::gold_sticker_at(&c, &back).expect("an achievements spot");
    assert!(play.0 + slot_ui::shelf_life::STICKER_W + 8 <= gold.0);
    // Above the board, which starts 42 down.
    assert!(
        play.1 + slot_ui::shelf_life::STICKER_H <= 42
            && gold.1 + slot_ui::shelf_life::STICKER_H <= 42
    );
}
