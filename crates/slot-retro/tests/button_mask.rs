use slot_retro::ButtonMask;

#[test]
fn without_select_lets_go_of_select_and_nothing_else() {
    let held = ButtonMask::SELECT
        | ButtonMask::START
        | ButtonMask::UP
        | ButtonMask::A
        | ButtonMask::B
        | ButtonMask::L
        | ButtonMask::R;
    let rest = held & !ButtonMask::SELECT;
    assert_eq!(ButtonMask(held).without_select(), ButtonMask(rest));
    assert_eq!(ButtonMask(rest).without_select(), ButtonMask(rest));
    assert_eq!(ButtonMask::default().without_select(), ButtonMask(0));
}

#[test]
fn the_lynxs_options_trade_places_and_nothing_else_moves() {
    let rest = ButtonMask::A | ButtonMask::UP | ButtonMask::START | ButtonMask::SELECT;
    for (held, seen) in [
        (ButtonMask::L, ButtonMask::R),
        (ButtonMask::R, ButtonMask::L),
        (ButtonMask::L | ButtonMask::R, ButtonMask::L | ButtonMask::R),
        (0, 0),
    ] {
        assert_eq!(
            ButtonMask(held | rest).lynx_options(),
            ButtonMask(seen | rest)
        );
    }
}
