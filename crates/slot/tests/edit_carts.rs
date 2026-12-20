//! slotPlus 3.4: Library → Rename & Delete. On a system's own shelf, a tap of X renames the
//! cart in front (its name on the shelf and its place there, never its file or save), and X
//! held three seconds asks "Delete <name>?" before the cart goes.

mod common;

use common::tmp_root_with_carts;
use slot::app::{App, CRUMBLE_MS, DELETE_HOLD_MS};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use tempfile::TempDir;

fn card(edit_carts: bool) -> (TempDir, App) {
    let d = tmp_root_with_carts(&["Apotris", "Drill Dozer", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            edit_carts,
            ..SlotState::default()
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    for _ in 0..4 {
        if a.selected_stem() == Some("Fusion") {
            break;
        }
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.selected_stem(), Some("Fusion"));
    (d, a)
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn rom_path(d: &TempDir, stem: &str) -> std::path::PathBuf {
    d.path().join("Games/GBA").join(format!("{stem}.gba"))
}

fn tap_x(a: &mut App) {
    a.apply(Action::GbaDown(Btn::X));
    a.tick_ms(a.now() + 100);
    a.apply(Action::GbaUp(Btn::X));
}

fn hold_x(a: &mut App) {
    a.apply(Action::GbaDown(Btn::X));
    a.tick_ms(a.now() + DELETE_HOLD_MS + 10);
    a.apply(Action::GbaUp(Btn::X));
    a.tick_ms(a.now() + 1);
}

fn type_text(a: &mut App, text: &str) {
    for ch in text.chars() {
        let want = ch.to_string();
        let kb = a.keyboard().expect("no keyboard");
        let (r, c) = kb
            .rows()
            .iter()
            .enumerate()
            .find_map(|(r, row)| {
                row.iter()
                    .position(|cap| kb.label(*cap) == want)
                    .map(|c| (r, c))
            })
            .unwrap_or_else(|| panic!("no key for {ch}"));
        for _ in 0..12 {
            if a.keyboard().unwrap().row() == r {
                break;
            }
            press(a, Btn::Down);
        }
        for _ in 0..12 {
            if a.keyboard().unwrap().col() == c {
                break;
            }
            press(a, Btn::Right);
        }
        press(a, Btn::A);
    }
}

fn shown(a: &App) -> Vec<String> {
    a.carts().map(slot_ui::label_text).collect()
}

#[test]
fn x_does_nothing_until_it_is_turned_on() {
    let (d, mut a) = card(false);
    tap_x(&mut a);
    assert!(a.keyboard().is_none());
    hold_x(&mut a);
    assert!(!a.delete_asking());
    assert!(rom_path(&d, "Fusion").exists());
}

#[test]
fn a_tap_renames_the_cart_on_the_shelf_only() {
    let (d, mut a) = card(true);
    std::fs::create_dir_all(d.path().join("Saves/GBA")).unwrap();
    std::fs::write(d.path().join("Saves/GBA/Fusion.sav"), b"save").unwrap();
    tap_x(&mut a);
    let kb = a.keyboard().expect("the keyboard");
    assert_eq!(kb.text(), "Fusion", "starts from its name");
    for _ in 0..6 {
        press(&mut a, Btn::B);
    }
    type_text(&mut a, "aaa");
    press(&mut a, Btn::Start);
    assert!(a.keyboard().is_none());
    assert_eq!(
        shown(&a),
        ["aaa", "Apotris", "Drill Dozer"],
        "sorted by its new name"
    );
    assert_eq!(a.selected_stem(), Some("Fusion"), "still in front");
    assert!(rom_path(&d, "Fusion").exists(), "the file keeps its name");
    assert!(
        d.path().join("Saves/GBA/Fusion.sav").exists(),
        "and so does its save"
    );

    // Kept on the card.
    let b = App::boot(d.path());
    let names: Vec<String> = b
        .carts()
        .filter(|c| c.stem == "Fusion")
        .map(slot_ui::label_text)
        .collect();
    assert!(names.iter().all(|n| n == "aaa"), "{names:?}");

    // Cleared, it has its own name back.
    tap_x(&mut a);
    for _ in 0..4 {
        press(&mut a, Btn::B);
    }
    press(&mut a, Btn::Start);
    assert_eq!(shown(&a), ["Apotris", "Drill Dozer", "Fusion"]);
    assert!(!d.path().join(slot_store::names::NAMES_FILE).exists());
}

#[test]
fn a_hold_asks_before_the_cart_is_deleted() {
    let (d, mut a) = card(true);
    std::fs::create_dir_all(d.path().join("Saves/GBA")).unwrap();
    std::fs::write(d.path().join("Saves/GBA/Fusion.sav"), b"save").unwrap();
    hold_x(&mut a);
    assert!(a.keyboard().is_none(), "a hold isn't a tap");
    assert!(a.delete_asking());
    assert_eq!(a.delete_ask_text().as_deref(), Some("Delete Fusion?"));
    press(&mut a, Btn::B);
    assert!(!a.delete_asking());
    a.tick_ms(a.now() + CRUMBLE_MS * 2);
    assert!(rom_path(&d, "Fusion").exists(), "B keeps it");

    hold_x(&mut a);
    assert!(a.delete_asking());
    press(&mut a, Btn::A);
    a.tick_ms(a.now() + 1);
    a.tick_ms(a.now() + CRUMBLE_MS + 10);
    assert!(!rom_path(&d, "Fusion").exists(), "A deletes it");
    assert!(
        d.path().join("Saves/GBA/Fusion.sav").exists(),
        "its save stays"
    );
    assert_eq!(shown(&a), ["Apotris", "Drill Dozer"]);
}

#[test]
fn letting_go_early_deletes_nothing() {
    let (d, mut a) = card(true);
    a.apply(Action::GbaDown(Btn::X));
    a.tick_ms(a.now() + DELETE_HOLD_MS / 2);
    a.apply(Action::GbaUp(Btn::X));
    a.tick_ms(a.now() + DELETE_HOLD_MS);
    assert!(a.keyboard().is_none(), "too long for a tap");
    assert!(!a.delete_asking());
    assert!(rom_path(&d, "Fusion").exists());
}

/// X Rename is unseen until the cart in front has been left alone two seconds, then fades
/// in (at the top right), and goes at the next press.
#[test]
fn the_rename_hint_waits_and_goes_at_a_press() {
    let (_d, mut a) = card(true);
    a.tick_ms(a.now() + 1);
    assert_eq!(a.rename_hint_alpha(), 0.0);
    a.tick_ms(a.now() + 1900);
    assert_eq!(a.rename_hint_alpha(), 0.0, "not before two seconds");
    a.tick_ms(a.now() + 500);
    assert_eq!(a.rename_hint_alpha(), 1.0);
    press(&mut a, Btn::Left);
    a.tick_ms(a.now() + 16);
    assert_eq!(a.rename_hint_alpha(), 0.0, "gone as the shelf moves");
    a.tick_ms(a.now() + 2500);
    assert_eq!(
        a.rename_hint_alpha(),
        1.0,
        "and back on the next cart, in its time"
    );

    let (_d, mut b) = card(false);
    b.tick_ms(b.now() + 5000);
    assert_eq!(b.rename_hint_alpha(), 0.0, "Rename & Delete off");
}
