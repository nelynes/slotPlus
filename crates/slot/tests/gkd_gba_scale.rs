use slot::video_mode::gba_sizing;
use slot_gfx::Sizing;
use slot_store::Scale;

#[test]
fn the_gkd_gba_scales_are_integer_integer_plus_and_full_screen_kept_in_shape() {
    assert_eq!(gba_sizing(Scale::Integer, true), Sizing::Integer);
    assert_eq!(gba_sizing(Scale::IntegerPlus, true), Sizing::IntegerPlus);
    assert_eq!(gba_sizing(Scale::FullScreen, true), Sizing::Fit);
    assert_eq!(
        gba_sizing(Scale::Fit, true),
        Sizing::Band,
        "an older Fit draws as Integer"
    );
}

#[test]
fn the_h700_gba_scales_are_unchanged() {
    assert_eq!(gba_sizing(Scale::Fit, false), Sizing::Band);
    assert_eq!(gba_sizing(Scale::Integer, false), Sizing::Integer);
    assert_eq!(gba_sizing(Scale::FullScreen, false), Sizing::Panel);
    assert_eq!(gba_sizing(Scale::IntegerPlus, false), Sizing::Integer);
}

#[test]
fn integer_plus_is_saved_by_name() {
    assert_eq!(Scale::IntegerPlus.name(), "integer-plus");
    assert_eq!(Scale::parse("integer-plus"), Some(Scale::IntegerPlus));
}

#[test]
fn integer_plus_has_a_cyan_plus() {
    let face = slot_ui::quick_value_face_of(slot_ui::QuickValue::IntegerPlus, true);
    let plain = slot_ui::quick_value_face("Integer+", true);
    assert_eq!((face.w, face.h), (plain.w, plain.h));
    let cyan = |rgba: &[u8]| {
        rgba.chunks(4)
            .filter(|p| p[3] > 0 && p[..3] == slot_ui::PLUS_INK)
            .count()
    };
    assert!(cyan(&face.rgba) > 20, "no cyan plus");
    assert_eq!(cyan(&plain.rgba), 0);
    // "Integer" itself stays white: the left three quarters hold no cyan.
    let w = face.w as usize;
    let left: Vec<u8> = face
        .rgba
        .chunks(w * 4)
        .flat_map(|row| row[..w * 3].to_vec())
        .collect();
    assert_eq!(cyan(&left), 0, "cyan inside the word");
}
