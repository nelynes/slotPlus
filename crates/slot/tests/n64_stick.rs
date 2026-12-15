//! slotPlus (GKD): the stick reaches an N64 game, on the GKD, also after the in-game menu.
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use slot::app::Phase;
use slot::session::Session;
use slot_input::{Btn, RawEvent};

fn n64_playing(root: &Path) -> Session {
    std::env::set_var("BASEOS_TARGET", "gkd350hultra");
    slot_store::set_home_consoles(true);
    for dir in ["Games/N64", "Saves/N64", "States/N64", "Labels/N64"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let mut rom = vec![0u8; 0x1000];
    rom[..4].copy_from_slice(&[0x80, 0x37, 0x12, 0x40]);
    std::fs::write(root.join("Games/N64/Test.z64"), rom).unwrap();
    common::clocked(root);
    let mut s = Session::boot(root.to_path_buf());
    s.app_mut().set_left_stick(true);
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut now = 16;
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the N64 cart never seated");
        if now % 200 == 16 {
            s.feed([RawEvent::Down(Btn::A)], now);
            s.feed([RawEvent::Up(Btn::A)], now + 8);
        }
        s.update(1.0 / 60.0);
        now += 16;
        std::thread::sleep(Duration::from_millis(1));
    }
    while !s.app().stick_is_the_games() {
        assert!(
            Instant::now() < deadline,
            "no N64 game on screen: {:?}",
            s.app().phase()
        );
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    s
}

#[test]
fn the_stick_reaches_an_n64_game_on_the_gkd() {
    let d = common::tmp_root_with_carts(&[]);
    let mut s = n64_playing(d.path());
    s.app_mut().set_stick((20000, -9000));
    s.update(1.0 / 60.0);
    eprintln!("dpad steer: {}", s.app().left_stick_dpad());
    assert_eq!(s.app().analog(), (20000, -9000));
}

fn press(s: &mut Session, btn: slot_input::Btn) {
    s.app_mut().apply(slot_input::Action::GbaDown(btn));
    s.app_mut().apply(slot_input::Action::GbaUp(btn));
}

#[test]
fn the_stick_still_reaches_an_n64_game_after_its_play_page() {
    use slot_ui::QuickRow;
    let d = common::tmp_root_with_carts(&[]);
    let mut s = n64_playing(d.path());
    s.app_mut().apply(slot_input::Action::QuickMenu);
    for step in [QuickRow::Settings, QuickRow::PlayGameplay] {
        for _ in 0..12 {
            if s.app().in_game_menu() == Some(step) {
                break;
            }
            press(&mut s, Btn::Down);
        }
        assert_eq!(s.app().in_game_menu(), Some(step));
        press(&mut s, Btn::A);
    }
    eprintln!("on the page: {:?}", s.app().in_game_menu());
    for _ in 0..3 {
        press(&mut s, Btn::Right);
        press(&mut s, Btn::Down);
    }
    for i in 0..6 {
        if s.app().in_game_menu().is_none() {
            break;
        }
        eprintln!("back {i}: {:?}", s.app().in_game_menu());
        press(&mut s, Btn::B);
    }
    for _ in 0..30 {
        s.update(1.0 / 60.0);
    }
    s.app_mut().set_stick((20000, -9000));
    eprintln!(
        "menu {:?} phase {:?} visible {}",
        s.app().in_game_menu(),
        s.app().phase(),
        s.app().game_visible()
    );
    assert_eq!(s.app().analog(), (20000, -9000));
}
