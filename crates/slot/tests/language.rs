//! slotPlus 3.4: slot in another language. Its own test program, as a language is chosen once
//! a process: the first App to boot here reads it.

mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::App;
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, SlotState};
use slot_ui::{QuickRow, QuickValue, Toast};

const SPANISH: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<language name="Español">
  <string en="Language">Idioma</string>
  <string en="Brightness">Brillo</string>
  <string en="On">Sí</string>
  <string en="Game Reset">Juego reiniciado</string>
  <string en="Same as {name}">Igual que {name}</string>
  <string en="Rumble"></string>
</language>
"#;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn a_language_on_the_card_is_chosen_under_system_and_used_from_the_next_start() {
    // No language on the card: no Language row.
    let d = tmp_root_with_carts(&["Aaa", "Zzz"]);
    let set = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &set).unwrap();
    let a = app_booting_at(d.path(), CLOCK_IS_SET).0;
    assert!(a.hidden_rows().contains(&QuickRow::Language));
    assert_eq!(QuickRow::Brightness.label(), "Brightness");

    // With slotPlus's own Español.xml in System/languages, and the player's own in Languages
    // (which wins), the row shows English and steps to Español, and slot starts again to speak
    // it.
    std::fs::create_dir_all(d.path().join("System/languages")).unwrap();
    std::fs::write(
        d.path().join("System/languages/Español.xml"),
        SPANISH.replace(">Brillo<", ">Luminosidad<"),
    )
    .unwrap();
    std::fs::write(
        d.path().join("System/languages/English.xml"),
        r#"<language name="English"><string en="Brightness">Brightness</string></language>"#,
    )
    .unwrap();
    std::fs::create_dir_all(d.path().join("Languages")).unwrap();
    std::fs::write(d.path().join("Languages/Mi español.xml"), SPANISH).unwrap();
    let mut a = app_booting_at(d.path(), CLOCK_IS_SET).0;
    assert!(!a.hidden_rows().contains(&QuickRow::Language));
    assert_eq!(a.language_choices(), ["English", "Español"]);
    assert_eq!(a.language_name(), "English");
    open_at(&mut a, QuickRow::Language);
    // Left/Right only step the row; A keeps the language and starts slot again.
    press(&mut a, Btn::Right);
    assert_eq!(a.language_shown(), "Español");
    assert_eq!(a.language_name(), "English");
    assert!(!a.relaunching(), "slot started again before A");
    press(&mut a, Btn::Right);
    assert_eq!(a.language_shown(), "English");
    press(&mut a, Btn::A);
    assert!(!a.relaunching(), "A with English still in use started slot again");
    press(&mut a, Btn::Left);
    assert_eq!(a.language_shown(), "Español");
    press(&mut a, Btn::A);
    assert_eq!(a.language_name(), "Español");
    assert!(a.relaunching(), "slot didn't start again for the language");
    assert_eq!(read_slot_state(d.path()).language, "Español");

    // The next start speaks Spanish; what the file leaves out, or leaves empty, stays English.
    let _a = app_booting_at(d.path(), CLOCK_IS_SET).0;
    assert_eq!(QuickRow::Brightness.label(), "Brillo");
    assert_eq!(QuickRow::Language.label(), "Idioma");
    assert_eq!(QuickValue::On.text(), "Sí");
    assert_eq!(QuickRow::Rumble.label(), "Rumble");
    assert_eq!(QuickRow::Mono.label(), "Mono Sound");
    assert_eq!(Toast::GameReset.text(), "Juego reiniciado");
    assert_eq!(
        Toast::Duplicate(QuickRow::ShelfFavorite).text(),
        format!("Igual que {}", QuickRow::ShelfFavorite.label())
    );
}
