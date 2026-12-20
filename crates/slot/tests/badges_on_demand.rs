//! slotPlus 3.4: a game's achievement badges are fetched while it's played, the first times
//! it's played, so Wi-Fi stays up in a game only until they're on the card.

mod common;

use slot::app::App;

fn held_after(a: &mut App, ticks: usize) -> bool {
    for _ in 0..ticks {
        let t = a.now();
        a.tick_ms(t + 1_000);
    }
    a.wifi().held
}

#[test]
fn wifi_stays_up_in_a_game_only_while_its_badges_are_coming() {
    if !slot::achievements_on() {
        return;
    }
    let d = common::tmp_root_with_carts(&["Emerald"]);
    let mut a = common::app_playing_in(d.path(), "Emerald");
    let mut fake = slot::wifi::Fake::demo();
    slot::wifi::Backend::add(&mut fake, "Home", "password", false);
    a.set_wifi(slot::wifi::Wifi::inline(Box::new(fake)));
    assert!(!held_after(&mut a, 6), "a game lets Wi-Fi go");
    a.set_badges_wanted(true);
    assert!(held_after(&mut a, 6), "but not while its badges are coming");
    a.set_badges_wanted(false);
    assert!(!held_after(&mut a, 6), "and lets it go once they're in");
}

#[test]
fn wifi_switched_off_stays_off_for_badges() {
    if !slot::achievements_on() {
        return;
    }
    let d = common::tmp_root_with_carts(&["Emerald"]);
    let mut a = common::app_playing_in(d.path(), "Emerald");
    let mut fake = slot::wifi::Fake::demo();
    slot::wifi::Backend::add(&mut fake, "Home", "password", false);
    a.set_wifi(slot::wifi::Wifi::inline(Box::new(fake)));
    a.set_wifi_off(true);
    a.set_badges_wanted(true);
    assert!(!held_after(&mut a, 6));
}
