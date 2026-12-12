use crate::bezel::{framed, screen_rect};
use crate::surface::{OUT_H, OUT_W};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sizing {
    Band,
    Integer,
    Fit,
    Panel,
    /// One whole size larger than Integer, centred and cropped by the screen's edges. Only
    /// a canvas of its own (the GKD) offers it; elsewhere it draws as Integer.
    IntegerPlus,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GameLayout {
    pub panel: bool,
    pub rect: [f32; 4],
}

impl GameLayout {
    pub const BAND: GameLayout = GameLayout {
        panel: false,
        rect: [0.0, 0.0, OUT_W as f32, OUT_H as f32],
    };
}

const GBA: (u32, u32) = (240, 160);
const GB: (u32, u32) = (160, 144);

type Row = [[f32; 4]; 4];
type Entry = ((u32, u32), (u32, u32), Row);

const TABLE: [Entry; 4] = [
    ((720, 720), GBA, [[0.0, 120.0, 720.0, 480.0]; 4]),
    ((1024, 768), GBA, [[32.0, 64.0, 960.0, 640.0]; 4]),
    (
        (720, 720),
        GB,
        [
            [0.0, 120.0, 720.0, 480.0],
            [40.0, 72.0, 640.0, 576.0],
            [0.0, 36.0, 720.0, 648.0],
            [0.0, 0.0, 720.0, 720.0],
        ],
    ),
    (
        (1024, 768),
        GB,
        [
            [32.0, 64.0, 960.0, 640.0],
            [112.0, 24.0, 800.0, 720.0],
            [85.0, 0.0, 853.0, 768.0],
            [0.0, 0.0, 1024.0, 768.0],
        ],
    ),
];

pub fn table_placement(
    canvas: (u32, u32),
    picture: (u32, u32),
    sizing: Sizing,
) -> Option<[f32; 4]> {
    let column = match sizing {
        Sizing::Band => 0,
        Sizing::Integer | Sizing::IntegerPlus => 1,
        Sizing::Fit => 2,
        Sizing::Panel => 3,
    };
    TABLE
        .iter()
        .find(|(c, p, _)| *c == canvas && *p == picture)
        .map(|(_, _, row)| row[column])
}

/// `step` is the panel's pixels per canvas pixel: whole scales are counted in panel pixels,
/// so the GKD's 2x canvas still gives a Mega Drive picture 5x and a DS pair 3x, not 4x and 2x.
fn own_canvas(
    canvas: crate::layout::Canvas,
    step: u32,
    picture: (u32, u32),
    sizing: Sizing,
    shape: Option<(u32, u32)>,
) -> GameLayout {
    let (cw, ch) = (canvas.w, canvas.h);
    let step = step.max(1) as f32;
    let (pw, ph) = (picture.0.max(1) as f32, picture.1.max(1) as f32);
    // A picture shown in a shape of its own (a TV's 4:3): whole sizes count its lines, and
    // its width follows from the shape.
    let shaped = shape.map(|(sw, sh)| sw.max(1) as f32 / sh.max(1) as f32);
    let (w, h) = match (sizing, shaped) {
        (Sizing::Panel, _) | (_, None) => (0.0, 0.0),
        (Sizing::Band | Sizing::Integer | Sizing::IntegerPlus, Some(wide)) => {
            let whole = (ch * step / ph)
                .min(cw * step / (ph * wide))
                .floor()
                .max(1.0);
            let k = whole + f32::from(u8::from(sizing == Sizing::IntegerPlus));
            ((ph * k * wide).round() / step, ph * k / step)
        }
        (Sizing::Fit, Some(wide)) => {
            let s = (cw * step / (ph * wide)).min(ch * step / ph);
            ((ph * wide * s).round() / step, (ph * s).round() / step)
        }
    };
    let (w, h) = match sizing {
        _ if w > 0.0 => (w, h),
        Sizing::Panel => (cw, ch),
        Sizing::Band | Sizing::Integer => {
            let k = (cw * step / pw).min(ch * step / ph).floor().max(1.0) / step;
            (pw * k, ph * k)
        }
        Sizing::IntegerPlus => {
            let k = ((cw * step / pw).min(ch * step / ph).floor().max(1.0) + 1.0) / step;
            (pw * k, ph * k)
        }
        Sizing::Fit => {
            let s = (cw * step / pw).min(ch * step / ph);
            ((pw * s).round() / step, (ph * s).round() / step)
        }
    };
    let (x, y) = (
        ((cw - w) / 2.0 * step).floor() / step,
        ((ch - h) / 2.0 * step).floor() / step,
    );
    let (sx, sy) = (OUT_W as f32 / cw, OUT_H as f32 / ch);
    GameLayout {
        panel: false,
        rect: [x * sx, y * sy, w * sx, h * sy],
    }
}

pub fn game_layout(window: (u32, u32), picture: (u32, u32), sizing: Sizing) -> GameLayout {
    game_layout_shaped(window, picture, sizing, None)
}

/// `game_layout` for a picture shown in a shape other than its pixels' (`shape`, as 4:3). The
/// shape counts only on a canvas of the picture's own (the GKD); elsewhere it is passed over.
pub fn game_layout_shaped(
    window: (u32, u32),
    picture: (u32, u32),
    sizing: Sizing,
    shape: Option<(u32, u32)>,
) -> GameLayout {
    let size = match crate::layout::fills(window) {
        true => crate::layout::panel_pixels(window),
        false => (OUT_W, OUT_H),
    };
    let canvas = crate::layout::Canvas {
        w: size.0 as f32,
        h: size.1 as f32,
    };
    if let (None, Some([x, y, w, h])) = (shape, table_placement(size, picture, sizing)) {
        let (sx, sy) = (OUT_W as f32 / canvas.w, OUT_H as f32 / canvas.h);
        return GameLayout {
            panel: false,
            rect: [x * sx, y * sy, w * sx, h * sy],
        };
    }
    let framed = framed(window);
    if !framed && size != (OUT_W, OUT_H) {
        return own_canvas(
            canvas,
            crate::layout::canvas_scale(window),
            picture,
            sizing,
            shape,
        );
    }
    let panel = match framed {
        true => size,
        false => (OUT_W, OUT_H),
    };
    let band = match framed {
        true => (panel.0, screen_rect(panel).3 as u32),
        false => panel,
    };
    let (pw, ph) = (picture.0.max(1), picture.1.max(1));
    let size = match sizing {
        Sizing::Band => return GameLayout::BAND,
        Sizing::Panel => {
            return GameLayout {
                panel: framed,
                ..GameLayout::BAND
            }
        }
        Sizing::Integer | Sizing::IntegerPlus => {
            let k = (panel.0 / pw).min(panel.1 / ph).max(1);
            (pw * k, ph * k)
        }
        Sizing::Fit => {
            let s = (panel.0 as f32 / pw as f32).min(panel.1 as f32 / ph as f32);
            (
                (pw as f32 * s).round() as u32,
                (ph as f32 * s).round() as u32,
            )
        }
    };
    let area = match size.0 <= band.0 && size.1 <= band.1 {
        true => band,
        false => panel,
    };
    let x = area.0.saturating_sub(size.0) / 2;
    let y = area.1.saturating_sub(size.1) / 2;
    let (sx, sy) = (OUT_W as f32 / area.0 as f32, OUT_H as f32 / area.1 as f32);
    GameLayout {
        panel: framed && area != band,
        rect: [
            x as f32 * sx,
            y as f32 * sy,
            size.0 as f32 * sx,
            size.1 as f32 * sy,
        ],
    }
}
