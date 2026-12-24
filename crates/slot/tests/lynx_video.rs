use slot::app::App;
use slot::core::{lynx_rotation, LYNX_ROTATION_FILE};
use slot::root::has_lynx_boot;
use slot::thumb;
use slot::video_mode::VideoMode;
use slot_gfx::{OUT_H, OUT_W};
use slot_store::{GameButton, Platform};

fn app() -> App {
    let mut app = App::new(Vec::new());
    app.set_panel((960, 640));
    app.set_platform(Platform::Lynx);
    app
}

/// The rectangle of the picture, in pixels of a 960x640 panel.
fn on_panel(app: &App) -> [f32; 4] {
    let [x, y, w, h] = app.game_layout().rect;
    let (sx, sy) = (960.0 / OUT_W as f32, 640.0 / OUT_H as f32);
    [x * sx, y * sy, w * sx, h * sy].map(f32::round)
}

/// The part of the core's buffer that is shown, in its own pixels.
fn texels(app: &App) -> [f32; 4] {
    let (w, h) = app.source_size();
    let [x, y, cw, ch] = app.source_rect();
    [x * w as f32, y * h as f32, cw * w as f32, ch * h as f32].map(f32::round)
}

#[test]
fn a_picture_is_six_panel_pixels_a_pixel_and_can_be_stretched() {
    let mut app = app();
    app.set_frame_shape((160, 102));
    assert_eq!(on_panel(&app), [0.0, 14.0, 960.0, 612.0]);
    assert_eq!(texels(&app), [0.0, 29.0, 160.0, 102.0]);
    app.set_video_mode(VideoMode::Stretch);
    assert_eq!(on_panel(&app), [0.0, 0.0, 960.0, 640.0]);
}

#[test]
fn a_picture_stood_up_is_as_tall_as_the_panel() {
    let mut app = app();
    app.set_frame_shape((102, 160));
    assert!(app.turned());
    assert_eq!(on_panel(&app), [276.0, 0.0, 408.0, 640.0]);
    assert_eq!(texels(&app), [29.0, 0.0, 102.0, 160.0]);
}

#[test]
fn the_shoulders_are_the_games_options() {
    assert!(app().taken_buttons().is_empty());
    let buttons = GameButton::of(Platform::Lynx);
    assert!(buttons.contains(&GameButton::L) && buttons.contains(&GameButton::R));
    use slot_retro::ButtonMask as B;
    assert_eq!(B(B::L | B::A).lynx(), B(B::R | B::A));
    assert_eq!(B(B::R | B::START).lynx(), B(B::L | B::START));
    assert_eq!(B(B::L | B::R).lynx(), B(B::L | B::R));
}

#[test]
fn turned_clockwise_the_face_buttons_go_by_where_they_are() {
    use slot_retro::ButtonMask as B;
    let turned = |held| B(held).face_turned_right().0;
    assert_eq!(turned(B::X), B::A, "on the right");
    assert_eq!(turned(B::A), B::B, "at the bottom");
    assert_eq!(turned(B::Y | B::B), B::X | B::Y);
    assert_eq!(turned(B::UP | B::L), B::UP | B::L);
}

#[test]
fn a_still_is_laid_out_as_the_frame_is() {
    let (w, h) = app().source_size();
    let frame = vec![0; (w * h * 4) as usize];
    assert!(thumb::png_of(&frame, (w, h), (160, 102)).is_some());
}

#[test]
fn a_game_known_to_be_played_on_its_side_is_turned_whatever_its_dump() {
    let root = tempfile::tempdir().unwrap();
    for (stem, turn) in [
        ("Klax (World)", "270"),
        ("KLAX [b1]", "270"),
        ("Gauntlet - The Third Encounter (USA, Europe)", "270"),
        ("Lexis (USA)", "90"),
        ("NFL Football", "90"),
        ("Klaxon (World)", "auto"),
        ("Double Dragon (USA, Europe)", "auto"),
    ] {
        assert_eq!(lynx_rotation(root.path(), stem), turn, "{stem}");
    }
    std::fs::create_dir_all(root.path().join("Config")).unwrap();
    std::fs::write(
        root.path().join(LYNX_ROTATION_FILE),
        "Klax (World) = Auto\nRaiden = 90\nLexis (USA) = sideways\n",
    )
    .unwrap();
    assert_eq!(lynx_rotation(root.path(), "Klax (World)"), "auto");
    assert_eq!(lynx_rotation(root.path(), "Raiden"), "90");
    assert_eq!(lynx_rotation(root.path(), "Lexis (USA)"), "90");
}

#[test]
fn the_boot_rom_counts_only_when_it_is_whole() {
    let root = tempfile::tempdir().unwrap();
    assert!(!has_lynx_boot(root.path()));
    std::fs::create_dir_all(root.path().join("BIOS")).unwrap();
    let at = root.path().join("BIOS/lynxboot.img");
    std::fs::write(&at, [0; 100]).unwrap();
    assert!(!has_lynx_boot(root.path()));
    std::fs::write(&at, [0; 512]).unwrap();
    assert!(has_lynx_boot(root.path()));
}
