use slot_store::{parse_stamp, Zone, FF_SPEEDS};
use slot_ui::{
    date_time_text, quick_label_face, quick_value_face, ClockPicker, ClockRow, QuickRow,
    QuickValue, UndoFace, MENU_PAD,
};

fn inked(f: &UndoFace, x: u32, y: u32) -> bool {
    f.rgba[((y * f.w + x) * 4 + 3) as usize] > 128
}

fn ink_columns(f: &UndoFace) -> (u32, u32) {
    let cols: Vec<u32> = (0..f.w)
        .filter(|&x| (0..f.h).any(|y| inked(f, x, y)))
        .collect();
    (
        *cols.first().expect("an empty face"),
        *cols.last().expect("an empty face"),
    )
}

#[test]
fn the_type_sits_exactly_menu_pad_in_from_both_sides_of_its_face() {
    for f in [
        quick_label_face(QuickRow::FastForwardSound, true),
        quick_label_face(QuickRow::Rumble, true),
        quick_value_face("Off", false),
        quick_value_face(QuickValue::Speed6.text(), true),
        quick_value_face("SEP 15 16:35", true),
    ] {
        let (first, last) = ink_columns(&f);
        let right = f.w - 1 - MENU_PAD;
        assert!(
            (MENU_PAD..MENU_PAD + 4).contains(&first),
            "ink starts at {first} of {}",
            f.w
        );
        assert!(
            (right - 4..=right).contains(&last),
            "ink ends at {last} of {}",
            f.w
        );
    }
}

#[test]
fn a_long_label_is_set_as_large_as_a_short_one() {
    let tall = |f: &UndoFace| {
        (0..f.h)
            .filter(|&y| (0..f.w).any(|x| inked(f, x, y)))
            .count()
    };
    let long = tall(&quick_label_face(QuickRow::FastForwardSound, true));
    let short = tall(&quick_label_face(QuickRow::Rumble, true));
    assert!(long + 1 >= short, "{long} rows of ink against {short}");
}

#[test]
fn the_fast_forward_row_offers_off_a_slow_speed_and_the_four_ceilings() {
    assert_eq!(FF_SPEEDS, [0, 6, 8, 12, 16, 24]);
    assert_eq!(
        FF_SPEEDS.map(QuickValue::speed),
        [
            Some(QuickValue::Off),
            Some(QuickValue::Speed1_5),
            Some(QuickValue::Speed2),
            Some(QuickValue::Speed3),
            Some(QuickValue::Speed4),
            Some(QuickValue::Speed6),
        ]
    );
    assert_eq!(QuickValue::Speed1_5.text(), "1.5×");
    for other in [1, 2, 3, 4, 5, 7, 9, 28, 255] {
        assert_eq!(
            QuickValue::speed(other),
            None,
            "{other} quarters is not a value the row has"
        );
    }
}

#[test]
fn the_rows_run_in_the_order_the_user_chose() {
    assert_eq!(
        QuickRow::MAIN.map(QuickRow::label),
        ["Look", "Library", "Play", "Screen", "Controls", "Online", "System"]
    );
    assert_eq!(
        QuickRow::GENERAL.map(QuickRow::label),
        [
            "Theme",
            "Wallpaper",
            "Wallpaper Tint",
            "Cart Slot",
            "Game Titles",
            "Shelf Life",
            "Shelf Life"
        ]
    );
    assert_eq!(
        QuickRow::SYSTEM.map(QuickRow::label),
        [
            "Kid Mode",
            "Date & Time",
            "Nickname",
            "Language",
            "Lid Power Off",
            "Mono Sound",
            "Battery Display",
            "About"
        ]
    );
    assert_eq!(
        QuickRow::ONLINE.map(QuickRow::label),
        [
            "Wi-Fi",
            "RetroAchievements",
            "RetroShelf",
            "Check for Updates"
        ]
    );
    assert_eq!(
        QuickRow::KID.map(QuickRow::label),
        [
            "Mode",
            "Kid Shelf",
            "Play Time",
            "Volume Limit",
            "Bedtime",
            "Wake-Up"
        ]
    );
    assert_eq!(
        QuickRow::NETWORK.map(QuickRow::label).to_vec(),
        tools_labels()
    );
    assert_eq!(
        QuickRow::CONTROL_PAGES.map(QuickRow::label),
        [
            "Shelf",
            "Collections",
            "Shortcuts",
            "In-Game",
            "Swap A/B and X/Y"
        ]
    );
    assert_eq!(
        QuickRow::SHELF_KEYS.map(QuickRow::label),
        ["Previous Shelf", "Next Shelf", "Favorite", "Remove Recent"]
    );
    assert_eq!(
        QuickRow::SCREEN.map(QuickRow::label),
        [
            "General",
            "Game Boy Advance",
            "Game Boy Color",
            "Game Boy",
            "WonderSwan",
            "Atari Lynx",
            "Game Gear",
            "NeoGeo Pocket",
            "TurboGrafx-16",
            "Nintendo DS",
            "Pokémon mini",
            "PICO-8",
            "NES",
            "SNES",
            "Nintendo 64",
            "Master System",
            "Genesis",
            "32X"
        ]
    );
    assert_eq!(
        QuickRow::SCREEN_PICO8.map(QuickRow::label),
        ["Shader", "Fill"]
    );
    assert_eq!(
        QuickRow::SCREEN_NES.map(QuickRow::label),
        ["Shader", "Scale", "Aspect"]
    );
    assert_eq!(
        QuickRow::SCREEN_SNES.map(QuickRow::label),
        ["Shader", "Scale", "Aspect"]
    );
    assert_eq!(
        QuickRow::SCREEN_N64.map(QuickRow::label),
        ["Shader", "Scale"]
    );
    assert_eq!(
        QuickRow::SCREEN_WS.map(QuickRow::label),
        ["Shader", "Bezel", "Scale"]
    );
    assert_eq!(
        QuickRow::SCREEN_LYNX.map(QuickRow::label),
        ["Shader", "Bezel", "Scale"]
    );
    assert_eq!(
        QuickRow::SCREEN_GG.map(QuickRow::label),
        ["Shader", "Bezel"]
    );
    assert_eq!(
        QuickRow::SCREEN_NGP.map(QuickRow::label),
        ["Shader", "Bezel", "Scale"]
    );
    assert_eq!(
        QuickRow::SCREEN_TG16.map(QuickRow::label),
        ["Shader", "Bezel", "Scale"]
    );
    assert_eq!(QuickRow::ScreenTg16.label(), "TurboGrafx-16");
    assert_eq!(
        QuickRow::SCREEN_NDS.map(QuickRow::label),
        ["Shader", "Bezel"]
    );
    assert_eq!(QuickRow::ScreenNds.label(), "Nintendo DS");
    assert_eq!(
        QuickRow::SCREEN_GENERAL.map(QuickRow::label),
        [
            "Brightness",
            "Blue Light",
            "Saturation",
            "Contrast",
            "Match Refresh Rate"
        ]
    );
    assert_eq!(
        QuickRow::SCREEN_GBA.map(QuickRow::label),
        [
            "Shader",
            "Overlay",
            "Color Correction",
            "Frame Blending",
            "Bezel",
            "Scale"
        ]
    );
    assert_eq!(
        QuickRow::SCREEN_GBC.map(QuickRow::label),
        [
            "Shader",
            "Overlay",
            "Color Correction",
            "Frame Blending",
            "Bezel",
            "Scale",
            "Stretch"
        ]
    );
    assert_eq!(
        QuickRow::SCREEN_GB.map(QuickRow::label),
        [
            "Shader",
            "Overlay",
            "Color Correction",
            "Frame Blending",
            "Palette",
            "Bezel",
            "Scale",
            "Stretch"
        ]
    );
    // slotPlus (GKD): the systems follow, for the GKD's Play by system.
    assert_eq!(QuickRow::GAME[6..].len(), 21);
    assert_eq!(
        QuickRow::PLAY_SYSTEM.map(QuickRow::label),
        [
            "Fast Forward",
            "Rewind",
            "Rumble",
            "Left Stick as D-Pad",
            "Resume",
            "Default Core",
            "Overclock",
            "Frame Skip"
        ]
    );
    assert_eq!(
        [0, 1, 2, 3, 4, 5].map(|i| QuickRow::GAME[i].label()),
        [
            "Fast Forward",
            "Rewind",
            "Rumble",
            "Left Stick as D-Pad",
            "Resume",
            "Default Cores"
        ]
    );
    let opens: Vec<QuickRow> = QuickRow::ALL.into_iter().filter(|r| r.opens()).collect();
    assert_eq!(
        opens,
        [
            QuickRow::Screen,
            QuickRow::DateTime,
            QuickRow::About,
            QuickRow::Game,
            QuickRow::Resume,
            QuickRow::States,
            QuickRow::Screenshots,
            QuickRow::Settings,
            QuickRow::ExitGame,
            QuickRow::UndoReset,
            QuickRow::PlayScreen,
            QuickRow::PlayGameplay,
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
            QuickRow::ScreenPico8,
            QuickRow::ScreenNes,
            QuickRow::ScreenSnes,
            QuickRow::ScreenN64,
            QuickRow::ScreenSms,
            QuickRow::ScreenMd,
            QuickRow::ScreenSega32x,
            QuickRow::General,
            QuickRow::PlayControls,
            QuickRow::Shortcuts,
            QuickRow::FetchArt,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt,
            QuickRow::Controls,
            QuickRow::ControlsShelf,
            QuickRow::ControlsCollections,
            QuickRow::ControlsInGame,
            QuickRow::ScreenGeneral,
            QuickRow::UndoSave,
            QuickRow::UndoLoad,
            QuickRow::Guide,
            QuickRow::AchievementList,
            QuickRow::Network,
            QuickRow::Wifi,
            QuickRow::Networks,
            QuickRow::CheckUpdates,
            QuickRow::Server,
            QuickRow::Achievements,
            QuickRow::RaUsername,
            QuickRow::RaPassword,
            QuickRow::RaDownload,
            QuickRow::Romm,
            QuickRow::Nickname,
            QuickRow::RommServer,
            QuickRow::RommPort,
            QuickRow::RommPair,
            QuickRow::RommDisconnect,
            QuickRow::System,
            QuickRow::ShelfLife,
            QuickRow::CleanAllCarts,
            QuickRow::Online,
            QuickRow::Kid,
            QuickRow::DefaultCores,
            QuickRow::PlaySysGba,
            QuickRow::PlaySysGbav,
            QuickRow::PlaySysGbc,
            QuickRow::PlaySysGb,
            QuickRow::PlaySysWs,
            QuickRow::PlaySysLynx,
            QuickRow::PlaySysGg,
            QuickRow::PlaySysNgp,
            QuickRow::PlaySysTg16,
            QuickRow::PlaySysNes,
            QuickRow::PlaySysSnes,
            QuickRow::PlaySysN64,
            QuickRow::PlaySysSms,
            QuickRow::PlaySysMd,
            QuickRow::PlaySysSega32x,
            QuickRow::PlaySysNds,
            QuickRow::PlaySysPm,
            QuickRow::PlaySysPdGba,
            QuickRow::PlaySysPdGb,
            QuickRow::PlaySysPdGbc,
            QuickRow::PlaySysPico8,
            QuickRow::RetroShelf,
            QuickRow::ShelfLink,
            QuickRow::ShelfUnlink,
        ]
    );
    for page in [
        &QuickRow::MAIN[..],
        &QuickRow::SCREEN[..],
        &QuickRow::SCREEN_GENERAL[..],
        &QuickRow::GAME[..],
        &QuickRow::GENERAL[..],
        &QuickRow::SYSTEM[..],
        &QuickRow::ONLINE[..],
        &QuickRow::KID[..],
        &QuickRow::NETWORK[..],
        &QuickRow::ROMM[..],
        &QuickRow::PLAY[..],
        &QuickRow::SETTINGS[..],
        &QuickRow::PLAY_SCREEN[..],
        &QuickRow::SCREEN_GBA[..],
        &QuickRow::SCREEN_GBC[..],
        &QuickRow::SCREEN_GB[..],
        &QuickRow::SCREEN_WS[..],
        &QuickRow::SCREEN_LYNX[..],
        &QuickRow::SCREEN_GG[..],
        &QuickRow::SCREEN_NGP[..],
        &QuickRow::SCREEN_TG16[..],
    ] {
        for &row in page {
            assert_eq!(row.page(), page, "{row:?}");
        }
    }
}

#[test]
fn a_hidden_row_is_stepped_over_and_takes_no_place() {
    let hidden = [QuickRow::WallpaperTint, QuickRow::DateTime];
    assert_eq!(QuickRow::Wallpaper.down(&hidden), QuickRow::CartSlot);
    assert_eq!(QuickRow::CartSlot.up(&hidden), QuickRow::Wallpaper);
    assert_eq!(QuickRow::Theme.up(&hidden), QuickRow::ShelfLife);
    assert_eq!(QuickRow::CartSlot.position(&hidden), 2);
    assert_eq!(QuickRow::Wallpaper.down(&[]), QuickRow::WallpaperTint);
    assert_eq!(QuickRow::CartSlot.position(&[]), 3);
    assert_eq!(
        slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::CartSlot, &hidden)
            - slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Wallpaper, &hidden),
        slot_ui::QUICK_PITCH
    );
}

#[test]
fn the_values_read_as_the_menu_prints_them() {
    assert_eq!(
        QuickValue::ALL.map(QuickValue::text),
        [
            "Low",
            "Medium",
            "High",
            "1.5×",
            "2×",
            "3×",
            "4×",
            "6×",
            "On",
            "Off",
            "LCD",
            "Grid",
            "Dot",
            "Simpletex",
            "Shimmerless",
            "Dark",
            "Light",
            "Show",
            "Hide",
            "25%",
            "45%",
            "65%",
            "Transparent",
            "Scanlines",
            "CRT",
            "Curved CRT",
            "1 min",
            "3 min",
            "5 min",
            "10 min",
            "15 min",
            "30 min",
            "0",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "Default",
            "Bespoke",
            "10",
            "11",
            "12",
            "13",
            "14",
            "15",
            "SP Screen",
            "Integer",
            "Integer+",
            "Fit",
            "Classic",
            "Full Screen",
            "Uncorrected",
            "4:3",
            "Mix",
            "Ghosting",
            "HTTPS",
            "HTTP",
            "All",
            "Collections",
            "One Shelf",
            "Shelves",
            "Both",
            "Icon",
            "Percentage",
            "45 min",
            "1 hour",
            "1.5 hours",
            "2 hours",
            "Wear",
            "Dust",
            "Disabled",
            "1.5× Sound",
            "2× Sound",
            "3× Sound",
            "4× Sound",
            "6× Sound",
            "Insert",
            "Power On",
            "Clean",
            "Retro",
            "mGBA",
            "armGBA",
            "gpSP",
            "Gambatte",
            "fake-08",
            "PICO-8",
            "Snes9x",
            "Snes9x 2010",
            "arqSNES",
            "PicoDrive",
            "Gearsystem",
            "Auto",
            "80%",
            "70%",
            "60%",
            "50%",
            "Cart Switcher",
            "States",
            "6:00 PM",
            "18:00",
            "6:15 PM",
            "18:15",
            "6:30 PM",
            "18:30",
            "6:45 PM",
            "18:45",
            "7:00 PM",
            "19:00",
            "7:15 PM",
            "19:15",
            "7:30 PM",
            "19:30",
            "7:45 PM",
            "19:45",
            "8:00 PM",
            "20:00",
            "8:15 PM",
            "20:15",
            "8:30 PM",
            "20:30",
            "8:45 PM",
            "20:45",
            "9:00 PM",
            "21:00",
            "9:15 PM",
            "21:15",
            "9:30 PM",
            "21:30",
            "9:45 PM",
            "21:45",
            "10:00 PM",
            "22:00",
            "10:15 PM",
            "22:15",
            "10:30 PM",
            "22:30",
            "10:45 PM",
            "22:45",
            "11:00 PM",
            "23:00",
            "5:00 AM",
            "05:00",
            "5:15 AM",
            "05:15",
            "5:30 AM",
            "05:30",
            "5:45 AM",
            "05:45",
            "6:00 AM",
            "06:00",
            "6:15 AM",
            "06:15",
            "6:30 AM",
            "06:30",
            "6:45 AM",
            "06:45",
            "7:00 AM",
            "07:00",
            "7:15 AM",
            "07:15",
            "7:30 AM",
            "07:30",
            "7:45 AM",
            "07:45",
            "8:00 AM",
            "08:00",
            "8:15 AM",
            "08:15",
            "8:30 AM",
            "08:30",
            "8:45 AM",
            "08:45",
            "9:00 AM",
            "09:00",
            "9:15 AM",
            "09:15",
            "9:30 AM",
            "09:30",
            "9:45 AM",
            "09:45",
            "10:00 AM",
            "10:00",
        ]
    );
    assert_eq!(QuickValue::flag(true), QuickValue::On);
    assert_eq!(QuickValue::flag(false), QuickValue::Off);
}

#[test]
fn the_date_and_time_read_as_a_month_a_day_and_the_carousels_clock() {
    let at = |stamp: &str, h24| date_time_text(parse_stamp(stamp).expect("a stamp"), h24);
    assert_eq!(at("2026-09-15_16-35-00", true), "SEP 15 16:35");
    assert_eq!(at("2027-01-05_04-07-59", true), "JAN 5 04:07");
    assert_eq!(at("2026-09-15_16-35-00", false), "SEP 15 4:35 PM");
}

#[test]
fn a_picker_for_a_set_clock_starts_at_the_local_time_in_its_city() {
    let utc = parse_stamp("2026-09-15_21-35-42").expect("a stamp");
    let ny = Zone::parse("America/New_York").expect("New York");
    let p = ClockPicker::new(utc, ny, true);
    assert_eq!(p.zone(), ny);
    assert_eq!(
        p.secs(),
        utc - 42,
        "the picker does not show the minute it was opened in"
    );
    assert_eq!(p.value_text(ClockRow::Date), "SEP 15 2026");
    assert_eq!(p.value_text(ClockRow::Time), "17:35");
}

#[test]
fn a_value_is_grey_until_its_row_is_in_hand() {
    let inkiest = |lit| {
        let f = quick_value_face("4×", lit);
        f.rgba
            .chunks(4)
            .max_by_key(|p| p[3])
            .map(|p| [p[0], p[1], p[2]])
            .expect("an empty face")
    };
    assert_eq!(inkiest(true), [0xf6, 0xf4, 0xef]);
    assert_eq!(inkiest(false), [0x9a, 0x9a, 0xa4]);
}

#[test]
fn the_pointer_is_a_crisp_pixel_arrow_in_the_menus_ink() {
    let p = slot_ui::quick_pointer_face();
    assert_eq!(p.w, 18);
    let opaque: Vec<&[u8]> = p.rgba.chunks(4).filter(|c| c[3] > 0).collect();
    assert!(!opaque.is_empty(), "an empty pointer");
    assert!(
        opaque.iter().all(|c| c == &[0xf6, 0xf4, 0xef, 0xff]),
        "the pointer is not one solid colour"
    );
    assert!(
        p.rgba.chunks(4).all(|c| c[3] == 0 || c[3] == 0xff),
        "the arrow was smoothed, not drawn in pixels"
    );
}

#[test]
fn a_label_is_grey_until_its_row_is_in_hand() {
    let inkiest = |lit| {
        let f = quick_label_face(QuickRow::Rumble, lit);
        f.rgba
            .chunks(4)
            .max_by_key(|p| p[3])
            .map(|p| [p[0], p[1], p[2]])
            .expect("an empty face")
    };
    assert_eq!(inkiest(true), [0xf6, 0xf4, 0xef]);
    assert_eq!(inkiest(false), [0x9a, 0x9a, 0xa4]);
}

#[test]
fn the_in_game_pages_hold_their_rows_in_order() {
    assert_eq!(
        QuickRow::PLAY,
        [
            QuickRow::Resume,
            QuickRow::UndoSave,
            QuickRow::UndoLoad,
            QuickRow::UndoReset,
            QuickRow::States,
            QuickRow::SwapCart,
            QuickRow::Screenshots,
            QuickRow::Guide,
            QuickRow::AchievementList,
            QuickRow::Settings,
            QuickRow::ExitGame
        ]
    );
    assert_eq!(
        QuickRow::SETTINGS.map(QuickRow::label),
        ["Screen", "Gameplay", "Controls"]
    );
    assert_eq!(
        QuickRow::CONTROLS.map(QuickRow::label),
        [
            "Up", "Down", "Left", "Right", "A Button", "B Button", "Select", "Start", "L Button",
            "R Button", "Turbo A", "Turbo B"
        ]
    );
    assert_eq!(
        QuickRow::PLAY_SCREEN,
        [
            QuickRow::Shader,
            QuickRow::Overlay,
            QuickRow::Bezel,
            QuickRow::Scale,
            QuickRow::Aspect,
            QuickRow::Stretch,
            QuickRow::Palette,
            QuickRow::ColourCorrection,
            QuickRow::Blending,
            QuickRow::PlayBrightness,
            QuickRow::PlayBlueLight,
            QuickRow::PlaySaturation,
            QuickRow::PlayContrast
        ]
    );
    for row in QuickRow::PLAY {
        assert_eq!(row.parent_in_game(), None, "{row:?}");
    }
}

#[test]
fn in_game_pages_climb_back_through_settings() {
    assert_eq!(QuickRow::Settings.child(), Some(QuickRow::PlayScreen));
    assert_eq!(QuickRow::PlayScreen.child(), Some(QuickRow::Shader));
    assert_eq!(
        QuickRow::PlayBrightness.parent_in_game(),
        Some(QuickRow::PlayScreen)
    );
    assert_eq!(QuickRow::PlayGameplay.child(), Some(QuickRow::FastForward));
    assert_eq!(
        QuickRow::Shader.parent_in_game(),
        Some(QuickRow::PlayScreen)
    );
    assert_eq!(
        QuickRow::PlayGameplay.parent_in_game(),
        Some(QuickRow::Settings)
    );
    assert_eq!(
        QuickRow::Rumble.parent_in_game(),
        Some(QuickRow::PlayGameplay)
    );
    assert_eq!(QuickRow::Rumble.parent(), Some(QuickRow::Game));
}

#[test]
fn in_game_rows_read_as_the_menu_shows_them() {
    let labels = [
        (QuickRow::Resume, "Resume"),
        (QuickRow::States, "States"),
        (QuickRow::Settings, "Settings"),
        (QuickRow::ExitGame, "Exit Game"),
        (QuickRow::PlayScreen, "Screen"),
        (QuickRow::PlayGameplay, "Gameplay"),
        (QuickRow::Shader, "Shader"),
        (QuickRow::ColourCorrection, "Color Correction"),
        (QuickRow::Palette, "Palette"),
        (QuickRow::PlayBrightness, "Brightness"),
        (QuickRow::PlayBlueLight, "Blue Light"),
    ];
    for (row, label) in labels {
        assert_eq!(row.label(), label);
    }
    for row in QuickRow::PLAY.into_iter().chain(QuickRow::SETTINGS) {
        assert!(row.centred(), "{row:?}");
    }
    for row in QuickRow::PLAY_SCREEN {
        assert!(!row.opens(), "{row:?}");
        assert!(!row.centred(), "{row:?}");
    }
    assert!(QuickRow::General.centred());
    assert!(QuickRow::System.centred());
    assert!(!QuickRow::Rumble.centred());
}

#[test]
fn a_hidden_palette_and_bezel_leave_nine_screen_rows() {
    let hidden = [
        QuickRow::Palette,
        QuickRow::Bezel,
        QuickRow::Overlay,
        QuickRow::Aspect,
    ];
    assert_eq!(
        QuickRow::Shader.shown(&hidden),
        vec![
            QuickRow::Shader,
            QuickRow::Scale,
            QuickRow::Stretch,
            QuickRow::ColourCorrection,
            QuickRow::Blending,
            QuickRow::PlayBrightness,
            QuickRow::PlayBlueLight,
            QuickRow::PlaySaturation,
            QuickRow::PlayContrast
        ]
    );
    assert_eq!(QuickRow::PlayContrast.down(&hidden), QuickRow::Shader);
}

#[test]
fn the_in_game_screen_panel_shows_three_rows_and_scrolls_the_rest() {
    assert_eq!(
        slot_ui::quick_window(
            slot_ui::Canvas::FRAMED,
            QuickRow::Shader,
            &[QuickRow::Overlay, QuickRow::Aspect]
        ),
        (0, 3)
    );
    assert_eq!(
        slot_ui::quick_window(
            slot_ui::Canvas::FRAMED,
            QuickRow::Bezel,
            &[QuickRow::Overlay, QuickRow::Aspect]
        ),
        (0, 3)
    );
    assert_eq!(
        slot_ui::quick_window(
            slot_ui::Canvas::FRAMED,
            QuickRow::Scale,
            &[QuickRow::Overlay, QuickRow::Aspect]
        ),
        (1, 3)
    );
    assert_eq!(
        slot_ui::quick_window(
            slot_ui::Canvas::FRAMED,
            QuickRow::Stretch,
            &[QuickRow::Overlay, QuickRow::Aspect]
        ),
        (2, 3)
    );
    assert_eq!(
        slot_ui::quick_window(
            slot_ui::Canvas::FRAMED,
            QuickRow::PlayContrast,
            &[QuickRow::Overlay, QuickRow::Aspect]
        ),
        (8, 3)
    );
    let hidden = [
        QuickRow::Palette,
        QuickRow::Bezel,
        QuickRow::Overlay,
        QuickRow::Aspect,
    ];
    assert_eq!(
        slot_ui::quick_window(slot_ui::Canvas::FRAMED, QuickRow::PlayContrast, &hidden),
        (6, 3)
    );
}

#[test]
fn a_scroll_bar_shows_only_on_a_page_with_rows_out_of_sight() {
    let top = slot_ui::quick_scroll(
        slot_ui::Canvas::FRAMED,
        QuickRow::Shader,
        &[QuickRow::Overlay, QuickRow::Aspect],
    )
    .expect("eleven rows in three");
    assert!(
        (top.thumb_y - top.y).abs() < 0.5,
        "the thumb is not at the top"
    );
    assert!(
        (top.thumb_h - top.h / 11.0).abs() < 0.5,
        "the thumb is not one row of eleven"
    );
    let end = slot_ui::quick_scroll(
        slot_ui::Canvas::FRAMED,
        QuickRow::PlayContrast,
        &[QuickRow::Overlay, QuickRow::Aspect],
    )
    .expect("eleven rows in three");
    assert!(
        (end.thumb_y + end.thumb_h - (end.y + end.h)).abs() < 0.5,
        "the thumb is not at the bottom"
    );
    assert!(
        slot_ui::quick_scroll(
            slot_ui::Canvas::FRAMED,
            QuickRow::Shader,
            &[QuickRow::Palette, QuickRow::Bezel, QuickRow::Overlay]
        )
        .is_some(),
        "nine rows in three still scroll"
    );
    assert_eq!(
        // The Play page with its systems hidden, as off the GKD.
        slot_ui::quick_scroll(
            slot_ui::Canvas::FRAMED,
            QuickRow::Rumble,
            &QuickRow::GAME[6..]
        ),
        None
    );
    assert!(slot_ui::quick_scroll(slot_ui::Canvas::FRAMED, QuickRow::GameUp, &[]).is_some());
}

#[test]
fn the_thumb_reaches_the_bottom_only_on_the_last_row() {
    let rows = QuickRow::CONTROLS;
    let mut last_y = f32::MIN;
    for (i, row) in rows.iter().enumerate() {
        let bar = slot_ui::quick_scroll(slot_ui::Canvas::FRAMED, *row, &[])
            .expect("the controls page scrolls");
        let at_bottom = (bar.thumb_y + bar.thumb_h - (bar.y + bar.h)).abs() < 0.5;
        assert_eq!(at_bottom, i == rows.len() - 1, "{row:?} at {i}");
        assert!(bar.thumb_y > last_y, "{row:?}: the thumb did not move down");
        last_y = bar.thumb_y;
    }
}

#[test]
fn screen_opens_a_page_per_console_and_each_backs_out_to_its_console() {
    assert_eq!(QuickRow::Screen.child(), Some(QuickRow::ScreenGeneral));
    assert_eq!(QuickRow::ScreenGeneral.child(), Some(QuickRow::Brightness));
    assert!(QuickRow::ScreenGeneral.opens());
    assert!(QuickRow::ScreenGeneral.centred());
    assert!(!QuickRow::Brightness.centred());
    assert!(!QuickRow::Brightness.opens());
    for (console, page) in [
        (QuickRow::ScreenGeneral, &QuickRow::SCREEN_GENERAL[..]),
        (QuickRow::ScreenGba, &QuickRow::SCREEN_GBA[..]),
        (QuickRow::ScreenGbc, &QuickRow::SCREEN_GBC[..]),
        (QuickRow::ScreenGb, &QuickRow::SCREEN_GB[..]),
        (QuickRow::ScreenWs, &QuickRow::SCREEN_WS[..]),
        (QuickRow::ScreenLynx, &QuickRow::SCREEN_LYNX[..]),
        (QuickRow::ScreenGg, &QuickRow::SCREEN_GG[..]),
        (QuickRow::ScreenNgp, &QuickRow::SCREEN_NGP[..]),
        (QuickRow::ScreenTg16, &QuickRow::SCREEN_TG16[..]),
    ] {
        assert_eq!(console.parent(), Some(QuickRow::Screen));
        assert_eq!(console.child(), Some(page[0]));
        for &row in page {
            assert_eq!(row.parent(), Some(console), "{row:?}");
        }
    }
    assert!(QuickRow::ScreenGb.centred());
    assert!(!QuickRow::GbShader.centred());
}

#[test]
fn screen_rows_in_game_sit_in_a_panel_at_the_bottom() {
    let hidden = [QuickRow::Palette];
    let shader = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Shader, &hidden);
    let bezel = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::Bezel, &hidden);
    assert_eq!(bezel - shader, slot_ui::QUICK_PITCH);
    // slotPlus: three rows just above the help line, which sits just above the slot.
    assert!(
        shader > slot_ui::OUT_H as f32 / 2.0 - 32.0,
        "the panel starts at {shader}, covering more than three rows and the help line"
    );
    assert!(slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::FastForward, &[]) < shader);
}

#[test]
fn the_wallpaper_tint_reads_as_how_much_it_darkens() {
    assert_eq!(
        [QuickValue::Low, QuickValue::Medium, QuickValue::High].map(QuickValue::text),
        ["25%", "45%", "65%"]
    );
}

#[test]
fn show_titles_sits_under_cart_slot_on_the_look_page() {
    let at = |r: QuickRow| QuickRow::GENERAL.iter().position(|g| *g == r);
    assert_eq!(
        at(QuickRow::ShowTitles),
        at(QuickRow::CartSlot).map(|i| i + 1)
    );
    assert_eq!(QuickRow::ShowTitles.parent(), Some(QuickRow::General));
}

#[test]
fn the_battery_display_sits_above_about_on_the_system_page() {
    let at = |r: QuickRow| QuickRow::SYSTEM.iter().position(|g| *g == r);
    assert_eq!(
        at(QuickRow::About),
        at(QuickRow::BatteryDisplay).map(|i| i + 1)
    );
    assert_eq!(QuickRow::BatteryDisplay.label(), "Battery Display");
    assert_eq!(QuickRow::BatteryDisplay.parent(), Some(QuickRow::System));
    assert!(!QuickRow::BatteryDisplay.opens());
    assert_eq!(
        [QuickValue::Both, QuickValue::Icon, QuickValue::Percentage].map(QuickValue::text),
        ["Both", "Icon", "Percentage"]
    );
}

#[test]
fn system_holds_kid_mode_the_clock_lid_power_off_and_about() {
    assert_eq!(QuickRow::MAIN.last(), Some(&QuickRow::System));
    assert!(!QuickRow::MAIN.contains(&QuickRow::About));
    assert_eq!(QuickRow::System.child(), Some(QuickRow::Kid));
    assert_eq!(QuickRow::Kid.child(), Some(QuickRow::KidMode));
    for row in QuickRow::KID {
        assert_eq!(row.parent(), Some(QuickRow::Kid), "{row:?}");
    }
    for row in QuickRow::SYSTEM {
        assert_eq!(row.parent(), Some(QuickRow::System), "{row:?}");
        assert!(!QuickRow::GENERAL.contains(&row), "{row:?}");
    }
    let at = |r: QuickRow| QuickRow::SYSTEM.iter().position(|g| *g == r);
    assert_eq!(
        at(QuickRow::Nickname),
        at(QuickRow::DateTime).map(|i| i + 1)
    );
    assert_eq!(QuickRow::SYSTEM.last(), Some(&QuickRow::About));
    assert_eq!(QuickRow::Nickname.parent(), Some(QuickRow::System));
    assert!(!QuickRow::NETWORK.contains(&QuickRow::Nickname));
    assert_eq!(QuickRow::WifiPower.parent(), Some(QuickRow::Wifi));
    assert_eq!(QuickRow::Wifi.parent(), Some(QuickRow::Online));
    assert_eq!(QuickRow::CheckUpdates.parent(), Some(QuickRow::Online));
    assert!(!QuickRow::BatteryDisplay.opens());
}

#[test]
fn fetch_legends_are_built_like_the_other_prompts() {
    let ink = [240, 240, 232];
    let [cancel, pick] = slot_ui::fetch_choice_legends(ink);
    let [want_cancel, _] = slot_ui::prompt_legends(ink, "Cancel", "Start");
    assert_eq!((cancel.w, cancel.h), (want_cancel.w, want_cancel.h));
    assert_eq!(cancel.rgba, want_cancel.rgba);
    assert_eq!(pick.h, cancel.h);
    let [want_stop, _] = slot_ui::prompt_legends(ink, "Stop", "Start");
    assert_eq!(slot_ui::fetch_legends(ink).rgba, want_stop.rgba);
}

#[test]
fn fetch_art_sits_below_recents_on_the_library_page() {
    assert!(!slot_ui::QuickRow::NETWORK.contains(&slot_ui::QuickRow::CheckUpdates));
    // slotPlus 3.4: Rename & Delete between them, with the other ways games are arranged.
    assert_eq!(slot_ui::QuickRow::NETWORK[2], slot_ui::QuickRow::EditCarts);
    assert_eq!(slot_ui::QuickRow::NETWORK[3], slot_ui::QuickRow::FetchArt);
    assert_eq!(slot_ui::QuickRow::FetchArt.label(), "Fetch Missing Art");
    assert!(slot_ui::QuickRow::FetchArt.opens());
}

#[test]
fn the_online_page_is_centred_and_the_library_page_holds_values() {
    for row in slot_ui::QuickRow::ONLINE {
        assert!(row.centred(), "{row:?}");
    }
    for row in slot_ui::QuickRow::NETWORK {
        assert!(!row.centred(), "{row:?}");
    }
    assert!(!slot_ui::QuickRow::RommProtocol.centred());
}

#[test]
fn skip_keeps_its_button_on_the_outer_edge() {
    let ink = [240, 240, 232];
    let [_, want] = slot_ui::prompt_legends(ink, "No", "Skip");
    assert_eq!(slot_ui::fetch_skip_legend(ink).w, want.w);
}

#[test]
fn server_sits_on_the_library_page() {
    assert_eq!(QuickRow::NETWORK[4], QuickRow::Server);
    assert_eq!(QuickRow::Network.child(), Some(QuickRow::ShelfMode));
    assert!(!QuickRow::MAIN.contains(&QuickRow::Server));
    assert_eq!(QuickRow::Server.parent(), Some(QuickRow::Network));
    assert_eq!(QuickRow::MAIN.len(), 7);
    assert_eq!(QuickRow::NETWORK.len(), tools_labels().len());
    assert_eq!(QuickRow::Server.label(), "Gamebit");
    assert!(QuickRow::Server.opens());
    assert!(QuickRow::Server.page() == QuickRow::NETWORK);
    assert!(QuickRow::ALL.contains(&QuickRow::Server));
    assert_eq!(QuickRow::ALL[QuickRow::Server.index()], QuickRow::Server);
}

#[test]
fn the_wifi_row_holds_its_place_when_the_tools_page_hides() {
    let all = slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::WifiPower, &[]);
    let off: Vec<QuickRow> = QuickRow::NETWORK.to_vec();
    assert_eq!(
        slot_ui::quick_row_top(slot_ui::Canvas::FRAMED, QuickRow::WifiPower, &off),
        all
    );
    assert_eq!(
        slot_ui::quick_row_top(
            slot_ui::Canvas::FRAMED,
            QuickRow::WifiPower,
            &[QuickRow::Server]
        ),
        all
    );
}

#[test]
fn the_romm_page_holds_both_sets_in_row_order() {
    assert_eq!(QuickRow::ROMM[..5], QuickRow::ROMM_SETUP);
    assert_eq!(QuickRow::ROMM[5..], QuickRow::ROMM_PAIRED);
    assert_eq!(QuickRow::RommProtocol.parent(), Some(QuickRow::Romm));
    for row in QuickRow::ROMM {
        assert!(row.page() == QuickRow::ROMM);
        assert_eq!(QuickRow::ALL[row.index()], row);
    }
    assert_eq!(QuickRow::ALL[QuickRow::Romm.index()], QuickRow::Romm);
}

#[test]
fn collections_sits_after_shelf_in_controls() {
    assert_eq!(
        QuickRow::CONTROL_PAGES,
        [
            QuickRow::ControlsShelf,
            QuickRow::ControlsCollections,
            QuickRow::Shortcuts,
            QuickRow::ControlsInGame,
            QuickRow::PadSwap,
        ]
    );
    assert_eq!(QuickRow::ControlsCollections.label(), "Collections");
    assert_eq!(
        QuickRow::ControlsCollections.child(),
        Some(QuickRow::CollPrev)
    );
    assert_eq!(
        QuickRow::CollNext.parent(),
        Some(QuickRow::ControlsCollections)
    );
}

#[test]
fn the_collections_page_lists_previous_and_next() {
    let labels: Vec<&str> = QuickRow::COLLECTION_KEYS
        .iter()
        .map(|r| r.label())
        .collect();
    assert_eq!(labels, ["Previous", "Next"]);
    assert_eq!(QuickRow::CollNext.page(), &QuickRow::COLLECTION_KEYS[..]);
}

#[test]
fn a_taller_canvas_shows_more_rows_at_the_same_height() {
    let short = slot_ui::visible_rows(slot_ui::Canvas { w: 720.0, h: 480.0 });
    let tall = slot_ui::visible_rows(slot_ui::Canvas { w: 720.0, h: 720.0 });
    let ds = slot_ui::visible_rows(slot_ui::Canvas {
        w: 1024.0,
        h: 768.0,
    });
    assert_eq!(short, slot_ui::QUICK_VISIBLE);
    assert!(tall > short && ds > tall, "{short} {tall} {ds}");
}

fn tools_labels() -> Vec<&'static str> {
    let mut labels = vec![
        "Shelf Mode",
        "Recents",
        "Rename & Delete",
        "Fetch Missing Art",
        "Gamebit",
        "RomM",
    ];
    if cfg!(feature = "nds") {
        labels.push("Fetch Box Art");
    }
    labels
}

#[test]
fn every_row_sits_in_all_at_its_own_index() {
    for (i, row) in QuickRow::ALL.iter().enumerate() {
        assert_eq!(
            row.index(),
            i,
            "{row:?} is declared out of step with QuickRow::ALL, so it would draw another row's label"
        );
    }
}

#[test]
fn shelf_life_is_a_page_at_the_foot_of_the_look_page() {
    assert_eq!(QuickRow::GENERAL.last(), Some(&QuickRow::ShelfLife));
    assert!(QuickRow::ShelfLife.opens());
    assert_eq!(QuickRow::ShelfLife.child(), Some(QuickRow::ShrinkWrap));
    assert_eq!(
        QuickRow::SHELF_LIFE.map(QuickRow::label),
        [
            "Shrink Wrap",
            "Dust",
            "Wear",
            "Beaten Stamps",
            "Monthly Summary",
            "Print Last Month",
            "Clean Button Resets",
            "Clean All Carts"
        ]
    );
    for row in QuickRow::SHELF_LIFE {
        assert_eq!(row.parent(), Some(QuickRow::ShelfLife), "{row:?}");
        // Clean All Carts asks before it does anything; the rest are settings.
        assert_eq!(row.opens(), row == QuickRow::CleanAllCarts, "{row:?}");
    }
}

/// Every row on a page says that page is its own, or the menu loses its place on it (a new
/// row left out of `page()` sent Down back to the top level).
#[test]
fn every_row_belongs_to_the_page_that_lists_it() {
    for row in QuickRow::ALL {
        let page = row.page();
        for other in page {
            assert_eq!(
                other.page(),
                page,
                "{other:?} is listed with {row:?} but names another page"
            );
        }
    }
}
