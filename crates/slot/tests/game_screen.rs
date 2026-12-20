//! slotPlus: a game's own screen settings: SELECT held 3 seconds on the in-game Screen page.

mod common;

use common::{app_playing_in, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, Platform, Shader};
use slot_ui::QuickRow;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_screen_page(a: &mut App) {
    a.apply(Action::QuickMenu);
    for step in [QuickRow::Settings, QuickRow::PlayScreen] {
        for _ in 0..12 {
            if a.in_game_menu() == Some(step) {
                break;
            }
            press(a, Btn::Down);
        }
        assert_eq!(a.in_game_menu(), Some(step));
        press(a, Btn::A);
    }
}

fn hold_select(a: &mut App, secs: f32) {
    a.select_raw(true);
    for _ in 0..(secs * 60.0) as u32 {
        a.update(1.0 / 60.0);
    }
    a.select_raw(false);
}

fn step_shader(a: &mut App) -> Shader {
    for _ in 0..12 {
        if a.in_game_menu() == Some(QuickRow::Shader) {
            break;
        }
        press(a, Btn::Up);
    }
    assert_eq!(a.in_game_menu(), Some(QuickRow::Shader));
    press(a, Btn::Right);
    a.screen_shader()
}

#[test]
fn a_game_follows_its_shelf_until_select_is_held_three_seconds() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    open_screen_page(&mut a);
    assert!(!a.game_screen_on());
    hold_select(&mut a, 2.5);
    assert!(!a.game_screen_on(), "a short hold changes nothing");
    hold_select(&mut a, 3.2);
    assert!(a.game_screen_on());
}

#[test]
fn a_games_own_shader_stays_off_the_shelf_and_comes_back_with_the_game() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    let shelf = a.screen_shader();
    open_screen_page(&mut a);
    hold_select(&mut a, 3.2);
    let own = step_shader(&mut a);
    assert_ne!(own, shelf);
    // The card keeps the shelf's shader in the state file and the game's beside it.
    assert_eq!(read_slot_state(d.path()).shader_gba, shelf);
    let lines = slot_store::game_screen::read(d.path(), Platform::Gba, "Emerald").expect("kept");
    assert!(lines.contains(&("shader_gba".to_string(), own.name().to_string())));

    // Another start of the same game takes its own shader; another game takes the shelf's.
    let mut b = app_playing_in(d.path(), "Emerald");
    b.enter_game_screen(Platform::Gba, "Emerald");
    assert!(b.game_screen_on());
    assert_eq!(b.screen_shader(), own);
    let mut c = app_playing_in(d.path(), "Fusion");
    c.enter_game_screen(Platform::Gba, "Fusion");
    assert!(!c.game_screen_on());
    assert_eq!(c.screen_shader(), shelf);
}

#[test]
fn holding_select_again_drops_the_games_own_settings() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    let shelf = a.screen_shader();
    open_screen_page(&mut a);
    hold_select(&mut a, 3.2);
    step_shader(&mut a);
    hold_select(&mut a, 3.2);
    assert!(!a.game_screen_on());
    assert_eq!(a.screen_shader(), shelf);
    assert!(slot_store::game_screen::read(d.path(), Platform::Gba, "Emerald").is_none());
}

#[test]
fn brightness_is_never_a_games_own() {
    for p in [Platform::Gba, Platform::Gb, Platform::Gbc, Platform::Nes, Platform::Nds] {
        let keys = slot_store::screen_keys(p);
        assert!(!keys.is_empty());
        for k in ["brightness", "blue_light", "saturation", "contrast"] {
            assert!(!keys.iter().any(|have| have == k), "{p:?} {k}");
        }
    }
    assert!(slot_store::screen_keys(Platform::Nes).contains(&"nes_tv_aspect".to_string()));
}

#[test]
fn select_held_outside_the_screen_page_does_nothing() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    hold_select(&mut a, 3.5);
    assert!(!a.game_screen_on());
    a.apply(Action::QuickMenu);
    hold_select(&mut a, 3.5);
    assert!(!a.game_screen_on());
}

#[test]
fn a_renamed_game_keeps_its_own_screen_settings_and_a_deleted_one_drops_them() {
    use slot_store::game_screen::{carry, read, write};
    let d = tempfile::tempdir().unwrap();
    let lines = vec![("gba_shader".to_string(), "clean".to_string())];
    write(d.path(), Platform::Gba, "Emerald", &lines).unwrap();
    carry(d.path(), Platform::Gba, "Emerald", Some("Pokemon Emerald"));
    assert_eq!(read(d.path(), Platform::Gba, "Emerald"), None);
    assert_eq!(read(d.path(), Platform::Gba, "Pokemon Emerald"), Some(lines));
    carry(d.path(), Platform::Gba, "Pokemon Emerald", None);
    assert_eq!(read(d.path(), Platform::Gba, "Pokemon Emerald"), None);
}
