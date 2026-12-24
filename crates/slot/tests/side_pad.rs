use slot::input::SidePad;
use slot_input::{Btn, RawEvent};
use slot_retro::ButtonMask as B;
use slot_store::Core;

fn down(pad: &mut SidePad, b: Btn, on_side: bool) -> Option<Btn> {
    match pad.take(RawEvent::Down(b), on_side) {
        Some(RawEvent::Down(b)) => Some(b),
        None => None,
        other => panic!("{other:?}"),
    }
}

fn up(pad: &mut SidePad, b: Btn, on_side: bool) -> Option<Btn> {
    match pad.take(RawEvent::Up(b), on_side) {
        Some(RawEvent::Up(b)) => Some(b),
        None => None,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_game_held_level_keeps_every_button() {
    let mut pad = SidePad::default();
    for b in [Btn::Start, Btn::Select, Btn::R1, Btn::R2, Btn::X, Btn::Y] {
        assert_eq!(down(&mut pad, b, false), Some(b));
        assert_eq!(pad.mask(Core::Lynx), 0);
        assert_eq!(up(&mut pad, b, false), Some(b));
    }
}

#[test]
fn on_its_side_start_select_and_the_right_shoulders_are_the_games_buttons() {
    for (b, ws, lynx) in [
        (Btn::Select, B::DOWN, B::A),
        (Btn::Start, B::LEFT, B::B),
        (Btn::R1, B::RIGHT, B::L),
        (Btn::R2, B::UP, B::R),
    ] {
        let mut pad = SidePad::default();
        assert_eq!(down(&mut pad, b, true), None);
        assert_eq!(pad.mask(Core::Cygne), ws);
        assert_eq!(pad.mask(Core::Lynx), lynx);
        assert_eq!(up(&mut pad, b, true), None);
        assert_eq!(pad.mask(Core::Cygne), 0);
    }
}

#[test]
fn on_its_side_x_y_and_l1_stand_in_for_the_buttons_the_game_took() {
    let mut pad = SidePad::default();
    for (b, seen) in [
        (Btn::Y, Btn::Start),
        (Btn::L1, Btn::R2),
        (Btn::A, Btn::A),
        (Btn::X, Btn::Select),
    ] {
        assert_eq!(down(&mut pad, b, true), Some(seen));
        assert_eq!(up(&mut pad, b, true), Some(seen));
    }
}

#[test]
fn a_shortcut_led_by_select_or_menu_still_works_on_its_side() {
    for lead in [Btn::X, Btn::Menu] {
        let mut pad = SidePad::default();
        down(&mut pad, lead, true);
        for b in [Btn::R1, Btn::L1, Btn::Y, Btn::Start] {
            assert_eq!(down(&mut pad, b, true), Some(b), "{lead:?} {b:?}");
            assert_eq!(up(&mut pad, b, true), Some(b), "{lead:?} {b:?}");
        }
    }
}

#[test]
fn a_button_goes_up_as_what_it_went_down_as() {
    let mut pad = SidePad::default();
    down(&mut pad, Btn::X, true);
    assert_eq!(up(&mut pad, Btn::X, false), Some(Btn::Select));
    down(&mut pad, Btn::Select, false);
    assert_eq!(up(&mut pad, Btn::Select, true), Some(Btn::Select));
    down(&mut pad, Btn::R1, true);
    assert_eq!(up(&mut pad, Btn::R1, false), None);
    assert_eq!(pad.mask(Core::Lynx), 0);
}
