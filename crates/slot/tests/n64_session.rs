//! slotPlus (GKD): an N64 game's L2 and R2 are its own (Z, and the C buttons on the face
//! buttons), not slot's rewind and fast forward.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use slot::app::Phase;
use slot::session::Session;
use slot_input::{Btn, RawEvent};
use slot_retro::ButtonMask;

fn n64_playing(root: &Path) -> Session {
    slot_store::set_home_consoles(true);
    for dir in ["Games/N64", "Saves/N64", "States/N64", "Labels/N64"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let mut rom = vec![0u8; 0x1000];
    rom[..4].copy_from_slice(&[0x80, 0x37, 0x12, 0x40]);
    std::fs::write(root.join("Games/N64/Test.z64"), rom).unwrap();
    common::clocked(root);
    let mut s = Session::boot(root.to_path_buf());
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
    // The cart goes in and the screen comes up.
    while !s.app().stick_is_the_games() {
        assert!(
            Instant::now() < deadline,
            "no N64 game came up on screen: {:?}",
            s.app().phase()
        );
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    s
}

fn pad(s: &Session) -> u16 {
    s.emu().expect("no core in the slot").input().0
}

#[test]
fn l2_and_r2_reach_an_n64_game_and_not_rewind_or_fast_forward() {
    let d = common::tmp_root_with_carts(&[]);
    let mut s = n64_playing(d.path());

    s.feed([RawEvent::Down(Btn::L2)], 1000);
    assert_ne!(pad(&s) & ButtonMask::L2, 0, "L2 (Z) did not reach the game");
    s.feed([RawEvent::Down(Btn::R2)], 1050);
    assert_ne!(
        pad(&s) & ButtonMask::R2,
        0,
        "R2 (the C buttons) did not reach the game"
    );
    s.feed([RawEvent::Down(Btn::A)], 1060);
    assert_ne!(
        pad(&s) & ButtonMask::A,
        0,
        "a face button under R2 did not reach the game"
    );
    s.feed([RawEvent::Up(Btn::A)], 1070);
    s.feed([RawEvent::Up(Btn::R2)], 1100);
    s.feed([RawEvent::Up(Btn::L2)], 1150);
    assert_eq!(
        pad(&s) & (ButtonMask::L2 | ButtonMask::R2),
        0,
        "a trigger stayed down"
    );
    assert_eq!(s.app().ff_badge(), None, "R2 fast forwarded as well");

    // R2 tapped twice is not the fast forward latch either.
    for t in [1200, 1300] {
        s.feed([RawEvent::Down(Btn::R2)], t);
        s.feed([RawEvent::Up(Btn::R2)], t + 50);
    }
    assert_eq!(
        s.app().ff_badge(),
        None,
        "two taps of R2 latched fast forward"
    );
}
