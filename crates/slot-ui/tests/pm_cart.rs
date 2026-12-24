use slot_store::{Cart, Platform};
use slot_ui::{
    bare_face, cart_backing_of, cart_box, cart_face, cart_face_with, cart_interior, is_clear,
    label_size, label_well, mould_of, mould_shadow, seated_box, shelf_shape, Mould, PM_CART_H,
    PM_CART_W, PM_LABEL_H, PM_LABEL_W,
};

fn cart() -> Cart {
    Cart {
        platform: Platform::Pm,
        stem: "Puzzle".into(),
        rom: "Games/PokeMini/Puzzle.min".into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

fn at(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * PM_CART_W + x) * 4) as usize;
    rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn a_pokemon_mini_cart_has_its_own_shape() {
    let c = cart();
    assert_eq!(mould_of(&c), Mould::Pm);
    assert_eq!(cart_box(Platform::Pm), (PM_CART_W, PM_CART_H));
    assert_eq!(label_size(&c), (PM_LABEL_W, PM_LABEL_H));
    assert_eq!(seated_box(Platform::Pm), (240, 210));
    for face in [
        cart_face(&c),
        cart_interior(&c),
        cart_backing_of(&c),
        mould_shadow(Mould::Pm),
    ] {
        assert_eq!((face.w, face.h), (PM_CART_W, PM_CART_H));
    }
}

#[test]
fn its_plastic_is_clear() {
    assert!(is_clear(&cart()));
    assert_eq!(shelf_shape(&cart()), (None, true));
}

#[test]
fn a_label_is_cut_to_the_wells_round_corners() {
    let c = cart();
    let red = [0xff, 0, 0, 0xff].repeat((PM_LABEL_W * PM_LABEL_H) as usize);
    let face = cart_face_with(&c, Some(red));
    let bare = bare_face(&c);
    let [x, y, w, h] = label_well(&c);
    for (cx, cy) in [(x, y + h - 1), (x + w - 1, y + h - 1)] {
        assert_eq!(at(&face.rgba, cx, cy), at(&bare.rgba, cx, cy));
    }
    let middle = at(&face.rgba, x + w / 2, y + h / 2);
    assert!(
        middle[0] > 150 && middle[1] < 80 && middle[3] == 255,
        "{middle:?}"
    );
}
