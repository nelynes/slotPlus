mod common;

use common::{
    app_booting_at, app_booting_with_clock, app_playing_in, tmp_root_with_carts, Clock,
    CLOCK_IS_SET,
};
use slot::app::{App, Phase};
use slot::video_mode::VideoMode;
use slot_input::{Action, Btn};
use slot_store::{
    read_slot_state, write_slot_state, Appearance, BatteryDisplay, BezelPick, Blending, GbColors,
    GbPalette, Platform, Scale, Shader, SlotState, Stretch, WallpaperPick, Zone,
};
use slot_ui::{
    Draw, Icon, QuickMenuFaces, QuickRow, QuickValue, TexId, Toast, HINT_EDGE, MENU_PAD, MOUTH_H,
    OUT_H, OUT_W,
};
use tempfile::TempDir;

fn on_carousel_with(state: SlotState) -> (TempDir, App, Clock) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    // A game for every system, so each Screen page shows.
    for (dir, file) in [
        ("GB", "Tetris.gb"),
        ("GBC", "Crystal.gbc"),
        ("WS", "Gunpey.ws"),
        ("Lynx", "Chips.lnx"),
        ("PokeMini", "Pinball.min"),
        ("GG", "Columns.gg"),
        ("NGP", "Puzzle.ngp"),
        ("TG16", "Bonk.pce"),
        ("NDS", "Kirby.nds"),
    ] {
        let dir = d.path().join("Games").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), vec![0u8; 0x8000]).unwrap();
    }
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..state
        },
    )
    .expect("write slot.state");
    let (a, clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(
        matches!(a.phase(), Phase::Shelf),
        "not on the carousel: {:?}",
        a.phase()
    );
    (d, a, clock)
}

fn on_carousel() -> (TempDir, App, Clock) {
    on_carousel_with(SlotState::default())
}

fn new_york() -> Zone {
    Zone::parse("America/New_York").expect("New York is on the list")
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn menu_opens_the_quick_menu_with_its_top_row_selected_every_time() {
    let (_d, mut a, _) = on_carousel();
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::MAIN[0]));
    press(&mut a, Btn::Down);
    a.apply(Action::QuickMenu);
    a.apply(Action::QuickMenu);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::MAIN[0]),
        "the menu opened where it was last left"
    );
}

#[test]
fn menu_or_b_closes_it_back_onto_the_carousel_where_you_were() {
    for close in [Action::QuickMenu, Action::GbaDown(Btn::B)] {
        let (_d, mut a, _) = on_carousel();
        press(&mut a, Btn::Right);
        assert_eq!(
            a.selected_stem(),
            Some("Fusion"),
            "the carousel never moved"
        );
        a.apply(Action::QuickMenu);
        a.apply(close);
        assert!(
            matches!(a.phase(), Phase::Shelf),
            "{close:?} left {:?}",
            a.phase()
        );
        assert_eq!(a.selected_stem(), Some("Fusion"), "{close:?} lost the cart");
    }
}

#[test]
fn the_quick_menu_is_only_on_the_carousel() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    a.apply(Action::QuickMenu);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "MENU raised the quick menu over a game: {:?}",
        a.phase()
    );
    assert_eq!(a.quick_menu(), None);
}

#[test]
fn wallpaper_cycles_none_random_per_shelf_then_the_folder_and_saves() {
    let (d, mut a, _) = on_carousel();
    let dir = d.path().join("Wallpapers");
    for name in ["b.png", "Crt.png", "a.png", "Default.png"] {
        std::fs::write(dir.join(name), b"png").unwrap();
    }
    open_at(&mut a, QuickRow::Wallpaper);
    assert_eq!(a.quick_menu(), Some(QuickRow::Wallpaper));
    assert_eq!(
        a.resolved_wallpaper(),
        WallpaperPick::File("Slot.png".into()),
        "a new card did not start on Slot.png"
    );
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::None);
    assert_eq!(read_slot_state(d.path()).wallpaper, WallpaperPick::None);
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Random);
    assert_eq!(a.resolved_wallpaper().label(), "Random");
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Shelf);
    assert_eq!(a.resolved_wallpaper().label(), "Per Shelf");
    assert_eq!(read_slot_state(d.path()).wallpaper, WallpaperPick::Shelf);
    for name in [
        "a.png",
        "b.png",
        "Crt.png",
        "Default.png",
        "Slot Blur.png",
        "Slot.png",
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.resolved_wallpaper(), WallpaperPick::File(name.into()));
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        a.resolved_wallpaper(),
        WallpaperPick::File("Slot Blur.png".into())
    );
    press(&mut a, Btn::A);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::Wallpaper),
        "wallpaper opened a page"
    );
}

fn random_card(names: &[&str]) -> TempDir {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::Random,
        wallpapers_given: true,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    for name in names {
        std::fs::write(dir.join(name), b"png").unwrap();
    }
    d
}

#[test]
fn random_shows_one_of_the_folder_and_keeps_it_for_the_boot() {
    let d = random_card(&["a.png", "b.png", "c.png"]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    let first = a.shown_wallpaper().expect("random showed nothing");
    assert!(
        ["a.png", "b.png", "c.png"].contains(&first.as_str()),
        "{first}"
    );
    for _ in 0..5 {
        assert_eq!(a.shown_wallpaper().as_deref(), Some(first.as_str()));
    }
}

#[test]
fn random_deals_every_wallpaper_once_before_a_repeat_across_boots() {
    let names = ["a.png", "b.png", "c.png"];
    let d = random_card(&names);
    let mut seen: Vec<String> = (0..names.len())
        .map(|_| {
            let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
            a.shown_wallpaper().expect("random showed nothing")
        })
        .collect();
    seen.sort();
    assert_eq!(seen, names);
}

#[test]
fn random_with_an_empty_folder_shows_the_default() {
    let d = random_card(&[]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Random);
    assert_eq!(a.shown_wallpaper(), None);
}

#[test]
fn theme_switches_between_dark_and_light_and_saves() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Theme);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme));
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Light));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Light);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme), "theme opened a page");
    press(&mut a, Btn::Left);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Dark);
}

#[test]
fn up_and_down_move_the_bar_and_wrap_at_the_ends() {
    let (_d, mut a, _) = on_carousel();
    a.apply(Action::QuickMenu);
    press(&mut a, Btn::Up);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::System),
        "up from the top did not wrap to the bottom"
    );
    for want in [
        QuickRow::General,
        QuickRow::Network,
        QuickRow::Game,
        QuickRow::Screen,
        QuickRow::Controls,
        QuickRow::Online,
        QuickRow::System,
        QuickRow::General,
    ] {
        press(&mut a, Btn::Down);
        assert_eq!(a.quick_menu(), Some(want));
    }
}

#[test]
fn fast_forward_steps_through_each_speed_then_with_sound_and_saves_each_one() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::FastForward);
    let card = |d: &TempDir| {
        let s = read_slot_state(d.path());
        (s.ff_speed, s.ff_sound)
    };
    // From the default 6×, without sound.
    for (btn, want) in [
        (Btn::Right, (24, true)),
        (Btn::Right, (0, false)),
        (Btn::Right, (6, false)),
        (Btn::Right, (6, true)),
        (Btn::Right, (8, false)),
        (Btn::Left, (6, true)),
        (Btn::Left, (6, false)),
        (Btn::Left, (0, false)),
        (Btn::Left, (24, true)),
        (Btn::Left, (24, false)),
    ] {
        press(&mut a, btn);
        assert_eq!(card(&d), want, "{btn:?}");
        assert_eq!(a.ff_speed(), want.0, "{btn:?}");
        assert_eq!(
            a.quick_value(QuickRow::FastForward),
            QuickValue::speed_with(want.0, want.1)
        );
    }
    assert_eq!(
        QuickValue::speed_with(8, true).map(QuickValue::text),
        Some("2× Sound")
    );
}

#[test]
fn resume_is_one_row_for_a_cart_going_in_and_the_handheld_starting() {
    let (d, mut a, _) = on_carousel();
    let card = |d: &TempDir| {
        let s = read_slot_state(d.path());
        (s.resume_insert, s.resume_power_on)
    };
    open_at(&mut a, QuickRow::ResumeInsert);
    assert_eq!(
        a.quick_value(QuickRow::ResumeInsert),
        Some(QuickValue::Both)
    );
    for (btn, want, shown) in [
        (Btn::Right, (false, false), QuickValue::Off),
        (Btn::Right, (true, false), QuickValue::Insert),
        (Btn::Right, (false, true), QuickValue::PowerOn),
        (Btn::Right, (true, true), QuickValue::Both),
        (Btn::Left, (false, true), QuickValue::PowerOn),
    ] {
        press(&mut a, btn);
        assert_eq!(card(&d), want, "{btn:?}");
        assert_eq!(a.quick_value(QuickRow::ResumeInsert), Some(shown));
    }
}

#[test]
fn rumble_flips_on_either_arrow_and_saves() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Rumble);
    press(&mut a, Btn::Right);
    assert!(!read_slot_state(d.path()).rumble);
    assert!(!a.rumble_enabled());
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::Off));
    press(&mut a, Btn::Left);
    assert!(read_slot_state(d.path()).rumble);
}

#[test]
fn each_systems_colour_correction_flips_on_either_arrow_and_saves_alone() {
    let saved = |d: &TempDir| {
        let s = read_slot_state(d.path());
        (
            s.colour_correction_gba,
            s.colour_correction_gb,
            s.colour_correction_gbc,
        )
    };
    for row in [
        QuickRow::GbaColourCorrection,
        QuickRow::GbColourCorrection,
        QuickRow::GbcColourCorrection,
    ] {
        let (d, mut a, _) = on_carousel();
        open_at(&mut a, row);
        assert_eq!(
            a.quick_value(row),
            Some(QuickValue::Off),
            "{row:?} did not open on the default, which is off"
        );
        for (btn, want) in [
            (Btn::Right, true),
            (Btn::Left, false),
            (Btn::Left, true),
            (Btn::Right, false),
        ] {
            press(&mut a, btn);
            let both = match row {
                QuickRow::GbaColourCorrection => (want, false, false),
                QuickRow::GbColourCorrection => (false, want, false),
                _ => (false, false, want),
            };
            assert_eq!(saved(&d), both, "{row:?} {btn:?}");
            assert_eq!(a.quick_value(row), Some(QuickValue::flag(want)));
        }
    }
}

#[test]
fn the_play_page_flips_rewind_and_saves_it() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Rewind);
    assert!(read_slot_state(d.path()).rewind);
    press(&mut a, Btn::Right);
    assert!(!read_slot_state(d.path()).rewind);
    assert!(!a.may_rewind(), "rewind still offered with it off");
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Game));
}

#[test]
fn screen_opens_a_page_of_its_own_and_b_comes_back_to_it() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Screen);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGeneral));
    for want in [
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::ScreenWs,
        QuickRow::ScreenLynx,
        QuickRow::ScreenGg,
        QuickRow::ScreenNgp,
        QuickRow::ScreenTg16,
        QuickRow::ScreenNds,
        QuickRow::ScreenPm,
        QuickRow::ScreenGeneral,
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
    ] {
        press(&mut a, Btn::Down);
        assert_eq!(
            a.quick_menu(),
            Some(want),
            "the page did not wrap on itself"
        );
    }
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::GbShader));
    for want in [
        QuickRow::GbColourCorrection,
        QuickRow::GbBlending,
        QuickRow::GbPalette,
        QuickRow::GbBezel,
        QuickRow::GbScale,
        QuickRow::GbStretch,
        QuickRow::GbShader,
    ] {
        press(&mut a, Btn::Down);
        assert_eq!(
            a.quick_menu(),
            Some(want),
            "the page did not wrap on itself"
        );
    }
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGb));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Screen));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), None);
}

#[test]
fn each_systems_frame_blending_steps_off_mix_lcd_ghosting_wraps_and_saves_alone() {
    let saved = |d: &TempDir| {
        let s = read_slot_state(d.path());
        (s.blending_gba, s.blending_gb, s.blending_gbc)
    };
    for row in [
        QuickRow::GbaBlending,
        QuickRow::GbBlending,
        QuickRow::GbcBlending,
    ] {
        let (d, mut a, _) = on_carousel();
        open_at(&mut a, row);
        assert_eq!(
            a.quick_value(row),
            Some(QuickValue::Off),
            "{row:?} did not open on the default, which is off"
        );
        for (btn, want, shown) in [
            (Btn::Right, Blending::Mix, QuickValue::Mix),
            (Btn::Right, Blending::Ghosting, QuickValue::Ghosting),
            (Btn::Right, Blending::Off, QuickValue::Off),
            (Btn::Left, Blending::Ghosting, QuickValue::Ghosting),
            (Btn::Left, Blending::Mix, QuickValue::Mix),
        ] {
            press(&mut a, btn);
            let off = Blending::Off;
            let alone = match row {
                QuickRow::GbaBlending => (want, off, off),
                QuickRow::GbBlending => (off, want, off),
                _ => (off, off, want),
            };
            assert_eq!(saved(&d), alone, "{row:?} {btn:?}");
            assert_eq!(a.quick_value(row), Some(shown), "{row:?} {btn:?}");
        }
    }
}

#[test]
fn each_platform_keeps_its_own_shader_wraps_and_starts_on_lcd_and_transparent() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::GbaShader);
    assert_eq!(a.quick_value(QuickRow::GbaShader), Some(QuickValue::Lcd3x));
    assert_eq!(
        a.quick_value(QuickRow::GbShader),
        Some(QuickValue::Transparent)
    );
    for (btn, want, shown) in [
        (Btn::Right, Shader::Grid, QuickValue::Grid),
        (Btn::Right, Shader::Dot, QuickValue::Dot),
        (Btn::Right, Shader::Shimmerless, QuickValue::Shimmerless),
        (Btn::Right, Shader::Off, QuickValue::Off),
        (Btn::Left, Shader::Shimmerless, QuickValue::Shimmerless),
        (Btn::Left, Shader::Dot, QuickValue::Dot),
        (Btn::Left, Shader::Grid, QuickValue::Grid),
        (Btn::Left, Shader::Lcd3x, QuickValue::Lcd3x),
        (Btn::Left, Shader::Off, QuickValue::Off),
    ] {
        press(&mut a, btn);
        assert_eq!(a.quick_value(QuickRow::GbaShader), Some(shown), "{btn:?}");
        assert_eq!(
            read_slot_state(d.path()).shader_gba,
            want,
            "{btn:?} never reached the card"
        );
    }
    assert_eq!(read_slot_state(d.path()).shader_gb, Shader::Transparent);
    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::GbShader);
    press(&mut a, Btn::Left);
    assert_eq!(read_slot_state(d.path()).shader_gb, Shader::Shimmerless);
    assert_eq!(read_slot_state(d.path()).shader_gba, Shader::Off);
    assert_eq!(
        a.quick_value(QuickRow::GbcShader),
        Some(QuickValue::Transparent)
    );
    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::GbcShader);
    press(&mut a, Btn::Left);
    let s = read_slot_state(d.path());
    assert_eq!(
        (s.shader_gba, s.shader_gb, s.shader_gbc),
        (Shader::Off, Shader::Shimmerless, Shader::Shimmerless),
        "GBC steps back from Transparent to Shimmerless"
    );
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_gbc,
        Shader::Transparent,
        "GBC steps from Shimmerless to Transparent"
    );
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_gbc,
        Shader::Off,
        "it did not wrap"
    );
}

#[test]
fn colour_correction_leaves_the_settings_around_it_alone() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::GbaColourCorrection);
    press(&mut a, Btn::Right);
    let s = read_slot_state(d.path());
    assert!(s.colour_correction_gba, "the row never took");
    assert!(!s.colour_correction_gb, "the Game Boy picture changed too");
    assert_eq!(
        (s.ff_speed, s.ff_sound, s.rumble),
        (
            SlotState::default().ff_speed,
            SlotState::default().ff_sound,
            SlotState::default().rumble
        ),
        "the row reached a setting that is not its own"
    );
}

#[test]
fn the_arrows_change_nothing_on_a_row_that_opens() {
    let (d, mut a, _) = on_carousel();
    let before = std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state");
    for row in [
        QuickRow::General,
        QuickRow::System,
        QuickRow::DateTime,
        QuickRow::About,
    ] {
        open_at(&mut a, row);
        press(&mut a, Btn::Left);
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_menu(), Some(row), "an arrow left {row:?}");
        while a.quick_menu().is_some() {
            press(&mut a, Btn::B);
        }
    }
    assert_eq!(
        std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state"),
        before,
        "an arrow on a row that opens wrote the card"
    );
}

#[test]
fn a_on_about_opens_the_label_and_b_comes_back_to_the_menu() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::About), "{:?}", a.phase());
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::About));
}

#[test]
fn x_on_about_restarts() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(!a.restarting(), "opening About restarted");
    press(&mut a, Btn::X);
    assert!(
        a.restarting() && !a.powering_off(),
        "X on About did not restart"
    );
}

#[test]
fn select_start_on_about_still_restarts() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(a.restart_chord());
    a.apply(Action::Restart);
    assert!(a.restarting() && !a.powering_off());
}

#[test]
fn the_top_level_runs_look_library_play_screen_controls_online_system() {
    assert_eq!(
        QuickRow::MAIN.map(QuickRow::label),
        ["Look", "Library", "Play", "Screen", "Controls", "Online", "System"]
    );
    assert_eq!(QuickRow::WIFI, [QuickRow::WifiPower, QuickRow::Networks]);
    // slotPlus: Shelf Life sits at the foot of the Look page.
    assert_eq!(QuickRow::GENERAL.last(), Some(&QuickRow::ShelfLife));
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::Network);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::ShelfMode));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Network));
}

#[test]
fn library_holds_how_games_are_arranged_and_how_they_arrive() {
    assert_eq!(
        QuickRow::NETWORK,
        [
            QuickRow::ShelfMode,
            QuickRow::Recents,
            QuickRow::EditCarts,
            QuickRow::FetchArt,
            QuickRow::Server,
            QuickRow::Romm,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt,
        ]
    );
    assert_eq!(
        QuickRow::NETWORK.map(QuickRow::label),
        [
            "Shelf Mode",
            "Recents",
            "Rename & Delete",
            "Fetch Missing Art",
            "Gamebit",
            "RomM",
            #[cfg(feature = "nds")]
            "Fetch Box Art",
        ]
    );
    assert_eq!(QuickRow::WIFI.map(QuickRow::label), ["Wi-Fi", "Network"]);
    assert!(!QuickRow::GENERAL.contains(&QuickRow::FetchArt));
    assert_eq!(QuickRow::FetchArt.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::Wifi.parent(), Some(QuickRow::Online));
    assert_eq!(QuickRow::CheckUpdates.parent(), Some(QuickRow::Online));
    assert_eq!(QuickRow::Achievements.parent(), Some(QuickRow::Online));
    assert_eq!(QuickRow::WifiPower.parent(), Some(QuickRow::Wifi));
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    for row in QuickRow::NETWORK {
        let shown =
            (row != QuickRow::Romm || cfg!(feature = "romm")) && row.label() != "Fetch Box Art";
        assert_eq!(!a.hidden_rows().contains(&row), shown, "{row:?}");
    }
}

const NO_NETWORK: &str = "Not connected";

#[test]
fn tools_opens_without_wifi_and_its_rows_show_the_message() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Network);
    press(&mut a, Btn::A);
    assert!(a
        .quick_menu()
        .is_some_and(|r| r.page() == QuickRow::NETWORK));
    assert!(a.update_text().is_none());
    for row in [QuickRow::Server, QuickRow::Romm, QuickRow::FetchArt] {
        let (_d, mut a, _) = on_carousel();
        if a.hidden_rows().contains(&row) {
            continue;
        }
        open_at(&mut a, row);
        press(&mut a, Btn::A);
        assert_eq!(a.quick_menu(), Some(row), "{row:?}");
        assert_eq!(
            a.update_text().map(|t| t.0),
            Some(NO_NETWORK.to_string()),
            "{row:?}"
        );
        press(&mut a, Btn::B);
        assert!(a.update_text().is_none(), "{row:?}");
        assert_eq!(a.quick_menu(), Some(row), "{row:?}");
    }
}

#[test]
fn tools_stays_put_when_wifi_drops() {
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::FetchArt);
    assert_eq!(a.quick_menu(), Some(QuickRow::FetchArt));
    a.wifi_send(slot::wifi::Cmd::Disconnect);
    for _ in 0..3 {
        a.tick_ms(a.now() + 1_000);
    }
    assert!(!a.wifi_up());
    assert_eq!(a.quick_menu(), Some(QuickRow::FetchArt));
    assert!(a.update_text().is_none());
}

#[test]
fn no_wifi_hardware_hides_what_needs_the_network_and_keeps_every_page() {
    let (d, mut a, _) = on_carousel();
    a.set_wifi_probe(d.path().join("net/wlan0"));
    a.tick_ms(a.now() + 1);
    let hidden = a.hidden_rows();
    for row in [
        QuickRow::Wifi,
        QuickRow::Server,
        QuickRow::Romm,
        QuickRow::FetchArt,
    ] {
        assert!(hidden.contains(&row), "{row:?}");
    }
    // Library keeps how games are arranged, and Online keeps RetroAchievements and updates.
    assert!(!QuickRow::MAIN.iter().any(|r| hidden.contains(r)));
    for row in [
        QuickRow::ShelfMode,
        QuickRow::Recents,
        QuickRow::Achievements,
        QuickRow::CheckUpdates,
    ] {
        assert!(!hidden.contains(&row), "{row:?}");
    }
}

#[test]
fn wifi_row_toggles_with_a_and_left_right() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::WifiPower);
    assert_eq!(a.quick_value(QuickRow::WifiPower), Some(QuickValue::On));
    for (btn, off) in [
        (Btn::A, true),
        (Btn::A, false),
        (Btn::Left, true),
        (Btn::Right, false),
        (Btn::Right, true),
    ] {
        press(&mut a, btn);
        assert_eq!(a.wifi_is_off(), off, "{btn:?}");
        assert_eq!(
            a.quick_value(QuickRow::WifiPower),
            Some(QuickValue::flag(!off)),
            "{btn:?}"
        );
        assert_eq!(
            a.quick_menu(),
            Some(QuickRow::WifiPower),
            "{btn:?} moved the bar"
        );
    }
    assert!(read_slot_state(d.path()).wifi_off, "Off was not saved");
}

#[test]
fn wifi_off_leaves_only_the_wifi_row_on_the_wifi_page() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::WifiPower);
    press(&mut a, Btn::A);
    assert!(a.wifi_is_off());
    assert_eq!(
        QuickRow::WifiPower.shown(&a.hidden_rows()),
        [QuickRow::WifiPower]
    );
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::WifiPower));
    press(&mut a, Btn::A);
    assert!(QuickRow::WifiPower
        .shown(&a.hidden_rows())
        .contains(&QuickRow::Networks));
}

#[test]
fn the_online_rows_wait_for_wlan0() {
    let (d, mut a, _) = on_carousel();
    let wlan0 = d.path().join("net/wlan0");
    a.set_wifi_probe(wlan0.clone());
    a.tick_ms(a.now() + 1);
    assert!(a.hidden_rows().contains(&QuickRow::Wifi));
    assert!(a.hidden_rows().contains(&QuickRow::Server));
    std::fs::create_dir_all(&wlan0).unwrap();
    a.tick_ms(a.now() + 1100);
    assert!(!a.hidden_rows().contains(&QuickRow::Wifi));
    assert!(!a.hidden_rows().contains(&QuickRow::Server));
    std::fs::remove_dir(&wlan0).unwrap();
    a.tick_ms(a.now() + 1100);
    assert!(!a.hidden_rows().contains(&QuickRow::Network));
}

#[test]
fn the_networks_row_says_off_or_not_connected() {
    let (_d, mut a, _) = on_carousel();
    assert_eq!(a.networks_value(), "Not Connected");
    a.set_wifi_off(true);
    assert_eq!(a.networks_value(), "Off");
}

#[test]
fn fetch_missing_art_waits_for_a_connection() {
    let (_d, mut a, _) = on_carousel();
    common::connect(&mut a);
    open_at(&mut a, QuickRow::FetchArt);
    press(&mut a, Btn::A);
    assert!(a.fetch_art().is_some(), "fetch did not open");
}

#[test]
fn a_on_date_and_time_opens_the_clock_at_the_time_it_already_has() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        zone: new_york(),
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    let picker = a.picker().expect("A on Date & Time did not open the clock");
    assert_eq!(picker.zone(), new_york(), "the city started over");
    assert_eq!(
        picker.secs(),
        CLOCK_IS_SET - CLOCK_IS_SET % 60,
        "the picker does not show the minute the clock is in"
    );
}

#[test]
fn b_on_the_clock_from_the_menu_saves_it_and_comes_back_to_the_menu() {
    let (d, mut a, clock) = on_carousel_with(SlotState {
        zone: new_york(),
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::A);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::A);
    let changed = a.picker().expect("not on the clock").secs() - (CLOCK_IS_SET - CLOCK_IS_SET % 60);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::DateTime), "{:?}", a.phase());
    assert_eq!(
        clock.get(),
        CLOCK_IS_SET + changed,
        "the platform clock was not set"
    );
    let s = read_slot_state(d.path());
    assert_eq!(s.zone, new_york().east(), "the city was not saved");
    assert!(s.clock_set);
}

#[test]
fn b_on_the_first_boot_clock_saves_it_and_goes_on() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut a, _) = app_booting_with_clock(d.path());
    press(&mut a, Btn::B);
    assert!(
        !matches!(a.phase(), Phase::SetClock { .. }),
        "B did not leave the first boot clock"
    );
    assert!(
        read_slot_state(d.path()).clock_set,
        "B did not save the clock"
    );
}

#[test]
fn brightness_and_volume_still_answer_over_the_quick_menu() {
    let (d, mut a, _) = on_carousel();
    let icons: Vec<TexId> = (0..Icon::ALL.len())
        .map(|i| TexId::from_raw(700 + i))
        .collect();
    a.set_icon_faces(icons.clone());
    open_at(&mut a, QuickRow::FastForward);
    let before = read_slot_state(d.path());
    a.apply(Action::BrightnessUp);
    a.apply(Action::VolumeDown);
    a.flush_state();
    let after = read_slot_state(d.path());
    assert_eq!(
        (after.brightness, after.volume),
        (before.brightness + 1, before.volume - 5)
    );
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::FastForward),
        "a level moved the menu"
    );
    let out = frame(&a);
    assert!(
        out.iter()
            .any(|d| matches!(*d, Draw::Tex { tex, .. } if icons.contains(&tex))),
        "the level's bar is not drawn over the menu"
    );
}

fn fake_faces(a: &mut App) {
    let id = TexId::from_raw;
    a.set_quick_menu_faces(QuickMenuFaces {
        labels: (0..QuickRow::ALL.len())
            .map(|i| [(id(1000 + i), 200, 40), (id(5000 + i), 200, 40)])
            .collect(),
        pm_labels: [
            [
                (TexId::from_raw(3100), 200, 40),
                (TexId::from_raw(3101), 200, 40),
            ],
            [
                (TexId::from_raw(3102), 200, 40),
                (TexId::from_raw(3103), 200, 40),
            ],
            [
                (TexId::from_raw(3104), 200, 40),
                (TexId::from_raw(3105), 200, 40),
            ],
        ],
        ws_turbo_labels: [
            [
                (TexId::from_raw(3000), 200, 40),
                (TexId::from_raw(3001), 200, 40),
            ],
            [
                (TexId::from_raw(3002), 200, 40),
                (TexId::from_raw(3003), 200, 40),
            ],
        ],
        pointer: (id(700), 32, 48),
        new_dot: (id(750), 10, 48),
        values: (0..QuickValue::ALL.len())
            .map(|i| [(id(2000 + i), 60, 40), (id(2100 + i), 60, 40)])
            .collect(),
        legend: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        legend_light: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        descriptions: [(id(410), 300, 44), (id(411), 340, 44)],
        help: (0..QuickRow::ALL.len())
            .map(|i| (id(900 + i), 400, 23))
            .collect(),
    });
    a.set_quick_clock_faces((id(500), 150, 40), (id(501), 150, 40));
    a.set_clock_legend_faces(
        [[
            (id(420), 80),
            (id(421), 110),
            (id(422), 90),
            (id(423), 100),
            (id(424), 100),
            (id(425), 80),
        ]; 2],
    );
    a.set_clock_title_face((id(430), 260, 40));
}

fn label(row: QuickRow, lit: bool) -> usize {
    if lit {
        5000 + row.index()
    } else {
        1000 + row.index()
    }
}

fn value(v: QuickValue, lit: bool) -> usize {
    if lit {
        2100 + v.index()
    } else {
        2000 + v.index()
    }
}

fn frame(a: &App) -> Vec<Draw> {
    let mut out = Vec::new();
    a.draw(&mut out);
    out
}

fn placed(out: &[Draw], id: usize) -> Option<[f32; 4]> {
    out.iter().find_map(|d| match *d {
        Draw::Tex {
            x, y, w, h, tex, ..
        } if tex == TexId::from_raw(id) => Some([x, y, w, h]),
        _ => None,
    })
}

fn drawn(out: &[Draw], id: usize) -> bool {
    placed(out, id).is_some()
}

#[test]
fn the_carousel_menu_keeps_the_empty_footer_where_the_shelf_left_it() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    for shelf in 0..6 {
        for index in 0..8 {
            a.set_cart_face(shelf, index, TexId::from_raw(79));
        }
    }
    a.set_slot_faces(TexId::from_raw(77), TexId::from_raw(78));
    let shelf = frame(&a);
    assert!(
        drawn(&shelf, 79),
        "the carousel lost its cart before the menu opened"
    );
    let shelf_mouth = strip_y(&a, 78);
    a.apply(Action::QuickMenu);
    let opened = strip_y(&a, 78);
    assert!(
        (opened - shelf_mouth).abs() < 1.0,
        "the carousel menu slid the footer: {shelf_mouth} -> {opened}"
    );
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    let parked = strip_y(&a, 78);
    assert!(
        (parked - (OUT_H as f32 - MOUTH_H)).abs() < 1.0,
        "the empty mouth is not the carousel strip: {parked}"
    );
    let open = frame(&a);
    assert!(
        open.iter()
            .any(|d| matches!(*d, Draw::Part { tex, .. } if tex == TexId::from_raw(77))),
        "the slot back is missing"
    );
    assert!(
        !drawn(&open, 79),
        "a cart is inserted in the footer while no game is playing"
    );
    let (lx, ly, _) = legend_box(&open, 400);
    let (rx, ry, rw) = legend_box(&open, 402);
    let footer = OUT_H as f32 - MOUTH_H;
    assert_eq!((ly, ry), (footer, footer));
    assert!(lx.abs() < 1.0, "Back is not on the left: {lx}");
    let right = rx + rw - HINT_EDGE as f32;
    assert!(
        (right - OUT_W as f32).abs() < 1.0,
        "Open is not on the right: {right}"
    );
    assert!(!drawn(&open, 403), "Resume is on the carousel menu");
    common::reach(
        &mut a,
        QuickRow::Game,
        |a| a.quick_menu(),
        |a| press(a, Btn::Down),
    );
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::FastForward));
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    let values = frame(&a);
    let (lx, ly, _) = legend_box(&values, 400);
    let (rx, ry, rw) = legend_box(&values, 401);
    let footer = OUT_H as f32 - MOUTH_H;
    assert_eq!((ly, ry), (footer, footer));
    assert!(lx.abs() < 1.0, "Back left the left edge: {lx}");
    let right = rx + rw - HINT_EDGE as f32;
    assert!(
        (right - OUT_W as f32).abs() < 1.0,
        "Change is not on the right: {right}"
    );
    assert!(!drawn(&values, 79), "the value page seated a cart");
}

fn strip_y(a: &App, id: usize) -> f32 {
    frame(a)
        .into_iter()
        .find_map(|d| match d {
            Draw::Part { y, tex, .. } if tex == TexId::from_raw(id) => Some(y),
            _ => None,
        })
        .unwrap_or_else(|| panic!("slot strip {id} is not drawn"))
}

fn legend_box(out: &[Draw], id: usize) -> (f32, f32, f32) {
    placed(out, id)
        .map(|b| (b[0], b[1], b[2]))
        .unwrap_or_else(|| panic!("legend {id} is not drawn"))
}

#[test]
fn the_legend_says_change_on_a_value_row_and_open_on_a_row_that_opens() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    a.apply(Action::QuickMenu);
    for row in QuickRow::MAIN {
        assert_eq!(a.quick_menu(), Some(row));
        let out = frame(&a);
        assert!(drawn(&out, 400), "no B BACK on {row:?}");
        // A greyed-out row (RetroAchievements, switched off) has neither.
        let live = !a.disabled_rows().contains(&row);
        assert_eq!(drawn(&out, 401), live && !row.opens(), "CHANGE on {row:?}");
        assert_eq!(drawn(&out, 402), live && row.opens(), "OPEN on {row:?}");
        press(&mut a, Btn::Down);
    }
}

#[test]
fn only_the_selected_rows_value_is_lit() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::FastForward);
    let out = frame(&a);
    assert!(
        drawn(&out, value(QuickValue::Speed6, true)),
        "6× is not lit"
    );
    assert!(
        drawn(&out, value(QuickValue::On, false)),
        "rewind's ON is not grey"
    );
    press(&mut a, Btn::B);
    for _ in QuickRow::Game.position(&[])..QuickRow::System.position(&[]) {
        press(&mut a, Btn::Down);
    }
    press(&mut a, Btn::A);
    for _ in 0..QuickRow::Kid.position(&a.hidden_rows()) {
        press(&mut a, Btn::Down);
    }
    let out = frame(&a);
    assert!(drawn(&out, 500), "the date and time is not grey");

    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::DateTime));
    let out = frame(&a);
    assert!(drawn(&out, 501), "the date and time in hand is not lit");
}

#[test]
fn the_pointer_stands_left_of_the_selected_row_and_only_it_is_lit() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    a.apply(Action::QuickMenu);
    for row in QuickRow::MAIN {
        let out = frame(&a);
        let pointers: Vec<_> = out
            .iter()
            .filter(|d| matches!(d, Draw::Tex { tex, .. } if *tex == TexId::from_raw(700)))
            .collect();
        assert_eq!(pointers.len(), 1, "{row:?}: {} pointers", pointers.len());
        let [px, py, pw, ph] = placed(&out, 700).expect("the pointer");
        // A greyed-out row keeps its dim label under the pointer.
        let lit = !a.disabled_rows().contains(&row);
        let [lx, ly, _, lh] = placed(&out, label(row, lit)).expect("the lit label");
        assert!(
            px + pw <= lx + MENU_PAD as f32,
            "{row:?}: the pointer runs into its label"
        );
        assert_eq!(
            py + ph / 2.0,
            ly + lh / 2.0,
            "{row:?}: the pointer is off the row"
        );
        for other in QuickRow::MAIN.into_iter().filter(|r| *r != row) {
            assert!(drawn(&out, label(other, false)), "{other:?} is not grey");
            assert!(!drawn(&out, label(other, true)), "{other:?} is lit");
        }
        press(&mut a, Btn::Down);
    }
}

#[test]
fn only_the_first_boot_clock_says_set_the_clock() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut first, _) = app_booting_with_clock(d.path());
    fake_faces(&mut first);
    assert!(
        drawn(&frame(&first), 430),
        "first boot has no SET THE CLOCK"
    );

    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    assert!(
        a.picker().is_some() && !drawn(&frame(&a), 430),
        "the clock from the menu says SET THE CLOCK"
    );
}

#[test]
fn the_clock_offers_b_back_and_never_a_set() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut first, _) = app_booting_with_clock(d.path());
    fake_faces(&mut first);
    for (way, app, back) in [("the menu", &mut a, 400), ("first boot", &mut first, 425)] {
        let out = frame(app);
        assert!(drawn(&out, 423), "{way}: the date does not offer A CHANGE");
        assert!(!drawn(&out, 402), "{way}: the date still says A OPEN");
        assert!(drawn(&out, back), "{way}: no B BACK or B DONE");
        assert!(
            back == 400 || !drawn(&out, 400),
            "{way}: says B BACK where B saves and goes on"
        );
        press(app, Btn::Down);
        press(app, Btn::Down);
        let out = frame(app);
        assert!(drawn(&out, 402), "{way}: the city lost A OPEN");
        press(app, Btn::A);
        let out = frame(app);
        assert!(
            drawn(&out, 424),
            "{way}: the city list does not offer A SELECT"
        );
        assert!(!drawn(&out, 420), "{way}: the city list still says A DONE");
        press(app, Btn::B);
        let out = frame(app);
        assert!(!drawn(&out, 405), "{way}: the city still offers A SET");
        press(app, Btn::Down);
        let out = frame(app);
        assert!(drawn(&out, 401), "{way}: the 12/24 row lost CHANGE");
    }
}

#[test]
fn brightness_steps_from_zero_to_fifteen_through_the_dim_steps() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        brightness: 3,
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::Brightness);
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level9)
    );
    for (btn, want) in [
        (Btn::Left, 2),
        (Btn::Left, 1),
        (Btn::Left, 0),
        (Btn::Left, 0),
    ] {
        press(&mut a, btn);
        assert_eq!(a.brightness(), want, "{btn:?}");
    }
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level5)
    );
    for _ in 0..5 {
        press(&mut a, Btn::Left);
    }
    assert_eq!(
        a.quick_value(QuickRow::Brightness),
        Some(QuickValue::Level0)
    );
    for _ in 0..20 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.brightness(), 9);
    a.flush_state();
    assert_eq!(read_slot_state(d.path()).brightness, 9);
}

#[test]
fn blue_light_steps_off_to_nine() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::BlueLight);
    assert_eq!(a.blue_light(), 0);
    assert_eq!(a.quick_value(QuickRow::BlueLight), Some(QuickValue::Off));
    press(&mut a, Btn::Right);
    assert_eq!(a.blue_light(), 1);
    assert_eq!(a.quick_value(QuickRow::BlueLight), Some(QuickValue::Level1));
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.blue_light(), 0);
    for _ in 0..12 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.blue_light(), 9);
}

#[test]
fn saturation_steps_off_to_nine_and_reaches_the_card() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Saturation);
    assert_eq!(a.saturation(), 0);
    assert_eq!(a.quick_value(QuickRow::Saturation), Some(QuickValue::Off));
    press(&mut a, Btn::Right);
    assert_eq!(a.saturation(), 1);
    assert_eq!(
        a.quick_value(QuickRow::Saturation),
        Some(QuickValue::Level1)
    );
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.saturation(), 0);
    for _ in 0..12 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.saturation(), 9);
    a.flush_state();
    assert_eq!(read_slot_state(d.path()).saturation, 9);
}

#[test]
fn contrast_steps_off_to_nine_on_its_own_and_reaches_the_card() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Contrast);
    assert_eq!(a.contrast(), 0);
    assert_eq!(a.quick_value(QuickRow::Contrast), Some(QuickValue::Off));
    press(&mut a, Btn::Right);
    assert_eq!(a.contrast(), 1);
    assert_eq!(a.quick_value(QuickRow::Contrast), Some(QuickValue::Level1));
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.contrast(), 0);
    for _ in 0..12 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.contrast(), 9);
    assert_eq!(a.saturation(), 0, "contrast moved saturation");
    a.flush_state();
    let s = read_slot_state(d.path());
    assert_eq!((s.contrast, s.saturation), (9, 0));
}

#[test]
fn the_game_boy_page_steps_the_palette_from_auto() {
    let (d, mut a, _) = on_carousel();
    assert_eq!(
        QuickRow::SCREEN_GB,
        [
            QuickRow::GbShader,
            QuickRow::GbOverlay,
            QuickRow::GbColourCorrection,
            QuickRow::GbBlending,
            QuickRow::GbPalette,
            QuickRow::GbBezel,
            QuickRow::GbScale,
            QuickRow::GbStretch,
        ]
    );
    open_at(&mut a, QuickRow::GbPalette);
    assert_eq!(a.gb_colors(), GbColors::Auto);
    assert_eq!(a.gb_colors_label(), "Auto");
    let grey = GbColors::Palette(GbPalette::parse("Grayscale").unwrap());
    let last = GbColors::Palette(GbPalette::parse("SGB 4-H").unwrap());
    // slotPlus 3.3: the Super Game Boy comes next to Auto.
    for (btn, want) in [
        (Btn::Right, GbColors::Sgb),
        (Btn::Right, grey),
        (Btn::Left, GbColors::Sgb),
        (Btn::Left, GbColors::Auto),
        (Btn::Left, last),
    ] {
        press(&mut a, btn);
        assert_eq!(a.gb_colors(), want, "{btn:?}");
        assert_eq!(
            read_slot_state(d.path()).gb_colors(),
            want,
            "{btn:?} never reached the card"
        );
    }
}

#[test]
fn no_row_in_hand_runs_its_value_into_its_label() {
    let (_d, mut a) = on_own_wallpaper(slot_store::WallpaperTint::Off);
    let id = TexId::from_raw;
    a.set_quick_menu_faces(QuickMenuFaces {
        labels: QuickRow::ALL
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let w = slot_ui::quick_label_face(*r, true).w;
                [(id(1000 + i), w, 40), (id(5000 + i), w, 40)]
            })
            .collect(),
        pm_labels: [
            [
                (TexId::from_raw(3100), 200, 40),
                (TexId::from_raw(3101), 200, 40),
            ],
            [
                (TexId::from_raw(3102), 200, 40),
                (TexId::from_raw(3103), 200, 40),
            ],
            [
                (TexId::from_raw(3104), 200, 40),
                (TexId::from_raw(3105), 200, 40),
            ],
        ],
        ws_turbo_labels: [
            [
                (TexId::from_raw(3000), 200, 40),
                (TexId::from_raw(3001), 200, 40),
            ],
            [
                (TexId::from_raw(3002), 200, 40),
                (TexId::from_raw(3003), 200, 40),
            ],
        ],
        pointer: (id(700), 32, 48),
        new_dot: (id(750), 10, 48),
        values: QuickValue::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let w = slot_ui::quick_value_face(v.text(), true).w;
                [(id(2000 + i), w, 40), (id(2100 + i), w, 40)]
            })
            .collect(),
        legend: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        legend_light: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 85),
            (id(405), 75),
            (id(406), 95),
            (id(407), 90),
        ],
        descriptions: [(id(410), 300, 44), (id(411), 340, 44)],
        help: (0..QuickRow::ALL.len())
            .map(|i| (id(900 + i), 400, 23))
            .collect(),
    });
    for page in [
        &QuickRow::SCREEN_GBA[..],
        &QuickRow::SCREEN_GBC[..],
        &QuickRow::SCREEN_GB[..],
        &QuickRow::GAME[..],
        &QuickRow::GENERAL[..],
    ] {
        for &row in page {
            if row.opens() || a.hidden_rows().contains(&row) {
                continue;
            }
            open_at(&mut a, row);
            let out = frame(&a);
            let [lx, _, lw, _] = placed(&out, 5000 + row.index()).expect("the lit label");
            let label_ends = lx + lw - MENU_PAD as f32;
            let lit_value = QuickValue::ALL
                .iter()
                .enumerate()
                .find_map(|(i, _)| placed(&out, 2100 + i));
            if let Some([vx, ..]) = lit_value {
                assert!(
                    vx + MENU_PAD as f32 - label_ends >= 16.0,
                    "{row:?} in hand puts its value {} px from its label",
                    vx + MENU_PAD as f32 - label_ends
                );
            }
            while a.quick_menu().is_some() {
                press(&mut a, Btn::B);
            }
        }
    }
}

fn on_own_wallpaper(tint: slot_store::WallpaperTint) -> (TempDir, App) {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::File("bright.png".into()),
        wallpaper_tint: tint,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bright.png"), b"png").unwrap();
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    a.set_ground(TexId::from_raw(800));
    a.set_wallpaper(TexId::from_raw(802));
    (d, a)
}

fn black_washes(draws: &[Draw]) -> Vec<f32> {
    draws
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { x, y, w, h, colour }
                if *x == 0.0
                    && *y == 0.0
                    && *w == OUT_W as f32
                    && *h == slot_ui::OUT_H as f32
                    && colour[..3] == [0.0; 3] =>
            {
                Some(colour[3])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn wallpaper_tint_hides_until_a_wallpaper_of_your_own_is_picked() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::None,
        wallpapers_given: true,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.png"), b"png").unwrap();
    open_at(&mut a, QuickRow::Wallpaper);
    press(&mut a, Btn::Down);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::CartSlot),
        "the tint row showed with no wallpaper"
    );
    press(&mut a, Btn::Up);
    for (pick, shown) in [
        (WallpaperPick::Random, true),
        (WallpaperPick::Shelf, true),
        (WallpaperPick::File("a.png".into()), true),
        (WallpaperPick::None, false),
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.resolved_wallpaper(), pick);
        press(&mut a, Btn::Down);
        let below = if shown {
            QuickRow::WallpaperTint
        } else {
            QuickRow::CartSlot
        };
        assert_eq!(a.quick_menu(), Some(below), "below {pick:?}");
        press(&mut a, Btn::Up);
    }
}

#[test]
fn wallpaper_tint_steps_off_low_medium_high_and_saves() {
    use slot_store::WallpaperTint;
    let (d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    assert_eq!(
        a.quick_value(QuickRow::WallpaperTint),
        Some(QuickValue::Off)
    );
    for (value, tint) in [
        (QuickValue::Low, WallpaperTint::Low),
        (QuickValue::Medium, WallpaperTint::Medium),
        (QuickValue::High, WallpaperTint::High),
        (QuickValue::Off, WallpaperTint::Off),
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_value(QuickRow::WallpaperTint), Some(value));
        assert_eq!(read_slot_state(d.path()).wallpaper_tint, tint);
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        a.quick_value(QuickRow::WallpaperTint),
        Some(QuickValue::High)
    );
}

#[test]
fn the_tint_darkens_your_own_wallpaper_on_the_shelf() {
    use slot_store::WallpaperTint;
    let (_d, a) = on_own_wallpaper(WallpaperTint::Off);
    assert_eq!(black_washes(&frame(&a)), Vec::<f32>::new());
    let mut seen = Vec::new();
    for tint in [
        WallpaperTint::Low,
        WallpaperTint::Medium,
        WallpaperTint::High,
    ] {
        let (_d, a) = on_own_wallpaper(tint);
        let draws = frame(&a);
        let wall = draws
            .iter()
            .position(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802)))
            .expect("the wallpaper was not drawn");
        let washes = black_washes(&draws[wall..]);
        assert_eq!(washes.len(), 1, "{tint:?}: {washes:?}");
        seen.push(washes[0]);
    }
    assert!(
        seen.windows(2).all(|w| w[0] < w[1]),
        "each step is not darker than the last: {seen:?}"
    );
}

#[test]
fn the_tint_darkens_the_menu_as_you_change_it() {
    use slot_store::WallpaperTint;
    let (_d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    let menu_washes = |a: &App| {
        let draws = frame(a);
        let wall = draws
            .iter()
            .position(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802)))
            .expect("the menu is not over the wallpaper");
        black_washes(&draws[wall..])
            .into_iter()
            .fold(1.0, |lit, alpha| lit * (1.0 - alpha))
    };
    let mut lit = vec![menu_washes(&a)];
    for _ in 0..3 {
        press(&mut a, Btn::Right);
        a.tick_ms(a.now() + 5_000);
        lit.push(menu_washes(&a));
    }
    assert!(
        lit.windows(2).all(|w| w[1] < w[0]),
        "the menu does not darken with each step: {lit:?}"
    );
    press(&mut a, Btn::Right);
    a.tick_ms(a.now() + 5_000);
    assert_eq!(menu_washes(&a), lit[0], "Off does not bring the menu back");
}

#[test]
fn changing_the_tint_peeks_at_the_shelf_then_fades_back() {
    use slot_store::WallpaperTint;
    let (_d, mut a) = on_own_wallpaper(WallpaperTint::Off);
    open_at(&mut a, QuickRow::WallpaperTint);
    let at = a.now();
    assert_eq!(
        a.tint_peek_alpha(at + 500),
        0.0,
        "it peeked before a change"
    );
    press(&mut a, Btn::Right);
    assert!(a.tint_peek_alpha(at + 60) > 0.0 && a.tint_peek_alpha(at + 60) < 1.0);
    assert_eq!(a.tint_peek_alpha(at + 300), 1.0);
    assert_eq!(a.tint_peek_alpha(at + 2_000), 0.0, "the peek never ended");
    assert_eq!(a.toast(), Some(Toast::TintLow), "the new tint is not said");
    a.tick_ms(at + 300);
    let draws = frame(&a);
    let peek = draws
        .iter()
        .rposition(|d| matches!(d, Draw::Part { tex, alpha, .. } if *tex == TexId::from_raw(802) && *alpha == 1.0))
        .expect("no peek at the wallpaper");
    assert!(
        draws[..peek]
            .iter()
            .any(|d| matches!(d, Draw::Part { tex, .. } if *tex == TexId::from_raw(802))),
        "the peek is the menu's own ground, not a layer over it"
    );
    assert_eq!(
        black_washes(&draws[peek..]),
        vec![0.25],
        "the peek is not tinted Low"
    );
    press(&mut a, Btn::Right);
    assert_eq!(
        a.tint_peek_alpha(a.now()),
        1.0,
        "a second change dipped the peek"
    );
    assert_eq!(
        a.toast(),
        Some(Toast::TintMedium),
        "the toast kept the old tint"
    );
    press(&mut a, Btn::Down);
    assert_eq!(
        a.tint_peek_alpha(a.now()),
        0.0,
        "moving off the row kept the peek"
    );
    assert_eq!(a.toast(), None, "moving off the row kept the toast");
}

#[test]
fn the_tint_leaves_the_default_wallpaper_alone() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        wallpaper_tint: slot_store::WallpaperTint::High,
        ..SlotState::default()
    });
    a.set_ground(TexId::from_raw(800));
    assert_eq!(black_washes(&frame(&a)), Vec::<f32>::new());
}

fn slot_ground_drawn(wallpaper: WallpaperPick, menu: bool) -> bool {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        wallpaper,
        wallpapers_given: true,
        ..SlotState::default()
    });
    a.set_ground(TexId::from_raw(800));
    a.set_blur(TexId::from_raw(801));
    if menu {
        open_at(&mut a, QuickRow::Wallpaper);
    }
    frame(&a).iter().any(|d| {
        matches!(d, Draw::Part { tex, .. }
            if *tex == TexId::from_raw(800) || *tex == TexId::from_raw(801))
    })
}

#[test]
fn slot_wallpaper_shows_only_when_picked() {
    for menu in [false, true] {
        assert!(
            slot_ground_drawn(WallpaperPick::Default, menu),
            "menu {menu}"
        );
        assert!(slot_ground_drawn(WallpaperPick::Blur, menu), "menu {menu}");
        assert!(
            !slot_ground_drawn(WallpaperPick::Shelf, menu),
            "menu {menu}"
        );
        assert!(
            !slot_ground_drawn(WallpaperPick::Random, menu),
            "menu {menu}"
        );
        assert!(
            !slot_ground_drawn(WallpaperPick::File("gone.png".into()), menu),
            "menu {menu}"
        );
    }
}

#[test]
fn a_wide_panel_offers_gb_and_gbc_frames_from_none_through_the_card() {
    let (d, mut a, _) = on_carousel();
    std::fs::write(d.path().join("Bezels/GBC/Pocket.png"), b"png").unwrap();
    std::fs::write(d.path().join("Bezels/GBC/._Pocket.png"), b"no").unwrap();
    assert_eq!(a.resolved_bezel(Platform::Gbc), BezelPick::None);
    open_at(&mut a, QuickRow::GbcBezel);
    for want in [
        BezelPick::Default,
        BezelPick::File("Pocket.png".into()),
        BezelPick::None,
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.resolved_bezel(Platform::Gbc), want);
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        read_slot_state(d.path()).bezel_gbc,
        BezelPick::File("Pocket.png".into())
    );
    assert_eq!(a.resolved_bezel(Platform::Gb), BezelPick::None);
    press(&mut a, Btn::Down);
    assert_eq!(a.quick_menu(), Some(QuickRow::GbcScale));
    assert!(!a.sp_frame());
}

#[test]
fn a_four_by_three_panel_keeps_ags_102_until_another_frame_is_picked() {
    let (d, mut a, _) = on_carousel();
    a.set_panel((640, 480));
    for platform in [Platform::Gba, Platform::Gb, Platform::Gbc] {
        assert_eq!(
            a.resolved_bezel(platform),
            BezelPick::Ags102,
            "{platform:?}"
        );
    }
    assert!(a.sp_frame());
    open_at(&mut a, QuickRow::GbaBezel);
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_bezel(Platform::Gba), BezelPick::None);
    assert!(!a.sp_frame());
    press(&mut a, Btn::Right);
    assert_eq!(a.resolved_bezel(Platform::Gba), BezelPick::Ags102);
    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::GbcBezel);
    press(&mut a, Btn::Left);
    assert_eq!(a.resolved_bezel(Platform::Gbc), BezelPick::Default);
    assert_eq!(read_slot_state(d.path()).bezel_gbc, BezelPick::Default);
    assert_eq!(read_slot_state(d.path()).bezel_gba, BezelPick::Ags102);
}

#[test]
fn gba_frames_from_the_card_show_only_on_a_four_by_three_panel() {
    let (d, mut a, _) = on_carousel();
    std::fs::write(d.path().join("Bezels/GBA/Classic.png"), b"png").unwrap();
    assert!(a.bezel_files(Platform::Gba).is_empty());
    a.set_panel((640, 480));
    assert_eq!(
        a.bezel_files(Platform::Gba),
        vec!["Classic.png".to_string()]
    );
    open_at(&mut a, QuickRow::GbaBezel);
    press(&mut a, Btn::Right);
    assert_eq!(
        a.resolved_bezel(Platform::Gba),
        BezelPick::File("Classic.png".into())
    );
    assert!(!a.sp_frame());
    assert_eq!(
        read_slot_state(d.path()).bezel_gba,
        BezelPick::File("Classic.png".into())
    );
    a.set_panel((720, 480));
    assert_eq!(a.resolved_bezel(Platform::Gba), BezelPick::None);
}

#[test]
fn a_frame_file_that_is_gone_reads_back_as_none() {
    let (_d, a, _) = on_carousel_with(SlotState {
        bezel_gb: BezelPick::File("gone.png".into()),
        ..SlotState::default()
    });
    assert_eq!(a.resolved_bezel(Platform::Gb), BezelPick::None);
}

#[test]
fn the_wonderswan_and_the_lynx_each_have_a_screen_page_with_their_own_shader() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::WsShader);
    assert_eq!(a.quick_value(QuickRow::WsShader), Some(QuickValue::Lcd3x));
    // Past Grid to Simpletex.
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).shader_ws, Shader::Shimmerless);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_ws,
        Shader::Off,
        "it did not wrap"
    );
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenWs));

    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::LynxShader);
    press(&mut a, Btn::Right);
    let s = read_slot_state(d.path());
    assert_eq!(s.shader_lynx, Shader::Grid);
    assert_eq!(
        (s.shader_gba, s.shader_gb, s.shader_gbc),
        (Shader::Lcd3x, Shader::Transparent, Shader::Transparent),
        "a WonderSwan or Lynx row moved another console's shader"
    );
}

#[test]
fn a_wonderswan_bezel_cycles_through_the_cards_own_pngs_and_none() {
    let (d, mut a, _) = on_carousel();
    let dir = d.path().join("Bezels").join("WS");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Swan.png"), b"png").unwrap();
    open_at(&mut a, QuickRow::WsBezel);
    assert_eq!(a.resolved_bezel(slot_store::Platform::Ws), BezelPick::None);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).bezel_ws,
        BezelPick::File("Swan.png".into())
    );
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_ws, BezelPick::None);
    assert!(
        !a.bezel_files(slot_store::Platform::Lynx)
            .contains(&"Swan.png".into()),
        "the Lynx read the WonderSwan's bezels"
    );
}

#[test]
fn the_game_gear_has_a_screen_page_with_its_own_shader_and_no_transparent() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::GgShader);
    assert_eq!(a.quick_value(QuickRow::GgShader), Some(QuickValue::Lcd3x));
    // Past Grid to Simpletex.
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).shader_gg, Shader::Shimmerless);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_gg,
        Shader::Off,
        "it went on to Transparent instead of wrapping"
    );
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    let s = read_slot_state(d.path());
    assert_eq!(s.shader_gg, Shader::Grid);
    assert_eq!(
        (s.shader_gb, s.shader_gbc, s.shader_ws),
        (Shader::Transparent, Shader::Transparent, Shader::Lcd3x),
        "the Game Gear row moved another console's shader"
    );
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenGg));
}

#[test]
fn a_game_gear_bezel_cycles_through_default_the_cards_own_pngs_and_none() {
    let (d, mut a, _) = on_carousel();
    let dir = d.path().join("Bezels").join("GG");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Gear.png"), b"png").unwrap();
    open_at(&mut a, QuickRow::GgBezel);
    assert_eq!(a.resolved_bezel(slot_store::Platform::Gg), BezelPick::None);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_gg, BezelPick::Default);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).bezel_gg,
        BezelPick::File("Gear.png".into())
    );
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_gg, BezelPick::None);
}

#[test]
fn the_neogeo_pocket_has_a_screen_page_with_its_own_shader_and_bezel() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::NgpShader);
    assert_eq!(a.quick_value(QuickRow::NgpShader), Some(QuickValue::Lcd3x));
    // Past Grid to Simpletex.
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).shader_ngp, Shader::Shimmerless);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_ngp,
        Shader::Off,
        "it went on to Transparent instead of wrapping"
    );
    assert_eq!(read_slot_state(d.path()).shader_gg, Shader::Lcd3x);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenNgp));

    let dir = d.path().join("Bezels").join("NGP");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Pocket.png"), b"png").unwrap();
    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::NgpBezel);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_ngp, BezelPick::Default);
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).bezel_ngp,
        BezelPick::File("Pocket.png".into())
    );
}

#[test]
fn the_turbografx_16_has_a_screen_page_with_its_own_shader_and_bezel() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Tg16Shader);
    assert_eq!(a.quick_value(QuickRow::Tg16Shader), Some(QuickValue::Grid));
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).shader_tg16, Shader::Dot);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).shader_tg16, Shader::Shimmerless);
    // slotPlus (GKD): then the TV looks, as it was a TV's console too.
    for want in [Shader::Scanlines, Shader::Crt, Shader::CurvedCrt] {
        press(&mut a, Btn::Right);
        assert_eq!(read_slot_state(d.path()).shader_tg16, want);
    }
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).shader_tg16,
        Shader::Off,
        "it went past Curved CRT instead of wrapping"
    );
    assert_eq!(read_slot_state(d.path()).shader_ngp, Shader::Lcd3x);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ScreenTg16));

    let dir = d.path().join("Bezels").join("TG16");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Express.png"), b"png").unwrap();
    while a.quick_menu().is_some() {
        press(&mut a, Btn::B);
    }
    open_at(&mut a, QuickRow::Tg16Bezel);
    assert_eq!(
        a.resolved_bezel(slot_store::Platform::Tg16),
        BezelPick::None
    );
    // The two bundled under their own names come first, then the card's own.
    for want in [
        BezelPick::Bundled("TG16".into()),
        BezelPick::Bundled("TG16 Wide".into()),
        BezelPick::Bundled("PCE".into()),
        BezelPick::Bundled("PCE Wide".into()),
        BezelPick::File("Express.png".into()),
        BezelPick::None,
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(read_slot_state(d.path()).bezel_tg16, want);
    }
    press(&mut a, Btn::Right);
    assert_eq!(
        read_slot_state(d.path()).bezel_tg16,
        BezelPick::Bundled("TG16".into()),
        "the list did not wrap round"
    );
}

#[test]
fn the_game_gear_bezel_offers_its_bundled_default() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::GgBezel);
    assert_eq!(a.resolved_bezel(slot_store::Platform::Gg), BezelPick::None);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_gg, BezelPick::Default);
    assert_eq!(
        a.resolved_bezel(slot_store::Platform::Gg),
        BezelPick::Default
    );
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).bezel_gg, BezelPick::None);
}

#[test]
fn the_menu_opens_after_playing_a_system_with_no_colour_correction() {
    // The menu's in-game Color Correction row stands for the playing
    // system's own row. A WonderSwan, Lynx, Game Gear or NeoGeo Pocket has
    // none, and that row used to look itself up forever and overflow the
    // stack, freezing the handheld as the menu opened.
    for platform in [
        slot_store::Platform::Ws,
        slot_store::Platform::Lynx,
        slot_store::Platform::Gg,
        slot_store::Platform::Ngp,
    ] {
        let (_d, mut a, _) = on_carousel();
        a.set_platform(platform);
        assert_eq!(
            a.quick_value(QuickRow::ColourCorrection),
            None,
            "{platform:?}"
        );
        assert!(a.quick_value(QuickRow::Shader).is_some(), "{platform:?}");
        a.apply(Action::QuickMenu);
        assert!(a.quick_menu().is_some());
        let mut out = Vec::new();
        a.draw(&mut out);
    }
}

#[test]
fn lid_power_off_steps_through_its_minutes_wraps_and_saves() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        lid_off_min: Some(3),
        ..Default::default()
    });
    open_at(&mut a, QuickRow::LidOff);
    assert_eq!(a.lid_off_min(), 3);
    for want in [5, 10, 15, 30, 1, 3] {
        press(&mut a, Btn::Right);
        assert_eq!(a.lid_off_min(), want);
        assert_eq!(read_slot_state(d.path()).lid_off_min, Some(want));
    }
    press(&mut a, Btn::Left);
    assert_eq!(a.lid_off_min(), 1);
}

#[test]
fn scale_rows_offer_only_choices_that_differ() {
    let (_d, mut a, _) = on_carousel();
    a.set_panel((720, 480));
    assert_eq!(a.scale_choices(Platform::Gba), [Scale::Fit]);
    assert_eq!(a.scale_choices(Platform::Gb), [Scale::Integer, Scale::Fit]);
    assert_eq!(
        a.stretch_choices(Platform::Gb),
        [Stretch::Classic, Stretch::FullScreen]
    );
    let hidden = a.hidden_rows();
    assert!(hidden.contains(&QuickRow::GbaScale));
    assert!(!hidden.contains(&QuickRow::GbScale));
    assert!(!hidden.contains(&QuickRow::GbStretch));
    a.set_panel((640, 480));
    assert_eq!(
        a.scale_choices(Platform::Gba),
        [Scale::Fit, Scale::Integer, Scale::FullScreen]
    );
    assert_eq!(
        a.scale_choices(Platform::Gb),
        [Scale::SpFrame, Scale::Integer, Scale::Fit]
    );
    assert!(!a.hidden_rows().contains(&QuickRow::GbaScale));
}

#[test]
fn a_saved_scale_this_panel_lacks_shows_as_its_equal_and_is_kept() {
    let (d, mut a, _) = on_carousel();
    a.set_panel((720, 480));
    assert_eq!(a.resolved_scale(Platform::Gb), Scale::Integer);
    assert_eq!(a.quick_value(QuickRow::GbScale), Some(QuickValue::Integer));
    open_at(&mut a, QuickRow::GbStretch);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).scale_gb, Scale::SpFrame);
    a.set_panel((640, 480));
    assert_eq!(a.resolved_scale(Platform::Gb), Scale::SpFrame);
    assert_eq!(a.quick_value(QuickRow::GbScale), Some(QuickValue::SpFrame));
}

#[test]
fn cycling_stretch_saves_and_applies() {
    let (d, mut a, _) = on_carousel();
    a.set_panel((640, 480));
    open_at(&mut a, QuickRow::GbStretch);
    assert_eq!(a.quick_menu(), Some(QuickRow::GbStretch));
    assert_eq!(
        a.quick_value(QuickRow::GbStretch),
        Some(QuickValue::Classic)
    );
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).stretch_gb, Stretch::FullScreen);
    assert_eq!(
        a.quick_value(QuickRow::GbStretch),
        Some(QuickValue::FullScreen)
    );
    a.set_platform(Platform::Gb);
    a.set_video_mode(slot::video_mode::VideoMode::Stretch);
    assert!(a.game_layout().panel);
    press(&mut a, Btn::Right);
    assert_eq!(read_slot_state(d.path()).stretch_gb, Stretch::Classic);
}

#[test]
fn fit_is_offered_on_both_panels() {
    let (_d, mut a, _) = on_carousel();
    a.set_panel((720, 480));
    assert_eq!(a.scale_choices(Platform::Gb), [Scale::Integer, Scale::Fit]);
    assert!(!a.hidden_rows().contains(&QuickRow::GbScale));
    a.set_panel((640, 480));
    assert_eq!(
        a.scale_choices(Platform::Gbc),
        [Scale::SpFrame, Scale::Integer, Scale::Fit]
    );
    assert_eq!(
        a.scale_choices(Platform::Gba),
        [Scale::Fit, Scale::Integer, Scale::FullScreen]
    );
}

#[test]
fn the_pokemon_mini_page_has_full_screen() {
    assert_eq!(
        QuickRow::SCREEN_PM.map(QuickRow::label),
        ["Shader", "Bezel", "Full Screen"]
    );
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::PmFullScreen);
    assert_eq!(a.quick_value(QuickRow::PmFullScreen), Some(QuickValue::Off));
    press(&mut a, Btn::Right);
    assert!(
        read_slot_state(d.path()).pm_full_screen,
        "Full Screen did not reach the card"
    );
}

#[test]
fn gba_skips_shimmerless_on_a_three_by_two_panel_and_keeps_it_on_four_by_three() {
    let (d, mut a, _) = on_carousel();
    a.set_panel((720, 480));
    open_at(&mut a, QuickRow::GbaShader);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::GbaShader), Some(QuickValue::Dot));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::GbaShader), Some(QuickValue::Off));
    assert_eq!(read_slot_state(d.path()).shader_gba, Shader::Off);
    press(&mut a, Btn::Left);
    assert_eq!(read_slot_state(d.path()).shader_gba, Shader::Dot);

    a.set_panel((640, 480));
    press(&mut a, Btn::Right);
    assert_eq!(
        a.quick_value(QuickRow::GbaShader),
        Some(QuickValue::Shimmerless)
    );
}

#[test]
fn game_boy_keeps_shimmerless_on_a_three_by_two_panel() {
    let (_d, mut a, _) = on_carousel();
    a.set_panel((720, 480));
    open_at(&mut a, QuickRow::GbShader);
    press(&mut a, Btn::Left);
    assert_eq!(
        a.quick_value(QuickRow::GbShader),
        Some(QuickValue::Shimmerless)
    );
}

#[test]
fn a_saved_gba_shimmerless_reads_as_off_on_three_by_two_and_survives_on_the_card() {
    let (d, mut a, _) = on_carousel_with(SlotState {
        shader_gba: Shader::Shimmerless,
        ..SlotState::default()
    });
    a.set_panel((720, 480));
    assert_eq!(a.quick_value(QuickRow::GbaShader), Some(QuickValue::Off));
    assert_eq!(read_slot_state(d.path()).shader_gba, Shader::Shimmerless);
    a.set_panel((640, 480));
    assert_eq!(
        a.quick_value(QuickRow::GbaShader),
        Some(QuickValue::Shimmerless)
    );
}

fn ra_file(d: &TempDir) -> String {
    std::fs::read_to_string(d.path().join("Config/retroachievements.toml")).unwrap_or_default()
}

#[test]
fn the_retroachievements_page_holds_the_account_mode_and_encore() {
    if !slot::ACHIEVEMENTS {
        return; // switched off in this build: see retroachievements_are_greyed_out
    }
    assert_eq!(
        QuickRow::ACHIEVEMENTS.map(QuickRow::label),
        [
            "Username",
            "Password",
            "Cheevo Mode",
            "Encore",
            "Download Achievement Sets"
        ]
    );
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Achievements);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::RaUsername));
    assert_eq!(
        a.achievements_values()[..3],
        ["Not Set", "Not Set", "Casual"]
    );
    assert_eq!(a.quick_value(QuickRow::RaEncore), Some(QuickValue::Off));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Achievements));
}

#[test]
fn the_username_is_typed_on_the_keyboard_and_reaches_the_file() {
    if !slot::ACHIEVEMENTS {
        return; // switched off in this build: see retroachievements_are_greyed_out
    }
    let (d, mut a, _) = on_carousel();
    std::fs::write(
        d.path().join("Config/retroachievements.toml"),
        "# mine\nusername = \"Player\"\ntoken = \"old\"\n",
    )
    .unwrap();
    open_at(&mut a, QuickRow::RaUsername);
    press(&mut a, Btn::A);
    assert!(a.keyboard().is_some(), "Username opens the keyboard");
    // The keyboard starts with the name already there; Start is Done.
    press(&mut a, Btn::Start);
    assert!(a.keyboard().is_none());
    assert!(
        ra_file(&d).contains("token = \"old\""),
        "an unchanged name leaves the file be"
    );
    assert!(!a.take_achievements_changed());
    press(&mut a, Btn::A);
    press(&mut a, Btn::Y);
    assert!(a.keyboard().is_none(), "Y cancels");
    assert_eq!(a.quick_menu(), Some(QuickRow::RaUsername));
}

#[test]
fn a_password_is_never_shown_and_turns_achievements_on() {
    if !slot::ACHIEVEMENTS {
        return; // switched off in this build: see retroachievements_are_greyed_out
    }
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::RaPassword);
    press(&mut a, Btn::A);
    assert!(a.keyboard().is_some());
    press(&mut a, Btn::X);
    press(&mut a, Btn::Start);
    assert!(a.keyboard().is_none());
    let text = ra_file(&d);
    assert!(
        text.contains("password = \" \"") && text.contains("enabled = true"),
        "{text}"
    );
    assert_eq!(a.achievements_values()[1], "Set");
    assert!(
        a.take_achievements_changed(),
        "the service starts again with it"
    );
}

#[test]
fn encore_flips_with_a_or_left_and_right() {
    if !slot::ACHIEVEMENTS {
        return; // switched off in this build: see retroachievements_are_greyed_out
    }
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::RaEncore);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_value(QuickRow::RaEncore), Some(QuickValue::On));
    assert!(ra_file(&d).contains("encore = true"));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::RaEncore), Some(QuickValue::Off));
    assert!(ra_file(&d).contains("encore = false"));
    // Cheevo Mode stays Casual.
    press(&mut a, Btn::Up);
    assert_eq!(a.quick_menu(), Some(QuickRow::RaMode));
    press(&mut a, Btn::A);
    press(&mut a, Btn::Right);
    assert_eq!(a.achievements_values()[2], "Casual");
}

#[test]
fn download_achievement_sets_reads_out_the_scan_and_b_stops_it() {
    use slot_achievements::{ScanReport, ScanState};
    if !slot::ACHIEVEMENTS {
        return; // switched off in this build: see retroachievements_are_greyed_out
    }
    assert_eq!(
        QuickRow::ACHIEVEMENT_SETS.map(QuickRow::label),
        ["Status", "Systems", "Sets", "No Achievements", "Badges"]
    );
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::RaDownload);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::RaSetsStatus));
    // No Wi-Fi here, so nothing is asked of the worker.
    assert_eq!(
        a.achievements_values()[3..],
        ["Wi-Fi Is Off", "-", "0 new, 0 already", "0", "0 new"]
    );
    assert_eq!(a.take_ra_scan_command(), None);
    // The pointer stays put: the page is read, not chosen from.
    press(&mut a, Btn::Down);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::RaSetsStatus));
    a.set_ra_scan_report(ScanReport {
        state: ScanState::Running,
        game: "Pokemon - Crystal Version (USA, Europe) (Rev 1)".into(),
        system: 2,
        systems: 3,
        new: 100,
        already: 1,
        none: 61,
        failed: 0,
        badges: 1200,
        ..ScanReport::default()
    });
    let values = a.achievements_values();
    assert_eq!(
        values[4..],
        ["2 of 3", "100 new, 1 already", "61", "1200 new"]
    );
    assert!(
        values[3].starts_with("Pokemon") && values[3].chars().count() <= 26,
        "{}",
        values[3]
    );
    // B stops it and stays to show what was saved; B again goes back.
    press(&mut a, Btn::B);
    assert_eq!(
        a.take_ra_scan_command(),
        Some(slot::app::RaScanCommand::Stop)
    );
    assert_eq!(a.quick_menu(), Some(QuickRow::RaSetsStatus));
    a.set_ra_scan_report(ScanReport {
        state: ScanState::Stopped,
        ..ScanReport::default()
    });
    assert_eq!(a.achievements_values()[3], "Stopped");
    // X does nothing before a run has been asked for (no Wi-Fi here)...
    press(&mut a, Btn::X);
    assert_eq!(a.take_ra_scan_command(), None);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::RaDownload));
    assert_eq!(a.take_ra_scan_command(), None);
}

#[test]
fn retroachievements_are_greyed_out_while_switched_off() {
    if slot::ACHIEVEMENTS {
        return;
    }
    let (d, mut a, _) = on_carousel();
    assert_eq!(a.disabled_rows(), &[QuickRow::Achievements]);
    open_at(&mut a, QuickRow::Achievements);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::Achievements),
        "the row can be reached"
    );
    press(&mut a, Btn::A);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::Achievements),
        "but A doesn't open its page"
    );
    press(&mut a, Btn::Right);
    assert!(a.keyboard().is_none());
    assert!(
        !d.path().join("Config/retroachievements.toml").exists(),
        "nothing is written for it"
    );
}

fn overlay_png(root: &std::path::Path, dir: &str, name: &str, w: u32, h: u32) {
    let dir = root.join("Overlays").join(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    let mut writer = enc.write_header().unwrap();
    writer
        .write_image_data(&vec![0u8; (w * h * 4) as usize])
        .unwrap();
    drop(writer);
    std::fs::write(dir.join(name), out).unwrap();
}

#[test]
fn the_overlay_rows_hide_while_the_folders_are_empty() {
    let (_d, a, _) = on_carousel();
    let hidden = a.hidden_rows();
    for row in [
        QuickRow::GbaOverlay,
        QuickRow::GbOverlay,
        QuickRow::GbcOverlay,
    ] {
        assert!(hidden.contains(&row), "{row:?} shown with nothing to pick");
    }
}

#[test]
fn the_overlay_row_cycles_off_then_each_file_and_saves() {
    let (d, mut a, _) = on_carousel();
    overlay_png(d.path(), "GBC", "a_tile.png", 3, 3);
    overlay_png(d.path(), "GBC", "b_tile.png", 3, 3);
    assert!(!a.hidden_rows().contains(&QuickRow::GbcOverlay));
    open_at(&mut a, QuickRow::GbcOverlay);
    for want in [Some("a"), Some("b"), None] {
        press(&mut a, Btn::Right);
        assert_eq!(
            a.resolved_overlay(Platform::Gbc).map(|e| e.name).as_deref(),
            want
        );
    }
    press(&mut a, Btn::Left);
    assert_eq!(read_slot_state(d.path()).overlay_gbc.as_deref(), Some("b"));
    assert_eq!(a.resolved_overlay(Platform::Gb), None);
}

#[test]
fn an_overlay_that_does_not_fit_this_screen_draws_nothing_and_stays_saved() {
    let (d, a, _) = on_carousel_with(SlotState {
        overlay_gba: Some("glass".into()),
        ..SlotState::default()
    });
    overlay_png(d.path(), "GBA", "glass.png", 9999, 9);
    assert_eq!(a.resolved_overlay(Platform::Gba), None);
    assert_eq!(
        read_slot_state(d.path()).overlay_gba.as_deref(),
        Some("glass")
    );
}

#[cfg(feature = "nds")]
#[test]
fn ds_keeps_its_own_overlay_pick() {
    let (d, a, _) = on_carousel_with(SlotState {
        overlay_nds: Some("grid".into()),
        ..SlotState::default()
    });
    overlay_png(d.path(), "NDS", "grid_tile.png", 4, 4);
    assert_eq!(
        a.resolved_overlay(Platform::Nds).map(|e| e.name).as_deref(),
        Some("grid")
    );
    assert_eq!(a.resolved_overlay(Platform::Gba), None);
}

#[test]
fn battery_display_steps_through_its_three_choices_and_is_saved() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::BatteryDisplay);
    assert_eq!(
        a.quick_value(QuickRow::BatteryDisplay),
        Some(QuickValue::Both)
    );
    for (want, saved) in [
        (QuickValue::Icon, BatteryDisplay::Icon),
        (QuickValue::Percentage, BatteryDisplay::Percent),
        (QuickValue::Both, BatteryDisplay::Both),
    ] {
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_value(QuickRow::BatteryDisplay), Some(want));
        assert_eq!(read_slot_state(d.path()).battery_display, saved);
    }
    press(&mut a, Btn::Left);
    assert_eq!(
        a.quick_value(QuickRow::BatteryDisplay),
        Some(QuickValue::Percentage)
    );
}

/// slotPlus: rows new in this version wear a blue dot between the pointer and the label, and
/// so does every row on the way to one.
#[test]
fn new_rows_and_the_way_to_them_wear_a_blue_dot() {
    let dots = |out: &[Draw]| -> Vec<[f32; 4]> {
        out.iter()
            .filter_map(|d| match *d {
                Draw::Tex {
                    x, y, w, h, tex, ..
                } if tex == TexId::from_raw(750) => Some([x, y, w, h]),
                _ => None,
            })
            .collect()
    };
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    a.apply(Action::QuickMenu);
    let hidden = a.hidden_rows();
    let marked: Vec<_> = QuickRow::MAIN
        .into_iter()
        .filter(|r| r.marked_new(&hidden, &[]))
        .collect();
    // 3.4: Library leads to Rename & Delete, Controls to Double-Tap MENU, System to Kid
    // Mode's new rows and Mono Sound; RetroShelf shows only with a client id, and this build
    // has none.
    let want = vec![QuickRow::Network, QuickRow::Controls, QuickRow::System];
    assert_eq!(marked, want);
    assert_eq!(dots(&frame(&a)).len(), want.len());

    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::Mono);
    let out = frame(&a);
    let on_page = dots(&out);
    // Kid Mode's new rows show only once it's on, so its page has no dot here.
    assert_eq!(on_page.len(), 1, "Mono Sound is new");
    let [px, _, pw, _] = placed(&out, 700).expect("the pointer");
    let [lx, ly, _, lh] = placed(&out, label(QuickRow::Mono, true)).unwrap();
    let [dx, dy, dw, dh] = on_page[0];
    assert!(px + pw <= dx, "the dot clears the pointer");
    assert!(dx + dw <= lx + MENU_PAD as f32, "the dot clears the label");
    assert_eq!(dy + dh / 2.0, ly + lh / 2.0, "the dot sits on the row");

    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::ONLINE[0]);
    assert!(
        dots(&frame(&a)).is_empty(),
        "nothing new on the Online page"
    );

    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::ScDoubleTap);
    assert_eq!(dots(&frame(&a)).len(), 1, "Double-Tap MENU");
}

/// slotPlus: Controls → Swap A/B and X/Y shows only while a wired controller is plugged in,
/// switches with Left/Right like the other on/off rows, and is kept.
#[test]
fn swap_a_b_and_x_y_shows_only_with_a_controller_plugged_in() {
    let (d, mut a, _) = on_carousel();
    assert!(a.hidden_rows().contains(&QuickRow::PadSwap));
    a.controller_plugged(true);
    assert!(!a.hidden_rows().contains(&QuickRow::PadSwap));
    open_at(&mut a, QuickRow::PadSwap);
    assert!(matches!(
        a.phase(),
        Phase::QuickMenu {
            row: QuickRow::PadSwap
        }
    ));
    assert!(!a.pad_swap());
    press(&mut a, Btn::Right);
    assert!(a.pad_swap());
    for _ in 0..4 {
        press(&mut a, Btn::B);
    }
    let (b, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(b.pad_swap(), "kept on the card");
    a.controller_plugged(true);
    a.controller_plugged(false);
    assert!(
        !a.hidden_rows().contains(&QuickRow::PadSwap),
        "one is still in"
    );
    a.controller_plugged(false);
    assert!(a.hidden_rows().contains(&QuickRow::PadSwap));
}

fn new_dots(a: &App) -> usize {
    frame(a)
        .iter()
        .filter(|d| matches!(d, Draw::Tex { tex, .. } if *tex == TexId::from_raw(750)))
        .count()
}

/// slotPlus: a row's blue dot goes for good once it has been pressed: opening a page clears
/// the dot on the way to it, and the new rows on the page keep theirs until pressed too.
#[test]
fn pressing_a_dotted_row_clears_its_dot_for_good() {
    let (d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::System);
    assert_eq!(new_dots(&a), 3, "Library, Controls and System");
    press(&mut a, Btn::A);
    assert_eq!(new_dots(&a), 1, "Mono Sound");
    press(&mut a, Btn::B);
    assert_eq!(new_dots(&a), 2, "System's dot is gone");
    press(&mut a, Btn::B);
    open_at(&mut a, QuickRow::Mono);
    assert_eq!(new_dots(&a), 1);
    press(&mut a, Btn::Right);
    assert_eq!(new_dots(&a), 0, "changing it counts as pressing it");

    // Kept on the card.
    let (mut b, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    fake_faces(&mut b);
    open_at(&mut b, QuickRow::Mono);
    assert_eq!(new_dots(&b), 0, "Mono's dot stays gone after a restart");
    let (mut b, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    fake_faces(&mut b);
    b.apply(Action::QuickMenu);
    assert_eq!(new_dots(&b), 2, "Library and Controls, never pressed, keep theirs");

    // A card whose cleared dots were for another version's list gets them all back.
    std::fs::write(d.path().join("Config/new-seen"), "3.3\nSystem\nMono\n").unwrap();
    let (mut c, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    fake_faces(&mut c);
    c.apply(Action::QuickMenu);
    assert_eq!(new_dots(&c), 3);
}

/// slotPlus: resting the pointer on a dotted row for five seconds clears its dot too; passing
/// over it doesn't.
#[test]
fn resting_on_a_dotted_row_for_five_seconds_clears_its_dot() {
    let (_d, mut a, _) = on_carousel();
    fake_faces(&mut a);
    open_at(&mut a, QuickRow::Controls);
    a.tick_ms(a.now() + 1);
    a.tick_ms(a.now() + 4_000);
    press(&mut a, Btn::Down);
    a.tick_ms(a.now() + 1);
    press(&mut a, Btn::Up);
    a.tick_ms(a.now() + 1);
    a.tick_ms(a.now() + 4_900);
    assert_eq!(new_dots(&a), 3, "the clock starts again on coming back to it");
    a.tick_ms(a.now() + slot::app::NEW_HOVER_MS);
    assert_eq!(new_dots(&a), 2, "Controls' dot is gone");
}

#[test]
fn screen_shows_a_page_only_for_systems_with_games_on_the_card() {
    // Two GBA games, a GBA Video pak and a PokeDaisy Game Boy game.
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    for (dir, file) in [("GBAV", "Shrek.gba"), ("PokeDaisy", "Red.gb")] {
        let dir = d.path().join("Games").join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), vec![0u8; 0x8000]).unwrap();
    }
    let mut state = read_slot_state(d.path());
    state.clock_set = true;
    write_slot_state(d.path(), &state).unwrap();
    let (a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    // PokeDaisy draws its own picture, so its Game Boy game shows no Game Boy page.
    assert_eq!(
        QuickRow::Screen.child().unwrap().shown(&a.hidden_rows()),
        [QuickRow::ScreenGeneral, QuickRow::ScreenGba]
    );
    // The GBA's shortcuts stay; the Game Boy's palettes go.
    let shortcuts = QuickRow::Shortcuts.child().unwrap().shown(&a.hidden_rows());
    for row in [
        QuickRow::ScSunlightDown,
        QuickRow::ScSunlightUp,
        QuickRow::ScColour,
    ] {
        assert!(shortcuts.contains(&row), "{row:?} is for the GBA");
    }
    for row in [QuickRow::ScPaletteBack, QuickRow::ScPaletteNext] {
        assert!(!shortcuts.contains(&row), "{row:?} is for the Game Boy");
    }
}

#[test]
fn a_card_with_no_game_boy_family_games_shows_none_of_their_settings() {
    let d = tmp_root_with_carts(&[]);
    let dir = d.path().join("Games").join("WS");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Klonoa.ws"), vec![0u8; 0x8000]).unwrap();
    let mut state = read_slot_state(d.path());
    state.clock_set = true;
    write_slot_state(d.path(), &state).unwrap();
    let (a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    let hidden = a.hidden_rows();
    assert_eq!(
        QuickRow::Screen.child().unwrap().shown(&hidden),
        [QuickRow::ScreenGeneral, QuickRow::ScreenWs]
    );
    let shortcuts = QuickRow::Shortcuts.child().unwrap().shown(&hidden);
    for row in [
        QuickRow::ScPaletteBack,
        QuickRow::ScPaletteNext,
        QuickRow::ScSunlightDown,
        QuickRow::ScSunlightUp,
        QuickRow::ScColour,
    ] {
        assert!(!shortcuts.contains(&row), "{row:?} has no game to act on");
    }
    assert!(shortcuts.contains(&QuickRow::ScShaderNext));
}

#[test]
fn kid_mode_has_its_own_page_under_system() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Kid);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::KidMode));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::Kid));
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::System));
}

/// slotPlus 3.3: Play → Default Cores lists each system with games and a choice of cores. A
/// change asks first; A moves every cart of the system, and B leaves things as they were.
#[test]
fn default_cores_asks_then_moves_every_cart_of_a_system() {
    let (d, mut a, _clock) = on_carousel();
    use slot_store::Core;
    let hidden = a.hidden_rows();
    for (row, shown) in [
        (QuickRow::DefaultCoreGba, true),
        (QuickRow::DefaultCoreGb, true),
        (QuickRow::DefaultCoreGbc, true),
        (QuickRow::DefaultCoreGbav, false),
        (QuickRow::DefaultCorePico8, false),
    ] {
        assert_eq!(!hidden.contains(&row), shown, "{row:?}");
    }
    slot_store::write_selected_core(d.path(), Platform::Gba, "Emerald", Core::Gpsp).unwrap();

    open_at(&mut a, QuickRow::DefaultCoreGba);
    assert_eq!(
        a.quick_value(QuickRow::DefaultCoreGba),
        Some(QuickValue::CoreMgba)
    );
    press(&mut a, Btn::Right);
    let lines = a.default_core_lines().expect("a change asks first");
    assert_eq!(lines[0], "Play GBA on armGBA?");
    press(&mut a, Btn::B);
    assert_eq!(a.default_core_lines(), None);
    assert_eq!(
        slot_store::default_core(d.path(), Platform::Gba),
        None,
        "B changed it"
    );

    press(&mut a, Btn::Right);
    press(&mut a, Btn::A);
    assert_eq!(a.default_core_lines(), None);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::DefaultCoreGba),
        "A left the page"
    );
    assert_eq!(
        a.quick_value(QuickRow::DefaultCoreGba),
        Some(QuickValue::CoreArmgba)
    );
    for stem in ["Emerald", "Fusion"] {
        assert_eq!(
            slot_store::core_for_platform(d.path(), stem, Platform::Gba, Core::Mgba),
            Core::Armgba,
            "{stem}"
        );
    }
    assert_eq!(
        slot_store::core_for_platform(d.path(), "Crystal", Platform::Gbc, a.gb_core()),
        a.gb_core(),
        "a Game Boy Color cart moved"
    );
}

/// Default Cores is the shelf's: a running game keeps its core until it's out.
#[test]
fn default_cores_is_not_offered_in_a_game() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let a = app_playing_in(d.path(), "Emerald");
    assert!(a.hidden_rows().contains(&QuickRow::DefaultCores));
}

/// slotPlus 3.4: PICO-8's page has Fill, how a game not yet sized with L1 or R1 starts.
#[test]
fn the_pico8_page_has_fill_for_games_not_yet_sized() {
    let d = tmp_root_with_carts(&["Emerald"]);
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    std::fs::write(d.path().join("Games/PICO8/Celeste.p8"), b"__lua__\n").unwrap();
    let state = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &state).unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    open_at(&mut a, QuickRow::Pico8Fill);
    assert_eq!(a.quick_value(QuickRow::Pico8Fill), Some(QuickValue::Off));
    assert_eq!(a.first_picture(Platform::Pico8), VideoMode::Actual);
    press(&mut a, Btn::Right);
    assert!(read_slot_state(d.path()).pico8_fill, "Fill did not reach the card");
    assert_eq!(a.first_picture(Platform::Pico8), VideoMode::Stretch);
    assert_eq!(a.first_picture(Platform::Gb), VideoMode::Actual, "PICO-8's alone");
}

/// slotPlus 3.4: Match Refresh Rate shows only where BaseOS can set the panel's rate (1.6),
/// is on to start with, and is kept.
#[test]
fn match_refresh_rate_shows_only_where_baseos_can_set_the_panel() {
    let (d, mut a, _) = on_carousel();
    assert!(a.hidden_rows().contains(&QuickRow::MatchRefresh), "BaseOS before 1.6");
    a.set_panel_rate(true);
    assert!(!a.hidden_rows().contains(&QuickRow::MatchRefresh));
    assert!(a.matches_refresh(), "on to start with");
    open_at(&mut a, QuickRow::MatchRefresh);
    assert_eq!(a.quick_value(QuickRow::MatchRefresh), Some(QuickValue::On));
    press(&mut a, Btn::Right);
    assert!(!a.matches_refresh());
    assert!(!read_slot_state(d.path()).match_refresh, "kept on the card");
    press(&mut a, Btn::Right);
    assert!(a.matches_refresh());
    a.set_panel_rate(false);
    assert!(!a.matches_refresh(), "on, but nothing to set on this BaseOS");
}

/// A handheld with BaseOS 1.6's pulsed motor, keeping the strength slot sets.
struct PulsedMotor {
    root: std::path::PathBuf,
    level: std::sync::Arc<std::sync::atomic::AtomicU8>,
}

impl slot_power::Platform for PulsedMotor {
    fn set_backlight(&mut self, _step: u8) {}
    fn battery(&self) -> Option<slot_power::Battery> {
        None
    }
    fn charge(&self) -> slot_power::Charge {
        slot_power::Charge::Unknown
    }
    fn set_led(&mut self, _state: slot_power::LedState) {}
    fn poweroff(&mut self) -> ! {
        panic!("poweroff")
    }
    fn restart(&mut self) -> ! {
        panic!("restart")
    }
    fn root(&self) -> &std::path::Path {
        &self.root
    }
    fn now(&self) -> i64 {
        CLOCK_IS_SET
    }
    fn set_clock(&mut self, _secs: i64) {}
    fn set_rumble(&mut self, _strength: u16) {}
    fn rumble_levels(&self) -> bool {
        true
    }
    fn set_rumble_level(&mut self, level: u8) {
        self.level.store(level, std::sync::atomic::Ordering::Relaxed);
    }
}

/// slotPlus 3.4: with BaseOS 1.6's pulsed motor, Rumble is Off, Low, Medium or High, and the
/// motor is set to the strength picked; before 1.6 it stays On or Off.
#[test]
fn rumble_has_strengths_with_a_pulsed_motor() {
    use std::sync::atomic::{AtomicU8, Ordering};
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Rumble);
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::On), "before 1.6");
    let level = std::sync::Arc::new(AtomicU8::new(u8::MAX));
    let motor = PulsedMotor {
        root: d.path().to_path_buf(),
        level: level.clone(),
    };
    a.set_power(slot_power::Power::new(
        Box::new(motor),
        std::time::Duration::from_secs(60),
    ));
    assert_eq!(level.load(Ordering::Relaxed), 1, "Medium, as BaseOS's own");
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::RumbleMedium));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::RumbleHigh));
    assert_eq!(level.load(Ordering::Relaxed), 2);
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::Off));
    assert!(!a.rumble_enabled());
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Rumble), Some(QuickValue::RumbleLow));
    assert_eq!(level.load(Ordering::Relaxed), 0);
    let kept = read_slot_state(d.path());
    assert!(kept.rumble);
    assert_eq!(kept.rumble_level, 0);
}
