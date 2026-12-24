use slot_retro::{GBA_H, GBA_W};

pub fn png(xrgb8888: &[u8]) -> Option<Vec<u8>> {
    let n = (GBA_W * GBA_H) as usize;
    if xrgb8888.len() < n * 4 {
        return None;
    }
    let mut rgb = Vec::with_capacity(n * 3);
    for px in xrgb8888[..n * 4].chunks_exact(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    encode(&rgb)
}

/// A thumbnail of a picture centred in a buffer of any size. One that fits a thumbnail is centred
/// in it pixel for pixel, and a taller one is shrunk to its height.
pub fn png_of(xrgb8888: &[u8], buffer: (u32, u32), shown: (u32, u32)) -> Option<Vec<u8>> {
    if buffer == (GBA_W, GBA_H) {
        return png(xrgb8888);
    }
    let ((bw, bh), (w, h)) = (buffer, shown);
    if w == 0 || h == 0 || w > bw || h > bh || xrgb8888.len() < (bw * bh * 4) as usize {
        return None;
    }
    let (tw, th) = placed(shown);
    let (from_x, from_y) = ((bw - w) / 2, (bh - h) / 2);
    let (to_x, to_y) = ((GBA_W - tw) / 2, (GBA_H - th) / 2);
    let mut rgb = vec![0u8; (GBA_W * GBA_H * 3) as usize];
    let span = |i: u32, from: u32, to: u32| {
        let a = i * from / to;
        a..((i + 1) * from).div_ceil(to).max(a + 1)
    };
    for y in 0..th {
        for x in 0..tw {
            let mut sum = [0u32; 3];
            let mut n = 0;
            for sy in span(y, h, th) {
                for sx in span(x, w, tw) {
                    let i = (((from_y + sy) * bw + from_x + sx) * 4) as usize;
                    for (c, sum) in sum.iter_mut().enumerate() {
                        *sum += u32::from(xrgb8888[i + 2 - c]);
                    }
                    n += 1;
                }
            }
            let o = (((to_y + y) * GBA_W + to_x + x) * 3) as usize;
            for (c, sum) in sum.iter().enumerate() {
                rgb[o + c] = ((sum + n / 2) / n) as u8;
            }
        }
    }
    encode(&rgb)
}

/// Where `png_of` puts a picture of this size, as fractions of the thumbnail.
pub fn still_rect(shown: (u32, u32)) -> [f32; 4] {
    crate::video_mode::centred(placed(shown), (GBA_W, GBA_H))
}

fn placed((w, h): (u32, u32)) -> (u32, u32) {
    if w <= GBA_W && h <= GBA_H {
        return (w, h);
    }
    let k = (GBA_W as f32 / w as f32).min(GBA_H as f32 / h as f32);
    // Even, so it centres on whole pixels.
    let even = |n: u32| ((n as f32 * k / 2.0).round() as u32 * 2).max(2);
    (even(w).min(GBA_W), even(h).min(GBA_H))
}

fn encode(rgb: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, GBA_W, GBA_H);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().ok()?;
    writer.write_image_data(rgb).ok()?;
    writer.finish().ok()?;
    Some(out)
}
