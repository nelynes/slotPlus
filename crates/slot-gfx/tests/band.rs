use slot_gfx::Canvas;

#[test]
fn the_480_band_is_centred_unless_it_rests_on_the_footer() {
    let gkd = Canvas::of((1600, 1440));
    assert_eq!((gkd.w, gkd.h), (800.0, 720.0));
    assert_eq!(gkd.spare_y(), 240.0);
    assert_eq!(Canvas::inset_for(gkd.spare_y(), false), 120.0);
    assert_eq!(Canvas::inset_for(gkd.spare_y(), true), 240.0);
}

#[test]
fn a_canvas_with_no_spare_rows_is_the_same_either_way() {
    let sp = Canvas::of((1440, 960));
    assert_eq!(sp.spare_y(), 0.0);
    assert_eq!(Canvas::inset_for(0.0, true), Canvas::inset_for(0.0, false));
}

#[test]
fn the_band_is_centred_by_default() {
    assert!(!slot_gfx::low_band());
    assert_eq!(Canvas::of((720, 720)).inset_y(), 120.0);
}
