//! slotPlus 4.0: the shelf picker: MENU held on the shelf (or SELECT + L1 or R1) steps back to a
//! cabinet with every system that has games, and A picks one up and goes to its shelf.

mod common;

use slot::app::App;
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

fn open(root: &std::path::Path) -> (App, common::Clock) {
    common::clocked(root);
    let (mut a, clock) = common::app_booting_at(root, common::CLOCK_IS_SET);
    a.apply(Action::ShelfPicker);
    assert!(a.shelf_picker_open());
    (a, clock)
}

fn standing(a: &App) -> Vec<(String, String)> {
    a.cabinet_exhibits()
        .expect("it's open")
        .iter()
        .map(|e| (e.name.clone(), e.count.clone()))
        .collect()
}

/// The 32X has no place of its own: it stands behind the Genesis once there's a game for it.
#[test]
fn the_32x_stands_behind_the_genesis_when_it_has_games() {
    use slot_ui::cabinet::{piece_at, pieces};
    let genesis = |a: &App| {
        let all = a.cabinet_exhibits().expect("it's open");
        let e = all.iter().find(|e| e.name == "Genesis").expect("a Genesis");
        (pieces()[e.piece].key, e.count.clone(), all.len())
    };
    slot_store::set_home_consoles(true);
    let d = card();
    let games = d.path().join("Games");
    std::fs::create_dir_all(games.join("Genesis")).unwrap();
    std::fs::write(games.join("Genesis/Sonic 2.md"), vec![0u8; 0x8000]).unwrap();
    let (key, count, places) = genesis(&open(d.path()).0);
    assert_eq!((key, count.as_str()), ("md", "1 game"));

    std::fs::create_dir_all(games.join("32X")).unwrap();
    std::fs::write(games.join("32X/Chaotix.32x"), vec![0u8; 0x8000]).unwrap();
    let (key, count, after) = genesis(&open(d.path()).0);
    assert_eq!((key, count.as_str()), ("md32x", "2 games"));
    assert_eq!(after, places);
    assert!(piece_at("md32x") != piece_at("md"));
}

/// Go along the cabinet until `name` is the chosen one.
fn choose(a: &mut App, name: &str) {
    for _ in 0..20 {
        a.apply(Action::GbaDown(Btn::Left));
    }
    for _ in 0..20 {
        for button in [Btn::Up, Btn::Down] {
            a.apply(Action::GbaDown(button));
            if a.shelf_picker_on() == Some(name) {
                return;
            }
        }
        a.apply(Action::GbaDown(Btn::Right));
    }
    panic!("{name} isn't on the cabinet: {:?}", a.cabinet_layout());
}

#[test]
fn it_shows_the_shelves_with_games_and_a_goes_to_one() {
    let d = card();
    let (mut a, _clock) = open(d.path());
    let shown = standing(&a);
    for (system, games) in [
        ("Game Boy Advance", "2 games"),
        ("Game Boy", "1 game"),
        ("Game Boy Color", "1 game"),
        ("WonderSwan", "1 game"),
    ] {
        assert!(
            shown.contains(&(system.into(), games.into())),
            "{system} missing from {shown:?}"
        );
    }
    assert!(
        !shown.iter().any(|(n, _)| n.contains("Neo")),
        "an empty shelf is on it: {shown:?}"
    );

    choose(&mut a, "WonderSwan");
    a.apply(Action::GbaDown(Btn::A));
    assert!(!a.shelf_picker_open());
    assert_eq!(a.shelf_platform_name(), Some("WonderSwan"));
}

#[test]
fn it_opens_on_the_shelf_it_was_opened_from() {
    let d = card();
    let (mut a, _clock) = open(d.path());
    choose(&mut a, "Game Boy Color");
    a.apply(Action::GbaDown(Btn::A));
    a.apply(Action::ShelfPicker);
    assert_eq!(a.shelf_picker_on(), Some("Game Boy Color"));
}

#[test]
fn b_closes_it_where_it_was() {
    let d = card();
    common::clocked(d.path());
    let (mut a, _clock) = common::app_booting_at(d.path(), common::CLOCK_IS_SET);
    let before = a.shelf_platform_name().map(str::to_owned);
    a.apply(Action::ShelfPicker);
    a.apply(Action::GbaDown(Btn::Right));
    a.apply(Action::GbaDown(Btn::B));
    assert!(!a.shelf_picker_open());
    assert_eq!(a.shelf_platform_name().map(str::to_owned), before);
}

/// Going to a shelf takes no longer than you do: a press on the way is the shelf's.
#[test]
fn a_press_on_the_way_to_a_shelf_counts() {
    let d = card();
    let (mut a, _clock) = open(d.path());
    choose(&mut a, "WonderSwan");
    a.apply(Action::GbaDown(Btn::A));
    assert!(a.cabinet_exhibits().is_some(), "it's still on its way");
    a.apply(Action::GbaDown(Btn::Right));
    assert!(a.cabinet_exhibits().is_none());
    a.apply(Action::ShelfPicker);
    assert!(a.shelf_picker_open());
}

/// Favorites and each collection stand by themselves, the collections after the systems.
#[test]
fn each_collection_stands_by_itself() {
    let d = card();
    let dir = d.path().join("Collections");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Road trip.txt"), "gba/Emerald\n").unwrap();
    std::fs::write(dir.join("Bedtime.txt"), "gb/Tetris\ngba/Fusion\n").unwrap();
    let (mut a, _clock) = open(d.path());
    let shown = standing(&a);
    let at = |name: &str| shown.iter().position(|(n, _)| n == name);
    assert!(at("Bedtime") > at("WonderSwan"), "{shown:?}");
    assert!(at("Road trip") > at("WonderSwan"), "{shown:?}");
    assert_eq!(shown[at("Bedtime").unwrap()].1, "2 games");
    choose(&mut a, "Road trip");
    a.apply(Action::GbaDown(Btn::A));
    a.apply(Action::ShelfPicker);
    assert_eq!(a.shelf_picker_on(), Some("Road trip"));
}

/// MENU held on the shelf opens it, and letting go of MENU leaves it open.
#[test]
fn holding_menu_opens_it() {
    let d = card();
    let (mut s, _motor) = common::session_with_platform(d.path());
    let mut now = 1_000;
    for _ in 0..30 {
        now += 16;
        s.update(0.016);
    }
    s.feed([RawEvent::Down(Btn::Menu)], now);
    assert!(!s.app().shelf_picker_open());
    s.feed([], now + 500);
    assert!(s.app().shelf_picker_open());
    s.feed([RawEvent::Up(Btn::Menu)], now + 600);
    assert!(s.app().shelf_picker_open());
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

/// MENU in the cabinet opens All Settings over it; B and MENU both come back to the cabinet,
/// and MENU held still leaves it.
#[test]
fn menu_in_the_cabinet_opens_all_settings_and_comes_back_to_it() {
    use slot_ui::QuickRow;
    let d = card();
    let (mut a, _clock) = open(d.path());
    choose(&mut a, "WonderSwan");
    for close in [Action::GbaDown(Btn::B), Action::QuickMenu] {
        a.apply(Action::QuickMenu);
        assert_eq!(a.quick_menu(), Some(QuickRow::General));
        assert_eq!(
            a.quick_menu().unwrap().shown(&a.hidden_rows()),
            QuickRow::MAIN,
            "everything, and no one system's pages"
        );
        a.apply(close);
        a.update(1.0 / 60.0);
        assert_eq!(a.quick_menu(), None, "{close:?}");
        assert!(a.shelf_picker_open(), "{close:?} left the cabinet");
        assert_eq!(a.shelf_picker_on(), Some("WonderSwan"), "{close:?}");
    }
    a.apply(Action::GbaDown(Btn::A));
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(!a.shelf_picker_open());
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::ShelfScreen));
    assert_eq!(a.page_system(), slot_store::Platform::Ws);
}
