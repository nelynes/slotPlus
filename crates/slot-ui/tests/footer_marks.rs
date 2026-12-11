//! The shelf's marks that sit by the slot or the footer follow the canvas's foot, so a tall
//! canvas (the RG CubeXX's 720x720, the GKD's 800x720, a TV) keeps them by the slot.
use slot_gfx::{Canvas, Draw, TexId};
use slot_ui::{draw_footer_sync, footer_y, trophy_spot, Printed, SyncIndicator, FOOTER_Y};

const CANVASES: [(u32, u32); 3] = [(1440, 960), (720, 720), (1600, 1440)];

#[test]
fn the_trophy_sits_just_above_the_slot_on_every_canvas() {
    let framed = trophy_spot(Canvas::of((1440, 960)), 34, 34).1;
    for panel in CANVASES {
        let canvas = Canvas::of(panel);
        let (_, y) = trophy_spot(canvas, 34, 34);
        assert_eq!(y, framed + canvas.h - 480.0, "{panel:?}");
    }
}

#[test]
fn the_sync_mark_shares_the_footer_on_every_canvas() {
    for panel in CANVASES {
        let canvas = Canvas::of(panel);
        let mut out = Vec::new();
        let icon = SyncIndicator {
            face: TexId::from_raw(1),
            turn: 0.0,
            alpha: 1.0,
            attention: false,
            progress: Some(TexId::from_raw(1)),
        };
        draw_footer_sync(canvas, Printed { face: None, w: 60 }, icon, &mut out);
        let ys: Vec<f32> = out
            .iter()
            .filter_map(|d| match d {
                Draw::Tex { y, .. } | Draw::Turned { y, .. } => Some(*y),
                _ => None,
            })
            .collect();
        assert!(!ys.is_empty());
        let top = footer_y(canvas);
        assert!(top >= FOOTER_Y, "{panel:?}");
        for y in ys {
            assert!(
                y >= top && y < canvas.h,
                "{panel:?}: {y} outside the footer at {top}"
            );
        }
    }
}
