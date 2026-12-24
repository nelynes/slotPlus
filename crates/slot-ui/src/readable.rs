//! An achievement list made easy to read. Y on a printed list sends the paper
//! away and shows this instead: large plain type on a dark screen, one achievement to a
//! block, with its badge in colour, its points and whether it's been earned.

use crate::lang::{t, tf};
use crate::printout::{PrintList, PrintRow};
use crate::quick_menu::print_easy_back_legends;
use crate::text::{self, Layout};
use crate::UndoFace;

pub const W: usize = 640;
pub const H: usize = 480;
const SIDE: usize = 28;
const BADGE: usize = 64;
const TEXT_X: usize = SIDE + BADGE + 18;
const TEXT_W: usize = W - TEXT_X - SIDE;
/// The game's name and the tally above the list, and the legends below it.
const HEAD_H: usize = 64;
const FOOT_H: usize = 40;
pub const VIEW_TOP: usize = HEAD_H;
pub const VIEW_H: usize = H - HEAD_H - FOOT_H;
const GAP: usize = 22;
const TITLE_PX: f32 = 26.0;
const BODY_PX: f32 = 21.0;
const META_PX: f32 = 18.0;

const BACK: [u8; 3] = [18, 19, 24];
const INK: [u8; 3] = [244, 244, 240];
const SOFT: [u8; 3] = [196, 198, 206];
const DIM: [u8; 3] = [150, 153, 164];
const GOLD: [u8; 3] = [246, 204, 92];
const RULE: [u8; 3] = [44, 46, 56];

struct Block {
    top: usize,
    h: usize,
    title: Vec<String>,
    body: Vec<String>,
    meta: String,
    earned: bool,
    badge: Option<Vec<u8>>,
}

/// The list laid out at the readable size, drawn a screen at a time.
pub struct Readable {
    game: String,
    tally: String,
    blocks: Vec<Block>,
    height: usize,
    legends: Vec<(UndoFace, usize)>,
}

impl Readable {
    pub fn new(list: &PrintList) -> Readable {
        let font = text::label_font();
        let wrap = |s: &str, px: f32| match font {
            Some(f) => text::wrap_plain(f, s, px, TEXT_W as f32),
            None => vec![s.to_string()],
        };
        let line_h = |px: f32| match font {
            Some(f) => text::lines_height(f, px, 1).ceil() as usize,
            None => px as usize,
        };
        let mut blocks = Vec::new();
        let mut y = GAP / 2;
        for row in &list.rows {
            let title = wrap(&row.title, TITLE_PX);
            let body = wrap(&row.description, BODY_PX);
            let meta = meta(row);
            let text_h = title.len() * line_h(TITLE_PX)
                + 4
                + body.len() * line_h(BODY_PX)
                + 6
                + line_h(META_PX);
            let h = text_h.max(BADGE);
            blocks.push(Block {
                top: y,
                h,
                title,
                body,
                meta,
                earned: row.earned,
                badge: row.badge.as_ref().map(|b| badge(b, row.earned)),
            });
            y += h + GAP;
        }
        let earned: Vec<&PrintRow> = list.rows.iter().filter(|r| r.earned).collect();
        let got: u32 = earned.iter().map(|r| r.points).sum();
        let all: u32 = list.rows.iter().map(|r| r.points).sum();
        let tally = tf(
            "{n} of {all} earned  ·  {got} of {points} points",
            &[
                ("n", &earned.len().to_string()),
                ("all", &list.rows.len().to_string()),
                ("got", &got.to_string()),
                ("points", &all.to_string()),
            ],
        );
        let mut legends = Vec::new();
        let row = print_easy_back_legends(INK);
        let gap = 18;
        let width: usize = row.iter().map(|l| l.w as usize).sum::<usize>() + gap * (row.len() - 1);
        let mut x = W.saturating_sub(width) / 2;
        for legend in row {
            let w = legend.w as usize;
            legends.push((legend, x));
            x += w + gap;
        }
        Readable {
            game: list.game.clone(),
            tally,
            blocks,
            height: y.saturating_sub(GAP / 2) + GAP / 2,
            legends,
        }
    }

    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// How tall the whole list is.
    pub fn height(&self) -> usize {
        self.height
    }

    /// How far the list can scroll.
    pub fn max_scroll(&self) -> usize {
        self.height.saturating_sub(VIEW_H)
    }

    /// The whole screen, with the list `scroll` pixels down.
    pub fn window(&self, scroll: usize) -> UndoFace {
        let scroll = scroll.min(self.max_scroll());
        let mut rgba = vec![0u8; W * H * 4];
        for px in rgba.chunks_exact_mut(4) {
            px[..3].copy_from_slice(&BACK);
            px[3] = 255;
        }
        for b in &self.blocks {
            let top = b.top as isize - scroll as isize + VIEW_TOP as isize;
            if top + b.h as isize <= VIEW_TOP as isize || top >= (VIEW_TOP + VIEW_H) as isize {
                continue;
            }
            self.block(&mut rgba, b, top);
            let rule = top + b.h as isize + (GAP / 2) as isize;
            fill(&mut rgba, SIDE, rule, W - 2 * SIDE, 1, RULE);
        }
        // The head and foot stay put over whatever scrolls under them.
        fill(&mut rgba, 0, 0, W, HEAD_H, BACK);
        fill(&mut rgba, 0, (H - FOOT_H) as isize, W, FOOT_H, BACK);
        fill(&mut rgba, 0, HEAD_H as isize - 1, W, 1, RULE);
        fill(&mut rgba, 0, (H - FOOT_H) as isize, W, 1, RULE);
        let title = text::label_font()
            .map(|f| text::fit(f, &self.game, (W - 2 * SIDE) as f32, 1, 24.0, 14.0));
        if let Some(t) = title {
            put(&mut rgba, &t, SIDE, 8, 30, None, INK);
        }
        put_plain(&mut rgba, &self.tally, META_PX, SIDE, 38, SOFT);
        if self.max_scroll() > 0 {
            let track = VIEW_H - 16;
            let thumb = (track * VIEW_H / self.height).max(24);
            let at = VIEW_TOP + 8 + (track - thumb) * scroll / self.max_scroll();
            fill(&mut rgba, W - 10, (VIEW_TOP + 8) as isize, 3, track, RULE);
            fill(&mut rgba, W - 10, at as isize, 3, thumb, DIM);
        }
        for (legend, x) in &self.legends {
            let y = H - FOOT_H + (FOOT_H - legend.h as usize) / 2;
            over(&mut rgba, legend, *x, y);
        }
        UndoFace {
            rgba,
            w: W as u32,
            h: H as u32,
        }
    }

    fn block(&self, rgba: &mut [u8], b: &Block, top: isize) {
        let clip = |y: isize| y >= VIEW_TOP as isize && y < (VIEW_TOP + VIEW_H) as isize;
        if let Some(badge) = &b.badge {
            for y in 0..BADGE {
                let dy = top + y as isize;
                if !clip(dy) {
                    continue;
                }
                let d = (dy as usize * W + SIDE) * 4;
                let s = y * BADGE * 4;
                rgba[d..d + BADGE * 4].copy_from_slice(&badge[s..s + BADGE * 4]);
            }
        } else {
            let y = top.max(VIEW_TOP as isize);
            let end = (top + BADGE as isize).min((VIEW_TOP + VIEW_H) as isize);
            if end > y {
                fill(rgba, SIDE, y, BADGE, (end - y) as usize, RULE);
            }
        }
        let (title, body) = match b.earned {
            true => (INK, SOFT),
            false => (SOFT, DIM),
        };
        let mut y = top;
        for line in &b.title {
            y += put_clipped(rgba, line, TITLE_PX, TEXT_X, y, title) as isize;
        }
        y += 4;
        for line in &b.body {
            y += put_clipped(rgba, line, BODY_PX, TEXT_X, y, body) as isize;
        }
        y += 6;
        let meta = match b.earned {
            true => GOLD,
            false => DIM,
        };
        put_clipped(rgba, &b.meta, META_PX, TEXT_X, y, meta);
    }
}

fn meta(row: &PrintRow) -> String {
    let points = match row.points {
        1 => t("1 point").to_string(),
        n => tf("{n} points", &[("n", &n.to_string())]),
    };
    match (row.earned, &row.date) {
        (true, Some(date)) => tf(
            "{points}  ·  Earned {date}",
            &[("points", &points), ("date", &title_case(date))],
        ),
        (true, None) => tf("{points}  ·  Earned", &[("points", &points)]),
        (false, _) => tf("{points}  ·  Not yet earned", &[("points", &points)]),
    }
}

/// "16 NOV 2026" → "16 Nov 2026".
fn title_case(date: &str) -> String {
    date.split(' ')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The badge at BADGE × BADGE, in colour if earned and dimmed to grey if not.
fn badge(b: &crate::printout::PrintBadge, earned: bool) -> Vec<u8> {
    let (sw, sh) = (b.w as usize, b.h as usize);
    let mut out = vec![0u8; BADGE * BADGE * 4];
    if sw == 0 || sh == 0 || b.rgba.len() < sw * sh * 4 {
        return out;
    }
    for y in 0..BADGE {
        for x in 0..BADGE {
            // Area average over the source pixels this one covers.
            let (x0, x1) = (
                x * sw / BADGE,
                ((x + 1) * sw / BADGE).max(x * sw / BADGE + 1),
            );
            let (y0, y1) = (
                y * sh / BADGE,
                ((y + 1) * sh / BADGE).max(y * sh / BADGE + 1),
            );
            let mut acc = [0u32; 4];
            let mut n = 0;
            for sy in y0..y1.min(sh) {
                for sx in x0..x1.min(sw) {
                    let i = (sy * sw + sx) * 4;
                    for (sum, v) in acc.iter_mut().zip(&b.rgba[i..i + 4]) {
                        *sum += *v as u32;
                    }
                    n += 1;
                }
            }
            let n = n.max(1);
            let mut px = [0u8; 4];
            for c in 0..4 {
                px[c] = (acc[c] / n) as u8;
            }
            if !earned {
                let lum = (px[0] as u32 * 3 + px[1] as u32 * 6 + px[2] as u32) / 10;
                let g = (lum * 45 / 100 + 20) as u8;
                px = [g, g, g, px[3]];
            }
            // Over the background, so the copy needs no blending.
            let a = px[3] as u32;
            let i = (y * BADGE + x) * 4;
            for c in 0..3 {
                out[i + c] = ((px[c] as u32 * a + BACK[c] as u32 * (255 - a)) / 255) as u8;
            }
            out[i + 3] = 255;
        }
    }
    out
}

fn fill(rgba: &mut [u8], x: usize, y: isize, w: usize, h: usize, colour: [u8; 3]) {
    for row in 0..h {
        let dy = y + row as isize;
        if dy < 0 || dy >= H as isize {
            continue;
        }
        for dx in x..(x + w).min(W) {
            let i = (dy as usize * W + dx) * 4;
            rgba[i..i + 3].copy_from_slice(&colour);
            rgba[i + 3] = 255;
        }
    }
}

/// `layout` drawn left-aligned at `(x, y)` in a box `h` tall, clipped to `clip` rows.
fn put(
    rgba: &mut [u8],
    layout: &Layout,
    x: usize,
    y: isize,
    h: usize,
    clip: Option<(usize, usize)>,
    colour: [u8; 3],
) {
    let w = W - x;
    let cov = text::coverage_left(w as u32, h as u32, layout, 0.0);
    for row in 0..h {
        let dy = y + row as isize;
        if dy < 0 || dy >= H as isize {
            continue;
        }
        if let Some((top, bottom)) = clip {
            if (dy as usize) < top || dy as usize >= bottom {
                continue;
            }
        }
        for col in 0..w {
            let a = cov[row * w + col] as u32;
            if a == 0 {
                continue;
            }
            let i = (dy as usize * W + x + col) * 4;
            for c in 0..3 {
                rgba[i + c] = ((colour[c] as u32 * a + rgba[i + c] as u32 * (255 - a)) / 255) as u8;
            }
        }
    }
}

fn line_layout(line: &str, px: f32) -> (Layout, usize) {
    let h = text::label_font()
        .map(|f| text::lines_height(f, px, 1).ceil() as usize)
        .unwrap_or(px as usize);
    let layout = Layout {
        lines: vec![line.to_string()],
        px,
        tracking: 0.0,
    };
    (layout, h)
}

fn put_plain(rgba: &mut [u8], line: &str, px: f32, x: usize, y: isize, colour: [u8; 3]) -> usize {
    let (layout, h) = line_layout(line, px);
    put(rgba, &layout, x, y, h, None, colour);
    h
}

/// One line of the list, clipped to the window; returns its height.
fn put_clipped(rgba: &mut [u8], line: &str, px: f32, x: usize, y: isize, colour: [u8; 3]) -> usize {
    let (layout, h) = line_layout(line, px);
    if y + h as isize > VIEW_TOP as isize && y < (VIEW_TOP + VIEW_H) as isize {
        put(
            rgba,
            &layout,
            x,
            y,
            h,
            Some((VIEW_TOP, VIEW_TOP + VIEW_H)),
            colour,
        );
    }
    h
}

/// A legend face laid over the screen, blended by its alpha.
fn over(rgba: &mut [u8], face: &UndoFace, x: usize, y: usize) {
    let (fw, fh) = (face.w as usize, face.h as usize);
    for row in 0..fh {
        let dy = y + row;
        if dy >= H {
            break;
        }
        for col in 0..fw {
            let dx = x + col;
            if dx >= W {
                break;
            }
            let s = (row * fw + col) * 4;
            let a = face.rgba[s + 3] as u32;
            if a == 0 {
                continue;
            }
            let i = (dy * W + dx) * 4;
            for c in 0..3 {
                rgba[i + c] =
                    ((face.rgba[s + c] as u32 * a + rgba[i + c] as u32 * (255 - a)) / 255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::printout::PrintBadge;

    fn list(n: usize) -> PrintList {
        PrintList {
            game: "Test Game".into(),
            rows: (0..n)
                .map(|i| PrintRow {
                    title: format!("Achievement {i}"),
                    description: "Do a thing that takes a fair few words to describe in full"
                        .into(),
                    points: 5,
                    badge: Some(PrintBadge {
                        w: 4,
                        h: 4,
                        rgba: vec![200; 64],
                    }),
                    earned: i % 2 == 0,
                    date: (i % 2 == 0).then(|| "16 NOV 2026".into()),
                })
                .collect(),
            printed: "15 DEC 2026".into(),
        }
    }

    #[test]
    fn a_long_list_scrolls_and_a_short_one_does_not() {
        assert_eq!(Readable::new(&list(1)).max_scroll(), 0);
        let long = Readable::new(&list(30));
        assert!(long.max_scroll() > 0);
        let face = long.window(long.max_scroll() + 500);
        assert_eq!((face.w, face.h), (W as u32, H as u32));
        assert_eq!(face.rgba.len(), W * H * 4);
    }

    #[test]
    fn the_meta_line_says_points_and_when_it_was_earned() {
        let rows = list(2).rows;
        assert_eq!(meta(&rows[0]), "5 points  ·  Earned 16 Nov 2026");
        assert_eq!(meta(&rows[1]), "5 points  ·  Not yet earned");
    }
}
