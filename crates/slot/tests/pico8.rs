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
fn inserting_splore_hands_off_once_it_is_in_and_leaves_the_slot_empty() {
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
        if let Some(to) = s.app_mut().take_hand_off() {
            break to;
        }
        assert!(
            !matches!(s.app().phase(), Phase::Playing { .. }),
            "Splore never plays on a core"
        );
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(handed, HandOff::Splore);
    assert!(
        matches!(s.app().phase(), Phase::Shelf),
        "{:?}",
        s.app().phase()
    );
    // Saved as out of the slot, so slot comes back to the shelf rather than into Splore.
    let state = slot_store::read_slot_state(d.path());
    assert_eq!(state.cart, None);
}
