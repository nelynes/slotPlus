//! slotPlus 3.3: the PICO-8 shelf's Splore, the player's own PICO-8.

mod common;

use std::time::{Duration, Instant};

use slot::app::{HandOff, Phase};
use slot::session::Session;
use slot_input::{Btn, RawEvent};

/// A card with the player's PICO-8 in Bios/ and no carts: the one shelf is PICO-8's, with
/// Splore on it.
fn card_with_pico8() -> tempfile::TempDir {
    let d = common::tmp_root_with_carts(&[]);
    std::fs::create_dir_all(d.path().join("Bios")).unwrap();
    std::fs::write(d.path().join("Bios/pico8_64"), b"").unwrap();
    std::fs::write(d.path().join("Bios/pico8.dat"), b"").unwrap();
    common::clocked(d.path());
    d
}

#[test]
fn splore_leads_the_pico8_shelf() {
    let d = card_with_pico8();
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    std::fs::write(d.path().join("Games/PICO8/Aardvark.p8"), b"__lua__\n").unwrap();
    let carts = slot_store::scan_shelf(d.path(), slot_store::Platform::Pico8).unwrap();
    let stems: Vec<&str> = carts.iter().map(|c| c.stem.as_str()).collect();
    assert_eq!(stems, ["Splore", "Aardvark"]);
    assert!(slot_store::pico8::is_splore(&carts[0]));
}

#[test]
fn inserting_splore_hands_off_once_it_is_in_and_saves_the_slot_empty() {
    let d = card_with_pico8();
    let mut s = Session::boot(d.path().to_path_buf());
    let (power, _backlight) = common::panel(d.path(), Duration::from_secs(300));
    s.app_mut().set_power(power);
    for _ in 0..10 {
        s.update(1.0 / 60.0);
    }
    assert!(
        matches!(s.app().phase(), Phase::Shelf),
        "Splore alone isn't started on its own: {:?}",
        s.app().phase()
    );
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    let handed = loop {
        assert!(Instant::now() < deadline, "never handed off");
        s.update(1.0 / 60.0);
        if s.app().hand_off_pending() {
            // The picture PICO-8 starts over: the box saying Splore is loading, on top.
            let mut drawn = Vec::new();
            s.app().draw(&mut drawn);
            let mut boxed = Vec::new();
            slot_ui::loading_box::draw(s.app().canvas(), "Loading Splore...", &mut boxed);
            assert!(drawn.ends_with(&boxed), "no loading box over the shelf");
        }
        if let Some(to) = s.app_mut().take_hand_off() {
            assert!(!s.app().hand_off_pending());
            break to;
        }
        assert!(
            !matches!(s.app().phase(), Phase::Playing { .. }),
            "Splore never plays on a core"
        );
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(handed, HandOff::Splore { fill: false });
    // On screen the cart stays all the way in, under the loading box, until slot steps aside.
    assert!(s.app().splore_seated(), "{:?}", s.app().phase());
    assert_eq!(s.app().seat(), 1.0);
    // Saved as out of the slot, so slot comes back to the shelf rather than into Splore.
    let state = slot_store::read_slot_state(d.path());
    assert_eq!(state.cart, None);
}

/// START on Splore opens its board with Integer and Fill to pick between; the pick is kept
/// and Splore is handed off with it.
#[test]
fn splore_board_picks_integer_or_fill() {
    use slot_input::Action;
    use slot_store::pico8::SploreScreen;
    let d = card_with_pico8();
    let mut s = Session::boot(d.path().to_path_buf());
    for _ in 0..10 {
        s.update(1.0 / 60.0);
    }
    let app = s.app_mut();
    app.apply(Action::GbaDown(Btn::Start));
    assert_eq!(app.splore_picker(), Some(SploreScreen::Integer));
    assert_eq!(app.core_picker(), None, "Splore's board has no cores on it");
    // No faces are made here, so the board opens once it has waited for them.
    app.update(1.6);
    app.update(0.5);
    app.apply(Action::GbaDown(Btn::Right));
    assert_eq!(app.splore_picker(), Some(SploreScreen::Fill));
    app.update(0.25);
    app.apply(Action::GbaDown(Btn::A));
    // A's sparks, then the lid.
    app.update(0.7);
    assert_eq!(app.splore_picker(), None, "A closes the board");
    assert!(app.splore_fill());
    assert!(slot_store::read_slot_state(d.path()).splore_fill);

    app.apply(Action::GbaDown(Btn::Start));
    assert_eq!(
        app.splore_picker(),
        Some(SploreScreen::Fill),
        "the chip starts where it was left"
    );
}

/// PICO-8's shader is Off, LCD (slotPlus 3.4) or Shimmerless, Shimmerless to start with;
/// anything else on the card falls back to it.
#[test]
fn pico8_shader_is_off_lcd_or_shimmerless() {
    use slot_store::{read_slot_state, write_slot_state, Shader, SlotState};
    let d = card_with_pico8();
    assert_eq!(SlotState::default().shader_pico8, Shader::Shimmerless);
    let off = SlotState {
        shader_pico8: Shader::Off,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &off).unwrap();
    assert_eq!(read_slot_state(d.path()).shader_pico8, Shader::Off);
    let file = d.path().join("Config/slot.state");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("shader_pico8=off", "shader_pico8=lcd3x")).unwrap();
    assert_eq!(read_slot_state(d.path()).shader_pico8, Shader::Lcd3x);
    std::fs::write(&file, text.replace("shader_pico8=off", "shader_pico8=grid")).unwrap();
    assert_eq!(read_slot_state(d.path()).shader_pico8, Shader::Shimmerless);
}

/// A PICO-8 cart's board has fake-08 and, with the player's own PICO-8 on the card, PICO-8
/// itself to pick; a cart put on PICO-8 is handed off to it once it's in, its play time noted
/// for it.
#[test]
fn a_cart_picked_onto_the_players_pico8_is_handed_off_to_it() {
    use slot_input::Action;
    use slot_store::{Core, Platform};
    let d = card_with_pico8();
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    let rom = d.path().join("Games/PICO8/Aardvark.p8");
    std::fs::write(&rom, b"__lua__\n").unwrap();
    let mut s = Session::boot(d.path().to_path_buf());
    for _ in 0..10 {
        s.update(1.0 / 60.0);
    }
    let app = s.app_mut();
    app.apply(Action::GbaDown(Btn::Right));
    app.apply(Action::GbaUp(Btn::Right));
    app.update(0.5);
    let stem = app.selected_cart().map(|c| c.stem.clone());
    assert_eq!(stem.as_deref(), Some("Aardvark"));
    app.apply(Action::GbaDown(Btn::Start));
    assert_eq!(app.core_picker(), Some(Core::Fake08));
    app.update(1.6);
    app.update(0.5);
    app.apply(Action::GbaDown(Btn::Right));
    assert_eq!(app.core_picker(), Some(Core::Pico8));
    app.update(0.25);
    app.apply(Action::GbaDown(Btn::A));
    // A's sparks, then the lid.
    app.update(0.7);
    assert_eq!(app.core_picker(), None);
    assert_eq!(
        slot_store::core_for_platform(d.path(), "Aardvark", Platform::Pico8, Core::Mgba),
        Core::Pico8
    );

    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    let handed = loop {
        assert!(Instant::now() < deadline, "never handed off");
        s.update(1.0 / 60.0);
        if let Some(to) = s.app_mut().take_hand_off() {
            break to;
        }
        assert!(!matches!(s.app().phase(), Phase::Playing { .. }));
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(handed, HandOff::Cart { rom, fill: false });
    assert_eq!(slot_store::read_slot_state(d.path()).cart, None);
    let (_, stem) = slot_store::pico8::take_played(d.path(), u64::MAX / 2).unwrap();
    assert_eq!(stem, "Aardvark");
}

/// Without the player's PICO-8 a PICO-8 cart's board is fake-08's alone.
#[test]
fn without_the_players_pico8_a_carts_board_is_fake08s_alone() {
    use slot_input::Action;
    use slot_store::Core;
    let d = common::tmp_root_with_carts(&[]);
    common::clocked(d.path());
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    std::fs::write(d.path().join("Games/PICO8/Aardvark.p8"), b"__lua__\n").unwrap();
    // A shelf with one cart puts it straight in.
    std::fs::write(d.path().join("Games/PICO8/Bandicoot.p8"), b"__lua__\n").unwrap();
    let mut s = Session::boot(d.path().to_path_buf());
    for _ in 0..10 {
        s.update(1.0 / 60.0);
    }
    let app = s.app_mut();
    let stem = app.selected_cart().map(|c| c.stem.clone());
    assert_eq!(stem.as_deref(), Some("Aardvark"));
    app.apply(Action::GbaDown(Btn::Start));
    assert_eq!(app.core_picker(), Some(Core::Fake08));
    app.update(1.6);
    app.update(0.5);
    app.apply(Action::GbaDown(Btn::Right));
    app.update(0.25);
    assert_eq!(app.core_picker(), Some(Core::Fake08));
}

/// X held three seconds on a PICO-8 cart deletes it: it shakes, falls apart, and is gone
/// from the card and the shelf. Let go sooner and nothing happens; Splore can't be deleted.
#[test]
fn holding_x_on_a_pico8_cart_deletes_it() {
    use slot_input::Action;
    let d = card_with_pico8();
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    let doomed = d.path().join("Games/PICO8/Aardvark.p8");
    std::fs::write(&doomed, b"__lua__\n").unwrap();
    std::fs::write(d.path().join("Games/PICO8/Bandicoot.p8"), b"__lua__\n").unwrap();
    let states = d.path().join("States/PICO8/fake08/Aardvark");
    std::fs::create_dir_all(&states).unwrap();
    std::fs::write(states.join("resume.state"), b"x").unwrap();
    let mut s = Session::boot(d.path().to_path_buf());
    for _ in 0..10 {
        s.update(1.0 / 60.0);
    }
    let app = s.app_mut();
    // Splore leads the shelf, and isn't for deleting.
    assert!(!app.can_delete_selected());
    app.apply(Action::GbaDown(Btn::Right));
    app.apply(Action::GbaUp(Btn::Right));
    app.update(0.5);
    assert_eq!(app.selected_stem(), Some("Aardvark"));
    assert!(app.can_delete_selected());

    // Let go after two seconds: nothing.
    app.apply(Action::GbaDown(Btn::X));
    app.update(1.0);
    app.update(1.0);
    assert!(app.deleting_progress().is_some_and(|t| t > 0.5 && t < 1.0));
    app.apply(Action::GbaUp(Btn::X));
    app.update(2.0);
    assert_eq!(app.deleting_progress(), None);
    assert!(doomed.exists());

    // Hold it through.
    app.apply(Action::GbaDown(Btn::X));
    for _ in 0..4 {
        app.update(0.8);
    }
    assert!(app.deleting_progress().is_some_and(|t| t >= 1.0), "falling apart");
    // Letting go now doesn't save it.
    app.apply(Action::GbaUp(Btn::X));
    app.update(0.4);
    app.update(0.4);
    assert_eq!(app.deleting_progress(), None);
    assert!(!doomed.exists());
    assert!(!states.exists());
    let stems = app.shelf_stems();
    assert!(!stems.contains(&"Aardvark"), "{stems:?}");
    assert!(stems.contains(&"Bandicoot"), "{stems:?}");
    assert!(d.path().join("Games/PICO8/Bandicoot.p8").exists());
}

/// slotPlus 3.4: a fake-08 game's L1 fills the screen's height, square (480x480 on the RG SP),
/// as PICO-8's own Fill does, and R1 puts it back to 3x.
#[test]
fn l1_fills_a_fake08_games_height_and_r1_puts_it_back() {
    use slot_input::Action;
    use slot_store::{write_slot_state, Platform, SlotState};
    let d = common::tmp_root_with_carts(&[]);
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    std::fs::write(d.path().join("Games/PICO8/Aardvark.p8"), b"__lua__\n").unwrap();
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Aardvark".into()),
            cart_platform: Some(Platform::Pico8),
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let mut a = slot::app::App::boot(d.path());
    a.set_panel((720, 480));
    a.set_platform(Platform::Pico8);
    a.set_snapshot(common::StubSnapshot::boxed());
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Playing { .. }), "{:?}", a.phase());
    assert_eq!(a.game_layout().rect, [168.0, 48.0, 384.0, 384.0], "3x to start");
    assert!(a.takes_from_the_game(Action::GbaDown(Btn::L1)));
    a.apply(Action::GbaDown(Btn::L1));
    a.apply(Action::GbaUp(Btn::L1));
    a.update(1.0 / 60.0);
    assert_eq!(a.game_layout().rect, [120.0, 0.0, 480.0, 480.0], "L1 fills the height");
    a.apply(Action::GbaDown(Btn::R1));
    a.apply(Action::GbaUp(Btn::R1));
    a.update(1.0 / 60.0);
    assert_eq!(a.game_layout().rect, [168.0, 48.0, 384.0, 384.0], "R1, 3x again");
    // The in-game Screen page's Stretch row is PICO-8's Fill, the same as L1 and R1, and the
    // game keeps it.
    use slot_ui::{QuickRow, QuickValue};
    assert_eq!(a.quick_value(QuickRow::Stretch), Some(QuickValue::Off));
    assert!(!a.in_game_hidden().contains(&QuickRow::Stretch));
    a.apply(Action::QuickMenu);
    for step in [QuickRow::Settings, QuickRow::PlayScreen, QuickRow::Stretch] {
        for _ in 0..12 {
            if a.in_game_menu() == Some(step) {
                break;
            }
            a.apply(Action::GbaDown(Btn::Down));
            a.apply(Action::GbaUp(Btn::Down));
        }
        assert_eq!(a.in_game_menu(), Some(step), "never reached {step:?}");
        if step != QuickRow::Stretch {
            a.apply(Action::GbaDown(Btn::A));
            a.apply(Action::GbaUp(Btn::A));
        }
    }
    a.apply(Action::GbaDown(Btn::Right));
    a.apply(Action::GbaUp(Btn::Right));
    assert_eq!(a.quick_value(QuickRow::Stretch), Some(QuickValue::On));
    assert_eq!(
        slot::video_mode::chosen_video_mode(d.path(), "Aardvark"),
        Some(slot::video_mode::VideoMode::Stretch)
    );
}
