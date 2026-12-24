use slot::app::App;
use slot::frames::Frames;
use slot::thumb;
use slot::video_mode::{picture_for, turned_picture, VideoMode};
use slot_gfx::{game_layout, Sizing, OUT_H, OUT_W};
use slot_store::{Platform, Scale, Stretch};

const PANEL: (u32, u32) = (960, 640);

fn on_panel([x, y, w, h]: [f32; 4]) -> [f32; 4] {
    let (sx, sy) = (PANEL.0 as f32 / OUT_W as f32, PANEL.1 as f32 / OUT_H as f32);
    [x * sx, y * sy, w * sx, h * sy].map(f32::round)
}

fn texels([x, y, w, h]: [f32; 4]) -> [f32; 4] {
    [x * 224.0, y * 224.0, w * 224.0, h * 224.0].map(f32::round)
}

#[test]
fn a_level_picture_is_four_panel_pixels_a_pixel() {
    let (sizing, crop) = picture_for(
        Platform::Ws,
        VideoMode::Actual,
        Scale::SpFrame,
        Stretch::Classic,
    );
    assert_eq!(texels(crop), [0.0, 40.0, 224.0, 144.0]);
    let layout = game_layout(PANEL, Platform::Ws.picture(), sizing);
    assert_eq!(on_panel(layout.rect), [32.0, 32.0, 896.0, 576.0]);
}

#[test]
fn a_level_picture_at_full_height_is_as_wide_as_the_panel() {
    let (sizing, crop) = picture_for(
        Platform::Ws,
        VideoMode::Actual,
        Scale::Fit,
        Stretch::Classic,
    );
    assert_eq!(texels(crop), [0.0, 40.0, 224.0, 144.0]);
    let layout = game_layout(PANEL, Platform::Ws.picture(), sizing);
    let [x, _, w, h] = on_panel(layout.rect);
    assert_eq!((x, w), (0.0, 960.0));
    assert!((w / h - 224.0 / 144.0).abs() < 0.005, "{w}x{h}");
}

#[test]
fn a_turned_picture_is_as_tall_as_the_panel() {
    let (sizing, crop) = turned_picture(Platform::Ws);
    assert_eq!(sizing, Sizing::Fit);
    assert_eq!(texels(crop), [40.0, 0.0, 144.0, 224.0]);
    let [_, y, w, h] = on_panel(game_layout(PANEL, (144, 224), sizing).rect);
    assert_eq!((y, h), (0.0, 640.0));
    assert!((w / h - 144.0 / 224.0).abs() < 0.005, "{w}x{h}");
}

#[test]
fn the_app_follows_the_shape_the_core_draws() {
    let mut app = App::new(Vec::new());
    app.set_panel(PANEL);
    app.set_platform(Platform::Ws);
    assert_eq!(app.source_size(), (224, 224));
    assert_eq!(texels(app.source_rect()), [0.0, 40.0, 224.0, 144.0]);
    let [x0, y0, x1, y1] = app.picture_rect();
    assert_eq!(texels([x0, y0, x1, y1]), [0.0, 40.0, 224.0, 184.0]);

    app.set_frame_shape((144, 224));
    assert!(app.turned());
    assert_eq!(texels(app.source_rect()), [40.0, 0.0, 144.0, 224.0]);
    assert_eq!(on_panel(app.game_layout().rect)[3], 640.0);

    app.set_frame_shape((224, 144));
    assert!(!app.turned());
    assert_eq!(on_panel(app.game_layout().rect), [32.0, 32.0, 896.0, 576.0]);
}

#[test]
fn another_game_starts_level() {
    let mut app = App::new(Vec::new());
    app.set_platform(Platform::Ws);
    app.set_frame_shape((144, 224));
    app.set_platform(Platform::Gba);
    assert!(!app.turned());
    assert_eq!(app.source_size(), (240, 160));
}

#[test]
fn a_frame_carries_the_shape_it_was_drawn_in() {
    let frames = Frames::new(4);
    frames.set_shown((144, 224));
    frames.publish(vec![0; 4], 0);
    frames.set_shown((224, 144));
    assert_eq!(frames.latest().unwrap().shown(), (144, 224));
}

fn decoded(png_bytes: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(png_bytes).read_info().unwrap();
    let mut rgb = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut rgb).unwrap();
    assert_eq!((info.width, info.height), (240, 160));
    rgb
}

/// A 224x224 buffer that is red where the picture is, green elsewhere.
fn buffer(shown: (u32, u32)) -> Vec<u8> {
    let (x0, y0) = ((224 - shown.0) / 2, (224 - shown.1) / 2);
    let mut out = Vec::new();
    for y in 0..224 {
        for x in 0..224 {
            let inside = (x0..x0 + shown.0).contains(&x) && (y0..y0 + shown.1).contains(&y);
            out.extend_from_slice(if inside {
                &[0, 0, 200, 0]
            } else {
                &[0, 200, 0, 0]
            });
        }
    }
    out
}

#[test]
fn a_still_holds_the_whole_picture_in_the_middle() {
    for shown in [(224, 144), (144, 224)] {
        let rgb = decoded(&thumb::png_of(&buffer(shown), (224, 224), shown).unwrap());
        let [x, y, w, h] = thumb::still_rect(shown);
        let (x0, x1) = (
            (x * 240.0).round() as usize,
            ((x + w) * 240.0).round() as usize,
        );
        let (y0, y1) = (
            (y * 160.0).round() as usize,
            ((y + h) * 160.0).round() as usize,
        );
        for py in 0..160 {
            for px in 0..240 {
                let i = (py * 240 + px) * 3;
                let want: [u8; 3] = match (x0..x1).contains(&px) && (y0..y1).contains(&py) {
                    true => [200, 0, 0],
                    false => [0, 0, 0],
                };
                assert_eq!(rgb[i..i + 3], want, "{shown:?} at {px},{py}");
            }
        }
    }
    assert!(thumb::png_of(&[0; 16], (224, 224), (224, 144)).is_none());
}
