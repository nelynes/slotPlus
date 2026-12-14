use std::fs;

use slot::input::evdev::{Ev, Hat, Keymap, ABS_X, ABS_Y, EV_ABS, EV_KEY};
use slot_input::{Btn, RawEvent};

fn key(code: u16, value: i32) -> Ev {
    Ev {
        kind: EV_KEY,
        code,
        value,
    }
}

fn abs(code: u16, value: i32) -> Ev {
    Ev {
        kind: EV_ABS,
        code,
        value,
    }
}

#[test]
fn basedos_naming_the_gkd_picks_its_map() {
    assert_eq!(Keymap::from_system(None, Some("gkd350hultra")), Keymap::Gkd);
    assert_eq!(Keymap::from_system(None, Some("rgsp")), Keymap::BaseOs);
    assert_eq!(Keymap::from_system(None, None), Keymap::BaseOs);
    // IS_DSOS still wins, so the RG DS+ is never mistaken for anything else.
    assert_eq!(
        Keymap::from_system(Some("1"), Some("gkd350hultra")),
        Keymap::DsOs
    );
}

#[test]
fn the_gkd_map_is_read_from_basedos_release_file() {
    let d = tempfile::tempdir().unwrap();
    let release = d.path().join("baseos-release");
    fs::write(
        &release,
        "BASEOS=1\nBASEOS_NAME=BasedOS\nBASEOS_PLATFORM=rk3576\nBASEOS_TARGET=gkd350hultra\n",
    )
    .unwrap();
    assert_eq!(Keymap::of_release(None, &release), Keymap::Gkd);
}

#[test]
fn the_gkd_buttons_are_the_ones_evtest_read() {
    for (code, want) in [
        (0x131, Btn::A),
        (0x130, Btn::B),
        (0x133, Btn::X),
        (0x134, Btn::Y),
        (0x136, Btn::L1),
        (0x137, Btn::R1),
        (0x138, Btn::L2),
        (0x139, Btn::R2),
        (0x13a, Btn::Select),
        (0x13b, Btn::Start),
        (0x13c, Btn::Menu),
        (0x13d, Btn::L3),
        (0x220, Btn::Up),
        (0x221, Btn::Down),
        (0x222, Btn::Left),
        (0x223, Btn::Right),
        (115, Btn::VolUp),
        (114, Btn::VolDown),
        (116, Btn::Power),
    ] {
        assert_eq!(Keymap::Gkd.btn(code), Some(want), "code {code:#x}");
    }
}

#[test]
fn the_ds_plus_menu_code_is_not_the_gkds() {
    assert_eq!(Keymap::Gkd.btn(0x135), None);
    assert_eq!(Keymap::DsOs.btn(0x13c), None);
}

#[test]
fn the_gkd_has_a_stick_on_x_and_y() {
    assert!(Keymap::Gkd.has_stick("gkd350hultra"));
    assert_eq!(Keymap::Gkd.stick_axes(), [ABS_X, ABS_Y]);
}

#[test]
fn the_gkd_stick_steers_well_inside_its_short_throw() {
    let mut hat = Hat::new(Keymap::Gkd);
    hat.steer_with_stick(true);
    // Its measured travel is about -836..733: a push to 500 is a deliberate tilt.
    assert_eq!(hat.feed(abs(ABS_X, 500)), vec![RawEvent::Down(Btn::Right)]);
    assert_eq!(hat.feed(abs(ABS_X, 0)), vec![RawEvent::Up(Btn::Right)]);
    assert_eq!(hat.feed(abs(ABS_Y, -500)), vec![RawEvent::Down(Btn::Up)]);
    // Resting drift stays inside the dead zone.
    assert_eq!(hat.feed(abs(ABS_Y, -100)), vec![RawEvent::Up(Btn::Up)]);
    assert!(hat.feed(abs(ABS_X, 120)).is_empty());
}

#[test]
fn the_gkd_d_pad_keys_press_the_directions() {
    let mut hat = Hat::new(Keymap::Gkd);
    assert!(hat.takes(key(0x222, 1)));
    assert_eq!(hat.feed(key(0x222, 1)), vec![RawEvent::Down(Btn::Left)]);
    assert_eq!(hat.feed(key(0x222, 0)), vec![RawEvent::Up(Btn::Left)]);
}

/// slotPlus (GKD): a Nintendo 64 game takes the stick as a stick. Resting drift reads as
/// centred, the short throw reaches full tilt a little before its end, and up stays negative,
/// as libretro has it.
#[test]
fn the_gkd_stick_reads_as_an_analog_stick_for_a_game_that_takes_one() {
    let mut hat = Hat::new(Keymap::Gkd);
    assert_eq!(hat.analog(), (0, 0));
    hat.feed(abs(ABS_X, 120));
    hat.feed(abs(ABS_Y, -140));
    assert_eq!(hat.analog(), (0, 0), "resting drift moved the game's stick");
    hat.feed(abs(ABS_X, 425));
    let (x, _) = hat.analog();
    assert!((16000..=16800).contains(&x), "half tilt read as {x}");
    hat.feed(abs(ABS_X, 836));
    hat.feed(abs(ABS_Y, -733));
    assert_eq!(hat.analog(), (32767, -32767));
    hat.feed(abs(ABS_X, -836));
    hat.feed(abs(ABS_Y, 0));
    assert_eq!(hat.analog(), (-32767, 0));
}
