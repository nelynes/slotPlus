use slot::app::App;
use slot::thumb;
use slot::video_mode::VideoMode;
use slot_gfx::{OUT_H, OUT_W};
use slot_store::{GameButton, Platform};

fn app() -> App {
    let mut app = App::new(Vec::new());
    app.set_panel((960, 640));
    app.set_platform(Platform::Pm);
    app
}

#[test]
fn a_picture_fills_a_3_by_2_panel_whatever_the_mode() {
    let mut app = app();
    for mode in [VideoMode::Actual, VideoMode::Stretch] {
        app.set_video_mode(mode);
        assert_eq!(
            app.game_layout().rect,
            [0.0, 0.0, OUT_W as f32, OUT_H as f32]
        );
        let [x, y, w, h] = app.source_rect();
        let texels = [x * 240.0, y * 160.0, w * 240.0, h * 160.0].map(f32::round);
        assert_eq!(texels, [72.0, 48.0, 96.0, 64.0]);
    }
}

#[test]
fn the_shoulders_are_the_games_shake_and_c() {
    assert!(app().taken_buttons().is_empty());
    let buttons = GameButton::of(Platform::Pm);
    assert!(buttons.contains(&GameButton::L) && buttons.contains(&GameButton::R));
    assert!(!buttons.contains(&GameButton::Start));
}

#[test]
fn a_still_is_laid_out_as_the_frame_is() {
    let app = app();
    assert_eq!(app.source_size(), (240, 160));
    assert!(thumb::png_of(&[0; 240 * 160 * 4], app.source_size(), (96, 64)).is_some());
}
