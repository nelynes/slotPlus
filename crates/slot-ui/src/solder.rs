//! slotPlus 3.3: sparks as A solders a chip into its socket on a cart's board (#47).
//!
//! A quick, small burst: bright specks jump off the chip's edges where its legs meet the
//! socket, arc out and fall, cooling from white-yellow to orange as they go, each with a short
//! trail; the chip flashes once at the touch. Drawn in the board's own pixels, so the specks
//! are as blocky as the art. Seeded by speck number, so every solder looks the same.

use slot_gfx::Draw;

use crate::board::Placed;

/// How many specks fly.
const SPECKS: u32 = 28;
/// How long the whole burst takes, in seconds: the picker's SOLDER_MS.
const BURST_S: f32 = 0.30;
/// Fall, in board pixels a second squared.
const GRAVITY: f32 = 700.0;

/// The burst `q` of the way through (0 to 1) around a chip seated at `body`, drawn `zoom`
/// canvas pixels to the board's one. Nothing once `q` reaches 1.
pub fn solder_sparks(body: Placed, zoom: f32, q: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    if !(0.0..1.0).contains(&q) {
        return out;
    }
    // The board's pixel, and never under two of the screen's, so a speck reads at a glance.
    let px = (zoom * 2.0).max(2.0).round();
    // The touch: the chip flashes and fades in the first fifth.
    if q < 0.2 {
        let a = 0.5 * (1.0 - q / 0.2);
        out.push(Draw::Rect {
            x: body.x,
            y: body.y,
            w: body.w,
            h: body.h,
            colour: [1.0, 0.95, 0.7, a],
        });
        // and its legs glow where they meet the socket.
        out.push(Draw::Rect {
            x: body.x - px,
            y: body.y + body.h - px,
            w: body.w + 2.0 * px,
            h: 2.0 * px,
            colour: [1.0, 0.8, 0.35, (1.6 * a).min(1.0)],
        });
    }
    for i in 0..SPECKS {
        let r = |k: u32| unit(i * 7 + k);
        // Started over the first third, each living for a third to two thirds of the burst.
        let born = r(0) * 0.33;
        let life = 0.35 + r(1) * 0.35;
        let t = (q - born) / life;
        if !(0.0..1.0).contains(&t) {
            continue;
        }
        let (x0, y0, nx, ny) = edge_point(body, i % 4, r(2));
        let speed = (70.0 + r(3) * 110.0) * px;
        let side = (r(4) - 0.5) * 90.0 * px;
        let (vx, vy) = (
            nx * speed + ny.abs() * side,
            ny * speed + nx.abs() * side - 70.0 * px,
        );
        let at = |s: f32| (x0 + vx * s, y0 + vy * s + 0.5 * GRAVITY * px * s * s);
        let s = t * life * BURST_S;
        let fade = 1.0 - t * t;
        // The trail first, so the speck sits on top of it.
        for (back, a) in [(0.024, 0.3), (0.012, 0.55)] {
            if s > back {
                let (x, y) = at(s - back);
                out.push(speck(x, y, px, px, [1.0, 0.5, 0.12, a * fade]));
            }
        }
        let (x, y) = at(s);
        let hot = 1.0 - t;
        // A soft glow round the hottest specks.
        if hot > 0.4 {
            let glow = px * 3.0;
            out.push(speck(x - px, y - px, px, glow, [1.0, 0.7, 0.2, 0.32 * hot]));
        }
        let colour = [1.0, 0.55 + 0.45 * hot, 0.12 + 0.7 * hot * hot, fade];
        let size = (px * if r(5) > 0.7 { 2.5 } else { 1.5 }).round();
        out.push(speck(x, y, px, size, colour));
    }
    out
}

/// A square speck `size` across at (x, y), snapped to the board's pixels (`px`).
fn speck(x: f32, y: f32, px: f32, size: f32, colour: [f32; 4]) -> Draw {
    Draw::Rect {
        x: (x / px).round() * px,
        y: (y / px).round() * px,
        w: size,
        h: size,
        colour,
    }
}

/// A point on one of the chip's four edges, `along` the way, and the way out of it.
fn edge_point(body: Placed, side: u32, along: f32) -> (f32, f32, f32, f32) {
    match side {
        0 => (body.x, body.y + body.h * along, -1.0, 0.0),
        1 => (body.x + body.w, body.y + body.h * along, 1.0, 0.0),
        2 => (body.x + body.w * along, body.y + body.h, 0.0, 1.0),
        _ => (body.x + body.w * along, body.y, 0.0, -1.0),
    }
}

/// A steady 0..1 from a number (a small integer hash).
fn unit(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5D1D_E2A3;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65536.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHIP: Placed = Placed {
        x: 300.0,
        y: 200.0,
        w: 60.0,
        h: 36.0,
    };

    fn rects(d: &[Draw]) -> Vec<(f32, f32, f32)> {
        d.iter()
            .filter_map(|d| match *d {
                Draw::Rect { x, y, colour, .. } => Some((x, y, colour[3])),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_burst_flashes_then_sparks_then_is_gone() {
        let start = solder_sparks(CHIP, 2.0, 0.0);
        assert!(matches!(start.first(), Some(Draw::Rect { w, .. }) if *w == CHIP.w));
        let mid = solder_sparks(CHIP, 2.0, 0.3);
        assert!(rects(&mid).len() > 15, "{}", mid.len());
        assert!(solder_sparks(CHIP, 2.0, 1.0).is_empty());
        assert!(solder_sparks(CHIP, 2.0, -0.1).is_empty());
    }

    /// Small: the specks stay near the chip, never across the screen.
    #[test]
    fn the_sparks_stay_near_the_chip() {
        for step in 0..100 {
            for (x, y, a) in rects(&solder_sparks(CHIP, 2.0, step as f32 / 100.0)) {
                assert!((0.0..=1.0).contains(&a));
                assert!((150.0..510.0).contains(&x), "{x} at {step}");
                assert!((80.0..420.0).contains(&y), "{y} at {step}");
            }
        }
    }

    #[test]
    fn the_same_burst_every_time() {
        assert_eq!(
            solder_sparks(CHIP, 3.0, 0.42),
            solder_sparks(CHIP, 3.0, 0.42)
        );
    }
}
