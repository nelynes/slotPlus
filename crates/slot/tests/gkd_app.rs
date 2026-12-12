//! The app as the GKD runs it. `BASEOS_TARGET` is read once per process, so this file keeps
//! a single test that sets it before anything asks.
mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::video_mode::VideoMode;
use slot_store::{write_slot_state, Platform, Scale, SlotState};
use slot_ui::{QuickRow, QuickValue};

#[test]
fn the_gkd_game_boy_has_no_sp_screen_and_no_stretch() {
    std::env::set_var("BASEOS_TARGET", "gkd350hultra");
    assert!(slot::video_mode::gba_scales_square());
    let d = tmp_root_with_carts(&["Emerald"]);
    for (dir, file) in [("GB", "Tetris.gb"), ("GBC", "Crystal.gbc")] {
        let dir = d.path().join("Games").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), vec![0u8; 0x8000]).unwrap();
    }
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    a.set_panel((1600, 1440));
    for platform in [Platform::Gb, Platform::Gbc] {
        assert!(a.stretch_choices(platform).is_empty(), "{platform:?}");
        assert_eq!(a.resolved_scale(platform), Scale::Integer, "{platform:?}");
        assert_eq!(a.scale_choices(platform).len(), 1, "{platform:?}");
    }
    assert_eq!(
        a.scale_choices(Platform::Gba),
        [Scale::Integer, Scale::IntegerPlus, Scale::FullScreen]
    );
    let hidden = a.hidden_rows();
    for row in [
        QuickRow::GbScale,
        QuickRow::GbcScale,
        QuickRow::GbStretch,
        QuickRow::GbcStretch,
    ] {
        assert!(hidden.contains(&row), "{row:?} shows");
    }
    a.set_platform(Platform::Gb);
    a.set_video_mode(VideoMode::Stretch);
    assert!(
        !a.picture_fills(),
        "a saved Stretch opens full size, not stretched"
    );
    assert!(a.taken_buttons().is_empty(), "L1 and R1 switch nothing");

    // Systems that leave bezels at their whole size get Integer, Integer+ and Full Screen;
    // the Game Gear fills the screen at 10x, so it has Integer alone (the user, 2026-12-11).
    // The Lynx's Full Screen is its 10x Integer (it fills the width), and the TurboGrafx-16's
    // its 6x (it fills the height), so theirs is left out.
    for platform in [Platform::Lynx, Platform::Tg16] {
        assert_eq!(
            a.scale_choices(platform),
            [Scale::Integer, Scale::IntegerPlus],
            "{platform:?}"
        );
    }
    for platform in [Platform::Ws, Platform::Ngp] {
        assert_eq!(
            a.scale_choices(platform),
            [Scale::Integer, Scale::IntegerPlus, Scale::FullScreen],
            "{platform:?}"
        );
    }
    assert_eq!(a.scale_choices(Platform::Gg), [Scale::Integer]);
    let hidden = a.hidden_rows();
    for row in [
        QuickRow::WsScale,
        QuickRow::LynxScale,
        QuickRow::NgpScale,
        QuickRow::Tg16Scale,
    ] {
        assert!(!hidden.contains(&row), "{row:?} hidden");
    }
    // The NES's 256x240 at 6x is the screen's full height, so its Full Screen is the same picture.
    assert_eq!(
        a.scale_choices(Platform::Nes),
        [Scale::Integer, Scale::IntegerPlus]
    );
    assert!(!hidden.contains(&QuickRow::NesShader));
    // The NeoGeo Pocket draws just its 160x152 picture, at its biggest whole size.
    a.set_platform(Platform::Ngp);
    a.set_video_mode(VideoMode::Actual);
    let src = a.source_rect();
    assert_eq!((src[2] * 240.0).round(), 160.0, "{src:?}");
    assert_eq!((src[3] * 160.0).round(), 152.0, "{src:?}");
    let rect = a.game_layout().rect;
    let tall = rect[3] * 1440.0 / 480.0;
    assert_eq!(tall.round(), 152.0 * 9.0, "{rect:?}");
    assert!(
        a.taken_buttons().is_empty(),
        "L1 and R1 switch nothing on the NeoGeo Pocket"
    );
    // An NES game fills the height at 6x, and L1 and R1 are the game's (a disk's side and eject).
    a.set_platform(Platform::Nes);
    let src = a.source_rect();
    assert_eq!((src[2] * 360.0).round(), 256.0, "{src:?}");
    assert_eq!((src[3] * 240.0).round(), 240.0, "{src:?}");
    let rect = a.game_layout().rect;
    assert_eq!((rect[3] * 1440.0 / 480.0).round(), 1440.0, "{rect:?}");
    assert!(a.taken_buttons().is_empty());

    // Every row of the NES page knows that page as its own.
    for row in QuickRow::SCREEN_NES {
        assert_eq!(row.page(), &QuickRow::SCREEN_NES[..], "{row:?}");
    }
    // Aspect: Uncorrected or 4:3, on the NES page and in an NES game alone.
    assert!(!a.hidden_rows().contains(&QuickRow::NesAspect));
    assert!(!a.in_game_hidden().contains(&QuickRow::Aspect));
    assert_eq!(
        a.quick_value(QuickRow::NesAspect),
        Some(QuickValue::Uncorrected)
    );
    a.set_nes_tv_aspect(true);
    assert_eq!(
        a.quick_value(QuickRow::Aspect),
        Some(QuickValue::FourByThree)
    );
    // Before a game has drawn, the picture is taken as 240 lines: 5x of those is the full
    // width, so Full Screen is folded in. (224 lines, as played, are in slot-gfx's placement.)
    assert_eq!(
        a.scale_choices(Platform::Nes),
        [Scale::Integer, Scale::IntegerPlus]
    );
    let rect = a.game_layout().rect;
    let (wide, tall) = (rect[2] * 1600.0 / 720.0, rect[3] * 1440.0 / 480.0);
    assert_eq!(
        (wide.round(), tall.round()),
        (1600.0, 1200.0),
        "5x of 240 lines"
    );
    a.set_platform(Platform::Ngp);
    assert!(a.in_game_hidden().contains(&QuickRow::Aspect));
}
