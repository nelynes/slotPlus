use slot_gfx::{Canvas, Draw, TexId, OUT_H};
use slot_store::Cart;

use crate::cart::{cart_box, label_colour, label_text, seated_box, SEATED_W};
use crate::footer::Printed;
use crate::icon::icon_box;
use crate::plate::HINT_H;
use crate::shelf::foot_y;

pub const ALERT_PX: f32 = 44.0;

pub const MOUTH_H: f32 = 58.0;
const BAND_Y: f32 = OUT_H as f32 - MOUTH_H;

pub const MOUTH_W: f32 = SEATED_W as f32 + 14.0;
const SLIT_H: f32 = 9.0;
const SLIT_Y: f32 = BAY_Y + 5.0;

pub const LIP_H: f32 = 2.0;

const BAY_W: f32 = MOUTH_W + 18.0;
const BAY_Y: f32 = BAND_Y + LIP_H;
const SCOOP_W: f32 = MOUTH_W * 0.88;
const SCOOP_D: f32 = RECESS_H - (SCOOP_Y - BAY_Y);
const SCOOP_Y: f32 = SLIT_Y + SLIT_H;

const RECESS_H: f32 = 42.0;
const RIM_W: f32 = 2.0;
const SCOOP_FLAT: f32 = 4.0;

pub fn drop(canvas: Canvas) -> f32 {
    canvas.h - OUT_H as f32
}

pub fn band_y(canvas: Canvas) -> f32 {
    BAND_Y + drop(canvas)
}

fn mouth_x(canvas: Canvas) -> f32 {
    canvas.centred(MOUTH_W)
}

fn bay_x(canvas: Canvas) -> f32 {
    canvas.centred(BAY_W)
}

const HOUSING: [u8; 3] = [0x24, 0x24, 0x29];
const RECESS: [u8; 3] = [0x1a, 0x1a, 0x1d];
const OPENING: [u8; 3] = [0x05, 0x05, 0x08];
const EDGE: [u8; 3] = [0x4d, 0x4d, 0x57];

fn rgb(c: [u8; 3]) -> [f32; 4] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        1.0,
    ]
}

pub fn housing() -> [f32; 4] {
    rgb(HOUSING)
}

pub fn opening() -> [f32; 4] {
    rgb(OPENING)
}

pub fn edge() -> [f32; 4] {
    rgb(EDGE)
}

pub fn recess() -> [f32; 4] {
    rgb(RECESS)
}

const LIP_Y: f32 = BAND_Y;

const SEATED_Y: f32 = BAY_Y + 4.0;

pub fn seated_rect(canvas: Canvas, platform: slot_store::Platform) -> [f32; 4] {
    let (sw, sh) = seated_box(platform);
    let (sw, sh) = (sw as f32, sh as f32);
    [canvas.w / 2.0 - sw / 2.0, SEATED_Y + drop(canvas), sw, sh]
}

fn catch_at(lip: f32, foot: f32, seated_foot: f32) -> f32 {
    (lip - foot) / (seated_foot - foot)
}

const CATCH_IN: f32 = 0.42;
const CATCH_OUT: f32 = 0.62;
const CREEP: f32 = 0.03;

pub struct SlotChrome<'a> {
    pub cart: &'a Cart,
    pub face: Option<TexId>,
    pub rest: f32,
    pub scale: f32,
    pub seat: f32,
    /// How far a cart that goes in upside down has turned, 0 as it stands on
    /// the shelf to 1 turned end over end. See `inserts_turned`.
    pub turn: f32,
    pub alert: Option<(TexId, f32)>,
    pub dim: f32,
    pub screen: f32,
    pub game: bool,
    /// When set, the picture opens behind a fading slot. A resumed boot, the picture opening, and the eject back to the shelf keep the cart between the slot back and front.
    pub over: bool,
    /// The back plastic and the board a see-through cart shows under its front shell.
    pub behind: [Option<TexId>; 2],
    pub slot: Option<(TexId, TexId)>,
    /// slotPlus (GKD): a whole slot drawn under this one, empty: the NES's, when the Disk
    /// System drive has risen over it and `slot` is the drive.
    pub under: Option<(TexId, TexId)>,
    /// slotPlus (GKD): a Satellaview memory pack docking in its adapter cart, or a 32X cart
    /// in the 32X (the adapter's texture and which it is), and how far: 0 standing alone on
    /// the shelf, 1 docked. See `draw_docked_in`.
    pub dock: Option<(f32, TexId, Dock)>,
    pub canvas: Canvas,
}

impl SlotChrome<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas;
        let seat = self.seat.clamp(0.0, 1.0);
        let dim = self.dim.clamp(0.0, 1.0);
        if dim > 0.0 {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: canvas.w,
                h: canvas.h,
                colour: [0.0, 0.0, 0.0, dim],
            });
        }

        let chrome = 1.0 - self.screen.clamp(0.0, 1.0);
        let opening = self.screen > 0.0;
        let held = opening && !self.over;
        let slot_alpha = if held { 1.0 } else { chrome };

        if self.game && opening && self.over {
            out.push(Draw::Game);
        }

        if self.under.is_some() {
            draw_slot_back(canvas, self.under, slot_alpha, out);
            draw_slot_front(canvas, self.under, slot_alpha, out);
        }
        draw_slot_back(canvas, self.slot, slot_alpha, out);

        let (cw, ch) = cart_box(self.cart.platform);
        let (cw, ch) = (cw as f32, ch as f32);

        let scale = self
            .scale
            .clamp(0.0, crate::shelf::zoom_of(Some(self.cart.platform)));
        let (w0, h0) = (cw * scale, ch * scale);
        let (sw, sh) = seated_box(self.cart.platform);
        let (sw, sh) = (sw as f32, sh as f32);
        let (foot0, seated_foot) = (foot_y(canvas, ch), SEATED_Y + drop(canvas) + sh);
        let catch = catch_at(LIP_Y + drop(canvas), foot0, seated_foot);
        let travel = travel(seat, catch);
        let k = (travel / catch).min(1.0);
        let (cw, ch) = (w0 + (sw - w0) * k, h0 + (sh - h0) * k);
        let centre = self.rest + w0 / 2.0;
        let x = centre + (canvas.w / 2.0 - centre) * k - cw / 2.0;
        let y = foot0 + (seated_foot - foot0) * travel - ch;
        let cart_alpha = if seat >= 1.0 && !held { chrome } else { 1.0 };
        // slotPlus (GKD): a cart that leaves the top of its box empty (a Famicom cassette)
        // rides up by that much as it seats, so its top shows in the slot.
        let y = y - ch * crate::cart::seated_lift(self.cart) * travel;
        let turn = std::f32::consts::PI * ease(self.turn.clamp(0.0, 1.0));
        let sprite = |tex: TexId| match turn {
            0.0 => Draw::Tex {
                x,
                y,
                w: cw,
                h: ch,
                tex,
                alpha: cart_alpha,
            },
            turn => Draw::Turned {
                x,
                y,
                w: cw,
                h: ch,
                tex,
                alpha: cart_alpha,
                turn,
            },
        };
        for tex in self.behind.into_iter().flatten() {
            out.push(sprite(tex));
        }
        // slotPlus (GKD): a pair whose adapter sits on top of the console (the 32X) stops going
        // down once the adapter's head reaches the slot's lip: only its stem goes in.
        let dock_y = match self.dock {
            Some((_, _, kind)) => kind.resting_y([y, ch], LIP_Y + drop(canvas)),
            None => y,
        };
        if let (Some((dock, adapter, kind)), Some(face)) = (self.dock, self.face) {
            draw_docked_in(
                kind,
                canvas,
                [x, dock_y, cw, ch],
                face,
                adapter,
                dock.clamp(0.0, 1.0),
                cart_alpha,
                out,
            );
        } else {
        out.push(match self.face {
            Some(tex) => sprite(tex),
            None => {
                let c = label_colour(&label_text(self.cart));
                Draw::Rect {
                    x,
                    y,
                    w: cw,
                    h: ch,
                    colour: [
                        c[0] as f32 / 255.0,
                        c[1] as f32 / 255.0,
                        c[2] as f32 / 255.0,
                        cart_alpha,
                    ],
                }
            }
        });
        }

        if let Some((tex, alpha)) = self.alert {
            let (w, h) = icon_box(ALERT_PX);
            let (w, h) = (w as f32, h as f32);
            out.push(Draw::Tex {
                x: x + (cw - w) / 2.0,
                y: y + (ch - h) / 2.0,
                w,
                h,
                tex,
                alpha,
            });
        }

        if self.over && chrome < 1.0 && self.slot.is_none() {
            front_bands(canvas, |x, y, w, h, _| {
                out.push(Draw::Rect {
                    x,
                    y,
                    w,
                    h,
                    colour: [0.0, 0.0, 0.0, 1.0],
                });
            });
        }
        draw_slot_front(
            canvas,
            self.slot,
            if self.over { chrome } else { slot_alpha },
            out,
        );
        // slotPlus (GKD): the 32X's head stays on top of the console; only its stem goes in.
        if let (Some((dock, adapter, kind)), Some(face)) = (self.dock, self.face) {
            draw_docked_front(
                kind,
                canvas,
                [x, dock_y, cw, ch],
                face,
                adapter,
                dock.clamp(0.0, 1.0),
                cart_alpha,
                out,
            );
        }

        if self.game && opening && !self.over {
            out.push(Draw::Game);
        }
    }
}

fn band(x: f32, y: f32, w: f32, h: f32, c: [f32; 4], alpha: f32) -> Draw {
    Draw::Rect {
        x,
        y,
        w,
        h,
        colour: [c[0], c[1], c[2], c[3] * alpha],
    }
}

fn strip(canvas: Canvas, tex: TexId, alpha: f32, out: &mut Vec<Draw>) {
    strip_at(canvas, tex, alpha, 0.0, out);
}

/// A strip `down` below where it rests (the Disk System drive on its way up).
fn strip_at(canvas: Canvas, tex: TexId, alpha: f32, down: f32, out: &mut Vec<Draw>) {
    let y = band_y(canvas) + down;
    let tex_w = crate::bitmaps::SLOT_W as f32;
    if canvas.w <= tex_w {
        out.push(Draw::Part {
            x: 0.0,
            y,
            w: canvas.w,
            h: MOUTH_H,
            tex,
            alpha,
            uv: canvas.window(tex_w),
        });
        return;
    }
    let left = canvas.centred(tex_w);
    let part = |x: f32, from: f32, w: f32| Draw::Part {
        x,
        y,
        w,
        h: MOUTH_H,
        tex,
        alpha,
        uv: [from / tex_w, 0.0, w / tex_w, 1.0],
    };
    out.push(part(left, 0.0, tex_w));
    let mut x = left;
    while x > 0.0 {
        let w = x.min(tex_w);
        out.push(part(x - w, tex_w - w, w));
        x -= w;
    }
    let mut x = left + tex_w;
    while x < canvas.w {
        let w = (canvas.w - x).min(tex_w);
        out.push(part(x, 0.0, w));
        x += w;
    }
}

pub fn draw_slot_back(
    canvas: Canvas,
    slot: Option<(TexId, TexId)>,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    if let Some((back, _)) = slot {
        strip(canvas, back, alpha, out);
        return;
    }
    let (bay_x, mouth_x, dy) = (bay_x(canvas), mouth_x(canvas), drop(canvas));
    out.push(band(bay_x, BAND_Y + dy, BAY_W, LIP_H, housing(), alpha));
    out.push(band(mouth_x, BAND_Y + dy, MOUTH_W, LIP_H, edge(), alpha));
    out.push(band(bay_x, BAY_Y + dy, BAY_W, RECESS_H, recess(), alpha));
    out.push(band(
        mouth_x,
        SLIT_Y + dy,
        MOUTH_W,
        SLIT_H,
        opening(),
        alpha,
    ));
    for_each_scoop_span(canvas, |x, w, depth| {
        out.push(band(x, SCOOP_Y + dy, w, depth, opening(), alpha));
    });
}

pub fn draw_slot_front(
    canvas: Canvas,
    slot: Option<(TexId, TexId)>,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    if let Some((_, front)) = slot {
        strip(canvas, front, alpha, out);
        return;
    }
    front_bands(canvas, |x, y, w, h, c| out.push(band(x, y, w, h, c, alpha)));
}

fn front_bands(canvas: Canvas, mut band: impl FnMut(f32, f32, f32, f32, [f32; 4])) {
    let w = canvas.w;
    let (bay_x, cx, dy) = (bay_x(canvas), canvas.w / 2.0, drop(canvas));
    let right = bay_x + BAY_W;
    let (band_top, scoop_y) = (BAND_Y + dy, SCOOP_Y + dy);
    let floor = scoop_y + SCOOP_D + RIM_W;
    band(0.0, band_top, bay_x, MOUTH_H, housing());
    band(right, band_top, w - right, MOUTH_H, housing());

    let near = cx - SCOOP_W / 2.0;
    band(bay_x, scoop_y, near - bay_x, floor - scoop_y, housing());
    let far = cx + SCOOP_W / 2.0;
    band(far, scoop_y, right - far, floor - scoop_y, housing());

    for_each_scoop_span(canvas, |x, w, depth| {
        let top = scoop_y + depth + RIM_W;
        band(x, top, w, floor - top, housing());
    });
    band(0.0, floor, w, canvas.h - floor, housing());
    for_each_scoop_span(canvas, |x, w, depth| {
        band(x, scoop_y + depth, w, RIM_W, edge());
    });
}

fn for_each_scoop_span(canvas: Canvas, mut span: impl FnMut(f32, f32, f32)) {
    let cx = canvas.w / 2.0;
    let hw = SCOOP_W / 2.0;
    let depth = |x: f32| SCOOP_D * (1.0 - (x.abs() / hw).powf(SCOOP_FLAT)).max(0.0);
    let mut x = -hw;
    while x < hw {
        let d = depth(x + 0.5).round();
        let start = x;
        while x < hw && depth(x + 0.5).round() == d {
            x += 1.0;
        }
        span(cx + start, x - start, d);
    }
}

const SLOT_NAME_GAP: f32 = 6.0;

pub fn slot_name_y(canvas: Canvas) -> f32 {
    canvas.h - MOUTH_H - HINT_H as f32 - SLOT_NAME_GAP
}

pub fn draw_slot_title(canvas: Canvas, title: Printed, alpha: f32, out: &mut Vec<Draw>) {
    let (Some(tex), true) = (title.face, alpha > 0.0) else {
        return;
    };
    let (w, h) = (title.w as f32, crate::plate::TITLE_LINE_H as f32);
    out.push(Draw::Tex {
        x: canvas.centred(w),
        y: slot_name_y(canvas) + HINT_H as f32 - h,
        w,
        h,
        tex,
        alpha,
    });
}

/// slotPlus (GKD): where the Disk System drive's lamp sits on its strip, as `LAMP` in
/// tools/slot_art/diskdrive.py.
pub const DRIVE_LAMP: (f32, f32) = (474.0, 21.0);

/// slotPlus (GKD): the Disk System drive, `rise` of the way up from under the foot of the
/// screen (0 hidden, 1 covering the NES's bay), with nothing in it.
pub fn draw_disk_drive(canvas: Canvas, drive: (TexId, TexId), rise: f32, out: &mut Vec<Draw>) {
    let rise = rise.clamp(0.0, 1.0);
    if rise <= 0.0 {
        return;
    }
    let down = ((1.0 - ease(rise)) * MOUTH_H).round();
    strip_at(canvas, drive.0, 1.0, down, out);
    strip_at(canvas, drive.1, 1.0, down, out);
}

/// slotPlus (GKD): the drive's lamp, lit while a disk is in.
pub fn draw_drive_lamp(canvas: Canvas, alpha: f32, out: &mut Vec<Draw>) {
    let x = canvas.centred(crate::bitmaps::SLOT_W as f32) + DRIVE_LAMP.0;
    let y = band_y(canvas) + DRIVE_LAMP.1;
    let mut rect = |dx: f32, dy: f32, w: f32, h: f32, c: [f32; 3], a: f32| {
        out.push(Draw::Rect {
            x: x + dx,
            y: y + dy,
            w,
            h,
            colour: [c[0], c[1], c[2], a * alpha],
        });
    };
    let red = [1.0, 0.22, 0.16];
    rect(-6.0, -5.0, 13.0, 11.0, red, 0.16);
    rect(-4.0, -3.0, 9.0, 7.0, red, 0.26);
    rect(-2.0, -2.0, 5.0, 5.0, [1.0, 0.25, 0.19], 1.0);
    rect(-1.0, -1.0, 1.0, 1.0, [1.0, 0.78, 0.7], 1.0);
}

/// slotPlus (GKD): where the NES slot's power light sits on its strip, as `LED` in
/// tools/slot_art/nes.py.
pub const NES_LIGHT: (f32, f32) = (66.0, 49.0);

/// slotPlus (GKD): the NES slot's power light, lit: drawn over the front strip once a pak
/// is seated, before the game takes the screen (the user, 2026-12-12). The plugged strip
/// has it lit already.
pub fn draw_power_light(canvas: Canvas, alpha: f32, out: &mut Vec<Draw>) {
    draw_power_light_at(canvas, NES_LIGHT, alpha, out);
}

/// slotPlus (GKD): where the Genesis slot's power light sits, in its red strip in front of
/// the slot, as `LED` in tools/slot_art/genesis.py.
pub const MD_LIGHT: (f32, f32) = (360.0, 51.0);

/// A slot's power light, lit, at its place on the strip.
pub fn draw_power_light_at(canvas: Canvas, at: (f32, f32), alpha: f32, out: &mut Vec<Draw>) {
    let x = canvas.centred(crate::bitmaps::SLOT_W as f32) + at.0;
    let y = band_y(canvas) + at.1;
    let mut rect = |dx: f32, dy: f32, w: f32, h: f32, c: [f32; 3], a: f32| {
        out.push(Draw::Rect {
            x: x + dx,
            y: y + dy,
            w,
            h,
            colour: [c[0], c[1], c[2], a * alpha],
        });
    };
    let red = [1.0, 0.24, 0.16];
    // The glow on the plastic round it, then the lens and its glint.
    rect(-8.0, -6.0, 17.0, 13.0, red, 0.14);
    rect(-6.0, -4.0, 13.0, 9.0, red, 0.22);
    rect(-3.0, -2.0, 7.0, 5.0, [1.0, 0.27, 0.19], 1.0);
    rect(-2.0, -2.0, 3.0, 2.0, [1.0, 0.75, 0.67], 1.0);
}

pub fn draw_plugged_slot(canvas: Canvas, plugged: Option<TexId>, alpha: f32, out: &mut Vec<Draw>) {
    if let Some(tex) = plugged {
        strip(canvas, tex, alpha, out);
    }
}

pub fn draw_empty_slot(canvas: Canvas, slot: Option<(TexId, TexId)>, out: &mut Vec<Draw>) {
    draw_slot_back(canvas, slot, 1.0, out);
    draw_slot_front(canvas, slot, 1.0, out);
}

fn travel(seat: f32, catch: f32) -> f32 {
    if seat < CATCH_IN {
        catch * ease(seat / CATCH_IN)
    } else if seat < CATCH_OUT {
        catch + CREEP * (seat - CATCH_IN) / (CATCH_OUT - CATCH_IN)
    } else {
        let caught = catch + CREEP;
        caught + (1.0 - caught) * ease((seat - CATCH_OUT) / (1.0 - CATCH_OUT))
    }
}

/// slotPlus (GKD): what docks in what: a Satellaview memory pack in its adapter cart, or a
/// 32X cart in the 32X.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Dock {
    Satellaview,
    Sega32x,
}

/// The two pieces' measures, in canvas units of the cart's box: the row of the cart's
/// picture that stands level with the adapter's top once docked, the row its head ends at
/// (above it shows in front of the adapter, below it goes down inside), the box's height,
/// and the adapter's width and height.
struct DockSpec {
    level: f32,
    head_foot: f32,
    box_w: f32,
    box_h: f32,
    adapter_w: f32,
    adapter_h: f32,
    /// The adapter's rows that stay on top of the console when it goes in, drawn in front of
    /// the slot (the 32X's head); None when the whole adapter goes into the slot.
    adapter_head: Option<f32>,
    /// slotPlus (GKD): the adapter's row where a cart dropping in front of it goes out of
    /// sight, the near lip of the slot in its top (the Satellaview's dark opening). None
    /// when the cart's head stays in front and the rest goes behind the adapter (the 32X).
    mouth: Option<f32>,
    /// The row of the cart's picture its top is at.
    top: f32,
}

/// slotPlus (GKD): how far through docking the cart comes to rest in the adapter: the end
/// of its drop, when the click sounds.
pub const DOCK_SEATED: f32 = 0.92;

/// How far below the top of the screen a raised cart's top stays.
const DOCK_MARGIN: f32 = 6.0;

impl DockSpec {
    /// How far the cart rises from docked, in rows (up, so less than 0): clear of the
    /// adapter's top, or, for a cart dropping in front of the adapter into the slot in its
    /// top, only clear of that slot's lip.
    fn raise(&self) -> f32 {
        match self.mouth {
            Some(_) => -(self.box_h - self.head_foot + 6.0),
            None => -(self.box_h - self.level + 6.0),
        }
    }
}

impl Dock {
    /// Where a docked pair's box `[y, h]` stands: as given, but no lower than leaves the
    /// adapter's head resting on the slot's lip at `lip`, when its head stays out.
    fn resting_y(self, [y, h]: [f32; 2], lip: f32) -> f32 {
        let s = self.spec();
        match s.adapter_head {
            Some(head) => {
                let stem = (s.adapter_h - head) * h / s.box_h;
                y.min(lip - h + stem)
            }
            None => y,
        }
    }

    fn spec(self) -> DockSpec {
        match self {
            // The pack drops in front of the adapter's top into the dark slot there, going
            // out of sight at the slot's near lip (52 down the adapter) until only its head
            // stands out of it: the head's foot (106 down the pack's picture) at the lip,
            // its top a little above the adapter's. The adapter is as wide as the cart's box.
            Dock::Satellaview => DockSpec {
                level: 106.0 - 52.0 + crate::bitmaps::SNES_TOP as f32,
                head_foot: 106.0 + crate::bitmaps::SNES_TOP as f32,
                box_w: crate::bitmaps::SNES_CART_W as f32,
                box_h: crate::bitmaps::SNES_CART_H as f32,
                adapter_w: crate::bitmaps::BSX_W as f32,
                adapter_h: crate::bitmaps::BSX_H as f32,
                adapter_head: None,
                mouth: Some(52.0),
                top: 45.0 + crate::bitmaps::SNES_TOP as f32,
            },
            // A 32X cart goes two fifths of the way down into the slot in the 32X's top;
            // the 32X is half as wide again as the cart.
            Dock::Sega32x => DockSpec {
                level: 104.0 + crate::bitmaps::MD_TOP as f32,
                head_foot: 104.0 + crate::bitmaps::MD_TOP as f32,
                box_w: crate::bitmaps::MD_CART_W as f32,
                box_h: crate::bitmaps::MD_CART_H as f32,
                adapter_w: crate::bitmaps::X32A_W as f32,
                adapter_h: crate::bitmaps::X32A_H as f32,
                // Only the stem goes into the console's slot; the head sits on top of it
                // (the user), as the 32X sat on the Genesis.
                adapter_head: Some(crate::bitmaps::X32A_HEAD_FOOT as f32),
                mouth: None,
                top: crate::bitmaps::MD_TOP as f32,
            },
        }
    }
}

/// slotPlus (GKD): a memory pack and its adapter cart, `dock` of the way through docking, in
/// the cart's box `[x, y, w, h]`. See `draw_docked_in`.
pub fn draw_docked(
    canvas: Canvas,
    at: [f32; 4],
    pack: TexId,
    adapter: TexId,
    dock: f32,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    draw_docked_in(Dock::Satellaview, canvas, at, pack, adapter, dock, alpha, out);
}

/// slotPlus (GKD): a cart and what it docks in, `dock` of the way through docking, in the
/// cart's box `[x, y, w, h]`. The cart rises off the shelf, the adapter flies in from the
/// right to stand where it stood, and the cart drops down into the slot in the adapter's
/// top. Docked, the two go into the console's slot together, the adapter's foot where a
/// cart's would be.
#[allow(clippy::too_many_arguments)]
pub fn draw_docked_in(
    kind: Dock,
    canvas: Canvas,
    [x, y, w, h]: [f32; 4],
    pack: TexId,
    adapter: TexId,
    dock: f32,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    let g = DockGeometry::new(kind, canvas, [x, y, w, h], dock);
    if let Some(mouth) = g.spec.mouth {
        // In front of the adapter, cut off at its slot's near lip: the rest is in the slot.
        if g.fly > 0.0 {
            out.push(g.adapter(adapter, alpha));
        }
        let lip = match g.fly > 0.0 {
            true => g.adapter_y + mouth * g.u,
            false => f32::INFINITY,
        };
        if let Some(part) = g.above(pack, lip, alpha) {
            out.push(part);
        }
        return;
    }
    // Below the head goes in behind the adapter; the head stays in front.
    out.push(g.part(pack, true, alpha));
    if g.fly > 0.0 {
        out.push(Draw::Tex {
            x: g.adapter_x,
            y: g.adapter_y,
            w: g.aw,
            h: g.ah,
            tex: adapter,
            alpha,
        });
    }
    out.push(g.part(pack, false, alpha));
}

/// slotPlus (GKD): what of a docked pair stays in front of the console's slot, drawn after
/// the slot's front: the 32X's head and the cart standing in it, so only the 32X's stem goes
/// into the slot. Nothing for a Satellaview adapter, which goes in whole.
#[allow(clippy::too_many_arguments)]
pub fn draw_docked_front(
    kind: Dock,
    canvas: Canvas,
    [x, y, w, h]: [f32; 4],
    pack: TexId,
    adapter: TexId,
    dock: f32,
    alpha: f32,
    out: &mut Vec<Draw>,
) {
    let g = DockGeometry::new(kind, canvas, [x, y, w, h], dock);
    let s = &g.spec;
    let Some(head) = s.adapter_head else {
        return;
    };
    if g.fly <= 0.0 {
        return;
    }
    let k = g.ah / s.adapter_h;
    out.push(Draw::Part {
        x: g.adapter_x,
        y: g.adapter_y,
        w: g.aw,
        h: head * k,
        tex: adapter,
        alpha,
        uv: [0.0, 0.0, 1.0, head / s.adapter_h],
    });
    out.push(g.part(pack, false, alpha));
}

/// Where a docking pair's pieces are, `dock` of the way through.
struct DockGeometry {
    spec: DockSpec,
    x: f32,
    w: f32,
    u: f32,
    y: f32,
    pack_dy: f32,
    fly: f32,
    adapter_x: f32,
    adapter_y: f32,
    aw: f32,
    ah: f32,
}

impl DockGeometry {
    /// Where the pieces are; the pair drawn smaller about the box's foot when, raised, the
    /// cart would go off the top of the screen (a large shelf zoom), which it no longer does
    /// as the pair shrinks on its way into the slot.
    fn new(kind: Dock, canvas: Canvas, [x, y, w, h]: [f32; 4], dock: f32) -> Self {
        let s = kind.spec();
        let u = h / s.box_h;
        let tallest = (s.adapter_h + s.level - s.top - s.raise()) * u;
        let room = y + h - DOCK_MARGIN;
        match tallest > room && tallest > 0.0 {
            true => {
                let k = room / tallest;
                let (nw, nh) = (w * k, h * k);
                Self::at(kind, canvas, [x + (w - nw) / 2.0, y + h - nh, nw, nh], dock)
            }
            false => Self::at(kind, canvas, [x, y, w, h], dock),
        }
    }

    fn at(kind: Dock, canvas: Canvas, [x, y, w, h]: [f32; 4], dock: f32) -> Self {
        let s = kind.spec();
        let u = h / s.box_h;
        let ah = s.adapter_h * u;
        let aw = w * s.adapter_w / s.box_w;
        let adapter_y = y + h - ah;
        // The cart's picture is drawn at this offset down from the box: 0 on the shelf, its
        // level row at the adapter's top when docked, and over the adapter before it drops.
        let docked = adapter_y - (y + s.level * u);
        let raised = docked + s.raise() * u;
        let phase = |a: f32, b: f32| ((dock - a) / (b - a)).clamp(0.0, 1.0);
        let rise = ease(phase(0.0, 0.3));
        let fly = phase(0.22, 0.62);
        let drop = phase(0.62, DOCK_SEATED);
        let drop = drop * drop; // it falls, and stops in the slot
        let pack_dy = raised * rise + (docked - raised) * drop;
        // The adapter comes in from beyond the right edge, slowing as it arrives.
        let fly = 1.0 - (1.0 - fly).powi(3);
        let from = canvas.w + 8.0;
        let to = x - (aw - w) / 2.0;
        DockGeometry {
            spec: s,
            x,
            w,
            u,
            y,
            pack_dy,
            fly,
            adapter_x: from + (to - from) * fly,
            adapter_y,
            aw,
            ah,
        }
    }

    /// The adapter where it is.
    fn adapter(&self, adapter: TexId, alpha: f32) -> Draw {
        Draw::Tex {
            x: self.adapter_x,
            y: self.adapter_y,
            w: self.aw,
            h: self.ah,
            tex: adapter,
            alpha,
        }
    }

    /// The cart down to the screen row `lip`, below which it is in the adapter's slot; None
    /// when none of it is above.
    fn above(&self, pack: TexId, lip: f32, alpha: f32) -> Option<Draw> {
        let (x, w) = (self.x, self.w);
        let s = &self.spec;
        let top = self.y + self.pack_dy;
        let v1 = ((lip - top) / self.u).min(s.box_h);
        (v1 > 0.0).then(|| Draw::Part {
            x,
            y: top,
            w,
            h: v1 * self.u,
            tex: pack,
            alpha,
            uv: [0.0, 0.0, 1.0, v1 / s.box_h],
        })
    }

    /// The cart's head, or (`below`) the rest of it, which goes down inside the adapter.
    fn part(&self, pack: TexId, below: bool, alpha: f32) -> Draw {
        let (x, w) = (self.x, self.w);
        let s = &self.spec;
        let (v0, v1) = match below {
            true => (s.head_foot, s.box_h),
            false => (0.0, s.head_foot),
        };
        Draw::Part {
            x,
            y: self.y + self.pack_dy + v0 * self.u,
            w,
            h: (v1 - v0) * self.u,
            tex: pack,
            alpha,
            uv: [0.0, v0 / s.box_h, 1.0, (v1 - v0) / s.box_h],
        }
    }
}

pub fn ease(u: f32) -> f32 {
    u * u * u * (u * (u * 6.0 - 15.0) + 10.0)
}
