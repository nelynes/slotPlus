//! slotPlus 3.4: the cart switcher: a double tap of MENU (or Swap Cart in the in-game menu)
//! shows the recent games over the paused one, and A swaps to the chosen one.

mod common;

use common::tmp_root_with_carts;
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, Platform, Recent, SlotState};
use slot_ui::QuickRow;
use tempfile::TempDir;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn settle(a: &mut App) {
    for _ in 0..240 {
        a.update(1.0 / 60.0);
    }
}

fn recent(stem: &str) -> Recent {
    Recent {
        platform: Platform::Gba,
        stem: stem.into(),
    }
}

fn playing(d: &TempDir, recents: &[&str], state: SlotState) -> App {
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Emerald".into()),
            clock_set: true,
            recents: recents.iter().map(|s| recent(s)).collect(),
            ..state
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    a.set_snapshot(common::StubSnapshot::boxed());
    a.on_core_ready();
    settle(&mut a);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    a
}

fn playing_cart(a: &App) -> Option<String> {
    match a.phase() {
        Phase::Playing { cart } | Phase::Inserting { cart, .. } => Some(cart.clone()),
        _ => None,
    }
}

fn card() -> TempDir {
    tmp_root_with_carts(&["Emerald", "Fusion", "Minish Cap"])
}

#[test]
fn a_double_tap_opens_the_switcher_over_the_paused_game() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState::default(),
    );
    a.apply(Action::Polaroids);
    assert!(a.switcher_open());
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("Fusion"),
        "the latest other game first"
    );
    press(&mut a, Btn::B);
    assert!(!a.switcher_open());
    assert_eq!(playing_cart(&a).as_deref(), Some("Emerald"));
}

#[test]
fn a_swaps_to_the_chosen_game() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState::default(),
    );
    a.apply(Action::Polaroids);
    press(&mut a, Btn::Right);
    assert_eq!(a.switcher_title().as_deref(), Some("Minish Cap"));
    press(&mut a, Btn::Right);
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("Fusion"),
        "it goes round"
    );
    press(&mut a, Btn::Left);
    assert_eq!(a.switcher_title().as_deref(), Some("Minish Cap"));
    press(&mut a, Btn::A);
    assert!(!a.switcher_open());
    assert!(
        matches!(a.phase(), Phase::Ejecting { .. }),
        "{:?}",
        a.phase()
    );
    settle(&mut a);
    a.on_core_ready();
    settle(&mut a);
    assert_eq!(
        playing_cart(&a).as_deref(),
        Some("Minish Cap"),
        "{:?}",
        a.phase()
    );
}

#[test]
fn with_no_other_recent_game_there_is_nothing_to_swap_to() {
    let d = card();
    let mut a = playing(&d, &["Emerald"], SlotState::default());
    assert!(a.in_game_hidden().contains(&QuickRow::SwapCart));
    a.apply(Action::Polaroids);
    assert!(!a.switcher_open());
    assert_eq!(playing_cart(&a).as_deref(), Some("Emerald"));
}

#[test]
fn games_no_longer_on_the_card_are_left_out() {
    let d = card();
    let mut a = playing(&d, &["Emerald", "Gone", "Fusion"], SlotState::default());
    a.apply(Action::Polaroids);
    assert_eq!(a.switcher_title().as_deref(), Some("Fusion"));
    press(&mut a, Btn::Right);
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("Fusion"),
        "Fusion is the only one"
    );
}

#[test]
fn shortcuts_can_give_the_double_tap_back_to_states() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion"],
        SlotState {
            double_tap_states: true,
            ..SlotState::default()
        },
    );
    a.apply(Action::Polaroids);
    assert!(!a.switcher_open());
    assert!(read_slot_state(d.path()).double_tap_states);
}

#[test]
fn swap_cart_in_the_in_game_menu_opens_it_too() {
    let d = card();
    let mut a = playing(&d, &["Emerald", "Fusion"], SlotState::default());
    assert!(!a.in_game_hidden().contains(&QuickRow::SwapCart));
    a.apply(Action::QuickMenu);
    for _ in 0..12 {
        if a.in_game_menu() == Some(QuickRow::SwapCart) {
            break;
        }
        press(&mut a, Btn::Down);
    }
    assert_eq!(a.in_game_menu(), Some(QuickRow::SwapCart));
    press(&mut a, Btn::A);
    assert!(a.switcher_open());
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn the_double_tap_row_sits_first_on_the_shortcuts_page() {
    assert_eq!(QuickRow::SHORTCUTS[0], QuickRow::ScDoubleTap);
    assert_eq!(QuickRow::ScDoubleTap.label(), "Double-Tap MENU");
    let at = |r: QuickRow| QuickRow::PLAY.iter().position(|p| *p == r).unwrap();
    assert_eq!(at(QuickRow::SwapCart), at(QuickRow::States) + 1);
}

#[test]
fn a_locked_kid_mode_has_no_switcher() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion"],
        SlotState {
            kid_mode: slot_store::KidMode::Shelves,
            ..SlotState::default()
        },
    );
    a.open_switcher();
    assert!(!a.switcher_open());
    a.unlock_kid_mode();
    a.open_switcher();
    assert!(a.switcher_open(), "a parent's unlock lets it open");
}
