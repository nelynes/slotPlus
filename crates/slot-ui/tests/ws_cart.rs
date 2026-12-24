use slot_store::{Cart, Platform};
use slot_ui::{
    cart_backing_of, cart_box, cart_face, cart_interior, is_clear, label_size, label_well,
    mould_of, seated_box, shelf_shape, Mould, OUT_W, WS_CART_H, WS_CART_W, WS_LABEL_H, WS_LABEL_W,
};

fn cart(file: &str) -> Cart {
    Cart {
        platform: Platform::Ws,
        stem: "Gunpey".into(),
        rom: format!("Games/WS/{file}").into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

fn at(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * WS_CART_W + x) * 4) as usize;
    rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn a_wonderswan_cart_has_its_own_shape() {
    let c = cart("Gunpey.ws");
    assert_eq!(mould_of(&c), Mould::Ws);
    assert_eq!(cart_box(Platform::Ws), (WS_CART_W, WS_CART_H));
    assert_eq!(label_size(&c), (WS_LABEL_W, WS_LABEL_H));
    let [x, y, w, h] = label_well(&c);
    assert!(x + w <= WS_CART_W && y + h <= WS_CART_H);
    let face = cart_face(&c);
    assert_eq!((face.w, face.h), (WS_CART_W, WS_CART_H));
    let (sw, sh) = seated_box(Platform::Ws);
    assert!(sw < OUT_W && sw * WS_CART_H / WS_CART_W <= sh + 1);
}

#[test]
fn a_mono_game_is_black_and_a_color_game_is_clear() {
    let mono = cart("Gunpey.ws");
    assert!(!is_clear(&mono));
    assert_eq!(shelf_shape(&mono), (None, false));
    let color = cart("Gunpey EX.WSC");
    assert!(is_clear(&color));
    assert_eq!(shelf_shape(&color), (None, true));
    for face in [cart_interior(&color), cart_backing_of(&color)] {
        assert_eq!((face.w, face.h), (WS_CART_W, WS_CART_H));
    }
}

#[test]
fn the_contacts_stay_gold_whatever_the_plastic() {
    let mut c = cart("Gunpey.ws");
    let contacts = |c: &Cart| {
        let face = cart_face(c);
        (24..328)
            .map(|x| at(&face.rgba, x, 190))
            .collect::<Vec<_>>()
    };
    let black = contacts(&c);
    assert!(black.iter().any(|p| p[0] > 120 && p[0] > p[2] + 50));
    c.shell = Some(slot_store::ShellChoice {
        outline: slot_store::Outline::Auto,
        colour: [0x20, 0x40, 0xd0],
        finish: slot_store::ShellFinish::Solid,
    });
    assert_eq!(contacts(&c), black);
}
