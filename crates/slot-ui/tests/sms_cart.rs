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
    // The box is as tall as Japan's taller cart; this one stands in its foot.
    assert_eq!(cart_box(Platform::Sms), (272, 314));
    assert_eq!(slot_ui::mould_top(Mould::Sms), 140);
    // The label scans are 600x87.
    assert!((595..=610).contains(&(SMS_LABEL_W * 87 / SMS_LABEL_H)));
    // A strip along the top edge, inside the cart's sides, above the ridges (46 down).
    assert!(SMS_LABEL_X + SMS_LABEL_W <= 272 - SMS_LABEL_X);
    assert!(SMS_LABEL_Y >= 140 && SMS_LABEL_Y + SMS_LABEL_H < 140 + 46);
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (272, 314));
}

#[test]
fn the_cart_is_black_inside_and_out() {
    let c = cart("Forest Quest.sms");
    let shell = slot_ui::default_shell(&c).colour;
    assert!(shell.iter().all(|&v| v < 0x40), "a black cart: {shell:?}");
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (272, 314));
    // The back plastic above the board, between the wall and the first sticker.
    let i = (((136 + 24) * back.w + 30) * 4) as usize;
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
            v >= 136.0 + 88.0 && v + sh <= 136.0 + 158.0,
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
        play.1 + slot_ui::shelf_life::STICKER_H <= 136 + 42
            && gold.1 + slot_ui::shelf_life::STICKER_H <= 136 + 42
    );
}

/// A game on a 32 KB file, named as a release for Japan, the USA or Europe.
fn card(dir: &std::path::Path, name: &str) -> Cart {
    let rom = dir.join(name);
    std::fs::write(&rom, vec![0u8; 32 * 1024]).unwrap();
    Cart { rom, ..cart(name) }
}

#[test]
fn a_small_licensed_game_comes_on_a_white_sega_card() {
    let d = tempfile::tempdir().unwrap();
    let c = card(d.path(), "Teddy Boy (USA, Europe, Brazil) (En).sms");
    assert_eq!(mould_of(&c), Mould::SmsCard);
    // It stands in the cartridge's box, and its label is printed on the card.
    assert_eq!(Mould::SmsCard.size(), Mould::Sms.size());
    assert!(slot_ui::label_on_card(Mould::SmsCard));
    let face = slot_ui::cart_face(&c);
    assert_eq!((face.w, face.h), (272, 314));
    // The label is the shape of Japan's 600x492 scans.
    assert_eq!(
        slot_ui::SMSCARD_LABEL_W * 492 / slot_ui::SMSCARD_LABEL_H,
        600
    );
    let shell = slot_ui::default_shell(&c).colour;
    assert!(shell.iter().all(|&v| v > 0xd0), "a white card: {shell:?}");
    // The contacts are at its foot, so it goes in without turning over, as a cartridge.
    assert!(!slot_ui::inserts_turned(&c));
    // Korea's small games and homebrew came on cartridges.
    // (Super Arkanoid's was the taller cart Japan's games came in.)
    assert_eq!(
        mould_of(&card(d.path(), "Super Arkanoid (Korea) (En).sms")),
        Mould::SmsJp
    );
    assert_eq!(
        mould_of(&card(d.path(), "Pong (World) (v1.3).sms")),
        Mould::Sms
    );
}

#[test]
fn the_shape_can_be_chosen_in_cart_studio() {
    use slot_store::{Outline, ShellChoice};
    let d = tempfile::tempdir().unwrap();
    let mut c = card(d.path(), "Hang On (Japan) (En).sms");
    assert_eq!(
        slot_ui::shape_choices(&c),
        Some(
            &[
                Outline::MasterSystem,
                Outline::MasterSystemJapan,
                Outline::SegaCard
            ][..]
        )
    );
    c.shell = ShellChoice::parse("mastersystem 26262a solid");
    assert_eq!(mould_of(&c), Mould::Sms);
    let mut big = cart("Forest Quest.sms");
    big.shell = ShellChoice::parse("segacard ecebe6 solid");
    assert_eq!(mould_of(&big), Mould::SmsCard);
}

#[test]
fn a_card_board_has_its_sockets_one_above_the_other_on_the_card() {
    let d = tempfile::tempdir().unwrap();
    let c = card(d.path(), "Hang On (Japan) (En).sms");
    let seats = slot_ui::seats_for_cart(&c, None);
    let (sw, sh) = seats.socket_size;
    let mut last = 0.0;
    for place in 0..2 {
        let (u, v) = seats.socket_uv(place, 2);
        // On the card, which runs from 80 to 192 across.
        assert!(u >= 82.0 && u + sw <= 190.0, "socket {place} at {u}");
        // Under the ROM (which ends 20 down), each under the last, above the contacts (152).
        assert!(
            v >= 136.0 + 20.0 && v >= last && v + sh < 136.0 + 152.0,
            "socket {place} at {v}"
        );
        last = v + sh;
        let (cu, cv) = seats.chip_uv(place, 2);
        assert!(cu > u && cv > v, "the chip sits in socket {place}");
    }
    let back = slot_ui::board_face(&c);
    assert_eq!((back.w, back.h), (272, 314));
}
