use crate::plate::UndoFace;
use crate::quick_menu::print_stop_legend;
use crate::text;

pub(crate) const PW: usize = 226;
pub(crate) const PH: usize = 425;
pub(crate) const CUT: usize = 407;
const TOP_PAD: usize = 40;
const MODULE: usize = 7;
const FIT_W: f32 = 204.0;
const MIN_PX: f32 = 8.0;
pub(crate) const STOP_Y: usize = 368;
pub(crate) const STOP_LIGHT: f32 = 0.62;
pub(crate) const STOP_DARK: f32 = 0.5;
const TOOTH_W: usize = 6;
const TOOTH_H: f32 = 5.0;
pub(crate) const PAPER: [f32; 3] = [0.945, 0.955, 0.945];
pub(crate) const INK: [f32; 3] = [0.10, 0.145, 0.125];

struct Geo {
    s: f32,
    pw: usize,
    ph: usize,
    cut: usize,
    top_pad: usize,
    module: usize,
    fit_w: f32,
    min_px: f32,
    stop_y: usize,
    tooth_w: usize,
    tooth_h: f32,
    cell: usize,
}

fn geo(s: f32) -> Geo {
    let at = |v: usize| (v as f32 * s).round() as usize;
    let even = |v: usize| ((v as f32 * s / 2.0).round() as usize) * 2;
    Geo {
        s,
        pw: even(PW),
        ph: at(PH),
        cut: at(CUT),
        top_pad: at(TOP_PAD),
        module: at(MODULE),
        fit_w: FIT_W * s,
        min_px: MIN_PX * s,
        stop_y: at(STOP_Y),
        tooth_w: at(TOOTH_W),
        tooth_h: TOOTH_H * s,
        cell: 2,
    }
}

pub struct ReceiptText {
    pub host: Option<String>,
    pub ip: String,
    pub pin: String,
}

pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 + 0.5) / 16_777_216.0
    }

    fn gauss(&mut self) -> f32 {
        let a = self.next();
        let b = self.next();
        (-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos()
    }

    pub(crate) fn field(&mut self, n: usize) -> Vec<f32> {
        (0..n).map(|_| self.gauss()).collect()
    }
}

pub(crate) fn kernel(sigma: f32) -> Vec<f32> {
    let r = (sigma * 3.0).ceil() as i32;
    let mut k: Vec<f32> = (-r..=r)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= sum);
    k
}

pub(crate) fn blur_line(src: &[f32], dst: &mut [f32], stride: usize, n: usize, k: &[f32]) {
    let r = (k.len() / 2) as i32;
    for i in 0..n as i32 {
        let mut acc = 0.0;
        for (j, w) in k.iter().enumerate() {
            let at = (i + j as i32 - r).clamp(0, n as i32 - 1) as usize;
            acc += src[at * stride] * w;
        }
        dst[i as usize * stride] = acc;
    }
}

pub(crate) fn blur(buf: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let k = kernel(sigma);
    let mut mid = vec![0.0; w * h];
    for y in 0..h {
        blur_line(&buf[y * w..], &mut mid[y * w..], 1, w, &k);
    }
    let mut out = vec![0.0; w * h];
    for x in 0..w {
        blur_line(&mid[x..], &mut out[x..], w, h, &k);
    }
    out
}

struct Line {
    text: String,
    px: f32,
    gap: usize,
}

fn fitted(font: &fontdue::Font, text: &str, px: f32, fit_w: f32, min_px: f32) -> f32 {
    let mut px = px;
    while px > min_px && text::line_width(font, text, px, 0.0) > fit_w {
        px -= 0.5;
    }
    px
}

fn fits(line: &str) -> bool {
    text::label_font()
        .is_none_or(|font| text::line_width(font, &line.to_uppercase(), MIN_PX, 0.0) <= FIT_W)
}

fn raster(lines: &[Line], top: usize, w: usize, h: usize, fit_w: f32, min_px: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    let Some(font) = text::label_font() else {
        return out;
    };
    let mut y = top as f32;
    for line in lines {
        let px = fitted(font, &line.text, line.px, fit_w, min_px);
        let Some(vm) = font.horizontal_line_metrics(px) else {
            continue;
        };
        let base = y + vm.ascent;
        let mut pen = (w as f32 - text::line_width(font, &line.text, px, 0.0)) / 2.0;
        for ch in line.text.chars() {
            let (m, cov) = font.rasterize(ch, px);
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
            for r in 0..m.height {
                for c in 0..m.width {
                    let (dx, dy) = (gx + c as i32, gy + r as i32);
                    if dx < 0 || dy < 0 || dx >= w as i32 || dy >= h as i32 {
                        continue;
                    }
                    let at = dy as usize * w + dx as usize;
                    out[at] = out[at].max(cov[r * m.width + c] as f32 / 255.0);
                }
            }
            pen += m.advance_width;
        }
        y += line.gap as f32;
    }
    out
}

fn type_ink(lines: &[Line], top: usize, g: &Geo) -> Vec<f32> {
    let smooth = raster(lines, top, g.pw, g.cut, g.fit_w, g.min_px);
    let cell = g.cell;
    let coarse: Vec<Line> = lines
        .iter()
        .map(|l| Line {
            text: l.text.clone(),
            px: l.px / cell as f32,
            gap: l.gap / cell,
        })
        .collect();
    let low = raster(
        &coarse,
        top / cell,
        g.pw / cell,
        g.cut / cell + 1,
        g.fit_w / cell as f32,
        g.min_px / cell as f32,
    );
    let lw = g.pw / cell;
    let mut out = vec![0.0f32; g.pw * g.ph];
    for (i, v) in smooth.iter().enumerate() {
        out[i] = *v * 0.5;
    }
    for (i, v) in low.iter().enumerate() {
        if *v > 90.0 / 255.0 {
            let (lx, ly) = (i % lw, i / lw);
            for oy in 0..cell {
                for ox in 0..cell {
                    let at = (ly * cell + oy) * g.pw + lx * cell + ox;
                    if at < g.pw * g.cut {
                        out[at] += 0.5;
                    }
                }
            }
        }
    }
    out
}

fn legend_at(legend: &UndoFace, fx: f32, fy: f32) -> [f32; 4] {
    let (w, h) = (legend.w as usize, legend.h as usize);
    let (x0, y0) = (fx.floor().max(0.0), fy.floor().max(0.0));
    let (tx, ty) = (fx - x0, fy - y0);
    let (x0, y0) = ((x0 as usize).min(w - 1), (y0 as usize).min(h - 1));
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let px = |x: usize, y: usize, c: usize| legend.rgba[(y * w + x) * 4 + c] as f32;
    std::array::from_fn(|c| {
        if tx == 0.0 && ty == 0.0 {
            return px(x0, y0, c);
        }
        let top = px(x0, y0, c) * (1.0 - tx) + px(x1, y0, c) * tx;
        let bottom = px(x0, y1, c) * (1.0 - tx) + px(x1, y1, c) * tx;
        top * (1.0 - ty) + bottom * ty
    })
}

fn stamp_stop(typed: &mut [f32], g: &Geo) {
    let legend = print_stop_legend([0, 0, 0]);
    if legend.w == 0 || legend.h == 0 {
        return;
    }
    let w = (legend.w as f32 * g.s).round() as usize;
    let h = (legend.h as f32 * g.s).round() as usize;
    let ox = g.pw.saturating_sub(w) / 2;
    for y in 0..h {
        for x in 0..w.min(g.pw) {
            let fx = (x as f32 + 0.5) / g.s - 0.5;
            let fy = (y as f32 + 0.5) / g.s - 0.5;
            let px = legend_at(&legend, fx, fy);
            let lum = (px[0] + px[1] + px[2]) / 765.0;
            let at = (g.stop_y + y) * g.pw + ox + x;
            if at >= typed.len() {
                continue;
            }
            let dark = ((STOP_LIGHT - lum) / (STOP_LIGHT - STOP_DARK)).clamp(0.0, 1.0);
            typed[at] = typed[at].max(dark * px[3] / 255.0);
        }
    }
}

/// The paper's teeth at a scale of 1, at both ends of a strip `h` tall.
pub(crate) fn tooth_cut_in(x: usize, y: usize, h: usize) -> bool {
    tooth(x, y, h, TOOTH_W, TOOTH_H)
}

fn tooth(x: usize, y: usize, h: usize, tooth_w: usize, tooth_h: f32) -> bool {
    let half = tooth_w as f32 / 2.0;
    let t = (x % tooth_w) as f32 + 0.5;
    let depth = tooth_h * (1.0 - (t - half).abs() / half);
    let from_top = y as f32 + 0.5;
    let from_bottom = h as f32 - from_top;
    from_top < depth || from_bottom < depth
}

fn tooth_cut(x: usize, y: usize, g: &Geo) -> bool {
    tooth(x, y, g.ph, g.tooth_w, g.tooth_h)
}

fn print(ink: &[f32], type_ink: &[f32], g: &Geo) -> UndoFace {
    let (pw, ph, s) = (g.pw, g.ph, g.s);
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ 3);
    let head_noise = {
        let row = rng.field(pw);
        let mut out = vec![0.0; pw];
        blur_line(&row, &mut out, 1, pw, &kernel(1.2 * s));
        out
    };
    let phase = rng.next() * 3.0;
    let mottle = blur(&rng.field(pw * ph), pw, ph, 0.8 * s);
    let grain = blur(&rng.field(pw * ph), pw, ph, 1.1 * s);
    let mut rgba = vec![0u8; pw * ph * 4];
    for y in 0..ph {
        let v = y as f32 / (ph - 1) as f32;
        let curl =
            1.0 - 0.09 * (-(v / 0.055).powi(2)).exp() - 0.05 * (-((1.0 - v) / 0.045).powi(2)).exp();
        let band = 0.97 + 0.03 * (y as f32 / (3.7 * s) + phase).sin().signum();
        for (x, head_n) in head_noise.iter().enumerate() {
            let at = y * pw + x;
            if tooth_cut(x, y, g) {
                continue;
            }
            let head = 0.95 + 0.05 * head_n * 2.2;
            let last = g.cell - 1;
            let grid = if y % g.cell != last || x % g.cell != last {
                1.0
            } else {
                0.0
            };
            let mot = 1.0 + mottle[at] * 0.16;
            let press = (head * band * mot * (0.90 + 0.10 * grid)).clamp(0.0, 1.0);
            let u = (x as f32 / (pw - 1) as f32 - 0.5) * 2.0;
            let roll = 0.90 + 0.10 * (u * 1.35).cos();
            let sheen = 0.075 * (-((u + 0.34) / 0.20).powi(2)).exp();
            let press_t = 1.0 - (1.0 - press) * 2.0 / 3.0;
            let a = (ink[at] * press).max(type_ink[at] * press_t);
            for c in 0..3 {
                let paper = PAPER[c] * (1.0 + grain[at] * 0.012);
                let col = paper * (1.0 - a) + INK[c] * a;
                let col = col * roll * curl + sheen;
                rgba[at * 4 + c] = (col.clamp(0.0, 1.0) * 255.0) as u8;
            }
            rgba[at * 4 + 3] = 255;
        }
    }
    UndoFace {
        rgba,
        w: pw as u32,
        h: ph as u32,
    }
}

fn stamp_code(ink: &mut [f32], modules: &[Vec<bool>], g: &Geo) -> usize {
    let n = modules.len();
    let ox = g.pw.saturating_sub(n * g.module) / 2;
    for (r, row) in modules.iter().enumerate() {
        for (c, on) in row.iter().enumerate() {
            if !*on {
                continue;
            }
            for dy in 0..g.module {
                for dx in 0..g.module {
                    let (x, y) = (ox + c * g.module + dx, g.top_pad + r * g.module + dy);
                    if x < g.pw && y < g.cut {
                        ink[y * g.pw + x] = 1.0;
                    }
                }
            }
        }
    }
    n * g.module
}

fn line(text: String, px: f32, gap: usize, s: f32) -> Line {
    Line {
        text,
        px: px * s,
        gap: ((gap as f32 * s / 2.0).round() as usize) * 2,
    }
}

pub fn receipt_face(modules: &[Vec<bool>], text: &ReceiptText) -> UndoFace {
    receipt_face_at(modules, text, 1.0)
}

pub fn receipt_face_at(modules: &[Vec<bool>], text: &ReceiptText, scale: f32) -> UndoFace {
    let g = geo(scale);
    let s = g.s;
    let mut ink = vec![0.0; g.pw * g.ph];
    let side = stamp_code(&mut ink, modules, &g);
    let mut lines = vec![line("SCAN OR GO TO".into(), 18.0, 24, s)];
    if let Some(host) = text.host.as_ref().filter(|h| fits(h)) {
        lines.push(line(host.to_uppercase(), 26.0, 28, s));
    }
    lines.push(line(text.ip.to_uppercase(), 22.0, 28, s));
    lines.push(line(format!("PIN  {}", text.pin), 24.0, 0, s));
    let gap = (12.0 * s).round() as usize;
    let top = (g.top_pad + side + gap) / g.cell * g.cell;
    let mut typed = type_ink(&lines, top, &g);
    stamp_stop(&mut typed, &g);
    print(&ink, &typed, &g)
}

pub fn receipt_blank(lines: &[&str]) -> UndoFace {
    receipt_blank_at(lines, 1.0)
}

pub fn receipt_blank_at(lines: &[&str], scale: f32) -> UndoFace {
    let g = geo(scale);
    let rows: Vec<Line> = lines
        .iter()
        .map(|l| line(l.to_uppercase(), 24.0, 32, g.s))
        .collect();
    let mut typed = type_ink(&rows, g.top_pad, &g);
    stamp_stop(&mut typed, &g);
    print(&vec![0.0; g.pw * g.ph], &typed, &g)
}
