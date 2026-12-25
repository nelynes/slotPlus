//! The picture settings on Android, for a system and for one game.
#![cfg(not(feature = "nds"))]

mod common;

use common::{app_playing_in, clocked, tmp_root_with_carts, tmp_root_with_gb_carts, StubSnapshot};
use slot::app::{App, Phase};
use slot_gfx::{FrameBlend, ScreenEffect};
use slot_input::{Action, Btn};
use slot_store::{
    read_slot_state, write_slot_state, BezelPick, Core, GbColors, GbPalette, Platform, Scale,
    Shader, ShaderPick, SlotState,
};
use slot_ui::{QuickRow, QuickValue, Toast};
use std::path::Path;

const DT: f32 = 1.0 / 60.0;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn put(root: &Path, file: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"x").unwrap();
}

fn playing(root: &Path, stem: &str, platform: Platform) -> App {
    write_slot_state(
        root,
        &SlotState {
            cart: Some(stem.into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..read_slot_state(root)
        },
    )
    .unwrap();
    let mut a = App::boot(root);
    a.set_on_android(true);
    a.set_panel((960, 640));
    a.set_snapshot(StubSnapshot::boxed());
    a.enter_game_screen(platform, stem);
    a.on_core_ready();
    for _ in 0..120 {
        a.update(DT);
    }
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    a
}

fn go_to(a: &mut App, row: QuickRow) {
    let at = |a: &App| a.in_game_menu().or(a.quick_menu());
    for _ in 0..12 {
        if at(a) == Some(row) {
            return;
        }
        press(a, Btn::Down);
    }
    panic!("{row:?} is not on the page of {:?}", at(a));
}

fn open_page(a: &mut App) {
    a.apply(Action::QuickMenu);
    go_to(a, QuickRow::Settings);
    press(a, Btn::A);
    assert_eq!(a.in_game_menu(), Some(QuickRow::Shader));
}

fn hold_select(a: &mut App, secs: f32) {
    a.select_raw(true);
    for _ in 0..(secs / DT) as u32 {
        a.update(DT);
    }
    a.select_raw(false);
}

fn step_to(a: &mut App, row: QuickRow, value: QuickValue) {
    go_to(a, row);
    for _ in 0..12 {
        if a.quick_value(row) == Some(value) {
            return;
        }
        press(a, Btn::Right);
    }
    panic!("{row:?} never read {value:?}");
}

#[test]
fn a_system_starts_with_the_look_it_always_had() {
    let d = tmp_root_with_gb_carts(&["Tetris"]);
    let a = playing(d.path(), "Tetris", Platform::Gb);
    assert_eq!(a.screen_effect(), ScreenEffect::Simpletex);
    assert_eq!(a.frame_blend(), FrameBlend::Off);
    assert_eq!(a.resolved_bezel(Platform::Gb), BezelPick::Default);
    assert_eq!(a.game_layout().rect, [0.0, 0.0, 720.0, 480.0]);
}

#[test]
fn the_page_in_a_game_changes_the_system_and_is_kept() {
    let d = tmp_root_with_gb_carts(&["Tetris", "Zelda"]);
    put(d.path(), "Bezels/GB/Mine.png");
    put(d.path(), "Shaders/dot.glslp");
    let mut a = playing(d.path(), "Tetris", Platform::Gb);
    open_page(&mut a);
    step_to(&mut a, QuickRow::Shader, QuickValue::Transparent);
    assert_eq!(a.screen_effect(), ScreenEffect::Transparent);
    press(&mut a, Btn::Right);
    assert_eq!(a.card_shader().as_deref(), Some("dot.glslp"));
    assert_eq!(a.screen_effect(), ScreenEffect::None);
    go_to(&mut a, QuickRow::Bezel);
    press(&mut a, Btn::Right);
    assert_eq!(
        a.resolved_bezel(Platform::Gb),
        BezelPick::File("Mine.png".into())
    );
    assert_eq!(
        a.screen_file_labels(),
        (Some("dot".into()), "Mine".to_string())
    );
    step_to(&mut a, QuickRow::Scale, QuickValue::Fit);
    assert_eq!(a.game_layout().rect[3], 480.0);
    step_to(&mut a, QuickRow::Blending, QuickValue::Ghosting);
    assert_eq!(a.frame_blend(), FrameBlend::Ghosting);
    a.flush_state();

    let b = playing(d.path(), "Zelda", Platform::Gb);
    assert_eq!(b.card_shader().as_deref(), Some("dot.glslp"));
    assert_eq!(b.frame_blend(), FrameBlend::Ghosting);
}

#[test]
fn a_game_keeps_its_own_after_select_is_held_and_gives_them_up_after_another_hold() {
    let d = tmp_root_with_gb_carts(&["Tetris", "Zelda"]);
    let mut a = playing(d.path(), "Tetris", Platform::Gb);
    hold_select(&mut a, 3.2);
    assert!(!a.game_screen_on(), "the hold counts on the page only");
    open_page(&mut a);
    hold_select(&mut a, 2.5);
    assert!(!a.game_screen_on(), "a shorter hold changes nothing");
    hold_select(&mut a, 3.2);
    assert!(a.game_screen_on());
    step_to(&mut a, QuickRow::Shader, QuickValue::Grid);
    step_to(&mut a, QuickRow::ColourCorrection, QuickValue::On);
    go_to(&mut a, QuickRow::Shader);
    a.flush_state();
    let system = read_slot_state(d.path());
    assert_eq!(
        system.screens.get(Platform::Gb).shader,
        ShaderPick::Slot(Shader::Simpletex)
    );
    assert!(!system.colour_correction_gb);

    let own = playing(d.path(), "Tetris", Platform::Gb);
    assert_eq!(own.screen_effect(), ScreenEffect::Grid);
    assert!(own.colour_correction());
    let other = playing(d.path(), "Zelda", Platform::Gb);
    assert_eq!(other.screen_effect(), ScreenEffect::Simpletex);
    assert!(!other.colour_correction());

    hold_select(&mut a, 3.2);
    assert!(!a.game_screen_on());
    assert_eq!(a.screen_effect(), ScreenEffect::Simpletex);
    assert_eq!(a.take_colour_correction(), Some(false));
    let back = playing(d.path(), "Tetris", Platform::Gb);
    assert!(!back.game_screen_on());
}

#[test]
fn settings_has_a_page_for_each_system_with_games_and_b_goes_back_to_it() {
    let d = tmp_root_with_gb_carts(&["Tetris", "Zelda"]);
    clocked(d.path());
    let mut a = App::boot(d.path());
    a.set_on_android(true);
    a.set_panel((960, 640));
    a.apply(Action::QuickMenu);
    go_to(&mut a, QuickRow::Screen);
    press(&mut a, Btn::A);
    assert_eq!(
        QuickRow::ScreenGb.shown(&a.hidden_rows()),
        [QuickRow::ScreenGeneral, QuickRow::ScreenGb]
    );
    go_to(&mut a, QuickRow::ScreenGb);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::SysShader));
    assert!(a.hidden_rows().iter().all(|r| *r != QuickRow::SysPalette));
    step_to(&mut a, QuickRow::SysShader, QuickValue::Transparent);
    step_to(&mut a, QuickRow::SysScale, QuickValue::Fit);
    let kept = read_slot_state(d.path()).screens.get(Platform::Gb);
    assert_eq!(kept.shader, ShaderPick::Slot(Shader::Transparent));
    assert_eq!(kept.scale, Scale::Fit);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGb));
    go_to(&mut a, QuickRow::ScreenGeneral);
    press(&mut a, Btn::A);
    step_to(&mut a, QuickRow::Contrast, QuickValue::Level2);
    assert_eq!(read_slot_state(d.path()).contrast, 2);
}

#[test]
fn a_shader_that_cannot_be_drawn_says_so_and_the_game_shows_plain() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    put(d.path(), "Shaders/GBA/odd.glslp");
    let mut a = playing(d.path(), "Emerald", Platform::Gba);
    open_page(&mut a);
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.card_shader().as_deref(), Some("GBA/odd.glslp"));
    let missing = slot_gfx::ShaderError::Missing("GBA/shaders/odd.glsl".into());
    a.card_shader_failed("GBA/odd.glslp", &missing);
    assert_eq!(a.card_shader(), None);
    assert_eq!(a.screen_effect(), ScreenEffect::None);
    assert_eq!(a.screen_file_labels().0.unwrap(), "odd (needs odd.glsl)");
}

#[test]
fn a_picture_that_fills_the_screen_has_no_bezel_or_size() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    put(d.path(), "Bezels/GBA/Mine.png");
    let a = playing(d.path(), "Emerald", Platform::Gba);
    let hidden = a.in_game_hidden();
    for row in [QuickRow::Bezel, QuickRow::Scale, QuickRow::Palette] {
        assert!(hidden.contains(&row), "{row:?}");
    }
}

#[test]
fn other_handhelds_keep_the_menu_they_had() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let a = app_playing_in(d.path(), "Emerald");
    assert!(a.in_game_hidden().contains(&QuickRow::Settings));
    assert!(a.hidden_rows().contains(&QuickRow::Screen));
}

#[test]
fn a_game_on_armgba_steps_through_the_colours_it_has_and_says_when_they_wait() {
    let d = tmp_root_with_gb_carts(&["Tetris"]);
    let mut a = playing(d.path(), "Tetris", Platform::Gb);
    a.set_core(Core::Armgba);
    a.set_palette_live(true);
    open_page(&mut a);
    go_to(&mut a, QuickRow::Palette);
    assert_eq!(a.gb_colors_label(), "Auto");
    let look = |i: usize| GbColors::Palette(GbPalette::all().nth(i).unwrap());
    for i in 0..4 {
        press(&mut a, Btn::Right);
        assert_eq!(a.take_gb_colors(), Some(look(i)));
        assert_eq!(
            a.toast(),
            Some(Toast::PaletteFreshStart),
            "it began in color"
        );
    }
    press(&mut a, Btn::Right);
    assert_eq!(a.gb_colors_label(), "Auto", "armGBA has no other palettes");
    press(&mut a, Btn::Left);
    a.set_palette_console(false);
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Right);
    assert_eq!(a.gb_colors_label(), look(3).label());

    a.set_core(Core::Mgba);
    press(&mut a, Btn::Right);
    assert_eq!(a.gb_colors(), look(4), "the other cores have them all");
}
