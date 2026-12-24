use slot::input::android::{android_btn, consumes, one35_key, takes_motion, AndroidKeys};
use slot_input::{Btn, InputSource, RawEvent};

#[test]
fn the_round_button_is_menu() {
    assert_eq!(android_btn(110), Some(Btn::Menu));
}

#[test]
fn every_face_and_shoulder_maps() {
    let table = [
        (19, Btn::Up),
        (20, Btn::Down),
        (21, Btn::Left),
        (22, Btn::Right),
        (96, Btn::A),
        (97, Btn::B),
        (99, Btn::X),
        (100, Btn::Y),
        (102, Btn::L1),
        (103, Btn::R1),
        (104, Btn::L2),
        (105, Btn::R2),
        (108, Btn::Start),
        (109, Btn::Select),
        (110, Btn::Menu),
    ];
    for (code, btn) in table {
        assert_eq!(android_btn(code), Some(btn), "keycode {code}");
    }
    assert_eq!(android_btn(3), None);
}

#[test]
fn repeats_are_dropped() {
    let mut keys = AndroidKeys::new();
    keys.key(96, true, 0);
    keys.key(96, true, 1);
    keys.key(96, true, 2);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::A)]);
    keys.key(96, false, 0);
    assert_eq!(keys.poll(0), vec![RawEvent::Up(Btn::A)]);
}

#[test]
fn back_is_consumed_and_home_is_not() {
    assert!(consumes(4));
    assert!(consumes(110));
    assert!(consumes(96));
    assert!(!consumes(3));
    assert!(!consumes(26));
    assert!(!consumes(999));
}

#[test]
fn back_presses_b() {
    assert_eq!(android_btn(4), Some(Btn::B));
    let mut keys = AndroidKeys::new();
    keys.key(4, true, 0);
    keys.key(4, false, 0);
    assert_eq!(
        keys.poll(0),
        vec![RawEvent::Down(Btn::B), RawEvent::Up(Btn::B)]
    );
}

#[test]
fn pause_closes_the_lid_and_resume_opens_it() {
    let mut keys = AndroidKeys::new();
    keys.set_resumed(false);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::Lid)]);
    keys.set_resumed(true);
    assert_eq!(keys.poll(0), vec![RawEvent::Up(Btn::Lid)]);
}

#[test]
fn losing_focus_closes_the_lid_once() {
    let mut keys = AndroidKeys::new();
    keys.set_focused(false);
    keys.set_resumed(false);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::Lid)]);
    keys.set_resumed(true);
    assert!(keys.poll(0).is_empty(), "the lid opened without focus");
    keys.set_focused(true);
    assert_eq!(keys.poll(0), vec![RawEvent::Up(Btn::Lid)]);
}

#[test]
fn pausing_releases_held_buttons() {
    let mut keys = AndroidKeys::new();
    keys.key(96, true, 0);
    keys.axes(1.0, 0.0, 0.0, 0.0);
    keys.poll(0);
    keys.set_resumed(false);
    let events = keys.poll(0);
    assert!(events.contains(&RawEvent::Up(Btn::A)));
    assert!(events.contains(&RawEvent::Up(Btn::Right)));
    assert_eq!(events.last(), Some(&RawEvent::Down(Btn::Lid)));
    keys.set_resumed(true);
    keys.poll(0);
    keys.key(96, true, 0);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::A)]);
}

#[test]
fn the_hat_presses_and_releases_the_dpad() {
    let mut keys = AndroidKeys::new();
    keys.axes(1.0, 0.0, 0.0, 0.0);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::Right)]);
    keys.axes(1.0, 0.0, 0.0, 0.0);
    assert!(keys.poll(0).is_empty(), "a held hat pressed twice");
    keys.axes(0.0, -1.0, 0.0, 0.0);
    let events = keys.poll(0);
    assert!(events.contains(&RawEvent::Up(Btn::Right)));
    assert!(events.contains(&RawEvent::Down(Btn::Up)));
    keys.axes(0.0, 0.0, 0.0, 0.0);
    assert_eq!(keys.poll(0), vec![RawEvent::Up(Btn::Up)]);
}

#[test]
fn the_stick_steers_only_when_asked() {
    let mut keys = AndroidKeys::new();
    keys.axes(0.0, 0.0, -0.9, 0.0);
    assert!(keys.poll(0).is_empty());
    keys.steer_with_stick(true);
    keys.axes(0.0, 0.0, -0.9, 0.0);
    assert_eq!(keys.poll(0), vec![RawEvent::Down(Btn::Left)]);
    keys.axes(0.0, 0.0, -0.3, 0.0);
    assert_eq!(keys.poll(0), vec![RawEvent::Up(Btn::Left)]);
}

#[test]
fn only_pads_steer_the_dpad() {
    assert!(takes_motion(0x0100_0010));
    assert!(takes_motion(0x0100_0411));
    assert!(takes_motion(0x0000_0401));
    assert!(!takes_motion(0x0000_1002));
    assert!(!takes_motion(0x0000_2002));
    assert!(!takes_motion(0x0010_0008));
}

#[test]
fn the_volume_keys_are_slots() {
    assert_eq!(android_btn(24), Some(Btn::VolUp));
    assert_eq!(android_btn(25), Some(Btn::VolDown));
    assert!(consumes(24));
    assert!(consumes(25));
}

#[test]
fn only_a_button_with_no_use_is_worth_logging() {
    for used in [96, 97, 4, 110, 24] {
        assert!(!slot::input::android::unknown(used), "{used}");
    }
    for system in [3, 26, 164, 187] {
        assert!(!slot::input::android::unknown(system), "{system}");
    }
    assert!(slot::input::android::unknown(106));
}

#[test]
fn the_one35s_extra_shoulders_are_l1_and_r1_once_it_is_turned() {
    assert_eq!(android_btn(one35_key(101, true)), Some(Btn::L1));
    assert_eq!(android_btn(one35_key(98, true)), Some(Btn::R1));
    for key in [19, 22, 96, 97, 102, 105] {
        assert_eq!(one35_key(key, true), key);
        assert_eq!(one35_key(key, false), key);
    }
    assert_eq!(android_btn(98), None, "another handheld's C button");
}

#[test]
fn the_one35_has_a_menu_button_whichever_way_it_is_held() {
    assert_eq!(android_btn(one35_key(98, false)), Some(Btn::Menu));
    for turned in [true, false] {
        for key in [106, 4] {
            assert_eq!(android_btn(one35_key(key, turned)), Some(Btn::Menu));
        }
    }
    assert_eq!(
        android_btn(4),
        Some(Btn::B),
        "another handheld's back button"
    );
}

#[test]
fn the_one35s_top_shoulder_goes_up_as_what_it_went_down_as() {
    let mut keys = AndroidKeys::new();
    assert_eq!(keys.one35(98, true, true), 103);
    assert_eq!(keys.one35(98, true, false), 103, "a repeat");
    assert_eq!(keys.one35(98, false, false), 103);
    assert_eq!(keys.one35(98, true, false), 110);
    assert_eq!(keys.one35(98, false, true), 110);
}
