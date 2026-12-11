//! The app as the GKD runs it. `BASEOS_TARGET` is read once per process, so this file keeps
//! a single test that sets it before anything asks.
mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::video_mode::VideoMode;
use slot_store::{write_slot_state, Platform, Scale, SlotState};
use slot_ui::QuickRow;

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
}
