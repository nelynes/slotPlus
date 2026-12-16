//! slotPlus (GKD): Settings → Play lists the systems with games, and each system has its own
//! Play settings. `BASEOS_TARGET` is read once per process, so this file sets it before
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

/// Settings → Play.
fn open_play(a: &mut App) {
    a.apply(Action::QuickMenu);
    for _ in 0..QuickRow::Game.position(&a.hidden_rows()) {
        press(a, Btn::Down);
    }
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
fn play_lists_the_systems_with_games_and_each_keeps_its_own_settings() {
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

    open_play(&mut a);
    assert_eq!(
        shown(&a),
        [
            QuickRow::PlaySysGba,
            QuickRow::PlaySysSnes,
            QuickRow::PlaySysN64,
            QuickRow::PlaySysNds,
        ],
        "the systems with games, and nothing else"
    );

    // The N64's page: no rewind (its states are too big) and no left stick (the game has
    // it); Overclock moved here from Screen; one core, so no Default Core.
    open_row(&mut a, QuickRow::PlaySysN64);
    assert_eq!(
        shown(&a),
        [
            QuickRow::SysFastForward,
            QuickRow::SysRumble,
            QuickRow::SysResume,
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
    while a.quick_menu() != Some(QuickRow::SysFastForward) {
        press(&mut a, Btn::Up);
    }
    // It starts where the card was.
    assert_eq!(
        a.quick_value(QuickRow::SysFastForward),
        Some(QuickValue::Speed2)
    );
    press(&mut a, Btn::Left);
    // The step below 2× is 1.5× with sound, as on the card-wide row.
    assert_eq!(
        a.quick_value(QuickRow::SysFastForward),
        Some(QuickValue::Speed1_5Sound)
    );
    press(&mut a, Btn::B);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::PlaySysN64),
        "Back lands on its row"
    );

    // The SNES's page: rewind and the stick, its two cores, no rumble or overclock; its fast
    // forward is still the card's.
    press(&mut a, Btn::Up);
    press(&mut a, Btn::A);
    assert_eq!(
        shown(&a),
        [
            QuickRow::SysFastForward,
            QuickRow::SysRewind,
            QuickRow::SysLeftStick,
            QuickRow::SysResume,
            QuickRow::SysDefaultCore,
        ]
    );
    assert_eq!(
        a.quick_value(QuickRow::SysFastForward),
        Some(QuickValue::Speed2)
    );
    assert_eq!(
        a.quick_value(QuickRow::SysDefaultCore),
        Some(QuickValue::CoreSnes9x)
    );
    open_row(&mut a, QuickRow::SysRewind);
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::SysRewind), Some(QuickValue::Off));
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
    press(&mut a, Btn::B);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::PlaySysNds));
    press(&mut a, Btn::A);
    assert_eq!(
        shown(&a),
        [
            QuickRow::SysFastForward,
            QuickRow::SysRumble,
            QuickRow::SysLeftStick,
            QuickRow::SysResume,
        ]
    );
    assert_eq!(a.quick_value(QuickRow::SysRumble), Some(QuickValue::Off));
    assert_eq!(
        a.quick_value(QuickRow::SysFastForward),
        Some(QuickValue::Speed2)
    );
    open_row(&mut a, QuickRow::SysRumble);
    press(&mut a, Btn::Right);
    assert!(read_slot_state(d.path()).play_for(Platform::Nds).rumble);

    // Screen → Nintendo 64 keeps only how it looks.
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
