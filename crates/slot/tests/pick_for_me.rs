//! slotPlus 3.4: Pick for Me. SELECT + Y on a shelf spins it like a slot machine's reel and
//! lands on a cart picked at random: never the one in front, and one never played on this
//! card while there are any.

mod common;

use common::tmp_root_with_carts;
use slot::app::{App, Phase, SPIN_MS};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, Platform, SlotState};
use tempfile::TempDir;

const CARTS: [&str; 5] = ["Apotris", "Drill Dozer", "Emerald", "Fusion", "Minish Cap"];

fn card() -> (TempDir, App) {
    let d = tmp_root_with_carts(&CARTS);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    (d, a)
}

fn bring(a: &mut App, stem: &str) {
    for _ in 0..CARTS.len() {
        if a.selected_stem() == Some(stem) {
            return;
        }
        a.apply(Action::GbaDown(Btn::Right));
        a.apply(Action::GbaUp(Btn::Right));
    }
    assert_eq!(a.selected_stem(), Some(stem));
}

/// Runs the spin to its end a frame at a time, counting how often the cart in front changed.
fn spin(a: &mut App) -> usize {
    let mut moves = 0;
    let mut at = a.selected_stem().map(str::to_string);
    for _ in 0..(SPIN_MS / 16 + 4) {
        a.tick_ms(a.now() + 16);
        let now = a.selected_stem().map(str::to_string);
        if now != at {
            moves += 1;
            at = now;
        }
    }
    assert!(!a.spinning(), "the spin ends");
    moves
}

#[test]
fn it_lands_on_a_game_never_played_and_never_the_one_in_front() {
    let (_d, mut a) = card();
    // Played: Apotris (in front), Emerald and Minish Cap.
    for stem in ["Apotris", "Emerald", "Minish Cap"] {
        a.add_play_time(Platform::Gba, stem, 600);
    }
    let mut landed = std::collections::BTreeSet::new();
    for seed in 1..40u64 {
        bring(&mut a, "Apotris");
        a.set_pick_seed(seed);
        a.apply(Action::PickForMe);
        assert!(a.spinning());
        spin(&mut a);
        landed.insert(a.selected_stem().unwrap().to_string());
    }
    assert_eq!(
        landed.into_iter().collect::<Vec<_>>(),
        ["Drill Dozer", "Fusion"],
        "only the two never played, each sometimes"
    );
}

#[test]
fn once_all_are_played_any_but_the_one_in_front_may_come_up() {
    let (_d, mut a) = card();
    for stem in CARTS {
        a.add_play_time(Platform::Gba, stem, 600);
    }
    let mut landed = std::collections::BTreeSet::new();
    for seed in 1..60u64 {
        bring(&mut a, "Apotris");
        a.set_pick_seed(seed);
        a.apply(Action::PickForMe);
        spin(&mut a);
        landed.insert(a.selected_stem().unwrap().to_string());
    }
    assert_eq!(landed.len(), 4);
    assert!(!landed.contains("Apotris"));
}

#[test]
fn the_reel_spins_past_a_dozen_carts_and_takes_no_other_press() {
    let (_d, mut a) = card();
    a.set_pick_seed(7);
    a.apply(Action::PickForMe);
    a.tick_ms(a.now() + 100);
    let target = {
        // Where it would land, from the same seed on a fresh card.
        let (_e, mut b) = card();
        b.set_pick_seed(7);
        b.apply(Action::PickForMe);
        spin(&mut b);
        b.selected_stem().unwrap().to_string()
    };
    a.apply(Action::GbaDown(Btn::Right));
    a.apply(Action::GbaUp(Btn::Right));
    a.apply(Action::GbaDown(Btn::A));
    a.apply(Action::GbaUp(Btn::A));
    assert!(matches!(a.phase(), Phase::Shelf), "A waits for the reel");
    let moves = spin(&mut a);
    assert!(moves >= 8, "it whirs past the carts: {moves} moves");
    assert_eq!(a.selected_stem(), Some(target.as_str()));
}

/// SELECT and Y together on the shelf spin it, and open neither Cart Studio (a tap of
/// SELECT) nor anything Y does alone: no favorite, no collections.
#[test]
fn select_and_y_spin_the_shelf() {
    let (d, _) = card();
    let (mut s, _motor) = common::session_with_platform(d.path());
    let mut now = 1_000;
    for _ in 0..30 {
        now += 16;
        s.update(0.016);
    }
    s.feed([slot_input::RawEvent::Down(Btn::Select)], now);
    s.feed([slot_input::RawEvent::Down(Btn::Y)], now + 40);
    s.feed([slot_input::RawEvent::Up(Btn::Y)], now + 120);
    s.feed([slot_input::RawEvent::Up(Btn::Select)], now + 160);
    assert!(s.app().spinning());
    assert!(s.app().studio().is_none());
    assert!(s.app().edit().is_none(), "no collections");
    for _ in 0..(SPIN_MS / 16 + 4) {
        s.update(0.016);
    }
    for stem in CARTS {
        assert!(
            !s.app().is_favorite(Platform::Gba, stem),
            "{stem} favorited"
        );
    }
}

/// On a long shelf the reel starts sixteen carts before the pick (a jump, at its fastest),
/// and asks for those carts' pictures as it starts, keeping them till it stops: too many to
/// load at speed left the shelf blank on the handheld until the reel stopped.
#[test]
fn on_a_long_shelf_the_reel_only_passes_carts_it_has_pictures_for() {
    let names: Vec<String> = (0..120).map(|i| format!("Game {i:03}")).collect();
    let stems: Vec<&str> = names.iter().map(String::as_str).collect();
    let d = tmp_root_with_carts(&stems);
    let clock = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clock).unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    a.set_pick_seed(3);
    a.apply(Action::PickForMe);
    assert!(a.spinning());
    let wants: Vec<usize> = a
        .face_wants()
        .iter()
        .filter(|w| w.on_screen)
        .map(|w| w.index)
        .collect();
    let index = |a: &App| {
        let stem = a.selected_stem().unwrap().to_string();
        stems.iter().position(|s| *s == stem).unwrap()
    };
    let start = index(&a);
    let moves = spin(&mut a);
    let end = index(&a);
    assert!(moves <= 16, "{moves} carts passed");
    let passed = (end + 120 - start) % 120;
    assert_eq!(passed, 16, "it starts sixteen before the pick");
    for k in 0..=16 {
        assert!(
            wants.contains(&((start + k) % 120)),
            "cart {k} on the way wasn't asked for"
        );
    }
}

/// The reel moves on one cart at a time, never back, going past the shelf's end and round
/// smoothly: on the handheld it trailed and then jumped about there.
#[test]
fn the_reel_only_ever_moves_forward_a_cart_at_a_time_even_round_the_end() {
    for seed in 1..25u64 {
        let (_d, mut a) = card();
        bring(&mut a, "Minish Cap");
        a.set_pick_seed(seed);
        a.apply(Action::PickForMe);
        let index = |a: &App| {
            let stem = a.selected_stem().unwrap();
            CARTS.iter().position(|s| *s == stem).unwrap()
        };
        let mut at = index(&a);
        let mut went_round = false;
        for _ in 0..(SPIN_MS / 16 + 4) {
            a.tick_ms(a.now() + 16);
            let now = index(&a);
            let step = (now + CARTS.len() - at) % CARTS.len();
            assert!(step <= 1, "seed {seed}: jumped {step} carts at once");
            went_round |= step == 1 && now == 0;
            at = now;
        }
        assert!(went_round, "seed {seed}: a dozen carts on five goes round");
    }
}
