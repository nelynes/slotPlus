use slot::video_mode::gba_sizing;
use slot_gfx::Sizing;
use slot_store::Scale;

#[test]
fn the_gkd_gba_scales_are_integer_integer_plus_and_full_screen_kept_in_shape() {
    assert_eq!(gba_sizing(Scale::Integer, true), Sizing::Integer);
    assert_eq!(gba_sizing(Scale::IntegerPlus, true), Sizing::IntegerPlus);
    assert_eq!(gba_sizing(Scale::FullScreen, true), Sizing::Fit);
    assert_eq!(
        gba_sizing(Scale::Fit, true),
        Sizing::Band,
        "an older Fit draws as Integer"
    );
}

#[test]
fn the_h700_gba_scales_are_unchanged() {
    assert_eq!(gba_sizing(Scale::Fit, false), Sizing::Band);
    assert_eq!(gba_sizing(Scale::Integer, false), Sizing::Integer);
    assert_eq!(gba_sizing(Scale::FullScreen, false), Sizing::Panel);
    assert_eq!(gba_sizing(Scale::IntegerPlus, false), Sizing::Integer);
}

#[test]
fn integer_plus_is_saved_by_name() {
    assert_eq!(Scale::IntegerPlus.name(), "integer-plus");
    assert_eq!(Scale::parse("integer-plus"), Some(Scale::IntegerPlus));
}

#[test]
fn integer_plus_has_a_cyan_plus() {
    let face = slot_ui::quick_value_face_of(slot_ui::QuickValue::IntegerPlus, true);
    let plain = slot_ui::quick_value_face("Integer+", true);
    assert_eq!((face.w, face.h), (plain.w, plain.h));
    let cyan = |rgba: &[u8]| {
        rgba.chunks(4)
            .filter(|p| p[3] > 0 && p[..3] == slot_ui::PLUS_INK)
            .count()
    };
    assert!(cyan(&face.rgba) > 20, "no cyan plus");
    assert_eq!(cyan(&plain.rgba), 0);
    // "Integer" itself stays white: the left three quarters hold no cyan.
    let w = face.w as usize;
    let left: Vec<u8> = face
        .rgba
        .chunks(w * 4)
        .flat_map(|row| row[..w * 3].to_vec())
        .collect();
    assert_eq!(cyan(&left), 0, "cyan inside the word");
}

#[test]
fn the_gkd_game_boy_opens_full_size_with_no_sp_screen() {
    use slot::video_mode::{gb_scale, picture_for, VideoMode};
    use slot_store::{Platform, Stretch};
    assert_eq!(gb_scale(Scale::SpFrame, true), Scale::Integer);
    assert_eq!(gb_scale(Scale::Fit, true), Scale::Fit);
    assert_eq!(
        gb_scale(Scale::SpFrame, false),
        Scale::SpFrame,
        "the H700 keeps SP Screen"
    );
    for platform in [Platform::Gb, Platform::Gbc] {
        let (sizing, _) = picture_for(
            platform,
            VideoMode::Actual,
            gb_scale(Scale::default(), true),
            Stretch::Classic,
        );
        assert_eq!(sizing, Sizing::Integer, "{platform:?}");
        let full = slot_gfx::game_layout((1600, 1440), platform.picture(), sizing);
        assert_eq!(
            full.rect,
            [0.0, 0.0, 720.0, 480.0],
            "{platform:?} fills the screen"
        );
    }
}

/// The DS's layouts on the GKD's 800x720 canvas (drawn 2x on its 1600x1440 panel), each fitted
/// to its shape; the 720x480 canvas keeps them as they were.
#[test]
fn the_gkd_ds_layouts_fit_its_canvas() {
    use slot::video_mode::{DsLayout, DsScreen, DsView};
    let on = |layout| {
        let (main, other) = DsView {
            main: DsScreen::Top,
            layout,
        }
        .parts_on((800.0, 720.0));
        (main.dst, other.map(|o| o.dst))
    };
    // Both filling the height, 3.75x: 960x1440 on the panel.
    assert_eq!(
        on(DsLayout::Stacked),
        ([160.0, 0.0, 480.0, 360.0], Some([160.0, 360.0, 480.0, 360.0]))
    );
    // One at the biggest whole scale, 6x on the panel.
    assert_eq!(on(DsLayout::Single), ([16.0, 72.0, 768.0, 576.0], None));
    // One filling the width at 4:3.
    assert_eq!(on(DsLayout::Fill), ([0.0, 60.0, 800.0, 600.0], None));
    // Main four fifths of the width, the other beside it.
    assert_eq!(
        on(DsLayout::Side),
        ([0.0, 120.0, 640.0, 480.0], Some([640.0, 120.0, 160.0, 120.0]))
    );
    // Main filling, the other at 1x (2x on the panel) in its bottom right corner.
    assert_eq!(
        on(DsLayout::Corner),
        ([0.0, 60.0, 800.0, 600.0], Some([544.0, 468.0, 256.0, 192.0]))
    );
    for layout in DsLayout::ALL {
        let view = DsView {
            main: DsScreen::Bottom,
            layout,
        };
        assert_eq!(view.parts_on((720.0, 480.0)), view.parts(), "{layout:?}");
    }
}
