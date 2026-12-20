//! slotPlus 3.4: the panel's refresh rate through BaseOS 1.6's `/sys/kernel/baseos_panel/`.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use slot_power::PanelRate;

/// A stand-in for the BaseOS folder: the RG SP's limits, its panel at its own rate.
fn baseos_panel(dir: &Path) {
    for (node, value) in [
        ("refresh_mhz", "59660"),
        ("stock_mhz", "59660"),
        ("safe_min_mhz", "48000"),
        ("safe_max_mhz", "60500"),
        ("reset", ""),
    ] {
        fs::write(dir.join(node), format!("{value}\n")).unwrap();
    }
}

fn read(dir: &Path, node: &str) -> String {
    fs::read_to_string(dir.join(node))
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn nothing_to_set_without_the_baseos_folder() {
    let d = tempfile::tempdir().unwrap();
    assert!(PanelRate::at(&d.path().join("baseos_panel")).is_none());
    assert!(
        PanelRate::at(d.path()).is_none(),
        "no refresh_mhz: BaseOS before 1.6"
    );
}

#[test]
fn a_game_boy_game_runs_the_panel_at_its_own_rate_and_the_shelf_puts_it_back() {
    let d = tempfile::tempdir().unwrap();
    baseos_panel(d.path());
    let mut rate = PanelRate::at(d.path()).unwrap();
    assert_eq!(rate.limits(), Some((48000, 60500)));
    let t = Instant::now();
    rate.follow(Some(59.7275), t);
    assert_eq!(read(d.path(), "refresh_mhz"), "59728");
    // Asked again, nothing is written.
    fs::write(d.path().join("reset"), "").unwrap();
    rate.follow(Some(59.7275), t + Duration::from_millis(16));
    assert_eq!(read(d.path(), "reset"), "");
    rate.follow(None, t + Duration::from_millis(32));
    assert_eq!(read(d.path(), "reset"), "1", "the panel's own rate");
}

#[test]
fn a_rate_the_panel_cannot_take_keeps_its_own() {
    let d = tempfile::tempdir().unwrap();
    baseos_panel(d.path());
    let mut rate = PanelRate::at(d.path()).unwrap();
    // The WonderSwan's 75.47 Hz is past the safe ceiling.
    assert_eq!(rate.target(Some(75.47)), None);
    assert_eq!(rate.target(Some(40.0)), None);
    assert_eq!(rate.target(Some(60.25)), Some(60250));
    rate.follow(Some(75.47), Instant::now());
    assert_eq!(read(d.path(), "refresh_mhz"), "59660", "not written");
    assert_eq!(read(d.path(), "reset"), "1");
}

#[test]
fn a_rate_put_back_by_a_sleep_is_set_again() {
    let d = tempfile::tempdir().unwrap();
    baseos_panel(d.path());
    let mut rate = PanelRate::at(d.path()).unwrap();
    let t = Instant::now();
    rate.follow(Some(59.7275), t);
    // BaseOS puts the panel back when the handheld sleeps.
    fs::write(d.path().join("refresh_mhz"), "59660\n").unwrap();
    rate.follow(Some(59.7275), t + Duration::from_millis(500));
    assert_eq!(
        read(d.path(), "refresh_mhz"),
        "59660",
        "not checked before a second"
    );
    rate.follow(Some(59.7275), t + Duration::from_millis(1100));
    assert_eq!(read(d.path(), "refresh_mhz"), "59728");
}

#[test]
fn a_refused_rate_is_not_tried_again_until_another_is_asked_for() {
    let d = tempfile::tempdir().unwrap();
    baseos_panel(d.path());
    let mut rate = PanelRate::at(d.path()).unwrap();
    // A write that fails, as BaseOS refuses one while the picture is on a TV.
    let reset = d.path().join("reset");
    fs::remove_file(&reset).unwrap();
    fs::create_dir(&reset).unwrap();
    let t = Instant::now();
    rate.follow(None, t);
    fs::remove_dir(&reset).unwrap();
    rate.follow(None, t + Duration::from_secs(5));
    assert!(!reset.exists(), "tried again");
    rate.follow(Some(59.7275), t + Duration::from_secs(6));
    assert_eq!(read(d.path(), "refresh_mhz"), "59728");
}
