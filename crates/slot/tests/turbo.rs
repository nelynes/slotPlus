//! slotPlus: the Turbo shortcut, then a button, turns that button's turbo on or off.

mod common;

use common::{app_playing_in, tmp_root_with_carts};
use slot::app::App;
use slot_input::{Action, Btn};
use slot_retro::ButtonMask;
use slot_ui::Toast;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

#[test]
fn the_turbo_shortcut_then_a_button_turns_its_turbo_on_and_off() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    assert_eq!(a.turbo_bits(), 0);
    a.apply(Action::TurboPick);
    assert_eq!(a.toast(), Some(Toast::TurboPick));
    a.apply(Action::GbaDown(Btn::A));
    assert!(a.takes_from_the_game(Action::GbaDown(Btn::A)), "the press is the shortcut's");
    a.apply(Action::GbaUp(Btn::A));
    assert_eq!(a.turbo_bits(), ButtonMask::A);
    assert_eq!(a.toast(), Some(Toast::Turbo(1)));
    // Without the shortcut first, A is the game's again.
    press(&mut a, Btn::A);
    assert!(!a.takes_from_the_game(Action::GbaDown(Btn::A)));
    assert_eq!(a.turbo_bits(), ButtonMask::A);
    a.apply(Action::TurboPick);
    press(&mut a, Btn::B);
    assert_eq!(a.turbo_bits(), ButtonMask::A | ButtonMask::B);
    a.apply(Action::TurboPick);
    press(&mut a, Btn::A);
    assert_eq!(a.turbo_bits(), ButtonMask::B);
    assert_eq!(a.toast(), Some(Toast::Turbo(0)));
}

#[test]
fn the_shortcut_waits_three_seconds_for_its_button() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    a.apply(Action::TurboPick);
    for _ in 0..(3.2 * 60.0) as u32 {
        a.update(1.0 / 60.0);
    }
    press(&mut a, Btn::A);
    assert_eq!(a.turbo_bits(), 0);
}
