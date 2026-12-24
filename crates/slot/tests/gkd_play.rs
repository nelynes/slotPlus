//! slotPlus (GKD): each system's shelf has its own Play settings, under MENU → Play. `BASEOS_TARGET` is read once per process, so this file sets it before
//! anything asks, and keeps to one test.
mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::App;
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, Platform, SlotState};
use slot_ui::{QuickRow, QuickValue};

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

/// A system's shelf, MENU, Play.
fn open_play(a: &mut App, system: Platform) {
    a.apply(Action::QuickMenu);
    if a.quick_menu().is_some() {
        a.apply(Action::QuickMenu);
    }
    common::stand_at(a, system);
    common::open_menu_at(a, QuickRow::ShelfPlay);
    press(a, Btn::A);
}

/// Down the list to a row, and A.
fn open_row(a: &mut App, row: QuickRow) {
    let hidden = a.hidden_rows();
    let from = a.quick_menu().unwrap().position(&hidden);
    for _ in from..row.position(&hidden) {
        press(a, Btn::Down);
    }
    assert_eq!(a.quick_menu(), Some(row));
    press(a, Btn::A);
}

fn shown(a: &App) -> Vec<QuickRow> {
    a.quick_menu().unwrap().shown(&a.hidden_rows()).to_vec()
}

#[test]
fn each_systems_shelf_keeps_its_own_play_settings() {
    std::env::set_var("BASEOS_TARGET", "gkd350hultra");
    slot_store::set_home_consoles(true);
    let d = tmp_root_with_carts(&["Emerald"]);
    for (dir, file) in [
        ("N64", "Mario.z64"),
        ("SNES", "Zelda.sfc"),
        ("NDS", "Kirby.nds"),
    ] {
        let dir = d.path().join("Games").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), vec![0u8; 0x8000]).unwrap();
    }
    // A card from before: one set of Play settings for every system.
    let before = SlotState {
        clock_set: true,
        ff_speed: 8, // 2×, in quarters
        rewind: true,
        rumble: true,
        left_stick_dpad: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &before).unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    a.set_left_stick(true);

    // The N64's page: no rewind (its states are too big) and no left stick (the game has
    // it); Overclock moved here from Screen; one core, so no Default Core.
    open_play(&mut a, Platform::N64);
    assert_eq!(
        shown(&a),
        [
            QuickRow::FastForward,
            QuickRow::Rumble,
            QuickRow::ResumeInsert,
            QuickRow::N64Overclock,
            QuickRow::N64FrameSkip,
        ]
    );
    // Frame Skip: Off until asked, then Auto, kept on the card.
    assert_eq!(a.quick_value(QuickRow::N64FrameSkip), Some(QuickValue::Off));
    while a.quick_menu() != Some(QuickRow::N64FrameSkip) {
        press(&mut a, Btn::Down);
    }
    press(&mut a, Btn::Right);
    assert_eq!(
        a.quick_value(QuickRow::N64FrameSkip),
        Some(QuickValue::Auto)
    );
    assert!(read_slot_state(d.path()).frameskip_n64);
    while a.quick_menu() != Some(QuickRow::FastForward) {
        press(&mut a, Btn::Up);
    }
    // It starts where the card was.
    assert_eq!(
        a.quick_value(QuickRow::FastForward),
        Some(QuickValue::Speed2)
    );
    press(&mut a, Btn::Left);
    // The step below 2× is 1.5× with sound, as on the card-wide row.
    assert_eq!(
        a.quick_value(QuickRow::FastForward),
        Some(QuickValue::Speed1_5Sound)
    );
    press(&mut a, Btn::B);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::ShelfPlay),
        "Back lands on its row"
    );

    // The SNES's page: rewind and the stick, its two cores, no rumble or overclock; its fast
    // forward is still the card's.
    open_play(&mut a, Platform::Snes);
    assert_eq!(
        shown(&a),
        [
            QuickRow::FastForward,
            QuickRow::Rewind,
            QuickRow::LeftStick,
            QuickRow::ResumeInsert,
            QuickRow::SysDefaultCore,
        ]
    );
    assert_eq!(
        a.quick_value(QuickRow::FastForward),
        Some(QuickValue::Speed2)
    );
    assert_eq!(
        a.quick_value(QuickRow::SysDefaultCore),
        Some(QuickValue::CoreSnes9x)
    );
    open_row(&mut a, QuickRow::Rewind);
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Rewind), Some(QuickValue::Off));
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::SysDefaultCore));
    press(&mut a, Btn::Right);
    let lines = a.default_core_lines().expect("a change of core asks first");
    assert_eq!(lines[0], "Play SNES on Snes9x 2010?");
    press(&mut a, Btn::B);

    // Kept, each system on its own; the GBA, untouched, still plays on the card's.
    let s = read_slot_state(d.path());
    assert_eq!(s.play_for(Platform::N64).ff_speed, 6, "1.5×");
    assert!(!s.play_for(Platform::Snes).rewind);
    assert_eq!(s.play_for(Platform::Snes).ff_speed, 8);
    assert!(s.play_for(Platform::Gba).rewind);
    assert_eq!(s.play_for(Platform::Gba).ff_speed, 8);

    // The DS's page: no rewind; Rumble (DSperate's Rumble Pak), off though the card's is on,
    // as the pak slows games that poll slot 2.
    open_play(&mut a, Platform::Nds);
    assert_eq!(
        shown(&a),
        [
            QuickRow::FastForward,
            QuickRow::Rumble,
            QuickRow::LeftStick,
            QuickRow::ResumeInsert,
        ]
    );
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::Off));
    assert_eq!(
        a.quick_value(QuickRow::FastForward),
        Some(QuickValue::Speed2)
    );
    open_row(&mut a, QuickRow::Rumble);
    press(&mut a, Btn::Right);
    assert!(read_slot_state(d.path()).play_for(Platform::Nds).rumble);

    // The N64's Screen page keeps only how it looks.
    assert_eq!(
        QuickRow::SCREEN_N64,
        [QuickRow::N64Shader, QuickRow::N64Scale]
    );
}

/// slotPlus (GKD): the Master System's Default Core row names its core (it was blank), and
/// offers its other.
#[test]
fn the_master_systems_default_core_row_names_its_cores() {
    use slot_store::Core;
    assert_eq!(
        QuickValue::core(Core::PicoDrive),
        Some(QuickValue::CorePicoDrive)
    );
    assert_eq!(
        QuickValue::core(Core::Gearsystem),
        Some(QuickValue::CoreGearsystem)
    );
    assert_eq!(
        QuickValue::core(Core::ArqSnes),
        Some(QuickValue::CoreArqSnes)
    );
    assert_eq!(QuickValue::CorePicoDrive.text(), "PicoDrive");
    assert_eq!(QuickValue::CoreGearsystem.text(), "Gearsystem");
    assert_eq!(QuickValue::CoreArqSnes.text(), "arqSNES");
}
