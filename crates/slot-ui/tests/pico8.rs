//! slotPlus 3.3: a PICO-8 cart's face is its own label, name and author.

use slot_store::{Cart, Platform};
use slot_ui::{PICO8_LABEL_W, PICO8_LABEL_X, PICO8_LABEL_Y};

fn cart_at(rom: std::path::PathBuf) -> Cart {
    // As the shelf's scan makes it: `name.p8.png`'s stem is `name.p8`.
    let stem = rom.file_stem().unwrap().to_string_lossy().into_owned();
    Cart {
        platform: Platform::Pico8,
        stem: stem.clone(),
        rom,
        label: None,
        code: String::new(),
        shell: None,
        title: stem,
        tags: Vec::new(),
    }
}

/// A `.p8` text cart: its code opens with the name and author, and its label is red (8)
/// with one blue (c) pixel at the top left.
fn text_cart(dir: &std::path::Path) -> std::path::PathBuf {
    let mut text = String::from(
        "pico-8 cartridge // http://www.pico-8.com\nversion 41\n__lua__\n\
         -- star hop\n-- by someone\nfunction _draw() end\n__label__\n",
    );
    for y in 0..128 {
        let row: String = (0..128)
            .map(|x| if (x, y) == (0, 0) { 'c' } else { '8' })
            .collect();
        text.push_str(&row);
        text.push('\n');
    }
    let path = dir.join("star_hop.p8");
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn a_pico8_carts_label_shows_its_picture_in_the_window() {
    let dir = tempfile::tempdir().unwrap();
    let cart = cart_at(text_cart(dir.path()));
    let face = slot_ui::cart_face(&cart);
    assert_eq!((face.w, face.h), (264, 336));
    // The window's middle is the label's red.
    let (x, y) = (
        PICO8_LABEL_X + PICO8_LABEL_W / 2,
        PICO8_LABEL_Y + PICO8_LABEL_W / 2,
    );
    let i = ((y * face.w + x) * 4) as usize;
    let px = &face.rgba[i..i + 3];
    assert!(
        px[0] > 200 && px[1] < 60 && px[2] < 110,
        "red in the window, not {px:?}"
    );
}

#[test]
fn a_pico8_carts_name_is_the_one_its_code_gives() {
    let dir = tempfile::tempdir().unwrap();
    let cart = cart_at(text_cart(dir.path()));
    assert_eq!(slot_ui::label_text(&cart), "star hop");
    let read = slot_ui::pico8::read(&cart.rom);
    assert_eq!(read.author.as_deref(), Some("by someone"));
}

#[test]
fn a_pico8_cart_that_names_nothing_goes_by_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Mystery Game.p8");
    std::fs::write(&path, "__lua__\nx=1\n").unwrap();
    let cart = cart_at(path);
    assert_eq!(slot_ui::label_text(&cart), "Mystery Game");
    let picture = dir.path().join("Other Game.p8.png");
    std::fs::write(&picture, b"not a png").unwrap();
    assert_eq!(slot_ui::label_text(&cart_at(picture)), "Other Game");
    // Still a whole face, with an empty window.
    let face = slot_ui::cart_face(&cart);
    assert_eq!(face.rgba.len(), (face.w * face.h * 4) as usize);
}

#[test]
fn only_p8_and_p8_png_files_are_pico8_carts() {
    let p = Platform::Pico8;
    for yes in ["a.p8", "A.P8", "celeste.p8.png", "x.P8.PNG"] {
        assert!(p.accepts(std::path::Path::new(yes)), "{yes}");
    }
    for no in ["label.png", ".p8.png", "a.p8.txt", "a.png"] {
        assert!(!p.accepts(std::path::Path::new(no)), "{no}");
    }
}

/// The play-time sticker on an opened PICO-8 cart sits clear of the board's two sockets, and
/// on the board.
#[test]
fn the_play_sticker_stays_clear_of_the_pico8_sockets() {
    use slot_ui::shelf_life::{self, STICKER_H, STICKER_W};
    use slot_ui::{board_face, PICO8_SEATS};
    let d = tempfile::tempdir().unwrap();
    let cart = cart_at(d.path().join("star.p8"));
    let back = board_face(&cart);
    let (x, y) = shelf_life::sticker_at(&cart, &back).expect("a spot on the board");
    let (sx0, sy0) = (x as f32, y as f32);
    let (sx1, sy1) = (sx0 + STICKER_W as f32, sy0 + STICKER_H as f32);
    let (w, h) = PICO8_SEATS.socket_size;
    for u in PICO8_SEATS.socket_u {
        let v = PICO8_SEATS.socket_v;
        let apart = sx1 <= u || sx0 >= u + w || sy1 <= v || sy0 >= v + h;
        assert!(apart, "the sticker at {x},{y} covers the socket at {u},{v}");
    }
    assert!(x + STICKER_W <= back.w && y + STICKER_H <= back.h);
}

/// The Splore cart stands out from the light grey PICO-8 carts in clear blue, unless the
/// player picks another shell for it.
#[test]
fn splore_is_blue_unless_picked_otherwise() {
    use slot_ui::{shell_for, Finish};
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Bios")).unwrap();
    std::fs::write(d.path().join("Bios/pico8_64"), b"").unwrap();
    std::fs::write(d.path().join("Bios/pico8.dat"), b"").unwrap();
    let mut splore = slot_store::pico8::splore_cart(d.path()).unwrap();
    let blue = shell_for(&splore);
    assert_eq!(blue.colour, [0x2f, 0x5c, 0xc0]);
    assert_eq!(blue.finish, Finish::Translucent);
    let other = shell_for(&cart_at(d.path().join("star.p8")));
    assert_ne!(other.colour, blue.colour);
    splore.shell = slot_store::ShellChoice::parse("auto ff0000 solid");
    assert_eq!(shell_for(&splore).colour, [0xff, 0, 0]);
}
