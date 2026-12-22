mod common;

use common::tmp_root;
use slot_store::{
    atomic_write, read_slot_state, sweep_temps, write_slot_state, Appearance, BezelPick, Blending,
    Core, GbPalette, Platform, Recent, Scale, Shader, SlotState, Stretch, WallpaperPick,
    WallpaperTint, Zone, FF_SPEEDS, FF_SPEED_DEFAULT,
};
use tempfile::tempdir;

#[test]
fn atomic_write_leaves_no_partial_file_and_no_temp_behind() {
    let d = tempdir().unwrap();
    let p = d.path().join("x.bin");
    atomic_write(&p, b"first").unwrap();
    atomic_write(&p, &vec![7u8; 4_000_000]).unwrap();
    assert_eq!(std::fs::read(&p).unwrap().len(), 4_000_000);
    let strays: Vec<_> = std::fs::read_dir(d.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name() != "x.bin")
        .collect();
    assert!(strays.is_empty(), "temp files left behind: {strays:?}");
}

#[test]
fn a_temp_left_by_an_interrupted_write_is_swept_and_nothing_else() {
    let d = tempdir().unwrap();
    let deep = d.path().join("States/GBA/mgba/Emerald");
    std::fs::create_dir_all(&deep).unwrap();
    let stray = deep.join(".resume.state.4242.7.tmp");
    let mine = deep.join(format!(".resume.state.{}.0.tmp", std::process::id()));
    let keep = [
        deep.join("resume.state"),
        deep.join(".hidden.tmp"),
        deep.join("notes.4242.7.tmp"),
        d.path().join(".x.y.tmp"),
    ];
    for p in keep.iter().chain([&stray, &mine]) {
        std::fs::write(p, b"bytes").unwrap();
    }
    sweep_temps(d.path());
    assert!(
        !stray.exists(),
        "a temp from an earlier run was left behind"
    );
    assert!(mine.exists(), "swept a temp this run may still be writing");
    for p in &keep {
        assert!(p.exists(), "swept {}", p.display());
    }
}

#[test]
fn a_name_the_card_accepts_is_a_name_that_can_be_written() {
    let d = tempdir().unwrap();
    for len in [8usize, 100, 200, 239, 240, 245, 250, 251] {
        let p = d.path().join(format!("{}.sav", "a".repeat(len)));
        if std::fs::write(&p, b"control").is_err() {
            continue;
        }
        atomic_write(&p, b"save")
            .unwrap_or_else(|e| panic!("{len} character name: {e}, and a plain write took it"));
        assert_eq!(std::fs::read(&p).unwrap(), b"save");
    }
}

#[test]
fn a_long_multibyte_name_is_written_rather_than_panicking() {
    let d = tempdir().unwrap();
    for pad in 0..3 {
        let p = d
            .path()
            .join(format!("{}{}.sav", "x".repeat(pad), "ポ".repeat(82)));
        if std::fs::write(&p, b"control").is_err() {
            continue;
        }
        atomic_write(&p, b"save")
            .unwrap_or_else(|e| panic!("a Japanese cart name, pad {pad}: {e}"));
        assert_eq!(std::fs::read(&p).unwrap(), b"save");
    }
}

#[test]
fn corrupt_slot_state_reads_as_default_rather_than_panicking() {
    let d = tmp_root();
    std::fs::write(d.path().join("Config/slot.state"), b"\x00\xff not json").unwrap();
    assert_eq!(read_slot_state(d.path()), SlotState::default());
}

#[test]
fn slot_state_round_trips_including_a_stem_with_an_equals_sign() {
    let d = tmp_root();
    let s = SlotState {
        cart: Some("Cheats = On".into()),
        brightness: 0,
        dim: 2,
        blue_light: 9,
        volume: 71,
        muted: true,
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()), s);
}

#[test]
fn a_slot_state_missing_a_key_reads_as_default_not_half_populated() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\n",
    )
    .unwrap();
    assert_eq!(read_slot_state(d.path()), SlotState::default());
}

#[test]
fn an_out_of_range_level_reads_as_default() {
    let d = tmp_root();
    for body in [
        "cart=\nbrightness=10\nblue_light=1\nvolume=50\n",
        "cart=\nbrightness=3\nblue_light=10\nvolume=50\n",
        "cart=\nbrightness=3\nblue_light=1\nvolume=101\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), body).unwrap();
        assert_eq!(
            read_slot_state(d.path()),
            SlotState::default(),
            "accepted {body:?}"
        );
    }
}

#[test]
fn a_first_boot_is_neither_dark_nor_silent() {
    let d = tmp_root();
    let s = read_slot_state(d.path());
    assert!(s.cart.is_none());
    assert!(s.brightness > 0, "boots with the backlight off");
    assert!(s.volume > 0, "boots muted");
}

#[test]
fn slot_state_round_trips_a_zone_west_of_utc() {
    let d = tmp_root();
    let s = SlotState {
        cart: None,
        brightness: 5,
        blue_light: 0,
        volume: 60,
        muted: false,
        clock_set: true,
        zone: Zone::parse("America/St_Johns").unwrap(),
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()).zone, s.zone);
}

#[test]
fn a_line_the_reader_does_not_know_is_skipped() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nfrom_a_later_build=7\nblue_light=1\nvolume=40\nmuted=1\n\
         no equals sign at all\nclock_set=1\nutc_offset_min=-300\n",
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        s.cart.as_deref(),
        Some("Emerald"),
        "the file was thrown away"
    );
    assert_eq!(
        (
            s.brightness,
            s.blue_light,
            s.volume,
            s.muted,
            s.clock_set,
            s.zone.offset_min(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64
            )
        ),
        (3, 1, 40, true, true, -300)
    );
}

#[test]
fn a_first_boot_rumbles_and_fast_forwards_silently_at_the_default() {
    let s = SlotState::default();
    assert!(s.rumble, "boots with the motor off");
    assert_eq!(s.ff_speed, FF_SPEED_DEFAULT);
    assert!(!s.ff_sound, "boots with fast forward audible");
    assert!(
        !s.colour_correction_gba,
        "boots with the GBA picture tinted"
    );
    assert!(
        !s.colour_correction_gb,
        "boots with the Game Boy picture tinted"
    );
    assert_eq!(s.shader_gba, Shader::Lcd3x);
    assert_eq!(s.shader_gb, Shader::Transparent);
}

#[test]
fn a_card_from_before_the_settings_keeps_all_its_values() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=1\nclock_set=1\nutc_offset_min=-300\n",
    )
    .unwrap();
    assert_eq!(
        read_slot_state(d.path()),
        SlotState {
            cart: Some("Emerald".into()),
            cart_platform: None,
            brightness: 3,
            dim: 0,
            blue_light: 1,
            saturation: 0,
            contrast: 0,
            volume: 40,
            volume_hp: 40,
            muted: true,
            muted_hp: true,
            clock_set: true,
            zone: Zone::for_offset(
                -300,
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64
            ),
            clock_24h: true,
            rumble: true,
            ff_speed: FF_SPEED_DEFAULT,
            ff_sound: false,
            colour_correction_gba: false,
            colour_correction_gb: false,
            colour_correction_gbc: false,
            shader_gba: Shader::Lcd3x,
            shader_gb: Shader::Transparent,
            shader_gbc: Shader::Transparent,
            shader_ws: Shader::Lcd3x,
            shader_lynx: Shader::Lcd3x,
            shader_gg: Shader::Lcd3x,
            shader_ngp: Shader::Lcd3x,
            shader_tg16: Shader::Shimmerless,
            shader_nds: Shader::Lcd3x,
            shader_pm: Shader::Lcd3x,
            pm_full_screen: false,
            resume_insert: true,
            resume_power_on: true,
            rewind: true,
            gb_palettes: false,
            gb_palette: GbPalette::DEFAULT,
            appearance: Appearance::Dark,
            wallpaper: WallpaperPick::Default,
            wallpaper_tint: WallpaperTint::Off,
            show_recents: false,
            show_titles: false,
            bespoke_slot: false,
            left_stick_dpad: true,
            lid_off_min: None,
            wifi_off: false,
            nickname: String::new(),
            network_time: false,
            bezel_gba: BezelPick::Ags102,
            bezel_gb: BezelPick::Ags102,
            bezel_gbc: BezelPick::Ags102,
            bezel_ws: BezelPick::None,
            bezel_lynx: BezelPick::None,
            bezel_gg: BezelPick::None,
            bezel_ngp: BezelPick::None,
            bezel_tg16: BezelPick::None,
            bezel_nds: BezelPick::Bundled("DS Lite".into()),
            bezel_pm: BezelPick::None,
            scale_gba: Scale::Fit,
            scale_gb: Scale::SpFrame,
            scale_gbc: Scale::SpFrame,
            stretch_gb: Stretch::Classic,
            stretch_gbc: Stretch::Classic,
            blending_gba: Blending::Off,
            blending_gb: Blending::Off,
            blending_gbc: Blending::Off,
            gb_core: Core::Mgba,
            recents: Vec::new(),
            favorites: Vec::new(),
            shelf: None,
            shelf_cart: None,
            ..SlotState::default()
        }
    );
}

#[test]
fn the_quick_menu_settings_round_trip_as_their_own_lines() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        rumble: false,
        ff_speed: 8,
        ff_sound: true,
        colour_correction_gba: true,
        colour_correction_gb: false,
        shader_gba: Shader::Dot,
        shader_gb: Shader::Off,
        resume_insert: false,
        resume_power_on: true,
        rewind: false,
        gb_palettes: true,
        gb_palette: GbPalette::parse("GBC Dark Green →A").unwrap(),
        wallpaper_tint: WallpaperTint::Medium,
        colour_correction_gbc: true,
        shader_gbc: Shader::Transparent,
        shader_ws: Shader::Lcd3x,
        shader_lynx: Shader::Dot,
        shader_gg: Shader::Lcd3x,
        bezel_ws: BezelPick::File("Swan.png".into()),
        bezel_lynx: BezelPick::None,
        bezel_gg: BezelPick::File("Gear.png".into()),
        shader_ngp: Shader::Grid,
        bezel_ngp: BezelPick::File("Pocket.png".into()),
        shader_tg16: Shader::Dot,
        shader_nds: Shader::Dot,
        bezel_tg16: BezelPick::Bundled("PCE".into()),
        bezel_nds: BezelPick::Bundled("PCE".into()),
        saturation: 4,
        contrast: 7,
        bezel_gba: BezelPick::None,
        bezel_gb: BezelPick::Default,
        bezel_gbc: BezelPick::File("Pocket.png".into()),
        blending_gba: Blending::Ghosting,
        blending_gb: Blending::Mix,
        shelf: Some("gba".into()),
        shelf_cart: Some(Recent {
            platform: Platform::Gba,
            stem: "Drill Dozer".into(),
        }),
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()), s);
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    for line in [
        "rumble=0",
        "ff_speed=2",
        "ff_sound=1",
        "colour_correction_gba=1",
        "colour_correction_gb=0",
        "shader_gba=dot",
        "shader_gb=off",
        "resume_insert=0",
        "resume_power_on=1",
        "rewind=0",
        "gb_palettes=1",
        "gb_palette=GBC Dark Green →A",
        "appearance=dark",
        "wallpaper_tint=medium",
        "bezel_gba=none",
        "bezel_gb=default",
        "bezel_gbc=Pocket.png",
        "colour_correction_gbc=1",
        "shader_gbc=transparent",
        "shader_ws=lcd3x",
        "shader_lynx=dot",
        "bezel_ws=Swan.png",
        "bezel_lynx=none",
        "shader_gg=lcd3x",
        "bezel_gg=Gear.png",
        "shader_ngp=grid",
        "bezel_ngp=Pocket.png",
        "shader_tg16=dot",
        "bezel_tg16=bundled:PCE",
        "saturation=4",
        "contrast=7",
        "blending_gba=ghosting",
        "blending_gb=mix",
        "blending_gbc=off",
        "shelf=gba",
        "shelf_cart=gba/Drill Dozer",
    ] {
        assert!(text.lines().any(|l| l == line), "no {line} in {text:?}");
    }
}

#[test]
fn a_card_that_still_carries_run_ahead_keeps_the_rest_of_its_values() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        rewind: false,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    let path = d.path().join("Config/slot.state");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replace("rewind=0\n", "rewind=0\nrunahead=1\n")).unwrap();
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("runahead=1"));
    assert_eq!(read_slot_state(d.path()), s);
}

#[test]
fn every_speed_the_row_offers_round_trips_as_its_own_number() {
    assert_eq!(FF_SPEEDS, [0, 6, 8, 12, 16, 24]);
    for (speed, written) in FF_SPEEDS.into_iter().zip(["0", "1.5", "2", "3", "4", "6"]) {
        let d = tmp_root();
        let s = SlotState {
            clock_set: true,
            ff_speed: speed,
            ..SlotState::default()
        };
        write_slot_state(d.path(), &s).unwrap();
        assert_eq!(read_slot_state(d.path()), s, "{written}x did not come back");
        let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
        let want = format!("ff_speed={written}");
        assert!(text.lines().any(|l| l == want), "no {want} in {text:?}");
    }
}

#[test]
fn an_older_build_reads_the_new_speed_as_its_own_default() {
    assert!(
        "1.5".parse::<u8>().is_err(),
        "1.5x parses as a whole number, so an older build would read it as a speed"
    );
    assert_eq!(SlotState::default().ff_speed, FF_SPEED_DEFAULT);
    assert!(
        FF_SPEEDS.contains(&FF_SPEED_DEFAULT),
        "the default is not one of the speeds the row offers"
    );
}

#[test]
fn a_saturation_or_contrast_the_rows_do_not_offer_reads_as_off_and_keeps_the_rest() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for bad in [
        "saturation=10\ncontrast=10\n",
        "saturation=-1\ncontrast=-1\n",
        "saturation=on\ncontrast=on\n",
        "saturation=\ncontrast=\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{bad}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!((s.saturation, s.contrast), (0, 0), "accepted {bad:?}");
        assert_eq!(
            (s.cart.as_deref(), s.brightness, s.volume),
            (Some("Emerald"), 3, 40),
            "{bad:?} took the rest of the card with it"
        );
    }
}

#[test]
fn an_out_of_range_setting_falls_back_to_its_default() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for bad in [
        "rumble=2\nff_speed=5\nff_sound=9\n",
        "rumble=\nff_speed=1\nff_sound=on\n",
        "rumble=-1\nff_speed=7\nff_sound=-1\n",
        "ff_speed=x\n",
        "colour_correction=2\n",
        "colour_correction=\n",
        "colour_correction=Auto\n",
        "colour_correction_gba=2\n",
        "colour_correction_gb=on\n",
        "ff_speed=5\n",
        "ff_speed=7\n",
        "ff_speed=8\n",
        "ff_speed=255\n",
        "ff_speed=1.25\n",
        "ff_speed=1.75\n",
        "ff_speed=2.0\n",
        "ff_speed=24\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{bad}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(
            (
                s.rumble,
                s.ff_speed,
                s.ff_sound,
                s.colour_correction_gba,
                s.colour_correction_gb
            ),
            (true, FF_SPEED_DEFAULT, false, false, false),
            "accepted {bad:?}"
        );
        assert_eq!(
            (s.cart.as_deref(), s.brightness, s.volume, s.clock_set),
            (Some("Emerald"), 3, 40, true),
            "{bad:?} took the rest of the card with it"
        );
    }
}

#[test]
fn every_platform_round_trips_as_its_own_line() {
    for platform in Platform::ALL {
        let d = tmp_root();
        let s = SlotState {
            cart: Some("Tetris".into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..SlotState::default()
        };
        write_slot_state(d.path(), &s).unwrap();
        assert_eq!(
            read_slot_state(d.path()),
            s,
            "{platform:?} did not come back"
        );
        let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
        let want = format!("cart_platform={}", platform.key());
        assert!(text.lines().any(|l| l == want), "no {want} in {text:?}");
    }
}

#[test]
fn an_empty_slot_writes_an_empty_platform() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(
        text.lines().any(|l| l == "cart_platform="),
        "no empty cart_platform line in {text:?}"
    );
    assert_eq!(read_slot_state(d.path()).cart_platform, None);
}

fn ds_build() -> Option<Platform> {
    #[cfg(feature = "nds")]
    {
        Some(Platform::Nds)
    }
    #[cfg(not(feature = "nds"))]
    {
        None
    }
}

#[test]
fn an_unreadable_platform_reads_as_a_card_that_never_said() {
    let d = tmp_root();
    let known = "cart=Tetris\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (line, want) in [
        ("cart_platform=\n", None),
        ("cart_platform=saturn\n", None),
        ("cart_platform=gameboy\n", None),
        ("cart_platform=0\n", None),
        ("cart_platform=psp\n", None),
        ("cart_platform=GBA\n", Some(Platform::Gba)),
        ("cart_platform=Gbc\n", Some(Platform::Gbc)),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{line}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(s.cart_platform, want, "read {line:?} wrong");
        assert_eq!(
            (s.cart.as_deref(), s.brightness, s.volume, s.clock_set),
            (Some("Tetris"), 3, 40, true),
            "{line:?} took the rest of the card with it"
        );
    }
}

#[test]
fn an_offset_outside_the_range_of_real_zones_reads_as_default() {
    let d = tmp_root();
    for body in [
        "cart=\nbrightness=5\nblue_light=0\nvolume=60\nmuted=0\nclock_set=1\nutc_offset_min=900\n",
        "cart=\nbrightness=5\nblue_light=0\nvolume=60\nmuted=0\nclock_set=1\nutc_offset_min=-780\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), body).unwrap();
        assert_eq!(read_slot_state(d.path()), SlotState::default(), "{body}");
    }
}

#[test]
fn a_missing_or_unknown_palette_falls_back_to_dmg_green() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for bad in [
        "",
        "gb_palette=\n",
        "gb_palette=Purple\n",
        "gb_palettes=2\ngb_palette=dmg green\n",
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{bad}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(
            s.cart.as_deref(),
            Some("Emerald"),
            "{bad:?} lost the other settings"
        );
        assert!(!s.gb_palettes, "{bad:?} turned palettes on");
        assert_eq!(s.gb_palette, GbPalette::DEFAULT, "{bad:?}");
    }
}

#[test]
fn a_card_with_one_colour_correction_setting_starts_both_systems_from_it() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (old, want) in [
        ("colour_correction=1\n", true),
        ("colour_correction=0\n", false),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), format!("{known}{old}")).unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(
            (s.colour_correction_gba, s.colour_correction_gb),
            (want, want),
            "{old:?}"
        );
    }
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction=1\ncolour_correction_gb=0\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        (s.colour_correction_gba, s.colour_correction_gb),
        (true, false),
        "the old line overrode a system's own setting"
    );
}

#[test]
fn a_wallpaper_tint_it_does_not_know_reads_as_off() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    for (line, want) in [
        ("wallpaper_tint=high", WallpaperTint::High),
        ("wallpaper_tint=blinding", WallpaperTint::Off),
    ] {
        std::fs::write(
            d.path().join("Config/slot.state"),
            format!("{known}wallpaper=a.png\n{line}\n"),
        )
        .unwrap();
        let s = read_slot_state(d.path());
        assert_eq!(s.wallpaper, WallpaperPick::File("a.png".into()), "{line}");
        assert_eq!(s.wallpaper_tint, want, "{line}");
    }
}

#[test]
fn a_card_from_before_the_gbc_split_starts_gbc_from_the_gb_c_settings() {
    let d = tmp_root();
    let known = "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=0\nclock_set=1\nutc_offset_min=0\n";
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction_gb=1\nshader_gb=grid\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!((s.colour_correction_gb, s.shader_gb), (true, Shader::Grid));
    assert_eq!(
        (s.colour_correction_gbc, s.shader_gbc),
        (true, Shader::Grid)
    );
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction=1\n"),
    )
    .unwrap();
    assert!(read_slot_state(d.path()).colour_correction_gbc);
    std::fs::write(
        d.path().join("Config/slot.state"),
        format!("{known}colour_correction_gb=1\nshader_gb=grid\ncolour_correction_gbc=0\nshader_gbc=off\n"),
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        (s.colour_correction_gbc, s.shader_gbc),
        (false, Shader::Off),
        "the GB settings overrode GBC's own"
    );
}

#[test]
fn a_card_from_before_wonderswan_and_lynx_shaders_keeps_the_ones_they_used() {
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=1\nclock_set=1\nutc_offset_min=-300\nshader_gba=dot\nshader_gb=grid\n",
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(
        s.shader_ws,
        Shader::Grid,
        "the WonderSwan used the GB shader"
    );
    assert_eq!(s.shader_lynx, Shader::Dot, "the Lynx used the GBA shader");
    assert_eq!(
        s.shader_gg,
        Shader::Grid,
        "the Game Gear used the GB shader"
    );
}

#[test]
fn transparent_is_on_both_game_boy_lists_and_no_other() {
    assert!(Shader::GB.contains(&Shader::Transparent));
    assert!(!Shader::WS.contains(&Shader::Transparent));
    assert!(!Shader::GG.contains(&Shader::Transparent));
    assert!(!Shader::NGP.contains(&Shader::Transparent));
    assert!(!Shader::GBA.contains(&Shader::Transparent));
    assert!(!Shader::LYNX.contains(&Shader::Transparent));
    assert_eq!(Shader::parse("transparent"), Some(Shader::Transparent));

    // GB and GBC each keep Transparent, and a WonderSwan falling back to a
    // Transparent Game Boy shader gets its default instead.
    let d = tmp_root();
    std::fs::write(
        d.path().join("Config/slot.state"),
        "cart=Emerald\nbrightness=3\nblue_light=1\nvolume=40\nmuted=1\nclock_set=1\nutc_offset_min=-300\nshader_gb=transparent\nshader_gbc=transparent\n",
    )
    .unwrap();
    let s = read_slot_state(d.path());
    assert_eq!(s.shader_gb, Shader::Transparent);
    assert_eq!(s.shader_gbc, Shader::Transparent);
    assert_eq!(s.shader_ws, SlotState::default().shader_ws);
    assert_eq!(s.shader_gg, SlotState::default().shader_gg);
    assert_eq!(s.shader_ngp, SlotState::default().shader_ngp);
    assert_eq!(s.shader_tg16, SlotState::default().shader_tg16);
}

#[test]
fn a_bundled_bezel_keeps_its_name_apart_from_a_file_of_the_same_name() {
    for pick in [
        BezelPick::Bundled("TG16".into()),
        BezelPick::Bundled("PCE Wide".into()),
        BezelPick::File("TG16.png".into()),
        BezelPick::File("TG16".into()),
    ] {
        assert_eq!(BezelPick::parse(&pick.key()), pick, "{pick:?}");
    }
    assert_eq!(BezelPick::Bundled("PCE".into()).label(), "PCE");
    assert_eq!(BezelPick::File("PCE.png".into()).label(), "PCE");
}

#[test]
fn lid_power_off_minutes_round_trip_and_drop_a_value_the_menu_does_not_offer() {
    let d = tmp_root();
    for min in [1, 3, 5, 10, 15, 30] {
        let s = SlotState {
            lid_off_min: Some(min),
            ..Default::default()
        };
        write_slot_state(d.path(), &s).unwrap();
        assert_eq!(read_slot_state(d.path()).lid_off_min, Some(min));
    }
    let path = d.path().join("Config").join("slot.state");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("lid_off_min=30", "lid_off_min=7");
    std::fs::write(&path, text).unwrap();
    assert_eq!(read_slot_state(d.path()).lid_off_min, None);
}

#[test]
fn scale_and_stretch_round_trip_and_fall_back() {
    let d = tmp_root();
    let s = SlotState {
        scale_gba: Scale::FullScreen,
        scale_gb: Scale::Integer,
        scale_gbc: Scale::Fit,
        stretch_gb: Stretch::FullScreen,
        stretch_gbc: Stretch::Classic,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()), s);
    let path = d.path().join("Config/slot.state");
    let text = std::fs::read_to_string(&path).unwrap();
    for line in [
        "scale_gba=full-screen",
        "scale_gb=integer",
        "scale_gbc=fit",
        "stretch_gb=full-screen",
        "stretch_gbc=classic",
    ] {
        assert!(text.lines().any(|l| l == line), "{line} missing");
    }
    let broken = text
        .replace("scale_gb=integer", "scale_gb=huge")
        .replace("stretch_gb=full-screen", "stretch_gb=");
    std::fs::write(&path, broken).unwrap();
    let back = read_slot_state(d.path());
    assert_eq!(
        (back.scale_gb, back.stretch_gb, back.scale_gba),
        (Scale::SpFrame, Stretch::Classic, Scale::FullScreen)
    );
    assert_eq!(Scale::SpFrame.name(), "sp-frame");
    assert_eq!(Scale::parse("sp-frame"), Some(Scale::SpFrame));
    assert_eq!(Scale::parse("default"), None);
}

#[test]
fn a_frame_blending_the_rows_do_not_offer_reads_as_off() {
    let d = tmp_root();
    let s = SlotState {
        clock_set: true,
        blending_gba: Blending::Mix,
        blending_gb: Blending::Mix,
        blending_gbc: Blending::Ghosting,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &s).unwrap();
    let path = d.path().join("Config/slot.state");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace("blending_gba=mix", "blending_gba=lcd_ghosting_fast")
            .replace("blending_gb=mix", "blending_gb=9"),
    )
    .unwrap();
    let read = read_slot_state(d.path());
    assert_eq!(read.blending_gba, Blending::Off);
    assert_eq!(read.blending_gb, Blending::Off);
    assert_eq!(
        read.blending_gbc,
        Blending::Ghosting,
        "a good line was thrown away with the bad ones"
    );
    assert!(
        read.clock_set,
        "the rest of the card was thrown away with it"
    );
}

#[test]
fn only_a_card_that_turned_turbo_off_reads_as_turbo_off() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    assert!(!slot_store::legacy_turbo_off(d.path()));
    for (text, off) in [
        ("rewind=1\nturbo=0\n", true),
        ("turbo=1\n", false),
        ("rewind=0\n", false),
        ("turbo=nope\n", false),
    ] {
        std::fs::write(d.path().join("Config/slot.state"), text).unwrap();
        assert_eq!(slot_store::legacy_turbo_off(d.path()), off, "{text:?}");
    }
    write_slot_state(d.path(), &read_slot_state(d.path())).unwrap();
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(
        !text.contains("turbo="),
        "slot.state still writes the turbo switch"
    );
}

#[test]
fn the_n64_overclock_reads_back_and_a_strange_one_reads_as_off() {
    use slot_store::N64Overclock;
    let d = tmp_root();
    let mut s = read_slot_state(d.path());
    assert_eq!(s.overclock_n64, N64Overclock::Off);
    s.overclock_n64 = N64Overclock::X1_5;
    write_slot_state(d.path(), &s).unwrap();
    assert_eq!(read_slot_state(d.path()).overclock_n64, N64Overclock::X1_5);
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    std::fs::write(
        d.path().join("Config/slot.state"),
        text.replace("overclock_n64=1.5", "overclock_n64=9"),
    )
    .unwrap();
    assert_eq!(read_slot_state(d.path()).overclock_n64, N64Overclock::Off);
}

/// slotPlus (GKD): a system's own Play settings read back; a system without reads the card's.
#[test]
fn a_systems_own_play_settings_read_back_and_others_keep_the_cards() {
    use slot_store::PlayPrefs;
    let d = tmp_root();
    let mut s = read_slot_state(d.path());
    s.ff_speed = 16;
    s.rewind = true;
    let n64 = PlayPrefs {
        ff_speed: 6,
        ff_sound: true,
        rewind: false,
        rumble: true,
        left_stick_dpad: false,
        resume_insert: true,
        resume_power_on: false,
    };
    s.set_play(Platform::N64, n64);
    write_slot_state(d.path(), &s).unwrap();
    let back = read_slot_state(d.path());
    assert_eq!(back.play_for(Platform::N64), n64);
    assert_eq!(back.play_for(Platform::Gba).ff_speed, 16);
    assert!(back.play_for(Platform::Gba).rewind);
    // A line it can't read is the card's.
    let text = std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();
    assert!(text.contains("play_n64=1.5,1,0,1,0,1,0"), "{text}");
    std::fs::write(
        d.path().join("Config/slot.state"),
        text.replace("play_n64=1.5,1,0,1,0,1,0", "play_n64=fast"),
    )
    .unwrap();
    assert_eq!(
        read_slot_state(d.path()).play_for(Platform::N64).ff_speed,
        16
    );
}
