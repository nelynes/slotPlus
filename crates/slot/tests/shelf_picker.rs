//! slotPlus 3.3: the shelf picker (#49): SELECT + L1 or R1 on the shelf lists every shelf with
//! games, and A goes straight to one.

mod common;

use slot_input::{Action, Btn, RawEvent};

fn card() -> tempfile::TempDir {
    let d = common::tmp_root_with_carts(&["Emerald", "Fusion"]);
    for (dir, file) in [
        ("GB", "Tetris.gb"),
        ("GBC", "Crystal.gbc"),
        ("WS", "Gunpey.ws"),
    ] {
        let dir = d.path().join("Games").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), vec![0u8; 0x8000]).unwrap();
    }
    std::fs::create_dir_all(d.path().join("Games/NGP")).unwrap();
    d
}

fn names(rows: &[(String, String)]) -> Vec<&str> {
    rows.iter().map(|(n, _)| n.as_str()).collect()
}

#[test]
fn it_lists_the_shelves_with_games_and_a_goes_to_one() {
    let d = card();
    common::clocked(d.path());
    let (mut a, _clock) = common::app_booting_at(d.path(), common::CLOCK_IS_SET);
    assert!(a.shelf_picker_offered());
    a.apply(Action::ShelfPicker);
    let rows = a.shelf_picker_rows().expect("it opened");
    let shown = names(&rows);
    for system in [
        "Game Boy Advance",
        "Game Boy",
        "Game Boy Color",
        "WonderSwan",
    ] {
        assert!(shown.contains(&system), "{system} missing from {shown:?}");
    }
    assert!(
        !shown.iter().any(|n| n.contains("Neo")),
        "an empty shelf is listed: {shown:?}"
    );
    assert!(rows
        .iter()
        .any(|(n, c)| n == "Game Boy Advance" && c == "2 games"));
    assert!(rows.iter().any(|(n, c)| n == "Game Boy" && c == "1 game"));

    let to = shown.iter().position(|n| *n == "WonderSwan").unwrap();
    while a.shelf_picker_at() != Some(to) {
        a.apply(Action::GbaDown(Btn::Down));
    }
    a.apply(Action::GbaDown(Btn::A));
    assert!(!a.shelf_picker_open());
    assert_eq!(a.shelf_platform_name(), Some("WonderSwan"));
}

#[test]
fn b_closes_it_where_it_was() {
    let d = card();
    common::clocked(d.path());
    let (mut a, _clock) = common::app_booting_at(d.path(), common::CLOCK_IS_SET);
    let before = a.shelf_platform_name().map(str::to_owned);
    a.apply(Action::ShelfPicker);
    assert!(a.shelf_picker_open());
    a.apply(Action::GbaDown(Btn::Down));
    a.apply(Action::GbaDown(Btn::B));
    assert!(!a.shelf_picker_open());
    assert_eq!(a.shelf_platform_name().map(str::to_owned), before);
}

/// SELECT and L1 (or R1) together on the shelf open it.
#[test]
fn select_and_a_shoulder_button_open_it() {
    let d = card();
    for button in [Btn::L1, Btn::R1] {
        let (mut s, _motor) = common::session_with_platform(d.path());
        let mut now = 1_000;
        for _ in 0..30 {
            now += 16;
            s.update(0.016);
        }
        s.feed([RawEvent::Down(Btn::Select)], now);
        s.feed([RawEvent::Down(button)], now + 40);
        s.feed([RawEvent::Up(button)], now + 120);
        s.feed([RawEvent::Up(Btn::Select)], now + 160);
        assert!(s.app().shelf_picker_open(), "{button:?}");
    }
}
