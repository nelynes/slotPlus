//! slotPlus 3.3: PICO-8's picture, at a whole size or filling the height, square either way.

use slot::video_mode::{picture_for, VideoMode};
use slot_gfx::Sizing;
use slot_store::{Platform, Scale, Stretch};

#[test]
fn pico8_is_actual_size_or_filled_and_ignores_scale_and_stretch() {
    for scale in [
        Scale::SpFrame,
        Scale::Integer,
        Scale::Fit,
        Scale::FullScreen,
    ] {
        for stretch in [Stretch::Classic, Stretch::FullScreen] {
            let (actual, crop) = picture_for(Platform::Pico8, VideoMode::Actual, scale, stretch);
            let (filled, same) = picture_for(Platform::Pico8, VideoMode::Stretch, scale, stretch);
            assert_eq!((actual, filled), (Sizing::Integer, Sizing::Fit));
            assert_eq!(crop, same);
            // The 128x128 picture, centred in the 240x160 buffer.
            let [x, y, w, h] = crop;
            assert_eq!(
                (x * 240.0, y * 160.0, w * 240.0, h * 160.0),
                (56.0, 16.0, 128.0, 128.0)
            );
        }
    }
}

#[test]
fn on_the_rg_sp_pico8_is_3x_or_fills_the_height() {
    let at = |sizing| slot_gfx::game_layout((720, 480), (128, 128), sizing).rect;
    assert_eq!(
        at(Sizing::Integer),
        [168.0, 48.0, 384.0, 384.0],
        "3x, centred"
    );
    assert_eq!(
        at(Sizing::Fit),
        [120.0, 0.0, 480.0, 480.0],
        "the whole height, square"
    );
}
