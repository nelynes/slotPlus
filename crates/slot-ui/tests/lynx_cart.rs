use slot_store::{Cart, Platform};
use slot_ui::{
    cart_backing_of, cart_box, cart_face, cart_interior, is_clear, label_size, mould_of,
    mould_shadow, seated_box, shelf_shape, Mould, LYNX_CART_H, LYNX_CART_W, LYNX_LABEL_H,
    LYNX_LABEL_W,
};

fn cart() -> Cart {
    Cart {
        platform: Platform::Lynx,
        stem: "Puzzle".into(),
        rom: "Games/Lynx/Puzzle.lnx".into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

fn at(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * LYNX_CART_W + x) * 4) as usize;
    rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn a_lynx_cart_has_its_own_shape() {
    let c = cart();
    assert_eq!(mould_of(&c), Mould::Lynx);
    assert_eq!(cart_box(Platform::Lynx), (LYNX_CART_W, LYNX_CART_H));
    assert_eq!(label_size(&c), (LYNX_LABEL_W, LYNX_LABEL_H));
    assert_eq!(seated_box(Platform::Lynx), (240, 252));
    for face in [
        cart_face(&c),
        cart_interior(&c),
        cart_backing_of(&c),
        mould_shadow(Mould::Lynx),
    ] {
        assert_eq!((face.w, face.h), (LYNX_CART_W, LYNX_CART_H));
    }
}

#[test]
fn its_plastic_is_solid_and_its_contacts_are_gold() {
    let c = cart();
    assert!(!is_clear(&c));
    assert_eq!(shelf_shape(&c), (None, false));
    let face = cart_face(&c);
    let y = LYNX_CART_H * 91 / 100;
    let gold = (0..LYNX_CART_W)
        .map(|x| at(&face.rgba, x, y))
        .filter(|p| p[0] > 140 && p[2] < 110)
        .count();
    assert!(gold > 100, "{gold}");
}
