use slot_gfx::{framed, game_layout, screen_rect, GameLayout, Sizing, OUT_H, OUT_W};

fn px(window: (u32, u32), l: GameLayout) -> (i32, i32, i32, i32) {
    let area = match l.panel || !framed(window) {
        true if framed(window) => window,
        true => (OUT_W, OUT_H),
        false => (window.0, screen_rect(window).3 as u32),
    };
    let (sx, sy) = (area.0 as f32 / OUT_W as f32, area.1 as f32 / OUT_H as f32);
    (
        (l.rect[0] * sx).round() as i32,
        (l.rect[1] * sy).round() as i32,
        (l.rect[2] * sx).round() as i32,
        (l.rect[3] * sy).round() as i32,
    )
}

#[test]
fn integer_picks_the_largest_whole_multiple_and_takes_the_strip_only_when_it_must() {
    let gb = game_layout((720, 480), (160, 144), Sizing::Integer);
    assert!(!gb.panel);
    assert_eq!(px((720, 480), gb), (120, 24, 480, 432));
    let gb = game_layout((640, 480), (160, 144), Sizing::Integer);
    assert!(gb.panel);
    assert_eq!(px((640, 480), gb), (80, 24, 480, 432));
    let gba = game_layout((640, 480), (240, 160), Sizing::Integer);
    assert!(!gba.panel);
    assert_eq!(px((640, 480), gba), (80, 53, 480, 320));
}

#[test]
fn band_and_panel_fill_their_area() {
    for window in [(720, 480), (640, 480)] {
        assert_eq!(
            game_layout(window, (160, 144), Sizing::Band),
            GameLayout::BAND
        );
    }
    assert_eq!(
        game_layout((720, 480), (160, 144), Sizing::Panel),
        GameLayout::BAND
    );
    assert_eq!(
        game_layout((640, 480), (160, 144), Sizing::Panel),
        GameLayout {
            panel: true,
            ..GameLayout::BAND
        }
    );
}

#[test]
fn fit_is_the_largest_uncropped_picture() {
    let wide = game_layout((720, 480), (160, 144), Sizing::Fit);
    assert!(!wide.panel);
    assert_eq!(px((720, 480), wide), (93, 0, 533, 480));
    let square = game_layout((640, 480), (160, 144), Sizing::Fit);
    assert!(square.panel);
    assert_eq!(px((640, 480), square), (53, 0, 533, 480));
    for (window, l) in [((720, 480), wide), ((640, 480), square)] {
        let (_, _, w, h) = px(window, l);
        assert!((w as f32 - h as f32 * 160.0 / 144.0).abs() <= 1.0);
    }
}

const GBA: (u32, u32) = (240, 160);
const GB: (u32, u32) = (160, 144);
const ALL: [slot_gfx::Sizing; 4] = [
    slot_gfx::Sizing::Band,
    slot_gfx::Sizing::Integer,
    slot_gfx::Sizing::Fit,
    slot_gfx::Sizing::Panel,
];

fn row(canvas: (u32, u32), picture: (u32, u32)) -> Vec<Option<[f32; 4]>> {
    ALL.iter()
        .map(|s| slot_gfx::table_placement(canvas, picture, *s))
        .collect()
}

#[test]
fn gba_on_the_square_panel_is_3x_with_bars_above_and_below() {
    assert_eq!(
        row((720, 720), GBA),
        vec![Some([0.0, 120.0, 720.0, 480.0]); 4]
    );
}

#[test]
fn gba_on_the_ds_plus_is_4x_for_every_setting() {
    assert_eq!(
        row((1024, 768), GBA),
        vec![Some([32.0, 64.0, 960.0, 640.0]); 4]
    );
}

#[test]
fn game_boy_on_the_square_panel_uses_the_chosen_values() {
    assert_eq!(
        row((720, 720), GB),
        vec![
            Some([0.0, 120.0, 720.0, 480.0]),
            Some([40.0, 72.0, 640.0, 576.0]),
            Some([0.0, 36.0, 720.0, 648.0]),
            Some([0.0, 0.0, 720.0, 720.0]),
        ]
    );
}

#[test]
fn game_boy_on_the_ds_plus_uses_the_chosen_values() {
    assert_eq!(
        row((1024, 768), GB),
        vec![
            Some([32.0, 64.0, 960.0, 640.0]),
            Some([112.0, 24.0, 800.0, 720.0]),
            Some([85.0, 0.0, 853.0, 768.0]),
            Some([0.0, 0.0, 1024.0, 768.0]),
        ]
    );
}

#[test]
fn the_reference_panels_keep_their_own_path() {
    for canvas in [(720, 480), (640, 480)] {
        for picture in [GBA, GB] {
            assert_eq!(
                row(canvas, picture),
                vec![None; 4],
                "{canvas:?} {picture:?}"
            );
        }
    }
}

fn canvas_px(window: (u32, u32), l: GameLayout) -> [f32; 4] {
    let c = slot_gfx::Canvas::of(window);
    let (sx, sy) = (c.w / OUT_W as f32, c.h / OUT_H as f32);
    let [x, y, w, h] = l.rect;
    [x * sx, y * sy, w * sx, h * sy].map(|v| (v * 100.0).round() / 100.0)
}

#[test]
fn a_2x_host_of_a_4_by_3_panel_lays_out_like_the_panel() {
    for sizing in ALL {
        assert_eq!(
            game_layout((1280, 960), GBA, sizing),
            game_layout((640, 480), GBA, sizing),
            "{sizing:?}"
        );
    }
}

#[test]
fn an_unlisted_canvas_keeps_the_picture_shape_at_a_whole_scale() {
    let at = |sizing| canvas_px((1000, 700), game_layout((1000, 700), GBA, sizing));
    assert_eq!(at(Sizing::Integer), [20.0, 30.0, 960.0, 640.0]);
    assert_eq!(at(Sizing::Band), [20.0, 30.0, 960.0, 640.0]);
    assert_eq!(at(Sizing::Panel), [0.0, 0.0, 1000.0, 700.0]);
    let [_, _, w, h] = at(Sizing::Fit);
    assert!((w / h - 1.5).abs() < 0.01, "fit changed the shape: {w}x{h}");
}

const GKD: (u32, u32) = (1600, 1440);

fn gkd_panel_px(picture: (u32, u32), sizing: Sizing) -> [f32; 4] {
    canvas_px(GKD, game_layout(GKD, picture, sizing)).map(|v| v * 2.0)
}

#[test]
fn the_gkd_counts_whole_scales_in_panel_pixels() {
    let whole = |picture| gkd_panel_px(picture, Sizing::Integer);
    assert_eq!(whole(GBA), [80.0, 240.0, 1440.0, 960.0], "GBA 6x");
    assert_eq!(
        whole((160, 144)),
        [0.0, 0.0, 1600.0, 1440.0],
        "Game Boy 10x"
    );
    assert_eq!(whole((256, 240)), [32.0, 0.0, 1536.0, 1440.0], "NES 6x");
    assert_eq!(whole((256, 224)), [32.0, 48.0, 1536.0, 1344.0], "SNES 6x");
    assert_eq!(
        whole((320, 224)),
        [0.0, 160.0, 1600.0, 1120.0],
        "Mega Drive 5x"
    );
    assert_eq!(
        whole((160, 152)),
        [80.0, 36.0, 1440.0, 1368.0],
        "Neo Geo Pocket 9x"
    );
    assert_eq!(
        whole((224, 144)),
        [16.0, 216.0, 1568.0, 1008.0],
        "WonderSwan 7x"
    );
    assert_eq!(
        whole((256, 384)),
        [416.0, 144.0, 768.0, 1152.0],
        "DS pair 3x"
    );
}

#[test]
fn the_gkd_fits_to_whole_panel_pixels() {
    let [x, y, w, h] = gkd_panel_px((320, 224), Sizing::Fit);
    for v in [x, y, w, h] {
        assert_eq!(v, v.round(), "{v} is not on a panel pixel");
    }
    assert_eq!(w, 1600.0);
}

#[test]
fn integer_plus_on_the_gkd_is_one_whole_size_past_integer_and_cropped_evenly() {
    assert_eq!(
        gkd_panel_px(GBA, Sizing::IntegerPlus),
        [-40.0, 160.0, 1680.0, 1120.0],
        "GBA 7x, 40 px off each side"
    );
    assert_eq!(
        gkd_panel_px(GBA, Sizing::Fit),
        [0.0, 186.0, 1600.0, 1067.0],
        "full screen fills the width and keeps the shape"
    );
}

#[test]
fn integer_plus_draws_as_integer_where_the_panel_frames_the_picture() {
    for window in [(640, 480), (720, 480), (1440, 960)] {
        assert_eq!(
            game_layout(window, GBA, Sizing::IntegerPlus),
            game_layout(window, GBA, Sizing::Integer),
            "{window:?}"
        );
    }
}

/// slotPlus (GKD): an NES picture in a TV's 4:3. Whole sizes count its 224 lines (5x, since 6x
/// would be wider than the screen), Integer+ is one more with the sides cut, and Full Screen
/// fills the width (the user, 2026-12-12).
#[test]
fn a_4_by_3_picture_on_the_gkd_counts_whole_sizes_by_its_lines() {
    let nes = (256, 224);
    let at = |sizing| {
        let l = slot_gfx::game_layout_shaped(GKD, nes, sizing, Some((4, 3)));
        canvas_px(GKD, l).map(|v| (v * 2.0).round())
    };
    assert_eq!(at(Sizing::Integer), [53.0, 160.0, 1493.0, 1120.0]);
    assert_eq!(at(Sizing::IntegerPlus), [-96.0, 48.0, 1792.0, 1344.0]);
    assert_eq!(at(Sizing::Fit), [0.0, 120.0, 1600.0, 1200.0]);
    // With no shape it is game_layout itself.
    for sizing in ALL {
        assert_eq!(
            slot_gfx::game_layout_shaped(GKD, nes, sizing, None),
            game_layout(GKD, nes, sizing)
        );
    }
}
