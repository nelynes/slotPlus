#![cfg(not(feature = "nds"))]

mod common;

use common::{app_playing_in, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot_input::Action;
use slot_store::{Core, Platform, StateRing};
use slot_ui::{Draw, QuickRow, TexId};
use tempfile::TempDir;

const CLOCK: usize = 4242;

fn playing(states: usize) -> (TempDir, App) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    for core in [Core::Mgba, Core::Gpsp] {
        let ring = StateRing::new(d.path(), Platform::Gba, core, "Emerald");
        for _ in 0..states {
            ring.push(&[1; 8], b"png", "2026-10-22_17-30-05").unwrap();
        }
    }
    let mut a = app_playing_in(d.path(), "Emerald");
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    a.set_shelf_clock_face(TexId::from_raw(CLOCK), 60);
    (d, a)
}

fn clock_drawn(a: &App) -> bool {
    let mut out = Vec::new();
    a.draw(&mut out);
    out.iter()
        .any(|d| matches!(d, Draw::Tex { tex, alpha, .. } if *tex == TexId::from_raw(CLOCK) && *alpha > 0.0))
}

fn frames(a: &mut App, ms: u32) {
    for _ in 0..ms / 16 {
        a.update(0.016);
    }
}

#[test]
fn settings_is_not_in_the_menu() {
    let (_d, a) = playing(1);
    assert!(a.in_game_hidden().contains(&QuickRow::Settings));
}

#[test]
fn an_empty_menu_only_peeks() {
    let (_d, mut a) = playing(0);
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert!(!a.in_game_has_choices());
    assert_eq!(a.in_game_menu(), None);
    assert!(a.peeking());
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert_eq!(a.in_game_menu(), None, "a second tap opened the menu");
    frames(&mut a, 1200);
    assert!(!a.peeking(), "the peek outlived 1500 ms");
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn a_menu_with_states_opens() {
    let (_d, mut a) = playing(1);
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert!(a.in_game_has_choices());
    assert_eq!(a.in_game_menu(), Some(QuickRow::Resume));
    assert!(!a.peeking());
}

#[test]
fn the_peek_draws_the_corners() {
    let (_d, mut a) = playing(0);
    assert!(
        !clock_drawn(&a),
        "the clock is over the game before the tap"
    );
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert!(clock_drawn(&a), "the peek drew no clock");
    frames(&mut a, 1600);
    assert!(!clock_drawn(&a), "the clock stayed after the peek");
}
