//! Draws a picture through RetroArch presets with no window: `shader_check in.png out_dir
//! preset...`. Prints a line for each, and writes what it drew. The picture is a game's own
//! frame, 240x160 or smaller.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn main() {
    use slot_gfx::{Compositor, HeadlessSurface, ShaderChain, SRC_H, SRC_W};
    use std::path::Path;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, out, presets @ ..] = &args[..] else {
        eprintln!("shader_check in.png out_dir preset...");
        return;
    };
    let (w, h, rgba) = read(Path::new(input)).expect("a PNG");
    let surface = HeadlessSurface::new().expect("a GL context");
    let mut c = Compositor::new(&surface).expect("a compositor");
    c.fit((960, 640));
    c.set_screen_power(1.0);
    let (ox, oy) = ((SRC_W - w) / 2, (SRC_H - h) / 2);
    let mut frame = vec![0u8; (SRC_W * SRC_H * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let from = ((y * w + x) * 4) as usize;
            let to = (((y + oy) * SRC_W + x + ox) * 4) as usize;
            let px = &rgba[from..from + 3];
            frame[to..to + 3].copy_from_slice(&[px[2], px[1], px[0]]);
        }
    }
    let (sw, sh) = (SRC_W as f32, SRC_H as f32);
    c.set_picture([
        ox as f32 / sw,
        oy as f32 / sh,
        (ox + w) as f32 / sw,
        (oy + h) as f32 / sh,
    ]);
    let mut worked = 0;
    for preset in presets {
        let start = std::time::Instant::now();
        let chain = ShaderChain::load(Path::new(preset), &read);
        let built = start.elapsed().as_millis();
        let chain = match chain {
            Ok(chain) => chain,
            Err(e) => {
                let e = e
                    .to_string()
                    .lines()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" | ");
                println!("FAIL {preset}: {e}");
                continue;
            }
        };
        c.set_shader_chain(Some(chain));
        for _ in 0..3 {
            c.upload_game(&frame);
            c.begin_frame();
            c.draw_game();
        }
        let shot = c.read_frame();
        let bright = shot.chunks(4).map(|p| u64::from(p[1])).sum::<u64>() / (960 * 640);
        println!("ok {preset}: {built} ms, mean {bright}");
        worked += 1;
        if out != "-" {
            let name = Path::new(preset).file_stem().unwrap().to_string_lossy();
            write(&Path::new(out).join(format!("{name}.png")), &shot);
        }
    }
    println!("{worked} of {}", presets.len());

    fn read(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
        let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec.read_info().ok()?;
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).ok()?;
        let px = info.color_type.samples();
        let rgba = buf[..info.buffer_size()]
            .chunks(px)
            .flat_map(|p| match p {
                [r, g, b, a] => [*r, *g, *b, *a],
                [r, g, b] => [*r, *g, *b, 255],
                [l, a] => [*l, *l, *l, *a],
                _ => [p[0], p[0], p[0], 255],
            })
            .collect();
        Some((info.width, info.height, rgba))
    }

    fn write(path: &Path, rgba: &[u8]) {
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut enc = png::Encoder::new(file, 960, 640);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(rgba).unwrap();
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn main() {}
