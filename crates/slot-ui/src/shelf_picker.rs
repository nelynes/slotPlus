//! slotPlus 3.3: the shelf picker (#49, Ultra): SELECT + L1 or R1 on the shelf lists every
//! shelf with games, laid out as a Settings page is (names on the left, how many games on the
//! right, the pointer at the chosen one), over the shelf darkened, and A goes straight there.

use crate::draw::{Canvas, Draw, TexId};
use crate::power_menu::MENU_PAD;
use crate::quick_menu::{
    legend_y, visible_rows, DIM_INK, POINTER_BLEED, POINTER_GAP, QUICK_EDGE, QUICK_LABEL_X,
    QUICK_PITCH, TYPE_DROP,
};

/// How dark the shelf is under the list.
const SCRIM: f32 = 0.82;
const SCROLL_W: f32 = 3.0;
const SCROLL_INSET: f32 = 12.0;

/// One shelf's faces: its name and its count of games, each dim and lit.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShelfRowFaces {
    pub name: [(TexId, u32, u32); 2],
    pub count: [(TexId, u32, u32); 2],
}

pub struct ShelfPickerView<'a> {
    pub rows: &'a [ShelfRowFaces],
    pub at: usize,
    pub pointer: Option<(TexId, u32, u32)>,
    pub canvas: Canvas,
}

/// The first row shown and how many, keeping the chosen one in view: all of them when they
/// fit (or overflow by one, as a Settings page lets them), else a window round it.
pub fn shelf_window(canvas: Canvas, count: usize, at: usize) -> (usize, usize) {
    let fits = visible_rows(canvas);
    if count <= fits + 1 {
        return (0, count);
    }
    (at.saturating_sub(fits / 2).min(count - fits), fits)
}

/// Where row `place` of the window sits, its top.
pub fn shelf_row_top(canvas: Canvas, shown: usize, place: usize) -> f32 {
    (legend_y(canvas) - QUICK_PITCH * shown as f32) / 2.0 + QUICK_PITCH * place as f32
}

impl ShelfPickerView<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            colour: [0.0, 0.0, 0.0, SCRIM],
        });
        let (start, len) = shelf_window(canvas, self.rows.len(), self.at);
        let (right, pad) = (canvas.w - QUICK_EDGE, MENU_PAD as f32);
        for (place, row) in self.rows.iter().enumerate().skip(start).take(len) {
            let lit = place == self.at;
            let y = shelf_row_top(canvas, len, place - start) + TYPE_DROP;
            let (tex, w, h) = row.name[lit as usize];
            let x = QUICK_LABEL_X - pad;
            push(out, tex, x, y, w, h);
            if lit {
                if let Some((tex, pw, ph)) = self.pointer {
                    let px = x + pad - POINTER_GAP - pw as f32;
                    push(out, tex, px, y - POINTER_BLEED as f32, pw, ph);
                }
            }
            let (tex, w, h) = row.count[lit as usize];
            push(out, tex, right - (w as f32 - pad), y, w, h);
        }
        if len < self.rows.len() {
            let top = shelf_row_top(canvas, len, 0);
            let h = QUICK_PITCH * len as f32;
            let thumb_h = h / self.rows.len() as f32;
            let along = self.at as f32 / (self.rows.len() - 1) as f32;
            let x = canvas.w - SCROLL_INSET - SCROLL_W;
            let ink = DIM_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: top,
                w: SCROLL_W,
                h,
                colour: [ink[0], ink[1], ink[2], 0.3],
            });
            let lit = crate::hud::HUD_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: top + (h - thumb_h) * along,
                w: SCROLL_W,
                h: thumb_h,
                colour: [lit[0], lit[1], lit[2], 1.0],
            });
        }
    }
}

fn push(out: &mut Vec<Draw>, tex: TexId, x: f32, y: f32, w: u32, h: u32) {
    out.push(Draw::Tex {
        x: x.round(),
        y: y.round(),
        w: w as f32,
        h: h as f32,
        tex,
        alpha: 1.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_list_shows_whole_and_a_long_one_keeps_the_chosen_shelf_in_view() {
        let canvas = Canvas::FRAMED;
        let fits = visible_rows(canvas);
        assert_eq!(shelf_window(canvas, 4, 3), (0, 4));
        let n = fits + 6;
        for at in 0..n {
            let (start, len) = shelf_window(canvas, n, at);
            assert_eq!(len, fits);
            assert!(
                (start..start + len).contains(&at),
                "{at} not in {start}+{len}"
            );
        }
    }
}
