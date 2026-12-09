//! slotPlus 3.3: the box on screen while slot steps aside for PICO-8. PICO-8 takes a few seconds
//! to start, and the screen keeps slot's last picture until it draws, so that picture says what
//! is happening: a pixel-art box in PICO-8's colours, "LOADING SPLORE...".
//!
//! Drawn from squares alone, in a small 3x5 capital font of slotPlus's own.

use crate::draw::{Canvas, Draw};

/// PICO-8's dark blue, white and light grey.
const FILL: [f32; 4] = rgb(0x1d, 0x2b, 0x53);
const INK: [f32; 4] = rgb(0xff, 0xf1, 0xe8);
const EDGE: [f32; 4] = rgb(0xc2, 0xc3, 0xc7);

/// The box's margin round the text, in its pixels.
const PAD: i32 = 4;
const GLYPH_W: i32 = 3;
const GLYPH_H: i32 = 5;

const fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

/// The glyph's five rows, three bits each, the left pixel highest. None: no glyph.
fn glyph(c: char) -> Option<[u8; 5]> {
    Some(match c.to_ascii_uppercase() {
        'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'N' => [0b110, 0b101, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'R' => [0b111, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        ' ' => [0; 5],
        _ => return None,
    })
}

/// Whether every letter of `text` can be drawn.
pub fn drawable(text: &str) -> bool {
    text.chars().all(|c| glyph(c).is_some())
}

/// The size of one of the box's pixels on `canvas`: whole canvas pixels, a 160th of the
/// screen's width (of its 4:3 middle on a wider one).
pub fn pixel(canvas: Canvas) -> f32 {
    (canvas.w.min(canvas.h * 4.0 / 3.0) / 160.0)
        .floor()
        .max(1.0)
}

/// The box's size in its own pixels for `text`.
pub fn size(text: &str) -> (i32, i32) {
    let n = text.chars().count() as i32;
    let text_w = (n * (GLYPH_W + 1) - 1).max(0);
    (text_w + 2 * PAD + 2, GLYPH_H + 2 * PAD + 2)
}

/// The box with `text`, centred on `canvas`.
pub fn draw(canvas: Canvas, text: &str, out: &mut Vec<Draw>) {
    let p = pixel(canvas);
    let (w, h) = size(text);
    let x0 = ((canvas.w - w as f32 * p) / 2.0).round();
    let y0 = ((canvas.h - h as f32 * p) / 2.0).round();
    let mut square = |x: i32, y: i32, w: i32, h: i32, colour: [f32; 4]| {
        out.push(Draw::Rect {
            x: x0 + x as f32 * p,
            y: y0 + y as f32 * p,
            w: w as f32 * p,
            h: h as f32 * p,
            colour,
        });
    };
    // The edge, with its corner pixels left out, as PICO-8 rounds its boxes.
    square(1, 0, w - 2, h, EDGE);
    square(0, 1, w, h - 2, EDGE);
    square(1, 1, w - 2, h - 2, FILL);
    for (i, c) in text.chars().enumerate() {
        let Some(rows) = glyph(c) else {
            continue;
        };
        let gx = 1 + PAD + i as i32 * (GLYPH_W + 1);
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..GLYPH_W {
                if bits & (1 << (GLYPH_W - 1 - col)) != 0 {
                    square(gx + col, 1 + PAD + row as i32, 1, 1, INK);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SP: Canvas = Canvas { w: 640.0, h: 480.0 };

    #[test]
    fn the_box_says_what_is_loading_in_letters_it_has() {
        assert!(drawable("Loading Splore..."));
        assert!(drawable("Loading PICO-8..."));
        assert!(!drawable("Loading Zelda"));
    }

    #[test]
    fn the_box_sits_in_the_middle_in_whole_pixels() {
        let mut out = Vec::new();
        draw(SP, "Loading Splore...", &mut out);
        let p = pixel(SP);
        assert_eq!(p, 4.0);
        let (bw, bh) = size("Loading Splore...");
        let (bw, bh) = (bw as f32 * p, bh as f32 * p);
        // The edge's full-width band, a pixel in from the top and bottom.
        let Draw::Rect { x, y, w, h, .. } = out[1] else {
            panic!("the edge first");
        };
        assert_eq!((x, y - p), ((SP.w - bw) / 2.0, (SP.h - bh) / 2.0));
        assert_eq!((w, h), (bw, bh - 2.0 * p));
        for d in &out {
            let Draw::Rect { x, y, w, h, .. } = *d else {
                panic!("squares only");
            };
            assert!(x >= 0.0 && y >= 0.0 && x + w <= SP.w && y + h <= SP.h);
            assert_eq!(x.fract(), 0.0);
            assert_eq!(y.fract(), 0.0);
        }
    }

    #[test]
    fn each_letter_is_its_own_pixels() {
        let mut out = Vec::new();
        draw(SP, "L", &mut out);
        // Three squares of box, and L's seven pixels.
        assert_eq!(out.len(), 3 + 7);
        let mut out = Vec::new();
        draw(SP, " ", &mut out);
        assert_eq!(out.len(), 3);
    }

    #[test]
    fn a_wide_screen_draws_bigger_pixels_and_still_fits() {
        let tv = Canvas {
            w: 1280.0,
            h: 720.0,
        };
        assert_eq!(pixel(tv), 6.0);
        let (w, _) = size("Loading PICO-8...");
        assert!(w as f32 * pixel(tv) < tv.w);
    }
}
