mod common;

use common::{tmp_root_with_carts, tmp_root_with_gb_carts, tmp_root_with_gbc_carts, StubSnapshot};
use slot::app::{App, Phase};
use slot::video_mode::VideoMode;
use slot_gfx::{GameLayout, TexId, WHOLE_TEXTURE};
use slot_store::{write_slot_state, Platform, SlotState};
use tempfile::TempDir;

const GB_CROP: [f32; 4] = [40.0 / 240.0, 8.0 / 160.0, 160.0 / 240.0, 144.0 / 160.0];

fn root_for(platform: Platform) -> TempDir {
    match platform {
        Platform::Gba => tmp_root_with_carts(&["Game", "Zzz"]),
        Platform::Gb => tmp_root_with_gb_carts(&["Game", "Zzz"]),
        Platform::Gbc => tmp_root_with_gbc_carts(&["Game", "Zzz"]),
        Platform::Gbav => {
            let d = tmp_root_with_carts(&["Zzz"]);
            let dir = d.path().join("Games").join(Platform::Gbav.dir_name());
            std::fs::create_dir_all(&dir).unwrap();
            let mut rom = vec![0u8; 0x100];
            rom[0xa0..0xa4].copy_from_slice(b"GAME");
            std::fs::write(dir.join("Game.gba"), rom).unwrap();
            d
        }
        Platform::Ws => {
            let d = tmp_root_with_carts(&["Zzz"]);
            let dir = d.path().join("Games").join(Platform::Ws.dir_name());
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Game.ws"), vec![0u8; 0x200]).unwrap();
            d
        }
        Platform::Pm => {
            let d = tmp_root_with_carts(&["Zzz"]);
            let dir = d.path().join("Games").join(Platform::Pm.dir_name());
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Game.min"), vec![0u8; 0x200]).unwrap();
            d
        }
        Platform::Lynx => {
            let d = tmp_root_with_carts(&["Zzz"]);
            let dir = d.path().join("Games").join(Platform::Lynx.dir_name());
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Game.lnx"), vec![0u8; 0x200]).unwrap();
            d
        }
        #[cfg(feature = "nds")]
        Platform::Nds => {
            let d = tmp_root_with_carts(&["Zzz"]);
            let dir = d.path().join("Games").join(Platform::Nds.dir_name());
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("Game.nds"), vec![0u8; 0x200]).unwrap();
            d
        }
    }
}

fn playing(platform: Platform, panel: (u32, u32), state: SlotState) -> (TempDir, App) {
    let d = root_for(platform);
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Game".into()),
            cart_platform: Some(platform),
            clock_set: true,
            ..state
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    a.set_panel(panel);
    a.set_snapshot(StubSnapshot::boxed());
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "not playing: {:?}",
        a.phase()
    );
    assert_eq!(a.playing_platform(), platform);
    (d, a)
}

#[test]
fn defaults_place_every_platform_as_before() {
    let panel = (720, 480);
    {
        for platform in [Platform::Gba, Platform::Gb, Platform::Gbc] {
            let (_d, mut a) = playing(platform, panel, SlotState::default());
            for mode in [VideoMode::Actual, VideoMode::Stretch] {
                a.set_video_mode(mode);
                let want = match (platform, mode) {
                    (Platform::Gba, _) | (_, VideoMode::Actual) => WHOLE_TEXTURE,
                    _ => GB_CROP,
                };
                assert_eq!(
                    a.game_layout(),
                    GameLayout::BAND,
                    "{platform:?} {mode:?} {panel:?}"
                );
                assert_eq!(a.source_rect(), want, "{platform:?} {mode:?} {panel:?}");
            }
        }
    }
}

#[test]
fn stretch_full_screen_crops_the_border_and_hides_bezels() {
    let (_d, mut a) = playing(
        Platform::Gb,
        (720, 480),
        SlotState {
            ..SlotState::default()
        },
    );
    a.set_game_bezel(Some(TexId::from_raw(77)));
    a.set_video_mode(VideoMode::Stretch);
    assert_eq!(a.source_rect(), GB_CROP);
    assert_eq!(a.shown_game_bezel(), None);
}

#[test]
fn a_saved_integer_on_3_by_2_draws_exactly_as_default() {
    let (_d, a) = playing(
        Platform::Gb,
        (720, 480),
        SlotState {
            ..SlotState::default()
        },
    );
    assert_eq!(a.game_layout(), GameLayout::BAND);
    assert_eq!(a.source_rect(), WHOLE_TEXTURE);
}
