//! slotPlus 3.3: what a PICO-8 cart says about itself, for its label on the shelf.
//!
//! A cart is a `.p8` text file or a `.p8.png` picture. Either way it carries a 128x128 label
//! picture and its Lua code, whose first two lines are, by PICO-8's own convention, comments
//! naming the game and its author (`-- celeste` / `-- by matt and noel`): PICO-8 prints those on
//! the cart picture too. A `.p8.png` hides its data in the low two bits of each pixel's channels,
//! and its code is usually compressed, in the old `:c:` format or the newer PXA one; both are
//! read here (after fake-08's and zepto8's readers).
//!
//! The cart picture itself is not used: it carries PICO-8's name and web address, and slotPlus
//! puts no maker's marks on its art. Only the label is.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

/// A PICO-8 picture cart: 160x205, the label at (16, 24).
const PNG_W: usize = 160;
const PNG_H: usize = 205;
const PNG_LABEL: (usize, usize) = (16, 24);
pub const LABEL_PX: usize = 128;

/// The 16 colours, then the 16 of the "secret" palette (`__label__`'s `g` to `v`).
const PALETTE: [[u8; 3]; 32] = [
    [0x00, 0x00, 0x00],
    [0x1d, 0x2b, 0x53],
    [0x7e, 0x25, 0x53],
    [0x00, 0x87, 0x51],
    [0xab, 0x52, 0x36],
    [0x5f, 0x57, 0x4f],
    [0xc2, 0xc3, 0xc7],
    [0xff, 0xf1, 0xe8],
    [0xff, 0x00, 0x4d],
    [0xff, 0xa3, 0x00],
    [0xff, 0xec, 0x27],
    [0x00, 0xe4, 0x36],
    [0x29, 0xad, 0xff],
    [0x83, 0x76, 0x9c],
    [0xff, 0x77, 0xa8],
    [0xff, 0xcc, 0xaa],
    [0x29, 0x18, 0x14],
    [0x11, 0x1d, 0x35],
    [0x42, 0x21, 0x36],
    [0x12, 0x53, 0x59],
    [0x74, 0x2f, 0x29],
    [0x49, 0x33, 0x3b],
    [0xa2, 0x88, 0x79],
    [0xf3, 0xef, 0x7d],
    [0xbe, 0x12, 0x50],
    [0xff, 0x6c, 0x24],
    [0xa8, 0xe7, 0x2e],
    [0x00, 0xb5, 0x43],
    [0x06, 0x5a, 0xb5],
    [0x75, 0x46, 0x65],
    [0xff, 0x6e, 0x59],
    [0xff, 0x9d, 0x81],
];

/// The old `:c:` format's table of common characters.
const LEGACY: &[u8] = b"\n 0123456789abcdefghijklmnopqrstuvwxyz!#%(){}[]<>+=/*:;.,~_";

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Pico8Cart {
    /// The label, 128x128 RGBA, when the cart has one.
    pub label: Option<Vec<u8>>,
    /// The game's name and its author, from the code's first two comment lines.
    pub title: Option<String>,
    pub author: Option<String>,
}

/// A cart as `read` finds it, kept for the session: the shelf asks for a cart's name often,
/// and a cart only changes when it is copied over, which changes its size or time.
pub fn cached(path: &Path) -> Arc<Pico8Cart> {
    type Seen = HashMap<PathBuf, (Option<(u64, SystemTime)>, Arc<Pico8Cart>)>;
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    let stamp = std::fs::metadata(path)
        .ok()
        .and_then(|m| Some((m.len(), m.modified().ok()?)));
    let seen = SEEN.get_or_init(Default::default);
    if let Some((was, cart)) = seen.lock().ok().and_then(|s| s.get(path).cloned()) {
        if was == stamp {
            return cart;
        }
    }
    let cart = Arc::new(read(path));
    if let Ok(mut s) = seen.lock() {
        s.insert(path.to_path_buf(), (stamp, cart.clone()));
    }
    cart
}

/// The Splore cart's label: slotPlus's own picture (assets/src/splore_label.py), and a line
/// saying what it's for.
pub fn splore() -> Pico8Cart {
    const PICTURE: &[u8] = include_bytes!("../assets/splore_label.png");
    let label = crate::art::decode_png_bytes(PICTURE)
        .filter(|(_, w, h)| (*w, *h) == (LABEL_PX as u32, LABEL_PX as u32))
        .map(|(rgba, _, _)| rgba);
    Pico8Cart {
        label,
        title: Some(slot_store::pico8::SPLORE_STEM.to_string()),
        author: Some(crate::lang::t("Find new carts").to_string()),
    }
}

/// Read a cart's label, name and author. Anything that can't be read is left out.
pub fn read(path: &Path) -> Pico8Cart {
    let Ok(bytes) = std::fs::read(path) else {
        return Pico8Cart::default();
    };
    let name = path.to_string_lossy().to_ascii_lowercase();
    if name.ends_with(".png") {
        from_png(&bytes)
    } else {
        from_text(&String::from_utf8_lossy(&bytes))
    }
}

pub fn from_png(bytes: &[u8]) -> Pico8Cart {
    let Some((rgba, w, h)) = crate::art::decode_png_bytes(bytes) else {
        return Pico8Cart::default();
    };
    let (w, h) = (w as usize, h as usize);
    if w != PNG_W || h != PNG_H || rgba.len() < w * h * 4 {
        return Pico8Cart::default();
    }
    let mut label = Vec::with_capacity(LABEL_PX * LABEL_PX * 4);
    for y in 0..LABEL_PX {
        for x in 0..LABEL_PX {
            let i = ((PNG_LABEL.1 + y) * w + PNG_LABEL.0 + x) * 4;
            label.extend_from_slice(&[rgba[i], rgba[i + 1], rgba[i + 2], 255]);
        }
    }
    let data: Vec<u8> = rgba
        .chunks_exact(4)
        .map(|p| ((p[3] & 3) << 6) | ((p[0] & 3) << 4) | ((p[1] & 3) << 2) | (p[2] & 3))
        .collect();
    let code = data.get(0x4300..0x8000).map(code_of).unwrap_or_default();
    let (title, author) = names(&code);
    Pico8Cart {
        label: Some(label),
        title,
        author,
    }
}

pub fn from_text(text: &str) -> Pico8Cart {
    let mut section = "";
    let mut code = String::new();
    let mut rows: Vec<&str> = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with("__") && line.ends_with("__") && line.len() > 4 {
            section = line;
            continue;
        }
        match section {
            "__lua__" => {
                code.push_str(line);
                code.push('\n');
            }
            "__label__" if rows.len() < LABEL_PX => rows.push(line),
            _ => {}
        }
    }
    let label = (rows.len() == LABEL_PX).then(|| {
        let mut rgba = Vec::with_capacity(LABEL_PX * LABEL_PX * 4);
        for row in &rows {
            let mut colours = row.chars().filter_map(|c| c.to_digit(32));
            for _ in 0..LABEL_PX {
                let [r, g, b] = PALETTE[colours.next().unwrap_or(0) as usize % 32];
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
        rgba
    });
    let (title, author) = names(&code);
    Pico8Cart {
        label,
        title,
        author,
    }
}

/// The code from a picture cart's code bytes (0x4300 to 0x8000), as text.
fn code_of(raw: &[u8]) -> String {
    let bytes = if raw.starts_with(b"\0pxa") {
        pxa(raw)
    } else if raw.starts_with(b":c:\0") {
        legacy(raw)
    } else {
        raw.iter().copied().take_while(|&b| b != 0).collect()
    };
    String::from_utf8_lossy(&bytes).into_owned()
}

fn legacy(raw: &[u8]) -> Vec<u8> {
    let length = raw
        .get(4..6)
        .map_or(0, |b| usize::from(b[0]) << 8 | usize::from(b[1]));
    let mut out: Vec<u8> = Vec::with_capacity(length);
    let mut i = 8;
    while i < raw.len() && out.len() < length {
        let b = raw[i];
        if b == 0 {
            i += 1;
            if let Some(&c) = raw.get(i) {
                out.push(c);
            }
        } else if b < 0x3c {
            out.push(LEGACY[usize::from(b - 1)]);
        } else {
            let Some(&next) = raw.get(i + 1) else { break };
            let offset = usize::from(b - 0x3c) * 16 + usize::from(next & 0xf);
            let len = usize::from(next >> 4) + 2;
            i += 1;
            if offset == 0 || offset > out.len() {
                break;
            }
            let start = out.len() - offset;
            for k in 0..len {
                out.push(out[start + k]);
            }
        }
        i += 1;
    }
    out
}

fn pxa(raw: &[u8]) -> Vec<u8> {
    let at = |i: usize| raw.get(i).copied().map_or(0, usize::from);
    let length = at(4) << 8 | at(5);
    let compressed = (at(6) << 8 | at(7)).min(raw.len());
    let end = compressed * 8;
    let mut pos = 64;
    let mut bits = |count: usize| -> usize {
        let mut n = 0;
        for i in 0..count {
            if pos >= end {
                break;
            }
            n |= ((raw[pos >> 3] >> (pos & 7)) as usize & 1) << i;
            pos += 1;
        }
        n
    };
    let mut mtf: Vec<u8> = (0..=255).collect();
    let mut out: Vec<u8> = Vec::with_capacity(length);
    // Every step reads at least one bit, so this ends with the stream.
    for _ in 0..end {
        if out.len() >= length {
            break;
        }
        if bits(1) == 1 {
            let mut nbits = 4;
            while bits(1) == 1 && nbits < 16 {
                nbits += 1;
            }
            let n = bits(nbits) + (1 << nbits) - 16;
            if n > 255 {
                break;
            }
            let ch = mtf.remove(n);
            mtf.insert(0, ch);
            if ch == 0 {
                break;
            }
            out.push(ch);
        } else {
            let nbits = if bits(1) == 1 {
                if bits(1) == 1 {
                    5
                } else {
                    10
                }
            } else {
                15
            };
            let offset = bits(nbits) + 1;
            if nbits == 10 && offset == 1 {
                loop {
                    let ch = bits(8) as u8;
                    if ch == 0 || out.len() >= length {
                        break;
                    }
                    out.push(ch);
                }
            } else {
                let mut len = 3;
                loop {
                    let n = bits(3);
                    len += n;
                    if n != 7 {
                        break;
                    }
                }
                if offset > out.len() {
                    break;
                }
                for _ in 0..len {
                    out.push(out[out.len() - offset]);
                }
            }
        }
    }
    out
}

/// The game's name and its author: the code's first two lines, when they are `--` comments.
fn names(code: &str) -> (Option<String>, Option<String>) {
    let mut lines = code.lines().map(str::trim);
    let comment = |line: Option<&str>| {
        line.and_then(|l| l.strip_prefix("--"))
            .map(|l| l.trim().trim_matches('-').trim())
            .map(printable)
            .filter(|l| !l.is_empty())
    };
    let title = comment(lines.next());
    let author = title.as_ref().and_then(|_| comment(lines.next()));
    (title, author)
}

/// PICO-8's own characters above ASCII are its glyphs (arrows, buttons, shapes); the label's
/// font has none of them, so they are left out.
fn printable(s: &str) -> String {
    let kept: String = s.chars().filter(|c| (' '..='~').contains(c)).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_and_author_are_the_first_two_comment_lines() {
        let text = "pico-8 cartridge // http://www.pico-8.com\nversion 41\n__lua__\n\
                    -- star hop\n-- by someone\nfunction _init() end\n__gfx__\n0000\n";
        let cart = from_text(text);
        assert_eq!(cart.title.as_deref(), Some("star hop"));
        assert_eq!(cart.author.as_deref(), Some("by someone"));
        assert_eq!(cart.label, None, "no label section");
    }

    #[test]
    fn code_that_does_not_open_with_comments_names_nothing() {
        let cart = from_text("__lua__\nx=1\n-- later\n");
        assert_eq!((cart.title, cart.author), (None, None));
        let cart = from_text("__lua__\n-- only a title\nx=1\n");
        assert_eq!(cart.title.as_deref(), Some("only a title"));
        assert_eq!(cart.author, None);
    }

    #[test]
    fn a_text_carts_label_is_read_in_both_palettes() {
        let mut text = String::from("__lua__\n-- t\n__label__\n");
        for y in 0..LABEL_PX {
            let c = if y == 0 { 'g' } else { '8' };
            text.push_str(&c.to_string().repeat(LABEL_PX));
            text.push('\n');
        }
        let label = from_text(&text).label.expect("a label");
        assert_eq!(label.len(), LABEL_PX * LABEL_PX * 4);
        assert_eq!(
            &label[..4],
            &[0x29, 0x18, 0x14, 255],
            "g: the secret palette's first"
        );
        assert_eq!(
            &label[LABEL_PX * 4..LABEL_PX * 4 + 4],
            &[0xff, 0x00, 0x4d, 255],
            "8: red"
        );
    }

    #[test]
    fn old_compressed_code_reads_back() {
        // ":c:\0", 12 bytes long, then "-- " as table characters, a literal 'x', and a copy of
        // the first eight characters again.
        let t = |c: u8| LEGACY.iter().position(|&l| l == c).unwrap() as u8 + 1;
        let mut raw = b":c:\0\x00\x0c\x00\x00".to_vec();
        raw.extend([0, b'-', 0, b'-', t(b' '), 0, b'x']);
        // Copy offset 4, length 8 (two passes over the 4 characters).
        raw.extend([0x3c, (6 << 4) | 4]);
        assert_eq!(String::from_utf8(legacy(&raw)).unwrap(), "-- x-- x-- x");
    }

    #[test]
    fn pxa_code_reads_back() {
        // "aaaa": a literal 'a' (index 97 in the move-to-front table), then a copy of 3 at
        // offset 1. Bits go in least significant first.
        let mut bits: Vec<u8> = Vec::new();
        let mut put = |n: usize, count: usize| {
            for i in 0..count {
                bits.push(((n >> i) & 1) as u8);
            }
        };
        // Literal: 1, then nbits 4 + 2 = 6 in unary (1, 1, 0), which spans indices 48 to 111,
        // then 97 - 48 = 49 in those 6 bits.
        put(1, 1);
        put(1, 1);
        put(1, 1);
        put(0, 1);
        put(97 - ((1 << 6) - 16), 6);
        // Copy: 0, offset in 5 bits (1, 1), offset 1 as 0, length 3 + 0.
        put(0, 1);
        put(1, 1);
        put(1, 1);
        put(0, 5);
        put(0, 3);
        let mut body = vec![0u8; bits.len().div_ceil(8)];
        for (i, b) in bits.iter().enumerate() {
            body[i / 8] |= b << (i % 8);
        }
        let total = 8 + body.len();
        let mut raw = vec![0, b'p', b'x', b'a', 0, 4, (total >> 8) as u8, total as u8];
        raw.extend(body);
        assert_eq!(pxa(&raw), b"aaaa");
    }

    #[test]
    fn pico8s_own_glyphs_are_left_out_of_names() {
        assert_eq!(printable("star \u{2665} hop"), "star hop");
    }
}
