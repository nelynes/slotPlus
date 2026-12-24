//! slotPlus 4.0: the shelf picker's cabinet: every system on the card stands on it as the
//! handheld or console itself, two boards high, with a brass plate under each, and the chosen
//! one is lit. This is the furniture: what stands where, the pictures made to the screen's
//! size, and how it's all drawn. What's chosen and where it leads is the app's (`app_cabinet`).
//!
//! The systems' pictures are baked by `tools/shelf_art/bake.py` into `assets/shelf`.

use std::sync::OnceLock;

use slot_store::Platform;

use crate::draw::{Canvas, Draw, TexId};
use crate::slot_chrome::{ease, MOUTH_H};
use crate::text::{self, Layout};

/// How much bigger the chosen system is than the rest.
const NEAR: f32 = 1.08;
/// How bright a system is that isn't chosen.
const DIM: f32 = 0.74;
/// How far the chosen system lifts off its stand.
const LIFT: f32 = 9.0;
/// How big the system in hand gets on the way to its shelf.
const HELD: f32 = 2.7;
/// Past this size the full picture is drawn, not the one made for the cabinet.
const FULL_FROM: f32 = 1.5;
const SHADOW_PAD: u32 = 20;
/// Columns in the cabinet's picture before its grain repeats.
const GRAIN_COLS: u32 = 3;
/// The cabinet's side panels.
const SIDE: u32 = 12;
const PLINTH: [u8; 3] = [16, 13, 12];

/// One picture that can stand on the cabinet.
pub struct Piece {
    pub key: &'static str,
    /// Its width in the cabinet's own measure (`Room::k` pixels to one).
    width: f32,
    stand: bool,
    /// Its screens, as parts of the picture: x, y, w, h.
    pub screens: Vec<[f32; 4]>,
    /// Where a name is written on it (the cardboard box's paper label).
    label: Option<[f32; 4]>,
    off: &'static [u8],
    lit: Option<&'static [u8]>,
}

impl Piece {
    /// Its first screen's width over its height.
    pub fn shape(&self) -> f32 {
        let size = png_size(self.off);
        match (self.screens.first(), size) {
            (Some([_, _, w, h]), Some((pw, ph))) => (w * pw as f32) / (h * ph as f32),
            _ => 1.5,
        }
    }
}

/// A PNG's size, from its header.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let at = |i: usize| Some(u32::from_be_bytes(png.get(i..i + 4)?.try_into().ok()?));
    Some((at(16)?, at(20)?))
}

macro_rules! art {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/shelf/", $name, ".png")) as &[u8]
    };
}

fn pictures(key: &str) -> Option<(&'static [u8], Option<&'static [u8]>)> {
    Some(match key {
        "gba" => (art!("gba"), Some(art!("gba_lit"))),
        "pokedaisy" => (art!("pokedaisy"), Some(art!("pokedaisy_lit"))),
        "gb" => (art!("gb"), Some(art!("gb_lit"))),
        "gbc" => (art!("gbc"), Some(art!("gbc_lit"))),
        "nds" => (art!("nds"), Some(art!("nds_lit"))),
        "tg16" => (art!("tg16"), Some(art!("tg16_lit"))),
        "ngp" => (art!("ngp"), Some(art!("ngp_lit"))),
        "gg" => (art!("gg"), Some(art!("gg_lit"))),
        "lynx" => (art!("lynx"), Some(art!("lynx_lit"))),
        "ws" => (art!("ws"), Some(art!("ws_lit"))),
        "pm" => (art!("pm"), Some(art!("pm_lit"))),
        "pico8" => (art!("pico8"), Some(art!("pico8_lit"))),
        "nes" => (art!("nes"), None),
        "snes" => (art!("snes"), None),
        "n64" => (art!("n64"), None),
        "sms" => (art!("sms"), None),
        "md" => (art!("md"), None),
        "md32x" => (art!("md32x"), None),
        "recents" => (art!("recents"), None),
        "favorites" => (art!("favorites"), None),
        "box" => (art!("box"), None),
        _ => return None,
    })
}

/// Every picture there is, read from the baker's table.
pub fn pieces() -> &'static [Piece] {
    static PIECES: OnceLock<Vec<Piece>> = OnceLock::new();
    PIECES.get_or_init(|| {
        include_str!("../../../assets/shelf/shelf.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|line| {
                let mut f = line.split('\t');
                let key = f.next()?;
                let width = f.next()?.parse().ok()?;
                let stand = f.next()? == "1";
                let rect = |s: &str| -> Option<[f32; 4]> {
                    let v: Vec<f32> = s.split(' ').filter_map(|n| n.parse().ok()).collect();
                    v.try_into().ok()
                };
                let screens = f.next()?.split(',').filter_map(rect).collect();
                let label = f.next().and_then(rect);
                let (off, lit) = pictures(key)?;
                Some(Piece {
                    key,
                    width,
                    stand,
                    screens,
                    label,
                    off,
                    lit,
                })
            })
            .collect()
    })
}

/// The piece called `key`, as its place in `pieces`.
pub fn piece_at(key: &str) -> usize {
    pieces()
        .iter()
        .position(|p| p.key == key)
        .expect("a piece in shelf.tsv")
}

/// What stands on the cabinet for a system. One with no picture of its own yet has a
/// cardboard box with its name on, as a collection does.
pub fn piece_for(platform: Platform) -> usize {
    piece_at(match platform {
        Platform::Gba | Platform::Gbav => "gba",
        Platform::Gb => "gb",
        Platform::Gbc => "gbc",
        Platform::Ws => "ws",
        Platform::Lynx => "lynx",
        Platform::Gg => "gg",
        Platform::Ngp => "ngp",
        Platform::Tg16 => "tg16",
        Platform::Pm => "pm",
        Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => "pokedaisy",
        Platform::Nds => "nds",
        Platform::Pico8 => "pico8",
        Platform::Nes => "nes",
        Platform::Snes => "snes",
        Platform::N64 => "n64",
        Platform::Sms => "sms",
        // 32X carts sit on the Genesis shelf: the 32X stands behind it when there are any.
        Platform::Md => "md",
        Platform::Sega32x => "md32x",
    })
}

/// Whether a system sits under a TV: the consoles have the cabinet's lower board.
pub fn is_console(platform: Platform) -> bool {
    matches!(
        platform,
        Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x
    )
}

/// A column of the cabinet: what's on its top and bottom boards.
pub type Column = [Option<usize>; 2];

/// Where everything stands: `first` (Recents and Favorites) in a column of their own, then the
/// handhelds above the consoles, then `last` (the collections). Handhelds with no console under
/// them fill both boards. The numbers are the caller's own, counted over the four in turn.
pub fn arrange(first: usize, handhelds: usize, consoles: usize, last: usize) -> Vec<Column> {
    let pairs = |from: usize, n: usize| -> Vec<Column> {
        (from..from + n)
            .step_by(2)
            .map(|i| [Some(i), (i + 1 < from + n).then_some(i + 1)])
            .collect()
    };
    let mut out = pairs(0, first);
    let (hand, cons) = (first, first + handhelds);
    if consoles == 0 {
        out.extend(pairs(hand, handhelds));
    } else {
        let cols = (handhelds + consoles).div_ceil(2).max(consoles);
        let over = handhelds.min(cols);
        for c in 0..cols {
            let top = (c < over).then_some(hand + c);
            let bottom = match c < consoles {
                true => Some(cons + c),
                false => Some(over + c - consoles)
                    .filter(|i| *i < handhelds)
                    .map(|i| hand + i),
            };
            out.push([top, bottom]);
        }
    }
    out.extend(pairs(cons + consoles, last));
    out
}

/// The cabinet's measures on a screen.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Room {
    pub w: u32,
    pub h: u32,
    pub pitch: u32,
    /// Pixels to one of a piece's own measure.
    pub k: f32,
    /// The top face of each board.
    pub boards: [u32; 2],
    /// A board's front edge, which the plates are on.
    pub edge: u32,
    /// Where the footer starts.
    pub foot: u32,
    /// The middle of the line that names the chosen one.
    pub name_y: f32,
}

impl Room {
    pub fn of(canvas: Canvas) -> Room {
        let (w, h) = (canvas.w as u32, canvas.h as u32);
        let foot = h - MOUTH_H as u32;
        // The name's line, under the lower board.
        let under = (h as f32 * 0.054).round().clamp(26.0, 36.0);
        let edge = (h as f32 * 0.034).round().clamp(18.0, 24.0);
        let low = foot as f32 - under - edge;
        // The upper board leaves both cubbies the same height.
        let high = ((low - edge) / 2.0).round();
        let three = match w >= 800 {
            true => 0.3125,
            false => 0.2875,
        };
        let pitch = (w.min(h * 3 / 2) as f32 * three / 2.0).round() as u32 * 2;
        let k = (pitch as f32 / 205.0).min(high / 213.0);
        Room {
            w,
            h,
            pitch,
            k,
            boards: [high as u32, low as u32],
            edge: edge as u32,
            foot,
            name_y: foot as f32 - under / 2.0,
        }
    }

    fn cubby(&self, row: usize) -> (u32, u32) {
        match row {
            0 => (0, self.boards[0]),
            _ => (self.boards[0] + self.edge, self.boards[1]),
        }
    }

    /// How wide a piece is when it's chosen: the widest are held to their cubby.
    fn chosen_w(&self, p: &Piece) -> f32 {
        (p.width * self.k * NEAR).min(self.pitch as f32 - 10.0)
    }

    fn stand_h(&self) -> f32 {
        (7.0 * self.k / 0.9).round()
    }

    /// The column in the middle of the screen when column `at` is chosen: a cabinet that fits
    /// stands still.
    pub fn camera(&self, columns: usize, at: usize) -> f32 {
        let all = columns as u32 * self.pitch + 2 * SIDE;
        match all <= self.w {
            true => (columns as f32 - 1.0) / 2.0,
            false => at as f32,
        }
    }
}

/// A picture and its size.
#[derive(Clone, Default)]
pub struct Face {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// A piece at the size it stands on the cabinet.
pub struct Standing {
    pub off: Face,
    /// The same in black, which the piece is dimmed with.
    pub black: Face,
    pub shadow: Face,
    pub lit: Option<Face>,
}

/// The cabinet's pictures for a screen, made off the frame's thread.
pub struct CabinetArt {
    pub room: Room,
    /// Three columns of it in the half light, and the same three with their lamps on.
    pub plain: Face,
    pub bright: Face,
    /// The wall to its left and right, with its side panel.
    pub walls: [Face; 2],
    pub stand: Face,
    /// By `pieces`' order.
    pub pieces: Vec<Standing>,
}

impl CabinetArt {
    pub fn build(room: Room) -> CabinetArt {
        let grain = Grain::new();
        let (plain, bright) = columns(&room, &grain);
        CabinetArt {
            room,
            plain,
            bright,
            walls: [wall(&room, &grain, true), wall(&room, &grain, false)],
            stand: stand(&room),
            pieces: pieces().iter().map(|p| standing(p, &room)).collect(),
        }
    }
}

/// A piece's whole picture, off and what goes over its lit screen, for holding it up.
pub fn full_faces(piece: usize) -> Option<(Face, Option<Face>)> {
    let p = pieces().get(piece)?;
    Some((face_of(p.off)?, p.lit.and_then(face_of)))
}

fn face_of(png: &[u8]) -> Option<Face> {
    let (rgba, w, h) = crate::art::decode_png_bytes(png)?;
    Some(Face { w, h, rgba })
}

fn standing(p: &Piece, room: &Room) -> Standing {
    let Some(off) = face_of(p.off) else {
        let none = Face::default;
        return Standing {
            off: none(),
            black: none(),
            shadow: none(),
            lit: None,
        };
    };
    let w = room.chosen_w(p).round().max(1.0) as u32;
    let h = (w * off.h).div_ceil(off.w).max(1);
    let off = shrink(&off, w, h);
    let mut black = off.clone();
    for px in black.rgba.chunks_exact_mut(4) {
        px[..3].fill(0);
    }
    Standing {
        shadow: shadow(&off),
        lit: p.lit.and_then(face_of).map(|f| shrink(&f, w, h)),
        black,
        off,
    }
}

/// `src` at `w` x `h`, each pixel the average of those it covers, clear ones not counted.
pub fn shrink(src: &Face, w: u32, h: u32) -> Face {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let spans = |n: u32, of: u32| -> Vec<Vec<(usize, f32)>> {
        let step = of as f32 / n as f32;
        (0..n)
            .map(|i| {
                let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
                (a as u32..(b.ceil() as u32).min(of))
                    .map(|s| {
                        (
                            s as usize,
                            (b.min(s as f32 + 1.0) - a.max(s as f32)).max(0.0),
                        )
                    })
                    .collect()
            })
            .collect()
    };
    let (xs, ys) = (spans(w, src.w), spans(h, src.h));
    for (y, rows) in ys.iter().enumerate() {
        for (x, cols) in xs.iter().enumerate() {
            let (mut sum, mut alpha, mut area) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for &(sy, wy) in rows {
                for &(sx, wx) in cols {
                    let px = &src.rgba[(sy * src.w as usize + sx) * 4..][..4];
                    let part = wx * wy;
                    let a = px[3] as f32 * part;
                    area += part;
                    alpha += a;
                    for (s, c) in sum.iter_mut().zip(px) {
                        *s += *c as f32 * a;
                    }
                }
            }
            if alpha > 0.0 {
                let to = &mut rgba[(y * w as usize + x) * 4..][..4];
                for (t, s) in to.iter_mut().zip(sum) {
                    *t = (s / alpha).round() as u8;
                }
                to[3] = (alpha / area).round() as u8;
            }
        }
    }
    Face { w, h, rgba }
}

/// The soft shadow a piece throws on the back of its cubby, `SHADOW_PAD` wider all round.
fn shadow(of: &Face) -> Face {
    let (w, h) = (of.w + 2 * SHADOW_PAD, of.h + 2 * SHADOW_PAD);
    let mut a = vec![0.0f32; (w * h) as usize];
    for y in 0..of.h {
        for x in 0..of.w {
            let at = ((y + SHADOW_PAD) * w + x + SHADOW_PAD) as usize;
            a[at] = of.rgba[((y * of.w + x) * 4 + 3) as usize] as f32 * 0.59;
        }
    }
    for _ in 0..3 {
        a = blur_rows(&a, w as usize, 6);
        a = turned(
            &blur_rows(&turned(&a, w as usize), h as usize, 6),
            h as usize,
        );
    }
    let rgba = a.iter().flat_map(|v| [0, 0, 0, v.round() as u8]).collect();
    Face { w, h, rgba }
}

/// Each row of `a` averaged over `r` either side.
fn blur_rows(a: &[f32], w: usize, r: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(a.len());
    let span = (2 * r + 1) as f32;
    for row in a.chunks_exact(w) {
        let mut sum: f32 = row.iter().take(r).sum();
        for x in 0..w {
            sum += row.get(x + r).copied().unwrap_or(0.0);
            if x > r {
                sum -= row[x - r - 1];
            }
            out.push((sum / span).max(0.0));
        }
    }
    out
}

fn turned(a: &[f32], w: usize) -> Vec<f32> {
    let h = a.len() / w;
    (0..w)
        .flat_map(|x| (0..h).map(move |y| a[y * w + x]))
        .collect()
}

type Rgb = [f32; 3];

/// The shelf's own wood: the clear strip along the top of the default wallpaper.
struct Grain {
    px: Vec<Rgb>,
}

const GRAIN_W: u32 = 720;
const GRAIN_H: u32 = 52;

impl Grain {
    fn new() -> Grain {
        let px = match crate::backdrop::default_background() {
            Some(rgba) => rgba
                .chunks_exact(4)
                .skip((GRAIN_W * 2) as usize)
                .take((GRAIN_W * GRAIN_H) as usize)
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                .collect(),
            None => vec![[70.0, 42.0, 34.0]; (GRAIN_W * GRAIN_H) as usize],
        };
        Grain { px }
    }

    /// The wood at a spot, its strips laid one under another, every other one turned over.
    fn at(&self, x: u32, y: u32, first: u32, bright: f32) -> Rgb {
        let strip = first + y / GRAIN_H;
        let mut sy = y % GRAIN_H;
        if strip % 2 == 1 {
            sy = GRAIN_H - 1 - sy;
        }
        let mut sx = x % (2 * GRAIN_W);
        if sx >= GRAIN_W {
            sx = 2 * GRAIN_W - 1 - sx;
        }
        if (strip / 2) % 2 == 1 {
            sx = GRAIN_W - 1 - sx;
        }
        self.px[(sy * GRAIN_W + sx) as usize].map(|c| c * bright)
    }

    /// The same along an upright, its grain running up.
    fn up(&self, x: u32, y: u32) -> Rgb {
        self.at(y, x * 5, 2, 0.70)
    }
}

fn over(under: Rgb, ink: Rgb, a: f32) -> Rgb {
    [0, 1, 2].map(|i| under[i] + (ink[i] - under[i]) * a)
}

const BLACK: Rgb = [0.0; 3];

/// How much of a blurred edge has passed by `d` pixels in, for a blur of `s`.
fn past(d: f32, s: f32) -> f32 {
    1.0 / (1.0 + (-1.7 * d / s).exp())
}

fn put(rgba: &mut Vec<u8>, c: Rgb) {
    rgba.extend(c.map(|v| v.round().clamp(0.0, 255.0) as u8));
    rgba.push(255);
}

/// The lamp over a cubby, `x` and `y` in it: a cone from the top and a pool on the board.
fn lamp(x: f32, y: f32, w: f32, h: f32) -> f32 {
    let off = x - w / 2.0;
    let cone = (1.0 - off.abs() / (w * 0.22 + y * 0.55))
        .clamp(0.0, 1.0)
        .powf(1.3);
    let fall = (1.15 - y / h * 0.75).clamp(0.0, 1.0);
    let pool = (-((off / (w * 0.42)).powi(2) + ((y - h) / (h * 0.16)).powi(2))).exp();
    (cone * fall * 0.75 + pool * 0.55).clamp(0.0, 1.0)
}

const LAMP: Rgb = [150.0, 112.0, 62.0];
/// What light there is in a cubby whose lamp is off.
const HALF_LIGHT: f32 = 0.16;

/// `GRAIN_COLS` columns of the cabinet, dark and lit.
fn columns(room: &Room, grain: &Grain) -> (Face, Face) {
    let (w, h) = (room.pitch * GRAIN_COLS, room.foot);
    let (mut plain, mut bright) = (Vec::new(), Vec::new());
    let end = room.boards[1] + room.edge;
    for y in 0..h {
        for x in 0..w {
            let along = x % room.pitch;
            let mut c = grain.at(x, y, 0, 0.40);
            let mut glow = 0.0;
            for row in 0..2 {
                let (top, board) = room.cubby(row);
                let d = y as f32 - top as f32;
                // The dark under what's above, and the shadow the board throws.
                c = over(c, BLACK, 0.47 * past(26.0 - d, 14.0) * past(d, 14.0));
                if row == 1 {
                    c = over(c, BLACK, 0.67 * past(14.0 - d, 7.0) * past(d, 7.0));
                }
                if (top..board).contains(&y) {
                    glow = lamp(along as f32, d, room.pitch as f32, (board - top) as f32);
                }
                // The board: its top face, then its front edge.
                if (board - 6..board).contains(&y) {
                    c = grain.at(x, y + 6 - board, 3, 0.62);
                }
                if (board..board + room.edge).contains(&y) {
                    c = match y - board {
                        0 => [214.0, 168.0, 120.0],
                        n if n + 2 >= room.edge => [30.0, 16.0, 8.0],
                        n => grain.at(x, n, 1, 0.92),
                    };
                }
            }
            if y >= end {
                c = PLINTH.map(f32::from);
            } else {
                // The uprights stand half in each column.
                let left = (along + 4) % room.pitch;
                c = match left {
                    0 => [150.0, 110.0, 78.0],
                    1..=6 => grain.up(left, y),
                    7 | 8 => [14.0, 8.0, 5.0],
                    _ => c,
                };
            }
            let add = |k: f32| [0, 1, 2].map(|i| c[i] + LAMP[i] * glow * k);
            put(&mut plain, add(HALF_LIGHT));
            put(&mut bright, add(HALF_LIGHT + 1.0));
        }
    }
    let face = |rgba| Face { w, h, rgba };
    (face(plain), face(bright))
}

/// The wall beside the cabinet and its side panel: `left` of it, or right.
fn wall(room: &Room, grain: &Grain, left: bool) -> Face {
    let (w, h) = (room.w / 2 + SIDE, room.foot);
    let mut rgba = Vec::new();
    let end = room.boards[1] + room.edge;
    for y in 0..h {
        let t = y as f32 / h as f32;
        for x in 0..w {
            // `d` out from the cabinet's inside edge.
            let d = if left { w - 1 - x } else { x };
            let c = if d < SIDE {
                let n = if left { SIDE - 1 - d } else { d };
                match n {
                    _ if y >= end => PLINTH.map(f32::from),
                    0 => [150.0, 110.0, 78.0],
                    n if n + 2 >= SIDE => [14.0, 8.0, 5.0],
                    n => grain.up(n, y),
                }
            } else {
                let stripe = if (x / 18) % 2 == 1 { 3.0 } else { 0.0 };
                let c = over([44.0, 48.0, 60.0], [26.0, 28.0, 36.0], t).map(|v| v + stripe);
                let reach = if left { 6.0 } else { 26.0 };
                over(c, BLACK, 0.59 * past(reach - (d - SIDE) as f32, 16.0))
            };
            put(&mut rgba, c);
        }
    }
    Face { w, h, rgba }
}

/// A handheld's display stand, seen from the front: drawn as wide as what's on it needs.
fn stand(room: &Room) -> Face {
    let (w, h) = (128u32, room.stand_h() as u32);
    let mut rgba = Vec::new();
    for y in 0..h {
        let inset = 6.0 * (1.0 - (y as f32 + 0.5) / h as f32);
        for x in 0..w {
            let from_end = (x.min(w - 1 - x)) as f32 + 0.5;
            let a = (from_end - inset + 0.5).clamp(0.0, 1.0);
            let c: [u8; 3] = if y == 0 {
                [130, 130, 144]
            } else {
                [34, 34, 40]
            };
            rgba.extend(c);
            rgba.push((a * 255.0) as u8);
        }
    }
    Face { w, h, rgba }
}

fn line(text: &str, px: f32, tracking: f32) -> Layout {
    Layout {
        lines: vec![text.to_uppercase()],
        px,
        tracking,
    }
}

/// `name` cut short with dots if it's wider than `max`.
fn cut_to(name: &str, px: f32, tracking: f32, max: f32) -> String {
    let Some(font) = text::label_font() else {
        return name.to_string();
    };
    let fits = |s: &str| text::line_width(font, &s.to_uppercase(), px, tracking) <= max;
    if fits(name) {
        return name.to_string();
    }
    let chars: Vec<char> = name.chars().collect();
    (1..chars.len())
        .rev()
        .map(|n| format!("{}...", chars[..n].iter().collect::<String>().trim_end()))
        .find(|s| fits(s))
        .unwrap_or_default()
}

/// The brass plate under a piece.
pub fn plate_face(room: &Room, name: &str) -> Face {
    let px = (10.0 * room.k / 0.9).floor().max(9.0);
    let name = cut_to(name, px, 1.0, room.pitch as f32 - 36.0);
    let layout = line(&name, px, 1.0);
    let ink = text::label_font().map_or(0.0, |f| text::line_width(f, &layout.lines[0], px, 1.0));
    let (w, h) = (ink.ceil() as u32 + 14, room.edge - 5);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let rim = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            let corner = (x == 0 || x == w - 1) && (y == 0 || y == h - 1);
            rgba.extend(match (rim, y) {
                (true, _) => [70u8, 50, 18],
                (_, 1) => [226, 196, 120],
                _ => [150, 118, 52],
            });
            rgba.push(if corner { 90 } else { 255 });
        }
    }
    text::draw_centred(&mut rgba, w, h, &layout, [40, 26, 8]);
    Face { w, h, rgba }
}

/// The line that names the chosen shelf and says how many games it has.
pub fn name_face(room: &Room, name: &str, count: &str) -> Face {
    let px = (15.0 * (room.h as f32 / 480.0 * 0.9).max(1.0)).floor();
    let room_for = room.w as f32 - 40.0;
    let after = format!("  ·  {count}");
    let taken =
        text::label_font().map_or(0.0, |f| text::line_width(f, &after.to_uppercase(), px, 2.4));
    let name = cut_to(name, px, 2.4, room_for - taken);
    let layout = line(&format!("{name}{after}"), px, 2.4);
    let ink = text::label_font().map_or(0.0, |f| text::line_width(f, &layout.lines[0], px, 2.4));
    let (w, h) = (ink.ceil() as u32 + 4, (px * 1.6).ceil() as u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    text::draw_centred(&mut rgba, w, h, &layout, [255, 255, 255]);
    Face { w, h, rgba }
}

const PEN: [u8; 3] = [0x22, 0x30, 0x6a];

/// A name written by hand on the box's paper label, big enough to hold the box up with.
pub fn label_face(name: &str) -> Face {
    let (w, h) = (280u32, 116u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let Some(hand) = crate::hand::hand_font() else {
        return Face { w, h, rgba };
    };
    let words: Vec<&str> = name.split_whitespace().collect();
    let two = |i: usize| vec![words[..i].join(" "), words[i..].join(" ")];
    let fits = |lines: &[String], px: f32| {
        lines
            .iter()
            .all(|l| hand.line_width(l, px) <= w as f32 - 16.0)
            && hand.line_height(px) * lines.len() as f32 <= h as f32 - 10.0
    };
    let mut ways = vec![vec![words.join(" ")]];
    ways.extend((1..words.len()).map(two));
    let best = (14..=66)
        .rev()
        .map(|px| px as f32)
        .find_map(|px| ways.iter().find(|l| fits(l, px)).map(|l| (l.clone(), px)));
    let (lines, px) = best.unwrap_or_else(|| (vec![name.to_string()], 14.0));
    let ink = hand.coverage(w, h, &lines, px);
    let inked = |y: &usize| {
        ink[y * w as usize..(y + 1) * w as usize]
            .iter()
            .any(|&a| a > 0)
    };
    let top = (0..h as usize).find(inked).unwrap_or(0);
    let end = (0..h as usize).rfind(inked).map_or(h as usize, |y| y + 1);
    // Centred on what's written, tails and all, so it doesn't sit low on the paper.
    let down = (h as usize - (end - top)) / 2;
    for (y, row) in rgba.chunks_exact_mut(w as usize * 4).enumerate() {
        let from = (y + top)
            .checked_sub(down)
            .filter(|from| *from < h as usize);
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            px[..3].copy_from_slice(&PEN);
            px[3] = from.map_or(0, |from| ink[from * w as usize + x]);
        }
    }
    Face { w, h, rgba }
}

/// A picture on the graphics chip, and its size.
pub type Tex = (TexId, u32, u32);

#[derive(Copy, Clone, Debug)]
pub struct StandingFaces {
    pub off: Tex,
    pub black: Tex,
    pub shadow: Tex,
    pub lit: Option<Tex>,
}

/// `CabinetArt`, uploaded.
#[derive(Clone, Debug)]
pub struct CabinetFaces {
    pub room: Room,
    pub plain: TexId,
    pub bright: TexId,
    pub walls: [Tex; 2],
    pub stand: TexId,
    pub pieces: Vec<StandingFaces>,
}

/// One thing standing on the cabinet.
#[derive(Copy, Clone, Debug)]
pub struct Item {
    pub piece: usize,
    pub plate: Tex,
    pub name: Tex,
    /// The name written on its paper label, for a box.
    pub label: Option<TexId>,
}

/// What's on a lit screen: a picture and the part of it shown, or none, a blank lit screen.
pub type Shown = Option<(TexId, [f32; 4])>;

pub struct CabinetView<'a> {
    pub canvas: Canvas,
    pub faces: &'a CabinetFaces,
    pub items: &'a [Item],
    pub columns: &'a [Column],
    /// The column in the middle of the screen, between two while it moves.
    pub camera: f32,
    /// How lit each item is, 0 to 1.
    pub glow: &'a [f32],
    /// Which item's screens show `screens`; another lit one's are blank.
    pub on: Option<usize>,
    pub screens: [Shown; 2],
    /// The item being picked up or put down, and how far along: 0 on its stand, 1 gone and its
    /// shelf in view.
    pub held: Option<(usize, f32)>,
    /// The held one's whole picture and what goes over its screen, once they're ready.
    pub full: Option<(Tex, Option<Tex>)>,
    /// Whether the chosen one's name is under the shelves: not behind a menu.
    pub captions: bool,
}

/// How far a shelf still has to rise into place when its system is `p` of the way there.
pub fn shelf_rise(p: f32) -> f32 {
    ((1.0 - shelf_in(p)) * 70.0).round()
}

fn shelf_in(p: f32) -> f32 {
    ease(((p - 0.30) / 0.60).clamp(0.0, 1.0))
}

const WARM: [f32; 3] = [0.90, 0.89, 0.85];

impl CabinetView<'_> {
    /// The room down to the footer, over the shelf when something's in hand. The footer is
    /// drawn after it, over whatever goes down past it.
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let room = &self.faces.room;
        let p = self.held.map_or(0.0, |(_, p)| p.clamp(0.0, 1.0));
        let away = ease(p);
        let there = 1.0 - shelf_in(p);
        if p > 0.0 {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas.w,
                h: self.canvas.h,
                colour: [0.03, 0.024, 0.024, there],
            });
        }
        let drop = (away * 150.0).round();
        let alpha = there * (1.0 - 0.75 * away);
        if alpha > 0.0 {
            self.furniture(drop, alpha, out);
            self.stands(drop, alpha, out);
        }
        if let Some((item, p)) = self.held.filter(|(_, p)| *p > 0.0) {
            self.in_hand(item, p, out);
        }
        let named = (1.0 - p * 3.0).max(0.0);
        if named > 0.0 && self.captions {
            for (item, glow) in self.items.iter().zip(self.glow) {
                let (tex, w, h) = item.name;
                let a = named * (glow * 2.0 - 1.0).max(0.0);
                let x = self.canvas.centred(w as f32);
                let y = room.name_y - h as f32 / 2.0;
                push(out, tex, [x.round(), y.round(), w as f32, h as f32], a);
            }
        }
    }

    /// The left edge of a column on the screen.
    fn column_x(&self, column: f32) -> f32 {
        let pitch = self.faces.room.pitch as f32;
        (self.canvas.w / 2.0 + (column - self.camera - 0.5) * pitch).round()
    }

    fn placed(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        self.columns.iter().enumerate().flat_map(|(c, column)| {
            column
                .iter()
                .enumerate()
                .filter_map(move |(r, item)| item.map(|i| (i, c, r)))
        })
    }

    fn glow_of(&self, item: usize) -> f32 {
        self.glow.get(item).copied().unwrap_or(0.0)
    }

    fn furniture(&self, drop: f32, alpha: f32, out: &mut Vec<Draw>) {
        let room = &self.faces.room;
        let (pitch, foot) = (room.pitch as f32, room.foot as f32);
        let part = 1.0 / GRAIN_COLS as f32;
        let end = self.column_x(self.columns.len() as f32);
        for (i, (tex, w, h)) in self.faces.walls.iter().enumerate() {
            let x = match i {
                0 => self.column_x(0.0) - *w as f32,
                _ => end,
            };
            if x < self.canvas.w && x + *w as f32 > 0.0 {
                push(out, *tex, [x, drop, *w as f32, *h as f32], alpha);
            }
        }
        for (c, column) in self.columns.iter().enumerate() {
            let x = self.column_x(c as f32);
            if x >= self.canvas.w || x + pitch <= 0.0 {
                continue;
            }
            let u = (c as u32 % GRAIN_COLS) as f32 * part;
            out.push(Draw::Part {
                x,
                y: drop,
                w: pitch,
                h: foot,
                tex: self.faces.plain,
                alpha,
                uv: [u, 0.0, part, 1.0],
            });
            for (r, item) in column.iter().enumerate() {
                let glow = item.map_or(0.0, |i| self.glow_of(i));
                if glow > 0.0 {
                    let (top, board) = room.cubby(r);
                    let (top, tall) = (top as f32, (board - top) as f32);
                    out.push(Draw::Part {
                        x,
                        y: top + drop,
                        w: pitch,
                        h: tall,
                        tex: self.faces.bright,
                        alpha: alpha * glow,
                        uv: [u, top / foot, part, tall / foot],
                    });
                }
            }
        }
    }

    /// A piece's box on the cabinet at `size` (1 as it stands unchosen), `lift` off its stand.
    fn place(&self, piece: usize, c: usize, r: usize, size: f32, lift: f32) -> [f32; 4] {
        let room = &self.faces.room;
        let (_, w, h) = self.faces.pieces[piece].off;
        let by = size / NEAR;
        let (w, h) = (w as f32 * by, h as f32 * by);
        let stand = match pieces()[piece].stand {
            true => room.stand_h(),
            false => -2.0,
        };
        let middle = self.column_x(c as f32) + room.pitch as f32 / 2.0;
        [
            middle - w / 2.0,
            room.boards[r] as f32 - stand - lift - h,
            w,
            h,
        ]
    }

    /// Where a chosen piece is, before it's picked up.
    fn chosen(&self, piece: usize, c: usize, r: usize, glow: f32) -> [f32; 4] {
        let lift = LIFT * glow * self.faces.room.k / 0.9;
        self.place(piece, c, r, 1.0 + (NEAR - 1.0) * glow, lift)
    }

    fn stands(&self, drop: f32, alpha: f32, out: &mut Vec<Draw>) {
        let room = &self.faces.room;
        let mut placed: Vec<_> = self
            .placed()
            .filter(|(_, c, _)| {
                let x = self.column_x(*c as f32);
                x < self.canvas.w + 40.0 && x + room.pitch as f32 > -40.0
            })
            .collect();
        // The chosen one last, over its neighbours.
        placed.sort_by(|a, b| self.glow_of(a.0).total_cmp(&self.glow_of(b.0)));
        for (i, c, r) in placed {
            let Some(item) = self.items.get(i) else {
                continue;
            };
            let glow = self.glow_of(i);
            let board = room.boards[r] as f32 + drop;
            let middle = self.column_x(c as f32) + room.pitch as f32 / 2.0;
            let (tex, w, h) = item.plate;
            let (w, h) = (w as f32, h as f32);
            let y = board + (room.edge as f32 - h) / 2.0;
            push(
                out,
                tex,
                [(middle - w / 2.0).round(), y.round(), w, h],
                alpha,
            );
            let rest = self.place(item.piece, c, r, 1.0, 0.0);
            if pieces()[item.piece].stand {
                let half = (rest[2] * 0.30).max(18.0) + 3.0;
                let h = room.stand_h();
                let at = [middle - half, board - h, half * 2.0, h];
                push(out, self.faces.stand, at, alpha);
            }
            if self.held.is_some_and(|(held, p)| held == i && p > 0.0) {
                continue;
            }
            let mut at = self.chosen(item.piece, c, r, glow);
            if glow <= 0.0 {
                at = [at[0].round(), at[1].round(), at[2], at[3]];
            }
            at[1] += drop;
            let deep = [5.0 + 6.0 * glow, 7.0 + 11.0 * glow];
            self.shadow(item.piece, at, deep, alpha, out);
            let faces = &self.faces.pieces[item.piece];
            if glow < 1.0 {
                push(out, faces.black.0, at, alpha);
            }
            push(out, faces.off.0, at, alpha * (DIM + (1.0 - DIM) * glow));
            self.dress(i, item, at, faces.lit, glow, alpha, out);
        }
    }

    fn shadow(&self, piece: usize, at: [f32; 4], by: [f32; 2], alpha: f32, out: &mut Vec<Draw>) {
        let faces = &self.faces.pieces[piece];
        let pad = SHADOW_PAD as f32 * at[2] / faces.off.1.max(1) as f32;
        let [x, y, w, h] = at;
        let box_ = [
            x - pad + by[0],
            y - pad + by[1],
            w + 2.0 * pad,
            h + 2.0 * pad,
        ];
        push(out, faces.shadow.0, box_, alpha);
    }

    /// What's on top of a piece: the name on its label, and its screens lit by `glow`.
    #[allow(clippy::too_many_arguments)]
    fn dress(
        &self,
        i: usize,
        item: &Item,
        at: [f32; 4],
        lit: Option<Tex>,
        glow: f32,
        alpha: f32,
        out: &mut Vec<Draw>,
    ) {
        let piece = &pieces()[item.piece];
        let part = |r: &[f32; 4]| {
            [
                at[0] + r[0] * at[2],
                at[1] + r[1] * at[3],
                r[2] * at[2],
                r[3] * at[3],
            ]
        };
        if let (Some(r), Some(tex)) = (&piece.label, item.label) {
            let [x, y, w, h] = part(r);
            out.push(Draw::Turned {
                x,
                y,
                w,
                h,
                tex,
                alpha: alpha * (DIM + (1.0 - DIM) * glow),
                turn: -0.035,
            });
        }
        if glow <= 0.0 || piece.screens.is_empty() {
            return;
        }
        for (n, r) in piece.screens.iter().enumerate() {
            let [x, y, w, h] = part(r);
            let a = alpha * glow;
            match self.screens.get(n).copied().flatten() {
                Some((tex, uv)) if self.on == Some(i) => out.push(Draw::Part {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    alpha: a,
                    uv,
                }),
                _ => out.push(Draw::Rect {
                    x,
                    y,
                    w,
                    h,
                    colour: [WARM[0], WARM[1], WARM[2], a * 0.55],
                }),
            }
        }
        if let Some((tex, ..)) = lit {
            push(out, tex, at, alpha * glow);
        }
    }

    /// The system picked up: toward you and to the middle, then down out of sight.
    fn in_hand(&self, i: usize, p: f32, out: &mut Vec<Draw>) {
        let (Some(item), Some((_, c, r))) =
            (self.items.get(i), self.placed().find(|(n, ..)| *n == i))
        else {
            return;
        };
        let foot = self.faces.room.foot as f32;
        let up = ease((p / 0.62).min(1.0));
        let down = ease(((p - 0.55) / 0.45).clamp(0.0, 1.0));
        let from = self.chosen(item.piece, c, r, 1.0);
        // A tall one isn't held closer than the screen has room for.
        let most = (foot * 0.86 / from[3]).min(self.canvas.w * 0.74 / from[2]);
        let near = (HELD / NEAR).min(most).max(1.0);
        let size = 1.0 + (near - 1.0) * up + 0.18 * down;
        let (w, h) = (from[2] * size, from[3] * size);
        let mid = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let x = mid(from[0] + from[2] / 2.0, self.canvas.w / 2.0, up);
        let gone = foot * 0.5 + h * 0.5 + 24.0;
        let y = mid(from[1] + from[3] / 2.0, foot * 0.5, up) + gone * down.powf(1.5);
        let at = [x - w / 2.0, y - h / 2.0, w, h];
        self.shadow(item.piece, at, [11.0 * size, 18.0 * size], 1.0, out);
        let faces = &self.faces.pieces[item.piece];
        let (off, lit) = match self.full {
            Some((off, lit)) if size * NEAR >= FULL_FROM => (off, lit),
            _ => (faces.off, faces.lit),
        };
        push(out, off.0, at, 1.0);
        self.dress(i, item, at, lit, 1.0, 1.0, out);
    }
}

/// Move everything in `draws` down by `by`.
pub fn lower(draws: &mut [Draw], by: f32) {
    for d in draws {
        match d {
            Draw::Rect { y, .. }
            | Draw::Tex { y, .. }
            | Draw::Part { y, .. }
            | Draw::Turned { y, .. } => *y += by,
            Draw::Quad { corners, .. } => corners.iter_mut().for_each(|c| c[1] += by),
            Draw::Paper { pivot, .. } => pivot[1] += by,
            Draw::Game | Draw::Shot { .. } | Draw::Capture => {}
        }
    }
}

fn push(out: &mut Vec<Draw>, tex: TexId, [x, y, w, h]: [f32; 4], alpha: f32) {
    if alpha > 0.0 {
        out.push(Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas(w: f32, h: f32) -> Canvas {
        Canvas { w, h }
    }

    #[test]
    fn every_system_has_something_to_stand_on_the_cabinet() {
        for p in Platform::ALL {
            let piece = &pieces()[piece_for(p)];
            assert!(face_of(piece.off).is_some(), "{p:?}");
            assert_eq!(piece.lit.is_some(), !piece.screens.is_empty(), "{p:?}");
            if piece.key == "box" {
                assert!(piece.label.is_some());
            }
        }
    }

    #[test]
    fn handhelds_stand_over_the_consoles_and_fill_in_round_them() {
        // Recents and Favorites, five handhelds, two consoles, one collection.
        assert_eq!(
            arrange(2, 5, 2, 1),
            vec![
                [Some(0), Some(1)],
                [Some(2), Some(7)],
                [Some(3), Some(8)],
                [Some(4), Some(6)],
                [Some(5), None],
                [Some(9), None],
            ]
        );
        // No consoles: the handhelds have both boards.
        assert_eq!(
            arrange(0, 3, 0, 0),
            vec![[Some(0), Some(1)], [Some(2), None]]
        );
        // More consoles than handhelds: they keep the lower board.
        assert_eq!(
            arrange(0, 1, 3, 0),
            vec![[Some(0), Some(1)], [None, Some(2)], [None, Some(3)]]
        );
    }

    #[test]
    fn everything_arranged_is_there_once() {
        for first in 0..3 {
            for hand in 0..14 {
                for cons in 0..7 {
                    for last in 0..4 {
                        let mut seen: Vec<usize> = arrange(first, hand, cons, last)
                            .into_iter()
                            .flatten()
                            .flatten()
                            .collect();
                        seen.sort_unstable();
                        let all: Vec<usize> = (0..first + hand + cons + last).collect();
                        assert_eq!(seen, all, "{first} {hand} {cons} {last}");
                    }
                }
            }
        }
    }

    /// Nothing on the cabinet is wider than its cubby or taller than it, on any handheld.
    #[test]
    fn every_piece_fits_its_cubby_on_every_screen() {
        for (w, h) in [
            (720.0, 480.0),
            (640.0, 480.0),
            (800.0, 600.0),
            (800.0, 720.0),
        ] {
            let room = Room::of(canvas(w, h));
            for p in pieces() {
                let (_, pw, ph) = crate::art::decode_png_bytes(p.off).unwrap();
                let wide = room.chosen_w(p);
                let tall = wide * ph as f32 / pw as f32 + room.stand_h() + LIFT * room.k / 0.9;
                assert!(wide <= room.pitch as f32 - 8.0, "{} {w}x{h}: {wide}", p.key);
                let (top, board) = room.cubby(1);
                assert!(tall <= (board - top) as f32, "{} {w}x{h}: {tall}", p.key);
            }
            assert!(3 * room.pitch <= room.w, "{w}x{h}: three columns show");
        }
    }

    #[test]
    fn a_cabinet_that_fits_the_screen_stands_still() {
        let room = Room::of(Canvas::FRAMED);
        assert_eq!(room.camera(3, 0), room.camera(3, 2));
        assert_eq!(room.camera(5, 4), 4.0);
    }

    #[test]
    fn a_long_name_is_cut_to_its_plate() {
        let room = Room::of(Canvas::FRAMED);
        let plate = plate_face(&room, "A collection with a very long name indeed");
        assert!(plate.w < room.pitch, "{}", plate.w);
    }
}
