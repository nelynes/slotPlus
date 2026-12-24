use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};

use slot_store::Cart;
use slot_ui::house_label::{stops, Label};
use slot_ui::hue::{fallback_hue, logo_luma};

use super::index::Look;

pub const STUDIO_CACHE: &str = "Cache/art/studio";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Real,
    Logo,
}

fn encoded(width: u32, height: u32, color: png::ColorType, pixels: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, width, height);
        enc.set_color(color);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().ok()?.write_image_data(pixels).ok()?;
    }
    Some(out)
}

fn webp_as_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let (width, height) = decoder.dimensions();
    let color = match decoder.has_alpha() {
        true => png::ColorType::Rgba,
        false => png::ColorType::Rgb,
    };
    let mut pixels = vec![0; decoder.output_buffer_size()?];
    decoder.read_image(&mut pixels).ok()?;
    encoded(width, height, color, &pixels)
}

pub fn as_png(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    if bytes.starts_with(b"RIFF") {
        return webp_as_png(bytes).map(Cow::Owned);
    }
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return Some(Cow::Borrowed(bytes));
    }
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    let pixels = decoder.decode().ok()?;
    let info = decoder.info()?;
    let color = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => png::ColorType::Rgb,
        jpeg_decoder::PixelFormat::L8 => png::ColorType::Grayscale,
        _ => return None,
    };
    encoded(
        u32::from(info.width),
        u32::from(info.height),
        color,
        &pixels,
    )
    .map(Cow::Owned)
}

/// A label made from a scan, at the cart's own label size.
pub fn real_label(scan: &[u8], cart: &Cart) -> Option<Vec<u8>> {
    let size = slot_ui::house_label::size_for(cart);
    let scan = as_png(scan)?;
    let scan = match slot_ui::is_tengen(cart) {
        true => tengen_scan(&scan, &cart.stem, size).map_or(scan, Cow::Owned),
        false if slot_ui::is_camerica(cart) => {
            camerica_scan(&scan, &cart.stem, size).map_or(scan, Cow::Owned)
        }
        false if slot_ui::is_bandai_tall(cart) => {
            squeezed_back(&scan, size, 1.0..1.45).map_or(scan, Cow::Owned)
        }
        false if slot_ui::is_bandai(cart) => bandai_scan(&scan, size).map_or(scan, Cow::Owned),
        false => scan,
    };
    Label::full_in(&scan, size).map(|l| l.png())
}

/// slotPlus (GKD): a scan of a label from Bandai's own cassette, pulled back to its 2.33 to 1:
/// the art set has most of them at the other cassettes' 2.08. None for one already its shape,
/// or nothing like it.
fn bandai_scan(scan: &[u8], (lw, lh): (u32, u32)) -> Option<Vec<u8>> {
    let (rgba, w, h) = slot_ui::decode_png_bytes(scan)?;
    let wide = (h as f32 * lw as f32 / lh as f32).round() as u32;
    if wide.abs_diff(w) < 4 || !slot_ui::near_shape((w, h), (lw, lh)) {
        return None;
    }
    encoded(wide, h, png::ColorType::Rgba, &pull_wide(&rgba, w, h, wide))
}

/// slotPlus (GKD): a scan the art set saved at another cart's proportions, pulled back to the
/// label's own. `off` is how many times too wide (or, under 1, too narrow) it may be: outside
/// that it is some other picture and left alone, as is one already the label's shape.
fn squeezed_back(
    scan: &[u8],
    (lw, lh): (u32, u32),
    off: std::ops::Range<f32>,
) -> Option<Vec<u8>> {
    let (rgba, w, h) = slot_ui::decode_png_bytes(scan)?;
    pulled_back(&rgba, (w, h), (lw, lh), off)
}

fn pulled_back(
    rgba: &[u8],
    (w, h): (u32, u32),
    (lw, lh): (u32, u32),
    off: std::ops::Range<f32>,
) -> Option<Vec<u8>> {
    let wide = (h as f32 * lw as f32 / lh as f32).round() as u32;
    // A picture of a whole cart has clear corners; a label's scan has none.
    let cart = rgba.get(3).is_none_or(|&a| a < 32);
    if cart || wide.abs_diff(w) < 4 || !off.contains(&(w as f32 / wide as f32)) {
        return None;
    }
    encoded(wide, h, png::ColorType::Rgba, &pull_wide(rgba, w, h, wide))
}

/// slotPlus (GKD): a scan of Camerica's label, pulled back to its shape: the art set has some
/// squeezed to a Game Pak label's. Linus Spacehead's has the cart's ribs under the label, which
/// are cut off.
fn camerica_scan(scan: &[u8], stem: &str, size: (u32, u32)) -> Option<Vec<u8>> {
    let (mut rgba, w, h) = slot_ui::decode_png_bytes(scan)?;
    let mut rows = h;
    if slot_ui::ribs_in_scan(stem) && w * 10 < h * 7 {
        rows = h * 455 / 600;
        rgba.truncate((w * rows * 4) as usize);
    }
    pulled_back(&rgba, (w, rows), size, 0.6..1.2)
}

/// Where the label is in a picture of a whole Tengen cart, as shares of its size: left, top,
/// right, bottom. Measured on Fantasy Zone's, 432x490.
const TENGEN_LABEL_IN: [f32; 4] = [54.0 / 432.0, 152.0 / 490.0, 376.0 / 432.0, 473.0 / 490.0];

/// slotPlus (GKD): a scan for Tengen's nearly square label, where it isn't one already: the
/// label cut out of a picture of the whole cart, one squeezed tall pulled back to its shape,
/// and the top of a tall one, where the title is. None for a scan that's fine as it is.
fn tengen_scan(scan: &[u8], stem: &str, (lw, lh): (u32, u32)) -> Option<Vec<u8>> {
    let (rgba, w, h) = slot_ui::decode_png_bytes(scan)?;
    let (x, y, cw, ch) = if whole_cart(&rgba, w, h) {
        let [l, t, r, b] = TENGEN_LABEL_IN;
        let at = |of: f32, size: u32| (of * size as f32).round() as u32;
        let (x, y) = (at(l, w), at(t, h));
        (x, y, at(r, w) - x, at(b, h) - y)
    } else if w * 5 < h * 4 {
        match slot_ui::squeezed_scan(stem) {
            true => {
                let wide = (h * lw / lh).max(1);
                let pulled = pull_wide(&rgba, w, h, wide);
                return encoded(wide, h, png::ColorType::Rgba, &pulled);
            }
            false => (0, 0, w, (w * lh / lw).clamp(1, h)),
        }
    } else {
        return None;
    };
    let mut cut = Vec::with_capacity((cw * ch * 4) as usize);
    for row in y..y + ch {
        let from = ((row * w + x) * 4) as usize;
        cut.extend_from_slice(&rgba[from..from + (cw * 4) as usize]);
    }
    encoded(cw, ch, png::ColorType::Rgba, &cut)
}

/// A cart's narrower top leaves both upper corners clear, and its body fills the width below.
fn whole_cart(rgba: &[u8], w: u32, h: u32) -> bool {
    if w < 32 || h < 32 || w >= h {
        return false;
    }
    let clear = |x: u32, y: u32| rgba[((y * w + x) * 4 + 3) as usize] < 32;
    let (side, top, low) = (w / 50, h / 10, h / 2);
    clear(side, top) && clear(w - 1 - side, top) && !clear(side, low) && !clear(w - 1 - side, low)
}

fn pull_wide(rgba: &[u8], w: u32, h: u32, wide: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((wide * h * 4) as usize);
    for y in 0..h {
        for x in 0..wide {
            let at = ((x as f32 + 0.5) * w as f32 / wide as f32 - 0.5).clamp(0.0, (w - 1) as f32);
            let (x0, k) = (at as u32, at.fract());
            let x1 = (x0 + 1).min(w - 1);
            for c in 0..4 {
                let px = |x: u32| rgba[((y * w + x) * 4 + c) as usize] as f32;
                out.push((px(x0) * (1.0 - k) + px(x1) * k).round() as u8);
            }
        }
    }
    out
}

/// A label made from a logo on a ground of its colour, at the cart's own label size.
pub fn logo_label(wheel: &[u8], look: Option<&Look>, cart: &Cart) -> Option<Vec<u8>> {
    let wheel = as_png(wheel)?;
    let wheel = &wheel[..];
    let deep = automatic_ground(wheel, look, &cart.stem);
    let size = slot_ui::house_label::size_for(cart);
    Label::from_png_in(wheel, deep, size, look.and_then(|l| l.band)).map(|l| l.png())
}

pub fn automatic_ground(wheel: &[u8], look: Option<&Look>, stem: &str) -> [u8; 3] {
    match look {
        Some(look) => look.ground,
        None => stops(fallback_hue(stem), logo_luma(wheel)).0,
    }
}

pub fn text_label(cart: &Cart, colour: [u8; 3]) -> Vec<u8> {
    let (w, h) = slot_ui::label_size(cart);
    slot_ui::house_label::text_png(&slot_ui::text_label(cart, colour), w, h, colour)
}

pub fn label_path(root: &Path, cart: &Cart) -> PathBuf {
    root.join("Labels")
        .join(cart.platform.dir_name())
        .join(format!("{}.png", cart.stem))
}

fn part_of(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    path.with_file_name(name)
}

fn write_part(path: &Path, png: &[u8]) -> std::io::Result<PathBuf> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = part_of(path);
    let mut file = std::fs::File::create(&part)?;
    file.write_all(png)?;
    file.sync_all()?;
    Ok(part)
}

pub fn write_new(path: &Path, png: &[u8]) -> std::io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    let part = write_part(path, png)?;
    if path.exists() {
        let _ = std::fs::remove_file(&part);
        return Ok(false);
    }
    std::fs::rename(&part, path)?;
    Ok(true)
}

pub fn keep_existing(root: &Path, cart: &Cart) -> std::io::Result<()> {
    let label = label_path(root, cart);
    let kept = root.join(STUDIO_CACHE).join("existing.png");
    if !label.is_file() || kept.is_file() {
        return Ok(());
    }
    write_replacing(&kept, &std::fs::read(label)?)
}

pub fn kept_label(root: &Path, cart: &Cart) -> std::io::Result<Option<PathBuf>> {
    let kept = root.join(STUDIO_CACHE).join("existing.png");
    if kept.is_file() {
        return Ok(Some(kept));
    }
    match cart.label {
        Some(_) => Err(std::io::ErrorKind::NotFound.into()),
        None => Ok(None),
    }
}

pub fn apply_label(root: &Path, cart: &Cart, src: Option<&Path>) -> std::io::Result<()> {
    let label = label_path(root, cart);
    let done = match src {
        Some(src) => write_replacing(&label, &std::fs::read(src)?),
        None if label.exists() => std::fs::remove_file(label),
        None => Ok(()),
    };
    forget_cached(root, cart);
    done
}

pub fn relabel(root: &Path, cart: &Cart, png: &[u8]) -> std::io::Result<()> {
    let done = write_replacing(&label_path(root, cart), png);
    forget_cached(root, cart);
    done
}

fn forget_cached(root: &Path, cart: &Cart) {
    let _ = std::fs::remove_file(crate::label_cache::cache_path(root, cart));
}

pub fn write_replacing(path: &Path, png: &[u8]) -> std::io::Result<()> {
    let part = write_part(path, png)?;
    std::fs::rename(&part, path)
}
