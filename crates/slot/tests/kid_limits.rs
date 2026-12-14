//! slotPlus 3.4: Kid Mode's volume limit and bedtime, and mono sound.

mod common;

use common::{app_booting_at, tmp_root_with_carts, Clock};
use slot::app::{in_bedtime, App, Phase};
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, KidMode, SlotState};
use slot_ui::{QuickRow, Toast};
use tempfile::TempDir;

const DAY: i64 = 86_400;
/// A day well after the clock was set, at midnight UTC (the default zone).
const MIDNIGHT: i64 = 20_000 * DAY;

fn at(hour: i64, minute: i64) -> i64 {
    MIDNIGHT + hour * 3600 + minute * 60
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn settle(a: &mut App) {
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
}

fn boot(d: &TempDir, state: SlotState, secs: i64) -> (App, Clock) {
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..state
        },
    )
    .unwrap();
    app_booting_at(d.path(), secs)
}

fn locked(state: SlotState) -> SlotState {
    SlotState {
        kid_mode: KidMode::Shelves,
        ..state
    }
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn bedtime_runs_past_midnight_to_wake_up() {
    let (bed, wake) = (20 * 60, 7 * 60);
    assert!(!in_bedtime(19 * 60 + 59, bed, wake));
    assert!(in_bedtime(20 * 60, bed, wake));
    assert!(in_bedtime(23 * 60 + 59, bed, wake));
    assert!(in_bedtime(0, bed, wake));
    assert!(in_bedtime(6 * 60 + 59, bed, wake));
    assert!(!in_bedtime(7 * 60, bed, wake));
    assert!(!in_bedtime(12 * 60, bed, wake));
    // A night that starts after midnight, and none at all.
    assert!(in_bedtime(60, 30, 7 * 60));
    assert!(!in_bedtime(15, 30, 7 * 60));
    assert!(!in_bedtime(600, 600, 600));
}

#[test]
fn the_new_rows_show_only_with_kid_mode_on_and_wake_up_only_with_a_bedtime() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (a, _clock) = boot(&d, SlotState::default(), at(12, 0));
    let hidden = a.hidden_rows();
    for row in [
        QuickRow::KidVolumeCap,
        QuickRow::KidBedtime,
        QuickRow::KidWake,
    ] {
        assert!(hidden.contains(&row), "{row:?}");
    }
    let (a, _clock) = boot(&d, locked(SlotState::default()), at(12, 0));
    let hidden = a.hidden_rows();
    assert!(!hidden.contains(&QuickRow::KidVolumeCap));
    assert!(!hidden.contains(&QuickRow::KidBedtime));
    assert!(hidden.contains(&QuickRow::KidWake));
    let night = locked(SlotState {
        kid_bedtime: Some(20 * 60),
        ..SlotState::default()
    });
    let (a, _clock) = boot(&d, night, at(12, 0));
    assert!(!a.hidden_rows().contains(&QuickRow::KidWake));
}

#[test]
fn the_rows_step_through_their_choices() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut a, _clock) = boot(&d, locked(SlotState::default()), at(12, 0));
    a.unlock_kid_mode();
    open_at(&mut a, QuickRow::KidVolumeCap);
    let mut caps = Vec::new();
    for _ in 0..5 {
        press(&mut a, Btn::Right);
        caps.push(read_slot_state(d.path()).kid_volume_cap);
    }
    assert_eq!(caps, [80, 70, 60, 50, 0]);
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::KidBedtime));
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).kid_bedtime, Some(18 * 60));
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(read_slot_state(d.path()).kid_bedtime, Some(23 * 60));
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::KidWake));
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).kid_wake, 7 * 60 + 15);
}

#[test]
fn a_locked_kid_mode_keeps_the_volume_under_its_limit() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let state = locked(SlotState {
        kid_volume_cap: 60,
        volume: 90,
        ..SlotState::default()
    });
    let (mut a, _clock) = boot(&d, state, at(12, 0));
    assert_eq!(
        a.output_volume(),
        60,
        "a level set before the limit plays at it"
    );
    for _ in 0..10 {
        a.apply(Action::VolumeDown);
    }
    for _ in 0..20 {
        a.apply(Action::VolumeUp);
    }
    assert_eq!(a.output_volume(), 60);
    assert!(a.volume() <= 60);
    a.unlock_kid_mode();
    for _ in 0..20 {
        a.apply(Action::VolumeUp);
    }
    assert_eq!(a.output_volume(), 100, "a parent's unlock lifts the limit");
}

#[test]
fn no_limit_without_kid_mode() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let state = SlotState {
        kid_volume_cap: 50,
        volume: 90,
        ..SlotState::default()
    };
    let (a, _clock) = boot(&d, state, at(12, 0));
    assert_eq!(a.output_volume(), 90);
}

#[test]
fn bedtime_keeps_the_cart_out_and_wake_up_lets_it_in() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let night = locked(SlotState {
        kid_bedtime: Some(20 * 60),
        kid_wake: 7 * 60,
        ..SlotState::default()
    });
    let (mut a, clock) = boot(&d, night, at(21, 0));
    assert!(a.kid_bedtime_now());
    press(&mut a, Btn::A);
    settle(&mut a);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    assert_eq!(a.toast(), Some(Toast::KidBedtime));
    clock.advance(10 * 3600);
    assert!(!a.kid_bedtime_now(), "7:00 the next morning");
    press(&mut a, Btn::A);
    assert!(!matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}

#[test]
fn bedtime_needs_the_clock_set() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &locked(SlotState {
            kid_bedtime: Some(20 * 60),
            ..SlotState::default()
        }),
    )
    .unwrap();
    let (a, _clock) = app_booting_at(d.path(), at(21, 0));
    assert!(!a.kid_bedtime_now());
}

#[test]
fn bedtime_warns_then_saves_and_ejects_the_cart() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    // A bedtime two hours from the real time, so the cart resumes at boot.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let minute = (now.rem_euclid(DAY) / 60) as u16;
    let bedtime = (minute + 120) % 1440;
    write_slot_state(
        d.path(),
        &locked(SlotState {
            cart: Some("Emerald".into()),
            clock_set: true,
            kid_bedtime: Some(bedtime),
            kid_wake: (bedtime + 60) % 1440,
            ..SlotState::default()
        }),
    )
    .unwrap();
    // Boot resumes the cart at the real time; the handheld's clock then reads three minutes
    // to bedtime.
    let three_before = MIDNIGHT + i64::from(bedtime) * 60 - 180;
    let (mut a, clock) = app_booting_at(d.path(), three_before);
    a.set_snapshot(common::StubSnapshot::boxed());
    a.on_core_ready();
    settle(&mut a);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    a.kid_tick(0.5);
    assert_eq!(a.toast(), Some(Toast::KidBedtimeSoon));
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    clock.advance(240);
    a.kid_tick(0.5);
    assert_eq!(a.toast(), Some(Toast::KidBedtime));
    settle(&mut a);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}

#[test]
fn mono_sound_is_a_switch_for_everyone() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut a, _clock) = boot(&d, SlotState::default(), at(12, 0));
    assert!(!a.mono());
    assert!(!a.hidden_rows().contains(&QuickRow::Mono));
    open_at(&mut a, QuickRow::Mono);
    press(&mut a, Btn::Right);
    assert!(a.mono());
    assert!(read_slot_state(d.path()).mono);
}

#[test]
fn mono_plays_each_frame_as_the_average_of_both_sides() {
    let mut samples = [1000i16, -1000, 300, 100, i16::MAX, i16::MAX];
    slot::audio::downmix(&mut samples);
    assert_eq!(samples, [0, 0, 200, 200, i16::MAX, i16::MAX]);
}
