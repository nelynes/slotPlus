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

fn playing_stem(d: &TempDir, stem: &str, recents: &[&str]) -> App {
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some(stem.into()),
            clock_set: true,
            recents: recents.iter().map(|s| recent(s)).collect(),
            ..SlotState::default()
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
fn the_row_starts_at_the_far_left_and_stops_after_six() {
    let d = tmp_root_with_carts(&["A", "B", "C", "D", "E", "F", "G", "H"]);
    let mut a = playing_stem(&d, "A", &["A", "B", "C", "D", "E", "F", "G", "H"]);
    a.apply(Action::Polaroids);
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("B"),
        "the most recent other game"
    );
    press(&mut a, Btn::Left);
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("B"),
        "nothing left of it to choose"
    );
    for _ in 0..10 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(
        a.switcher_title().as_deref(),
        Some("G"),
        "the sixth, and no further"
    );
    press(&mut a, Btn::Left);
    assert_eq!(a.switcher_title().as_deref(), Some("F"));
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
fn b_puts_recents_back_as_it_was() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState::default(),
    );
    a.apply(Action::Polaroids);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::B);
    assert!(!a.switcher_open());
    assert_eq!(playing_cart(&a).as_deref(), Some("Emerald"));
}

#[test]
fn with_recents_shown_it_swaps_the_same_and_recents_keeps_its_games() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState {
            show_recents: true,
            ..SlotState::default()
        },
    );
    a.apply(Action::Polaroids);
    assert_eq!(a.switcher_title().as_deref(), Some("Fusion"));
    press(&mut a, Btn::B);
    a.apply(Action::Polaroids);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::A);
    settle(&mut a);
    a.on_core_ready();
    settle(&mut a);
    assert_eq!(playing_cart(&a).as_deref(), Some("Minish Cap"));
    let first: Vec<String> = read_slot_state(d.path())
        .recents
        .iter()
        .map(|r| r.stem.clone())
        .collect();
    assert_eq!(first[0], "Minish Cap");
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

#[test]
fn after_a_swap_the_game_sits_on_its_own_shelf_and_a_hidden_recents_stays_hidden() {
    let d = card();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState::default(),
    );
    a.apply(Action::Polaroids);
    press(&mut a, Btn::A);
    settle(&mut a);
    a.on_core_ready();
    settle(&mut a);
    assert_eq!(playing_cart(&a).as_deref(), Some("Fusion"));
    press(&mut a, Btn::Menu);
    a.apply(Action::Eject);
    settle(&mut a);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    assert_eq!(
        a.selected_stem().as_deref(),
        Some("Fusion"),
        "back on its own shelf"
    );
    assert!(!read_slot_state(d.path()).show_recents);
}

fn wait(a: &mut App, ms: u32) {
    for _ in 0..ms / 10 {
        a.update(0.01);
    }
}

#[test]
fn ejecting_keeps_a_picture_with_the_resume_state_and_a_new_state_drops_it() {
    use slot_store::{Core, StateRing};
    let d = card();
    let mut a = playing(&d, &["Emerald", "Fusion"], SlotState::default());
    // Swapping ejects Emerald; its writes happen on a thread of their own.
    a.apply(Action::Polaroids);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::Ejecting { .. }), "{:?}", a.phase());
    std::thread::sleep(std::time::Duration::from_millis(300));
    let ring = StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald");
    let thumb = ring
        .resume_thumb()
        .expect("a picture beside the resume state");
    assert_eq!(std::fs::read(thumb).unwrap(), b"png");
    ring.write_resume(b"another state").unwrap();
    assert_eq!(
        ring.resume_thumb(),
        None,
        "an earlier picture is no picture of this state"
    );
}

#[test]
fn a_cart_chosen_a_moment_shows_where_it_would_pick_up() {
    use slot_store::{Core, StateRing};
    let d = card();
    let fusion = StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Fusion");
    fusion.write_resume(b"state").unwrap();
    fusion.write_resume_thumb(b"png").unwrap();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion", "Minish Cap"],
        SlotState::default(),
    );
    a.apply(Action::Polaroids);
    wait(&mut a, 1000);
    assert_eq!(a.switcher_peek_path(), None, "not yet");
    wait(&mut a, 700);
    assert_eq!(a.switcher_peek_path(), fusion.resume_thumb());
    press(&mut a, Btn::Right);
    assert_eq!(
        a.switcher_peek_path(),
        None,
        "Minish Cap's wait starts again"
    );
    wait(&mut a, 1700);
    assert_eq!(
        a.switcher_peek_path(),
        None,
        "Minish Cap has no resume state"
    );
}

#[test]
fn no_picture_when_a_cart_going_in_starts_fresh() {
    use slot_store::{Core, StateRing};
    let d = card();
    let fusion = StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Fusion");
    fusion.write_resume(b"state").unwrap();
    fusion.write_resume_thumb(b"png").unwrap();
    let mut a = playing(
        &d,
        &["Emerald", "Fusion"],
        SlotState {
            resume_insert: false,
            ..SlotState::default()
        },
    );
    a.apply(Action::Polaroids);
    wait(&mut a, 2000);
    assert_eq!(a.switcher_peek_path(), None);
}
