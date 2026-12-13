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
    assert_eq!(cart_box(Platform::Snes), (304, 192));
    // The art set's US scans are 600x257.
    assert_eq!(SNES_LABEL_W * 257 / SNES_LABEL_H, 602);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (304, 192));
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
    assert!(play.1 + 26 <= 58 && gold.1 + 26 <= 58);
}

#[test]
fn japan_and_europe_wear_the_rounded_super_famicom_cart_with_its_wider_label() {
    for name in [
        "Hoshi no Kirby - Super Deluxe (Japan).sfc",
        "International Superstar Soccer (Europe).sfc",
        "BS Zelda no Densetsu (Japan).bs",
    ] {
        assert_eq!(mould_of(&cart(name)), Mould::Sfc, "{name}");
    }
    assert_eq!(mould_of(&cart("Super Metroid (Japan, USA) (En).sfc")), Mould::Snes);
    // Japan's and Europe's scans are 600x209.
    assert_eq!(SFC_LABEL_W * 209 / SFC_LABEL_H, 598);
    let c = cart("Hoshi no Kirby - Super Deluxe (Japan).sfc");
    assert_eq!(slot_ui::house_label::size_for(&c).0 * 100 / slot_ui::house_label::size_for(&c).1, 286);
    let back = slot_ui::board_face(&c);
    assert!(slot_ui::shelf_life::sticker_at(&c, &back).is_some());
    assert_ne!(slot_ui::shell_for(&c), slot_ui::shell_for(&cart("Chrono Trigger (USA).sfc")));
}
