use slot_gfx::Canvas;
use slot_store::{Cart, Core};

use crate::bitmaps::{self, GB_CHIP_H, GB_CHIP_W};
use crate::cart::{
    cart_back_shell, clean_label, gb_backing, gb_shell_of, CartFace, CART_H, CART_W, GB_CART_H,
    GB_CART_W, LYNX_CART_H, LYNX_CART_W, LYNX_LABEL_W, LYNX_LABEL_X,
};
use crate::shelf::foot_y;
use crate::silhouette::GbShell;
use crate::slot_chrome::ease;
use crate::text;

pub const BOARD_W: u32 = CART_W;
pub const BOARD_H: u32 = CART_H;

/// The black ROM chip on `assets/board.png`: x 61..132, y 48..138.
pub const ROM_X: u32 = 61;
pub const ROM_Y: u32 = 48;
pub const ROM_W: u32 = 71;
pub const ROM_H: u32 = 90;

const MARK_LINE_CHARS: usize = 10;
const MARK_LINES: usize = 3;
const MARK_PAD: u32 = 4;
const MARK_PX: f32 = 10.0;
const MARK_MIN_PX: f32 = 6.0;
const MARK_INK: [u8; 3] = [0xbd, 0xbd, 0xbd];

pub fn rom_marking(stem: &str) -> Vec<String> {
    let mut title: Vec<String> = Vec::new();
    for word in clean_label(stem).to_uppercase().split_whitespace() {
        match title.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= MARK_LINE_CHARS => {
                line.push(' ');
                line.push_str(word);
            }
            _ => title.push(word.to_string()),
        }
    }
    if title.len() > MARK_LINES {
        let tail = title.split_off(MARK_LINES - 1).join(" ");
        title.push(tail);
    }
    title
}

pub fn rom_marking_face(stem: &str) -> CartFace {
    marking_face(&rom_marking(stem))
}

pub fn bare_board_face() -> CartFace {
    bitmap_face(bitmaps::board(), BOARD_W, BOARD_H)
}

pub fn update_cart_face() -> CartFace {
    bitmap_face(bitmaps::update_cart(), CART_W, CART_H)
}

pub fn baseos_cart_face() -> CartFace {
    bitmap_face(bitmaps::baseos_cart(), CART_W, CART_H)
}

/// slotPlus (GKD): BaseOS's cart with BasedOS's name, in the look of its boot screen.
pub fn basedos_cart_face() -> CartFace {
    bitmap_face(bitmaps::basedos_cart(), CART_W, CART_H)
}

fn marking_face(title: &[String]) -> CartFace {
    marking_sized(title, ROM_W, ROM_H)
}

/// slotPlus: the ROM chip on `assets/ws_board.png` (drawn by `assets/src/carts.py`,
/// `WS_ROM`), a wide one lying across the board.
pub const WS_ROM_X: u32 = 124;
pub const WS_ROM_Y: u32 = 28;
pub const WS_ROM_W: u32 = 112;
pub const WS_ROM_H: u32 = 60;
/// slotPlus: where the game's name is marked on the Pokémon mini board's chip, as
/// `PM_ROM` in assets/src/carts.py.
pub const PM_ROM_X: u32 = 95;
pub const PM_ROM_Y: u32 = 24;
pub const PM_ROM_W: u32 = 102;
pub const PM_ROM_H: u32 = 46;
/// slotPlus 3.3: the big square chip on a PICO-8 cart's board (assets/src/carts.py P8_ROM).
/// slotPlus (GKD): the program ROM on the NES board, as `NES_ROM` in carts.py.
pub const NES_ROM_X: u32 = 60;
pub const NES_ROM_Y: u32 = 214 + bitmaps::NES_TOP;
pub const NES_ROM_W: u32 = 88;
pub const NES_ROM_H: u32 = 38;
/// slotPlus (GKD): the blank sticker on a disk card's back, `DISK_NAME` moved by `DISK_AT`.
pub const DISK_NAME_X: u32 = 85;
pub const DISK_NAME_Y: u32 = 252;
pub const DISK_NAME_W: u32 = 134;
pub const DISK_NAME_H: u32 = 40;
/// slotPlus (GKD): the same on the Famicom board, `FC_ROM` in carts.py moved by `FC_AT`.
pub const FC_ROM_X: u32 = 41;
pub const FC_ROM_Y: u32 = 226 + bitmaps::NES_TOP;
pub const FC_ROM_W: u32 = 94;
pub const FC_ROM_H: u32 = 38;
/// slotPlus (GKD): the program ROM on the N64 board, as `N64_ROM` in carts.py.
pub const N64_ROM_X: u32 = 116;
pub const N64_ROM_Y: u32 = 118;
pub const N64_ROM_W: u32 = 132;
pub const N64_ROM_H: u32 = 28;
/// slotPlus (GKD): the ROM on a Sega Card's board, as `SMSCARD_ROM` in insides.py, moved to
/// the card's place in the Master System canvas (`SMSCARD_AT` in carts.py, 80 across, 2 down).
pub const SMSCARD_ROM_X: u32 = 104;
pub const SMSCARD_ROM_Y: u32 = 8 + bitmaps::SMS_TOP;
pub const SMSCARD_ROM_W: u32 = 64;
pub const SMSCARD_ROM_H: u32 = 12;
/// slotPlus (GKD): the program ROM on the Master System board, as `SMS_ROM` in carts.py.
pub const SMS_ROM_X: u32 = 76;
pub const SMS_ROM_Y: u32 = 60 + bitmaps::SMS_TOP;
pub const SMS_ROM_W: u32 = 120;
pub const SMS_ROM_H: u32 = 24;
/// slotPlus (GKD): the program ROM on the Genesis board, as `MD_ROM` in carts.py.
pub const MD_ROM_X: u32 = 62;
pub const MD_ROM_Y: u32 = 102 + bitmaps::MD_TOP;
pub const MD_ROM_W: u32 = 150;
pub const MD_ROM_H: u32 = 24;
/// slotPlus (GKD): the program ROM on the 32X board, as `X32_ROM` in carts.py.
pub const X32_ROM_X: u32 = 84;
pub const X32_ROM_Y: u32 = 104 + bitmaps::MD_TOP;
pub const X32_ROM_W: u32 = 130;
pub const X32_ROM_H: u32 = 24;
/// slotPlus (GKD): the program ROM on Tengen's board: the NES board turned over, contacts at
/// the top (`tengen` in assets/src/insides.py).
pub const TENGEN_ROM_X: u32 = 156;
pub const TENGEN_ROM_Y: u32 = 86;
/// slotPlus (GKD): the program ROM on the SNES board, as `SNES_ROM` in carts.py.
pub const SNES_ROM_X: u32 = 128;
pub const SNES_ROM_Y: u32 = 66 + bitmaps::SNES_TOP;
pub const SNES_ROM_W: u32 = 126;
pub const SNES_ROM_H: u32 = 26;
/// slotPlus (GKD): the memory pack's flash chip marking (`PACK_FLASH` in carts.py, on the
/// canvas).
pub const PACK_ROM_X: u32 = 106;
pub const PACK_ROM_Y: u32 = 83 + bitmaps::SNES_TOP;
pub const PACK_ROM_W: u32 = 92;
pub const PACK_ROM_H: u32 = 21;
pub const PICO8_ROM_X: u32 = 40;
pub const PICO8_ROM_Y: u32 = 44;
pub const PICO8_ROM_W: u32 = 110;
pub const PICO8_ROM_H: u32 = 110;
/// slotPlus: the same on the Game Gear board's tall chip, as `GG_ROM` in carts.py.
pub const GG_ROM_X: u32 = 136;
pub const GG_ROM_Y: u32 = 112 + bitmaps::GG_TOP;
pub const GG_ROM_W: u32 = 66;
pub const GG_ROM_H: u32 = 90;
/// slotPlus: the same on the NeoGeo Pocket board's tall chip, as `NGP_ROM` in carts.py.
pub const NGP_ROM_X: u32 = 124;
pub const NGP_ROM_Y: u32 = 63 + bitmaps::NGP_TOP;
pub const NGP_ROM_W: u32 = 66;
pub const NGP_ROM_H: u32 = 121;
/// slotPlus: the same on the DS card board's big chip, as `NDS_ROM` in carts.py.
pub const NDS_ROM_X: u32 = 52;
pub const NDS_ROM_Y: u32 = 92;
pub const NDS_ROM_W: u32 = 126;
pub const NDS_ROM_H: u32 = 78;
/// slotPlus: where a NeoGeo Pocket pak's foot starts. The foot, with its plaques, is one
/// piece with the back, so it stays on when the lid comes off and hides most of the
/// contacts.
const NGP_FOOT_Y: u32 = 211;

/// slotPlus: carts whose back can be turned to, with nothing to pick there, only the
/// board (and the play-time sticker) to see.
pub fn shows_board_alone(platform: slot_store::Platform) -> bool {
    // slotPlus: the PokeDaisy shelf's carts play on PokeDaisy alone, so START just opens them.
    matches!(
        platform,
        slot_store::Platform::Ws
            | slot_store::Platform::Pm
            | slot_store::Platform::Gg
            | slot_store::Platform::Ngp
            | slot_store::Platform::Nds
            | slot_store::Platform::PdGba
            | slot_store::Platform::PdGb
            | slot_store::Platform::PdGbc
            | slot_store::Platform::PdNds
            // slotPlus 3.3: PICO-8 carts play on fake-08 alone.
            | slot_store::Platform::Pico8
            // slotPlus (GKD): and the NES shelf's on FCEUmm alone.
            | slot_store::Platform::Nes
            // slotPlus (GKD): and the N64 shelf's on arqN64 alone.
            | slot_store::Platform::N64
            // slotPlus (GKD): and the Genesis and 32X shelves' on PicoDrive alone.
            | slot_store::Platform::Md
            | slot_store::Platform::Sega32x
    )
}

fn marking_sized(title: &[String], w: u32, h: u32) -> CartFace {
    let mut face = CartFace {
        rgba: vec![0; (w * h * 4) as usize],
        w,
        h,
    };
    let Some(font) = text::label_font() else {
        return face;
    };
    let max_w = (w - 2 * MARK_PAD) as f32;
    let line_h = (MARK_PX * 1.25).ceil() as u32;
    let mut top = h.saturating_sub(line_h * title.len() as u32) / 2;
    for line in title {
        let layout = text::fit(font, line, max_w, 1, MARK_PX, MARK_MIN_PX);
        ink_band(&mut face, top, line_h, &layout, MARK_INK, 1.0);
        top += line_h;
    }
    face
}

pub fn board_face(cart: &Cart) -> CartFace {
    if let Some(shell) = gb_shell_of(cart) {
        // slotPlus 3.3: a Game Boy or Game Boy Color cart's three cores; PokeDaisy's carts
        // keep the board they had.
        let board = match cart.platform {
            slot_store::Platform::Gb | slot_store::Platform::Gbc => bitmaps::gb_board_three(),
            _ => bitmaps::gb_board_empty(),
        };
        return gb_backing(board, shell);
    }
    if cart.platform == slot_store::Platform::Ws {
        let (w, h) = bitmaps::Mould::Ws.size();
        let mut face = CartFace {
            rgba: bitmaps::extra_board(bitmaps::Mould::Ws).to_vec(),
            w,
            h,
        };
        let mark = marking_sized(&rom_marking(&cart.stem), WS_ROM_W, WS_ROM_H);
        over(&mut face, &mark, WS_ROM_X, WS_ROM_Y);
        return face;
    }
    // slotPlus 3.4: a PokeDaisy DS card has a DS card's board.
    let chip = match cart.platform.hardware() {
        slot_store::Platform::Pm => {
            Some((bitmaps::Mould::Pm, (PM_ROM_X, PM_ROM_Y, PM_ROM_W, PM_ROM_H)))
        }
        slot_store::Platform::Pico8 => Some((
            bitmaps::Mould::Pico8,
            (PICO8_ROM_X, PICO8_ROM_Y, PICO8_ROM_W, PICO8_ROM_H),
        )),
        slot_store::Platform::Gg => Some((
            crate::cart::mould_of(cart),
            (GG_ROM_X, GG_ROM_Y, GG_ROM_W, GG_ROM_H),
        )),
        slot_store::Platform::Nes if crate::cart::mould_of(cart) == bitmaps::Mould::Disk => Some((
            bitmaps::Mould::Disk,
            (DISK_NAME_X, DISK_NAME_Y, DISK_NAME_W, DISK_NAME_H),
        )),
        slot_store::Platform::Nes
            if matches!(
                crate::cart::mould_of(cart),
                bitmaps::Mould::Fc
                    | bitmaps::Mould::FcNamco
                    | bitmaps::Mould::FcKonami
                    | bitmaps::Mould::FcBandai
                    | bitmaps::Mould::FcTall
            ) =>
        {
            Some((
                crate::cart::mould_of(cart),
                (FC_ROM_X, FC_ROM_Y, FC_ROM_W, FC_ROM_H),
            ))
        }
        slot_store::Platform::Nes if crate::cart::reads_turned(crate::cart::mould_of(cart)) => {
            Some((
                crate::cart::mould_of(cart),
                (TENGEN_ROM_X, TENGEN_ROM_Y, NES_ROM_W, NES_ROM_H),
            ))
        }
        slot_store::Platform::Nes => Some((
            bitmaps::Mould::Nes,
            (NES_ROM_X, NES_ROM_Y, NES_ROM_W, NES_ROM_H),
        )),
        slot_store::Platform::Snes if crate::cart::mould_of(cart) == bitmaps::Mould::Pack => {
            Some((
                bitmaps::Mould::Pack,
                (PACK_ROM_X, PACK_ROM_Y, PACK_ROM_W, PACK_ROM_H),
            ))
        }
        slot_store::Platform::Snes => Some((
            crate::cart::mould_of(cart),
            (SNES_ROM_X, SNES_ROM_Y, SNES_ROM_W, SNES_ROM_H),
        )),
        slot_store::Platform::N64 => Some((
            bitmaps::Mould::N64,
            (N64_ROM_X, N64_ROM_Y, N64_ROM_W, N64_ROM_H),
        )),
        slot_store::Platform::Sms if crate::cart::mould_of(cart) == bitmaps::Mould::SmsCard => {
            Some((
                bitmaps::Mould::SmsCard,
                (SMSCARD_ROM_X, SMSCARD_ROM_Y, SMSCARD_ROM_W, SMSCARD_ROM_H),
            ))
        }
        slot_store::Platform::Sms => Some((
            crate::cart::mould_of(cart),
            (SMS_ROM_X, SMS_ROM_Y, SMS_ROM_W, SMS_ROM_H),
        )),
        slot_store::Platform::Sega32x => Some((
            bitmaps::Mould::X32,
            (X32_ROM_X, X32_ROM_Y, X32_ROM_W, X32_ROM_H),
        )),
        // A Mega Drive cart has the Genesis board in its own shell.
        slot_store::Platform::Md => Some((
            crate::cart::mould_of(cart),
            (MD_ROM_X, MD_ROM_Y, MD_ROM_W, MD_ROM_H),
        )),
        slot_store::Platform::Nds => Some((
            bitmaps::Mould::Nds,
            (NDS_ROM_X, NDS_ROM_Y, NDS_ROM_W, NDS_ROM_H),
        )),
        slot_store::Platform::Ngp => Some((
            bitmaps::Mould::Ngp,
            (NGP_ROM_X, NGP_ROM_Y, NGP_ROM_W, NGP_ROM_H),
        )),
        _ => None,
    };
    if let Some((mould, (x, y, w, h))) = chip {
        let (fw, fh) = mould.size();
        let mut face = CartFace {
            rgba: bitmaps::extra_board(mould).to_vec(),
            w: fw,
            h: fh,
        };
        // slotPlus (GKD): an NES board takes 60% of its pak, so the back half's plastic
        // shows above it.
        if matches!(
            mould,
            bitmaps::Mould::Nes
                | bitmaps::Mould::Fc
                | bitmaps::Mould::FcNamco
                | bitmaps::Mould::FcKonami
                | bitmaps::Mould::FcBandai
                | bitmaps::Mould::FcTall
                | bitmaps::Mould::Camerica
                | bitmaps::Mould::Tengen
                | bitmaps::Mould::Disk
                | bitmaps::Mould::Snes
                | bitmaps::Mould::Sfc
                | bitmaps::Mould::Pack
                | bitmaps::Mould::N64
                | bitmaps::Mould::Sms
                | bitmaps::Mould::SmsJp
                | bitmaps::Mould::Md
                | bitmaps::Mould::Mdj
                | bitmaps::Mould::MdEa
                | bitmaps::Mould::MdAccolade
                | bitmaps::Mould::MdCodemasters
                | bitmaps::Mould::MdVr
                | bitmaps::Mould::MdSk
                | bitmaps::Mould::X32
        ) {
            let mut inside = bitmaps::extra_interior(mould).to_vec();
            // The back half takes the cart's colour, as the front does. A Master System or
            // Genesis inside is drawn in neutral grey for it (black inside as well as out, the
            // user's photographs).
            let colour = crate::shell::shell_for(cart).colour;
            // slotPlus (GKD): the others are drawn in their system's own plastic, so each
            // pixel is first read as light or dark against that plastic (the user,
            // 2026-12-19: a red cart is red inside too).
            let plastic = match mould {
                bitmaps::Mould::Sms
                | bitmaps::Mould::SmsJp
                | bitmaps::Mould::Md
                | bitmaps::Mould::Mdj
                | bitmaps::Mould::MdEa
                | bitmaps::Mould::MdAccolade
                | bitmaps::Mould::MdCodemasters
                | bitmaps::Mould::MdVr
                | bitmaps::Mould::MdSk
                | bitmaps::Mould::X32 => None,
                _ => Some(usual_light(&inside)),
            };
            for px in inside.chunks_exact_mut(4) {
                if let Some(plastic) = plastic {
                    let light = u32::from(px[0]) + u32::from(px[1]) + u32::from(px[2]);
                    let grey = (light * 128 / plastic.max(1)).min(255) as u8;
                    px[..3].fill(grey);
                }
                for c in 0..3 {
                    px[c] = crate::cart::overlay(px[c], colour[c]);
                }
            }
            let board = std::mem::replace(&mut face.rgba, inside);
            let board = CartFace {
                rgba: board,
                w: fw,
                h: fh,
            };
            over(&mut face, &board, 0, 0);
        }
        // slotPlus 3.3: a PICO-8 chip carries the name the cart's code gives.
        let name = match cart.platform {
            slot_store::Platform::Pico8 => crate::cart::label_text(cart),
            _ => cart.stem.clone(),
        };
        let mark = marking_sized(&rom_marking(&name), w, h);
        over(&mut face, &mark, x, y);
        if cart.platform == slot_store::Platform::Ngp {
            keep_foot(
                &mut face,
                &crate::cart::cart_face_with(cart, None),
                NGP_FOOT_Y,
            );
        }
        return face;
    }
    let mut face = CartFace {
        rgba: bitmaps::board().to_vec(),
        w: BOARD_W,
        h: BOARD_H,
    };
    over(&mut face, &rom_marking_face(&cart.stem), ROM_X, ROM_Y);
    face
}

/// Lay the rows of the cart's own face from `from_y` down over the board: the part of
/// the shell that stays when the lid comes off.
fn keep_foot(board: &mut CartFace, front: &CartFace, from_y: u32) {
    if (board.w, board.h) != (front.w, front.h) {
        return;
    }
    let start = (from_y * front.w * 4) as usize;
    let mut foot = CartFace {
        rgba: vec![0; front.rgba.len()],
        w: front.w,
        h: front.h,
    };
    foot.rgba[start..].copy_from_slice(&front.rgba[start..]);
    over(board, &foot, 0, 0);
}

fn ink_band(
    face: &mut CartFace,
    top: u32,
    band: u32,
    layout: &text::Layout,
    ink: [u8; 3],
    strength: f32,
) {
    let band = band.min(face.h.saturating_sub(top));
    for (i, a) in text::coverage(face.w, band, layout).into_iter().enumerate() {
        let a = (a as f32 * strength).round() as u8;
        if a == 0 {
            continue;
        }
        let at = ((top * face.w) as usize + i) * 4;
        let (a, d_a) = (a as f32 / 255.0, face.rgba[at + 3] as f32 / 255.0);
        let out_a = a + d_a * (1.0 - a);
        for (k, &c) in ink.iter().enumerate() {
            let d_rgb = face.rgba[at + k] as f32 / 255.0;
            let out_rgb = (c as f32 / 255.0 * a + d_rgb * d_a * (1.0 - a)) / out_a;
            face.rgba[at + k] = (out_rgb * 255.0).round() as u8;
        }
        face.rgba[at + 3] = (out_a * 255.0).round() as u8;
    }
}

fn ink_turned(face: &mut CartFace, layout: &text::Layout, ink: [u8; 3], strength: f32) {
    let band = face.w;
    let cov = text::coverage(face.h, band, layout);
    for (i, a) in cov.into_iter().enumerate() {
        let a = (a as f32 * strength).round() as u8;
        if a == 0 {
            continue;
        }
        let (along, across) = (i as u32 % face.h, i as u32 / face.h);
        let at = (((face.h - 1 - along) * face.w + across) * 4) as usize;
        let (a, d_a) = (a as f32 / 255.0, face.rgba[at + 3] as f32 / 255.0);
        let out_a = a + d_a * (1.0 - a);
        for (k, &c) in ink.iter().enumerate() {
            let d_rgb = face.rgba[at + k] as f32 / 255.0;
            let out_rgb = (c as f32 / 255.0 * a + d_rgb * d_a * (1.0 - a)) / out_a;
            face.rgba[at + k] = (out_rgb * 255.0).round() as u8;
        }
        face.rgba[at + 3] = (out_a * 255.0).round() as u8;
    }
}

fn over(dst: &mut CartFace, src: &CartFace, x: u32, y: u32) {
    for row in 0..src.h {
        for col in 0..src.w {
            let s = ((row * src.w + col) * 4) as usize;
            let a = src.rgba[s + 3] as u32;
            let (dx, dy) = (x + col, y + row);
            if a == 0 || dx >= dst.w || dy >= dst.h {
                continue;
            }
            let d = ((dy * dst.w + dx) * 4) as usize;
            for k in 0..3 {
                dst.rgba[d + k] =
                    ((src.rgba[s + k] as u32 * a + dst.rgba[d + k] as u32 * (255 - a)) / 255) as u8;
            }
            dst.rgba[d + 3] = dst.rgba[d + 3].max(a as u8);
        }
    }
}

fn bitmap_face(rgba: &[u8], w: u32, h: u32) -> CartFace {
    CartFace {
        rgba: rgba.to_vec(),
        w,
        h,
    }
}

pub fn board_x(canvas: Canvas) -> f32 {
    canvas.centred(BOARD_W as f32)
}

pub const BOARD_Y: f32 = 150.0;

pub const TURN_PAD: u32 = 2;

pub const LID_TURN: f32 = -5.0 * std::f32::consts::PI / 180.0;
pub const CHIP_TIP: f32 = 4.0 * std::f32::consts::PI / 180.0;
pub const HOP_LIFT: f32 = 10.0;

pub const SLIDE_SHARE: f32 = 160.0 / 420.0;
pub const SLIDE_UP: f32 = CART_H as f32 / 3.0;

pub fn slide_of(progress: f32) -> f32 {
    ease((progress / SLIDE_SHARE).clamp(0.0, 1.0))
}

pub fn lift_of(progress: f32) -> f32 {
    ease(((progress - SLIDE_SHARE) / (1.0 - SLIDE_SHARE)).clamp(0.0, 1.0))
}

pub const FINGERS: [(f32, f32); 32] = [
    (35.0, 43.0),
    (46.0, 52.0),
    (55.0, 61.0),
    (64.0, 70.0),
    (73.0, 79.0),
    (82.0, 88.0),
    (91.0, 97.0),
    (100.0, 106.0),
    (109.0, 115.0),
    (118.0, 124.0),
    (127.0, 133.0),
    (136.0, 142.0),
    (145.0, 151.0),
    (154.0, 160.0),
    (163.0, 169.0),
    (172.0, 178.0),
    (181.0, 187.0),
    (190.0, 196.0),
    (199.0, 205.0),
    (208.0, 214.0),
    (217.0, 223.0),
    (226.0, 232.0),
    (235.0, 241.0),
    (244.0, 250.0),
    (253.0, 259.0),
    (262.0, 268.0),
    (271.0, 277.0),
    (280.0, 286.0),
    (289.0, 295.0),
    (298.0, 304.0),
    (307.0, 313.0),
    (316.0, 324.0),
];
pub const FINGER_Y: f32 = 167.0;
pub const FINGER_H: f32 = 28.0;

pub const SOCKET_U: [f32; 2] = [99.5, 171.5];
pub const SOCKET_V: f32 = 59.1;
pub const SOCKET_W: u32 = 64;
pub const SOCKET_H: u32 = 46;

pub const CHIP_U: [f32; 2] = [101.0, 173.0];

/// slotPlus 3.3: the GBA board's three sockets, in a triangle right of the ROM chip, clear
/// of the notch at the top and the "2026 Slot." below: bottom left, top, bottom right.
pub const TRI_SOCKET_UV: [(f32, f32); 3] = [(92.0, 55.0), (134.0, 14.0), (176.0, 55.0)];
pub const CHIP_V: f32 = 60.6;
pub const CHIP_W: u32 = 59;
pub const CHIP_H: u32 = 41;

pub const SHADOW_W: u32 = 66;
pub const SHADOW_H: u32 = 12;

const NAME_PX: f32 = 17.0;
const NAME_MIN_PX: f32 = 8.0;
const SOCKET_INK: [u8; 3] = [0xee, 0xf5, 0xe6];
const CHIP_INK: [u8; 3] = [0xf2, 0xf2, 0xf2];

fn lid_rest(canvas: Canvas) -> Placed {
    Placed {
        x: canvas.centred(144.0),
        y: 70.5 + canvas.inset_y() - LID_REST_H / 2.0,
        w: 144.0,
        h: LID_REST_H,
    }
}

const LID_REST_H: f32 = 144.0 * CART_H as f32 / CART_W as f32;

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Placed {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn shelf_cart(canvas: Canvas) -> Placed {
    shelf_cart_at(canvas, canvas.centred(CART_W as f32), 1.0)
}

pub fn shelf_cart_at(canvas: Canvas, x: f32, scale: f32) -> Placed {
    let (w, h) = (CART_W as f32 * scale, CART_H as f32 * scale);
    Placed {
        x,
        y: foot_y(canvas, CART_H as f32) - h,
        w,
        h,
    }
}

/// slotPlus: whether a cart of `size` opens in the GBA's wide layout. The WonderSwan's is
/// near enough the GBA's shape; the squarer carts (Pokémon mini, Game Gear, NeoGeo
/// Pocket, DS) open the way a Game Boy cart does, their board resting larger and lower.
fn opens_wide((cw, ch): (u32, u32)) -> bool {
    let wide = CART_W as f32 / CART_H as f32;
    (cw as f32 / ch as f32) > wide * 0.9
}

/// slotPlus: where a squarer cart sits on the shelf, at its own shape, as the shelf
/// draws it.
fn shelf_cart_sized(canvas: Canvas, (cw, ch): (u32, u32), x: f32, scale: f32) -> Placed {
    let (w, h) = (cw as f32 * scale, ch as f32 * scale);
    Placed {
        x,
        y: foot_y(canvas, ch as f32) - h,
        w,
        h,
    }
}

/// `size` is the selected cart's own (`cart_box`); it shapes the opening of a cart that is
/// not a Game Boy's (`shell` is `None`) and not GBA-shaped.
pub fn shelf_cart_shaped(
    canvas: Canvas,
    shell: Option<GbShell>,
    size: (u32, u32),
    x: f32,
    scale: f32,
) -> Placed {
    if shell.is_none() {
        // At its own size, wide or not: a SNES or N64 cart opens the GBA's way but is
        // narrower than a GBA cart, and drawn as one it grew and stood off centre.
        return shelf_cart_sized(canvas, size, x, scale);
    }
    let (w, h) = (GB_CART_W as f32 * scale, GB_CART_H as f32 * scale);
    Placed {
        x,
        y: foot_y(canvas, GB_CART_H as f32) - h,
        w,
        h,
    }
}

const GB_BOARD_Y: f32 = 128.0;
const GB_BOARD_REST_H: f32 = 284.0;
const GB_LID_REST_H: f32 = 92.0;
const GB_LID_REST_Y: f32 = 56.0;
const GB_SLIDE_UP: f32 = 36.0;

pub fn board_from_shaped(
    canvas: Canvas,
    shell: Option<GbShell>,
    size: (u32, u32),
    shelf: Placed,
    progress: f32,
) -> Placed {
    if opens_in_place() {
        return board_in(shelf);
    }
    if shell.is_none() {
        if !opens_wide(size) {
            // As a Game Boy cart's: as tall as its board rests, no wider than a GBA's.
            let (cw, ch) = (size.0 as f32, size.1 as f32);
            let k = (GB_BOARD_REST_H / ch).min(BOARD_W as f32 / cw);
            let (w, h) = (cw * k, ch * k);
            let rest = Placed {
                x: canvas.centred(w),
                y: GB_BOARD_Y + canvas.inset_y() + (GB_BOARD_REST_H - h) / 2.0,
                w,
                h,
            };
            return lerp(board_in(shelf), rest, lift_of(progress));
        }
        return board_from(canvas, shelf, progress);
    }
    let w = GB_BOARD_REST_H * GB_CART_W as f32 / GB_CART_H as f32;
    let rest = Placed {
        x: canvas.centred(w),
        y: GB_BOARD_Y + canvas.inset_y(),
        w,
        h: GB_BOARD_REST_H,
    };
    lerp(board_in(shelf), rest, lift_of(progress))
}

/// slotPlus (GKD): a cart opens where it stands, at the size the shelf shows it. On the tall
/// screen the old opening shrank the board to the RG SP's size, too small to read the chips
/// and stickers; only the lid moves now.
pub fn opens_in_place() -> bool {
    crate::shelf::shelf_zoom() > 1.0
}

/// How far the lid of a cart opened in place turns as it comes off.
pub const LID_OFF_TURN: f32 = -12.0 * std::f32::consts::PI / 180.0;
/// The gap left between a cart opened in place and its lid.
pub const LID_OFF_GAP: f32 = 18.0;

/// slotPlus (GKD): the lid of a cart opened in place: it keeps its size, and slides and
/// turns straight up until it is clear of the cart, with a small gap. It may pass the top of
/// the screen. `filled` is how much of its box's height the cart fills, standing on its foot
/// (a Famicom cassette or disk card is drawn on the pak's canvas).
pub fn lid_lifted(shelf: Placed, filled: f32, progress: f32) -> (Placed, f32) {
    // Turned, the lid's corners dip below where its flat foot would be.
    let dip = shelf.w / 2.0 * LID_OFF_TURN.abs().sin();
    let travel = shelf.h * filled + dip + LID_OFF_GAP;
    let k = ease(progress.clamp(0.0, 1.0));
    let lid = Placed {
        y: shelf.y - travel * k,
        ..shelf
    };
    (lid, LID_OFF_TURN * k)
}

pub fn lid_from_shaped(
    canvas: Canvas,
    shell: Option<GbShell>,
    size: (u32, u32),
    shelf: Placed,
    progress: f32,
) -> (Placed, f32) {
    if shell.is_none() && opens_wide(size) {
        return lid_from(canvas, shelf, progress);
    }
    let slid = Placed {
        y: shelf.y - GB_SLIDE_UP * slide_of(progress),
        ..shelf
    };
    let (cw, ch) = match shell {
        Some(_) => (GB_CART_W, GB_CART_H),
        None => size,
    };
    let w = GB_LID_REST_H * cw as f32 / ch as f32;
    let rest = Placed {
        x: canvas.centred(w),
        y: GB_LID_REST_Y + canvas.inset_y() - GB_LID_REST_H / 2.0,
        w,
        h: GB_LID_REST_H,
    };
    let lift = lift_of(progress);
    (lerp(slid, rest, lift), LID_TURN * lift)
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Seats {
    /// slotPlus 3.3: where three sockets go, on a board that takes three: the GBA's triangle,
    /// or the Game Boy's row along its foot.
    pub tri: Option<[(f32, f32); 3]>,
    /// slotPlus (GKD): how far down the second of two sockets sits, when it sits under the
    /// first (a Sega Card's) and not beside it.
    pub lower_v: Option<f32>,
    pub socket_u: [f32; 2],
    pub socket_v: f32,
    pub chip_u: [f32; 2],
    pub chip_v: f32,
    pub socket_size: (f32, f32),
    pub chip_size: (f32, f32),
    pub shadow_uv: (f32, f32),
    units_w: f32,
    units_h: f32,
    bitmap_w: f32,
}

pub const GBA_SEATS: Seats = Seats {
    tri: Some(TRI_SOCKET_UV),
    lower_v: None,
    socket_u: SOCKET_U,
    socket_v: SOCKET_V,
    chip_u: CHIP_U,
    chip_v: CHIP_V,
    socket_size: (SOCKET_W as f32, SOCKET_H as f32),
    chip_size: (CHIP_W as f32, CHIP_H as f32),
    shadow_uv: (19.0, 29.4),
    units_w: UNITS_W,
    units_h: UNITS_H,
    bitmap_w: BOARD_W as f32,
};

const GB_UNIT: f32 = BOARD_W as f32 / UNITS_W;

const GB_FOOT_U: [f32; 2] = [70.0 / GB_UNIT, 189.0 / GB_UNIT];
const GB_FOOT_V: f32 = 169.0 / GB_UNIT;

/// slotPlus 3.3: the three chips of a Game Boy board, side by side along its foot
/// (`gb_board_three.png`): mGBA, armGBA and Gambatte. 4 px in from each socket's corner.
const GB_THREE_U: [f32; 3] = [46.0 / GB_UNIT, 127.0 / GB_UNIT, 208.0 / GB_UNIT];

pub const GB_SEATS: Seats = Seats {
    lower_v: None,
    tri: Some([
        (GB_THREE_U[0], GB_FOOT_V),
        (GB_THREE_U[1], GB_FOOT_V),
        (GB_THREE_U[2], GB_FOOT_V),
    ]),
    socket_u: GB_FOOT_U,
    socket_v: GB_FOOT_V,
    chip_u: GB_FOOT_U,
    chip_v: GB_FOOT_V,
    socket_size: (GB_CHIP_W as f32, GB_CHIP_H as f32),
    chip_size: (GB_CHIP_W as f32, GB_CHIP_H as f32),
    shadow_uv: (
        GB_CHIP_W as f32 / 2.0 / GB_UNIT,
        GB_CHIP_H as f32 / GB_UNIT + 2.0,
    ),
    units_w: GB_CART_W as f32 / GB_UNIT,
    units_h: GB_CART_H as f32 / GB_UNIT,
    bitmap_w: GB_CART_W as f32,
};

/// slotPlus 3.3: the Splore cart's two sockets, Integer and Fill, side by side on the open
/// PICO-8 board below its two chips and above the print at its foot. The board's own pixels
/// are its units; the chip sits in the middle of its socket.
const PICO8_SOCKET_U: [f32; 2] = [58.0, 142.0];
const PICO8_SOCKET_V: f32 = 188.0;
const PICO8_IN_SOCKET: (f32, f32) = (
    (SOCKET_W - CHIP_W) as f32 / 2.0,
    (SOCKET_H - CHIP_H) as f32 / 2.0,
);

pub const PICO8_SEATS: Seats = Seats {
    tri: None,
    lower_v: None,
    socket_u: PICO8_SOCKET_U,
    socket_v: PICO8_SOCKET_V,
    chip_u: [
        PICO8_SOCKET_U[0] + PICO8_IN_SOCKET.0,
        PICO8_SOCKET_U[1] + PICO8_IN_SOCKET.0,
    ],
    chip_v: PICO8_SOCKET_V + PICO8_IN_SOCKET.1,
    socket_size: (SOCKET_W as f32, SOCKET_H as f32),
    chip_size: (CHIP_W as f32, CHIP_H as f32),
    shadow_uv: (CHIP_W as f32 / 2.0, CHIP_H as f32 + 3.0),
    units_w: bitmaps::PICO8_CART_W as f32,
    units_h: bitmaps::PICO8_CART_H as f32,
    bitmap_w: bitmaps::PICO8_CART_W as f32,
};

/// slotPlus (GKD): the SNES board's two sockets, snes9x and snes9x2010, side by side where
/// the save RAM would be (`SNES_SOCKETS` in assets/src/carts.py). The board's own pixels are
/// its units; the chip sits in the middle of its socket.
const SNES_SOCKET_U: [f32; 2] = [108.0, 186.0];
const SNES_SOCKET_V: f32 = 102.0 + bitmaps::SNES_TOP as f32;

pub const SNES_SEATS: Seats = Seats {
    tri: None,
    lower_v: None,
    socket_u: SNES_SOCKET_U,
    socket_v: SNES_SOCKET_V,
    chip_u: [
        SNES_SOCKET_U[0] + PICO8_IN_SOCKET.0,
        SNES_SOCKET_U[1] + PICO8_IN_SOCKET.0,
    ],
    chip_v: SNES_SOCKET_V + PICO8_IN_SOCKET.1,
    socket_size: (SOCKET_W as f32, SOCKET_H as f32),
    chip_size: (CHIP_W as f32, CHIP_H as f32),
    shadow_uv: (CHIP_W as f32 / 2.0, CHIP_H as f32 + 3.0),
    units_w: bitmaps::SNES_CART_W as f32,
    units_h: bitmaps::SNES_CART_H as f32,
    bitmap_w: bitmaps::SNES_CART_W as f32,
};

/// slotPlus (GKD): the Master System board's two sockets, PicoDrive and Gearsystem, side by
/// side under the ROM (`SMS_SOCKETS` in assets/src/carts.py).
const SMS_SOCKET_U: [f32; 2] = [66.0, 142.0];
const SMS_SOCKET_V: f32 = 94.0 + bitmaps::SMS_TOP as f32;

/// slotPlus (GKD): a Sega Card's two sockets, one above the other under its ROM, as the card
/// is too narrow for them side by side (`SMSCARD_SOCKETS` in insides.py, moved to the card's
/// place in the Master System canvas).
const SMSCARD_SOCKET_U: [f32; 2] = [88.0, 88.0];
const SMSCARD_SOCKET_V: f32 = 26.0 + bitmaps::SMS_TOP as f32;
const SMSCARD_LOWER_V: f32 = 74.0 + bitmaps::SMS_TOP as f32;

pub const SMSCARD_SEATS: Seats = Seats {
    socket_u: SMSCARD_SOCKET_U,
    socket_v: SMSCARD_SOCKET_V,
    chip_u: [
        SMSCARD_SOCKET_U[0] + PICO8_IN_SOCKET.0,
        SMSCARD_SOCKET_U[1] + PICO8_IN_SOCKET.0,
    ],
    chip_v: SMSCARD_SOCKET_V + PICO8_IN_SOCKET.1,
    lower_v: Some(SMSCARD_LOWER_V),
    ..SMS_SEATS
};

pub const SMS_SEATS: Seats = Seats {
    socket_u: SMS_SOCKET_U,
    socket_v: SMS_SOCKET_V,
    chip_u: [
        SMS_SOCKET_U[0] + PICO8_IN_SOCKET.0,
        SMS_SOCKET_U[1] + PICO8_IN_SOCKET.0,
    ],
    chip_v: SMS_SOCKET_V + PICO8_IN_SOCKET.1,
    units_w: bitmaps::SMS_CART_W as f32,
    units_h: bitmaps::SMS_CART_H as f32,
    bitmap_w: bitmaps::SMS_CART_W as f32,
    ..SNES_SEATS
};

/// slotPlus (GKD): the memory pack's two sockets, under its flash chip (`PACK_SOCKETS` in
/// assets/src/carts.py), on the SNES cart's canvas.
const PACK_SOCKET_U: [f32; 2] = [86.0, 154.0];
const PACK_SOCKET_V: f32 = 112.0 + bitmaps::SNES_TOP as f32;

pub const PACK_SEATS: Seats = Seats {
    socket_u: PACK_SOCKET_U,
    socket_v: PACK_SOCKET_V,
    chip_u: [
        PACK_SOCKET_U[0] + PICO8_IN_SOCKET.0,
        PACK_SOCKET_U[1] + PICO8_IN_SOCKET.0,
    ],
    chip_v: PACK_SOCKET_V + PICO8_IN_SOCKET.1,
    ..SNES_SEATS
};

/// slotPlus (GKD): the sockets of the board a cart opens onto: a memory pack's own, or its
/// platform's.
pub fn seats_for_cart(cart: &slot_store::Cart, shell: Option<GbShell>) -> Seats {
    match crate::cart::mould_of(cart) {
        bitmaps::Mould::Pack => PACK_SEATS,
        bitmaps::Mould::SmsCard => SMSCARD_SEATS,
        _ => seats_for(cart.platform, shell),
    }
}

/// slotPlus 3.3: the sockets of an opened cart's board: the PICO-8 board's own, a Game
/// Boy's along its foot, or the GBA's.
pub fn seats_for(platform: slot_store::Platform, shell: Option<GbShell>) -> Seats {
    match platform {
        slot_store::Platform::Pico8 => PICO8_SEATS,
        slot_store::Platform::Snes => SNES_SEATS,
        slot_store::Platform::Sms => SMS_SEATS,
        // slotPlus (GKD): these boards keep the Game Boy's sockets, laid out on boxes that
        // have since grown at the top (the fronts from slot. for Android).
        slot_store::Platform::Nes => seats(shell).lowered(bitmaps::NES_TOP, bitmaps::NES_CART_H),
        slot_store::Platform::Md | slot_store::Platform::Sega32x => {
            seats(shell).lowered(bitmaps::MD_TOP, bitmaps::MD_CART_H)
        }
        slot_store::Platform::Gg => seats(shell).lowered(bitmaps::GG_TOP, bitmaps::GG_CART_H),
        slot_store::Platform::Ngp => seats(shell).lowered(bitmaps::NGP_TOP, bitmaps::NGP_CART_H),
        _ => seats(shell),
    }
}

pub fn seats(shell: Option<GbShell>) -> Seats {
    match shell {
        None => GBA_SEATS,
        Some(_) => GB_SEATS,
    }
}

impl Seats {
    /// These seats on a box that grew by `top` rows at its top, to `h` rows: everything
    /// stays where it was above the foot.
    fn lowered(self, top: u32, h: u32) -> Seats {
        let old = (h - top) as f32;
        let dv = top as f32 * self.units_h / old;
        Seats {
            socket_v: self.socket_v + dv,
            chip_v: self.chip_v + dv,
            lower_v: self.lower_v.map(|v| v + dv),
            tri: self.tri.map(|t| t.map(|(u, v)| (u, v + dv))),
            units_h: self.units_h * h as f32 / old,
            ..self
        }
    }

    /// slotPlus 3.3: where the socket at `place` goes on a board of `count`, in board units.
    pub fn socket_uv(&self, place: usize, count: usize) -> (f32, f32) {
        match self.tri {
            Some(tri) if count == 3 => tri[place.min(2)],
            _ if place >= 1 && self.lower_v.is_some() => {
                (self.socket_u[1], self.lower_v.unwrap_or(self.socket_v))
            }
            _ => (self.socket_u[place.min(1)], self.socket_v),
        }
    }

    /// Where the chip sits in the socket at `place`: the socket's spot, moved in as the
    /// two-socket layout has it.
    pub fn chip_uv(&self, place: usize, count: usize) -> (f32, f32) {
        let (u, v) = self.socket_uv(place, count);
        (
            u + self.chip_u[0] - self.socket_u[0],
            v + self.chip_v - self.socket_v,
        )
    }

    pub fn at(&self, board: Placed, u: f32, v: f32) -> (f32, f32) {
        (
            board.x + u * board.w / self.units_w,
            board.y + v * board.h / self.units_h,
        )
    }

    pub fn zoom(&self, board: Placed) -> f32 {
        board.w / self.bitmap_w
    }
}

pub fn board_at(canvas: Canvas, progress: f32) -> Placed {
    board_from(canvas, shelf_cart(canvas), progress)
}

pub fn board_from(canvas: Canvas, shelf: Placed, progress: f32) -> Placed {
    let rest = Placed {
        x: board_x(canvas),
        y: BOARD_Y + canvas.inset_y(),
        w: BOARD_W as f32,
        h: BOARD_H as f32,
    };
    lerp(board_in(shelf), rest, lift_of(progress))
}

/// The board and the back shell fill the cart they sit in, same size as the lid. Letterboxing them
/// to the board bitmap's own aspect made both look shorter the moment the cart opened.
pub fn board_in(cart: Placed) -> Placed {
    cart
}

pub fn lid_at(canvas: Canvas, progress: f32) -> (Placed, f32) {
    lid_from(canvas, shelf_cart(canvas), progress)
}

pub fn lid_from(canvas: Canvas, shelf: Placed, progress: f32) -> (Placed, f32) {
    let slid = Placed {
        y: shelf.y - SLIDE_UP * slide_of(progress),
        ..shelf
    };
    let lift = lift_of(progress);
    (lerp(slid, lid_rest(canvas), lift), LID_TURN * lift)
}

const UNITS_W: f32 = 240.0;
const UNITS_H: f32 = 135.0;

pub fn on_board(board: Placed, u: f32, v: f32) -> (f32, f32) {
    (
        board.x + u * board.w / UNITS_W,
        board.y + v * board.h / UNITS_H,
    )
}

pub fn board_zoom(board: Placed) -> f32 {
    board.w / BOARD_W as f32
}

pub fn grown(p: Placed, by: f32) -> Placed {
    Placed {
        x: p.x - by,
        y: p.y - by,
        w: p.w + 2.0 * by,
        h: p.h + 2.0 * by,
    }
}

fn lerp(a: Placed, b: Placed, t: f32) -> Placed {
    Placed {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        w: a.w + (b.w - a.w) * t,
        h: a.h + (b.h - a.h) * t,
    }
}

pub fn padded(face: &CartFace, pad: u32) -> CartFace {
    let (w, h) = (face.w + 2 * pad, face.h + 2 * pad);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let stride = (face.w * 4) as usize;
    for row in 0..face.h {
        let from = (row * face.w * 4) as usize;
        let to = (((row + pad) * w + pad) * 4) as usize;
        rgba[to..to + stride].copy_from_slice(&face.rgba[from..from + stride]);
    }
    CartFace { rgba, w, h }
}

pub fn socket_face(core: Core) -> CartFace {
    socket_face_text(core.text())
}

pub fn socket_face_text(name: &str) -> CartFace {
    let mut face = bitmap_face(bitmaps::socket(), SOCKET_W, SOCKET_H);
    if let Some(layout) = name_layout(name, (SOCKET_W - 12) as f32) {
        ink_band(&mut face, 4, 37, &layout, SOCKET_INK, 0.5);
    }
    face
}

/// The ways a Lynx can be held, in the order of the sockets on the back of its
/// cart: north, west, east, south. The chip's socket says which way the top of
/// the handheld points while the game is played.
pub const HOLD_NAMES: [&str; 4] = ["Upright", "90CCW", "90CW", "180"];

const HOLD_EDGE: u32 = 10;

/// Where each hold's socket sits on the back of a Lynx cart, as the top-left
/// corner of the socket in the face's own pixels: a compass in the recessed
/// panel the label sits in on the front.
pub const fn hold_socket_at(i: usize) -> (u32, u32) {
    let (x, y, w, h) = (BACK_FLAT_X, BACK_FLAT_Y, BACK_FLAT_W, BACK_FLAT_H);
    let (cx, cy) = (x + w / 2, y + h / 2);
    match i {
        0 => (cx - SOCKET_W / 2, y + HOLD_EDGE),
        1 => (x + HOLD_EDGE, cy - SOCKET_H / 2),
        2 => (x + w - HOLD_EDGE - SOCKET_W, cy - SOCKET_H / 2),
        _ => (cx - SOCKET_W / 2, y + h - HOLD_EDGE - SOCKET_H),
    }
}

/// The lip across the top of a Lynx cart's back: the front's curved top stands
/// proud of the flat back by this much, and casts a short shadow below it.
const BACK_LIP_H: u32 = 32;
const BACK_LIP_TOP: u32 = 22;
const BACK_LIP_SHADOW: u32 = 12;
/// The flat of the back below the lip, where the sockets go.
const BACK_FLAT_X: u32 = 22;
const BACK_FLAT_Y: u32 = BACK_LIP_H + 22;
const BACK_FLAT_W: u32 = LYNX_CART_W - 2 * BACK_FLAT_X;
const BACK_FLAT_H: u32 = LYNX_CART_H - BACK_FLAT_Y - 26;

/// Where the chip sits when it is seated in a hold's socket, its top-left
/// corner in the back face's pixels.
pub fn hold_chip_at(i: usize) -> (f32, f32) {
    let (x, y) = hold_socket_at(i);
    (
        x as f32 + (SOCKET_W - CHIP_W) as f32 / 2.0,
        y as f32 + (SOCKET_H - CHIP_H) as f32 / 2.0,
    )
}

/// A socket marked with a word instead of a core's name.
pub fn named_socket_face(name: &str) -> CartFace {
    let mut face = bitmap_face(bitmaps::socket(), SOCKET_W, SOCKET_H);
    if let Some(layout) = word_layout(name, (SOCKET_W - 12) as f32) {
        ink_band(&mut face, 4, 37, &layout, SOCKET_INK, 0.5);
    }
    face
}

/// How light an inside's plastic usually is: the middle of its solid pixels, as the sum of
/// the three channels.
fn usual_light(rgba: &[u8]) -> u32 {
    let mut seen = [0u32; 766];
    let mut solid = 0u32;
    for px in rgba.chunks_exact(4).filter(|px| px[3] == 255) {
        seen[usize::from(px[0]) + usize::from(px[1]) + usize::from(px[2])] += 1;
        solid += 1;
    }
    let mut below = 0u32;
    for (light, n) in seen.iter().enumerate() {
        below += n;
        if below * 2 >= solid.max(1) {
            return light as u32;
        }
    }
    384
}

/// The back of a Lynx cart: flat plastic in the shell's colour, with the lip
/// of the curved top standing out across it, and a socket for each rotation
/// with Rotation marked in the middle of them.
pub fn lynx_back_face(cart: &Cart) -> CartFace {
    let mut face = cart_back_shell(cart);
    flat_back(&mut face);
    for (i, name) in HOLD_NAMES.iter().enumerate() {
        let (x, y) = hold_socket_at(i);
        over(&mut face, &named_socket_face(name), x, y);
    }
    if let Some(layout) = word_layout(crate::lang::t("Rotation"), 100.0) {
        let line_h = (NAME_PX * 1.4).ceil() as u32;
        let top = BACK_FLAT_Y + BACK_FLAT_H / 2 - line_h / 2;
        let mut band = CartFace {
            rgba: vec![0; (face.w * line_h * 4) as usize],
            w: face.w,
            h: line_h,
        };
        // Moulded into the plastic: a shade lighter or darker than the shell,
        // whichever reads on it.
        let ink = match luminance(shell_colour(&face)) > 0.45 {
            true => [0x40, 0x40, 0x44],
            false => SOCKET_INK,
        };
        ink_band(&mut band, 0, line_h, &layout, ink, 0.55);
        over(&mut face, &band, 0, top);
    }
    face
}

/// slotPlus: the NAME line printed on the back of a HuCard, as hucard_back.py
/// draws it: the name is written from just after "NAME:" to the line's end,
/// sitting on the line at this height.
const HUCARD_NAME_X: u32 = 58;
const HUCARD_NAME_END: u32 = 194;
const HUCARD_NAME_LINE_Y: u32 = 119;
/// Felt-tip ink, not the navy of the print.
const HUCARD_PEN: [u8; 3] = [34, 34, 44];

/// slotPlus: the back of a HuCard. It has nothing inside to open, so START turns
/// it over to this: the back plastic in the card's own colour (its grip tab
/// moulded in), the print from `assets/tg16_back.png` over it, and `name`
/// written by hand on the NAME line. An empty name leaves the line blank.
pub fn hucard_back_face(cart: &Cart, name: &str) -> CartFace {
    let mut face = cart_back_shell(cart);
    let (w, h) = bitmaps::Mould::Tg16.size();
    if (face.w, face.h) == (w, h) {
        over(
            &mut face,
            &bitmap_face(bitmaps::hucard_back_print(), w, h),
            0,
            0,
        );
    }
    write_owner(
        &mut face,
        name.trim(),
        HUCARD_NAME_X,
        HUCARD_NAME_END,
        HUCARD_NAME_LINE_Y,
        false,
    );
    face
}

/// slotPlus: where the player's name is written on a disk card's B-side label, as
/// disk_side_b.py leaves room for it: between these, sitting on the rule at this height.
const DISK_OWNER_X: u32 = 38;
const DISK_OWNER_END: u32 = 142;
const DISK_OWNER_LINE_Y: u32 = 43;

/// slotPlus: the back of a disk card, its B side. The plastic is the same on both sides,
/// so START turns it over to the same card with slotPlus's own label in place of the
/// game's: SIDE B, and "This disk belongs to" with `name` written under it by hand. An
/// empty name leaves the rule blank.
pub fn disk_back_face(cart: &Cart, name: &str) -> CartFace {
    let (w, h) = (crate::cart::DISK_LABEL_W, crate::cart::DISK_LABEL_H);
    let mut label = bitmap_face(bitmaps::disk_side_b(), w, h);
    write_owner(
        &mut label,
        name.trim(),
        DISK_OWNER_X,
        DISK_OWNER_END,
        DISK_OWNER_LINE_Y,
        true,
    );
    crate::cart::cart_face_with(cart, Some(label.rgba))
}

/// slotPlus (GKD): where a memory pack's title is written on its label, as
/// satellaview_labels.py leaves room for it.
const PACK_TITLE_X: u32 = 25;
const PACK_TITLE_END: u32 = 116;
const PACK_TITLE_LINE_Y: u32 = 21;

/// slotPlus (GKD): a memory pack's label: slotPlus's own, with the game's title written on
/// its line by hand, as someone would have on a pack they had filled. A title starting
/// "BS " is written without it; the label says Satellaview already.
pub fn pack_label(cart: &Cart) -> Vec<u8> {
    let (w, h) = (crate::cart::PACK_LABEL_W, crate::cart::PACK_LABEL_H);
    let mut label = bitmap_face(bitmaps::pack_label(), w, h);
    let title = crate::cart::label_text(cart);
    let title = title.strip_prefix("BS ").unwrap_or(&title);
    write_owner_down_to(
        &mut label,
        title.trim(),
        PACK_TITLE_X,
        PACK_TITLE_END,
        PACK_TITLE_LINE_Y,
        true,
        8.0,
    );
    label.rgba
}

/// A name written by hand on a printed line: from `x` to `end`, sitting on the line at
/// `line_y`; `centred` puts it in the middle of that room, not at its start.
fn write_owner(face: &mut CartFace, name: &str, x: u32, end: u32, line_y: u32, centred: bool) {
    write_owner_down_to(face, name, x, end, line_y, centred, 11.0)
}

/// `write_owner`, writing smaller, down to `min_px`, before a long name is cut short.
fn write_owner_down_to(
    face: &mut CartFace,
    name: &str,
    x: u32,
    end: u32,
    line_y: u32,
    centred: bool,
    min_px: f32,
) {
    let Some(hand) = crate::hand::hand_font() else {
        return;
    };
    if name.is_empty() {
        return;
    }
    let room = (end - x) as f32;
    let mut px = 17.0;
    while px > min_px && hand.line_width(name, px) > room {
        px -= 1.0;
    }
    // A name too long for the line even written small stops where the line does.
    let mut name: String = name.to_string();
    while name.chars().count() > 1 && hand.line_width(&name, px) > room - 2.0 {
        name.pop();
    }
    let name = name.trim_end();
    let bw = (hand.line_width(name, px).ceil() as u32 + 4).min(room as u32);
    let bh = 22;
    let top = line_y + 3 - bh;
    let x = match centred {
        true => x + (room as u32 - bw) / 2,
        false => x,
    };
    let cover = hand.coverage(bw, bh, &[name.to_string()], px);
    let mut band = CartFace {
        rgba: vec![0; (bw * bh * 4) as usize],
        w: bw,
        h: bh,
    };
    for (i, a) in cover.into_iter().enumerate() {
        band.rgba[i * 4..i * 4 + 3].copy_from_slice(&HUCARD_PEN);
        band.rgba[i * 4 + 3] = a;
    }
    over(face, &band, x, top);
}

/// The shell's own colour, from the plain plastic near the top of the face.
fn shell_colour(face: &CartFace) -> [f32; 3] {
    let w = face.w as usize;
    let mut sum = [0f32; 3];
    let mut n = 0f32;
    for y in RECESS_SAMPLE_Y..RECESS_SAMPLE_Y + 12 {
        for x in LYNX_LABEL_X..LYNX_LABEL_X + LYNX_LABEL_W {
            let at = (y as usize * w + x as usize) * 4;
            for (k, total) in sum.iter_mut().enumerate() {
                *total += face.rgba[at + k] as f32;
            }
            n += 1.0;
        }
    }
    sum.map(|c| c / n)
}

fn luminance(c: [f32; 3]) -> f32 {
    (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255.0
}

/// Repaint the face as the back of the cart. The front's curved line, label
/// recess and contact strip are not on the back: it is one flat face, lit
/// from above, with a lip across the top. The plastic's grain is kept as a
/// faint texture, and the outline keeps a soft rounded edge.
fn flat_back(face: &mut CartFace) {
    let shell = shell_colour(face);
    let (w, h) = (face.w as usize, face.h as usize);
    let alpha: Vec<u8> = face.rgba.chunks_exact(4).map(|px| px[3]).collect();
    let inside = |x: i32, y: i32| {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && alpha[y as usize * w + x as usize] > 128
    };
    for y in 0..h {
        for x in 0..w {
            let at = (y * w + x) * 4;
            if alpha[y * w + x] == 0 {
                continue;
            }
            let yy = y as u32;
            let light = if yy < BACK_LIP_TOP {
                // The top of the lip faces the light.
                1.12
            } else if yy < BACK_LIP_H {
                // Its front turns down towards the flat, darkening as it goes.
                let t = (yy - BACK_LIP_TOP) as f32 / (BACK_LIP_H - BACK_LIP_TOP) as f32;
                1.02 - 0.22 * t
            } else if yy < BACK_LIP_H + BACK_LIP_SHADOW {
                // The shadow the lip throws on the flat, fading out.
                let t = (yy - BACK_LIP_H) as f32 / BACK_LIP_SHADOW as f32;
                0.62 + 0.34 * t * t.sqrt()
            } else {
                0.96
            };
            // A rounded edge all the way round: darker the nearer the outline.
            let mut near = 0;
            for d in 1..=EDGE_BEVEL as i32 {
                let (x, y) = (x as i32, y as i32);
                if !(inside(x - d, y) && inside(x + d, y) && inside(x, y - d) && inside(x, y + d)) {
                    near = EDGE_BEVEL as i32 + 1 - d;
                    break;
                }
            }
            let bevel = 1.0 - 0.07 * near as f32;
            let grain = 1.0 + (hash_noise(x as u32, y as u32) - 0.5) * 0.05;
            for (k, c) in shell.iter().enumerate() {
                face.rgba[at + k] = (c * light * bevel * grain).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    // A bright line along the lip's edge, where its top turns down.
    for y in [BACK_LIP_TOP as usize - 1, BACK_LIP_TOP as usize] {
        for x in 0..w {
            let at = (y * w + x) * 4;
            if alpha[y * w + x] > 0 {
                for (k, c) in shell.iter().enumerate() {
                    face.rgba[at + k] = (c * 1.3).round().min(255.0) as u8;
                }
            }
        }
    }
}

const EDGE_BEVEL: u32 = 4;

/// A fixed fine noise, for the moulding's grain.
fn hash_noise(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

/// A row of plain shell above the panel, where the colour is taken from.
const RECESS_SAMPLE_Y: u32 = 40;

pub fn chip_face(core: Option<Core>) -> CartFace {
    match core {
        Some(core) => chip_face_text(core.text()),
        None => padded(&bitmap_face(bitmaps::chip(), CHIP_W, CHIP_H), TURN_PAD),
    }
}

pub fn chip_face_text(name: &str) -> CartFace {
    let mut face = bitmap_face(bitmaps::chip(), CHIP_W, CHIP_H);
    if let Some(layout) = name_layout(name, (CHIP_W - 8) as f32) {
        ink_band(&mut face, 4, 34, &layout, CHIP_INK, 1.0);
    }
    padded(&face, TURN_PAD)
}

/// slotPlus 3.3: a chip marked with a word instead of a core's name (Splore's Integer and
/// Fill).
pub fn named_chip_face(name: &str) -> CartFace {
    let mut face = bitmap_face(bitmaps::chip(), CHIP_W, CHIP_H);
    if let Some(layout) = word_layout(name, (CHIP_W - 8) as f32) {
        ink_band(&mut face, 4, 34, &layout, CHIP_INK, 1.0);
    }
    padded(&face, TURN_PAD)
}

pub fn gb_socket_face(core: Core) -> CartFace {
    let mut face = CartFace {
        rgba: vec![0; (GB_CHIP_W * GB_CHIP_H * 4) as usize],
        w: GB_CHIP_W,
        h: GB_CHIP_H,
    };
    if let Some(layout) = name_layout(core.text(), (GB_CHIP_H - 12) as f32) {
        ink_turned(&mut face, &layout, SOCKET_INK, 0.5);
    }
    face
}

pub fn gb_chip_face(core: Option<Core>) -> CartFace {
    let mut face = bitmap_face(bitmaps::gb_chip(), GB_CHIP_W, GB_CHIP_H);
    if let Some(layout) = core.and_then(|c| name_layout(c.text(), (GB_CHIP_H - 12) as f32)) {
        ink_turned(&mut face, &layout, CHIP_INK, 1.0);
    }
    padded(&face, TURN_PAD)
}

pub fn chip_shadow_face() -> CartFace {
    let (w, h) = (SHADOW_W, SHADOW_H);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 + 0.5 - w as f32 / 2.0) / (w as f32 / 2.0);
            let dy = (y as f32 + 0.5 - h as f32 / 2.0) / (h as f32 / 2.0);
            let fall = (1.0 - (dx * dx + dy * dy)).max(0.0);
            rgba.extend_from_slice(&[0, 0, 0, (fall * fall * 255.0) as u8]);
        }
    }
    CartFace { rgba, w, h }
}

fn name_layout(name: &str, max_w: f32) -> Option<text::Layout> {
    word_layout(name, max_w)
}

fn word_layout(word: &str, max_w: f32) -> Option<text::Layout> {
    let font = text::label_font()?;
    let tracking = |px: f32| (px * 0.10).round();
    let mut px = NAME_PX;
    while px > NAME_MIN_PX && text::line_width(font, word, px, tracking(px)) > max_w {
        px -= 1.0;
    }
    Some(text::Layout {
        lines: vec![word.to_string()],
        px,
        tracking: tracking(px),
    })
}

#[cfg(test)]
mod lid_lifted_tests {
    use super::*;

    #[test]
    fn a_lid_lifted_off_keeps_its_size_and_clears_the_cart() {
        let shelf = Placed {
            x: 210.0,
            y: 200.0,
            w: 380.0,
            h: 422.0,
        };
        let (shut, turn) = lid_lifted(shelf, 1.0, 0.0);
        assert_eq!((shut, turn), (shelf, 0.0));
        let (off, turn) = lid_lifted(shelf, 1.0, 1.0);
        assert_eq!((off.w, off.h, off.x), (shelf.w, shelf.h, shelf.x));
        assert_eq!(turn, LID_OFF_TURN);
        // Its lowest corner, turned, is still a gap above the cart's top.
        let low = off.y + off.h / 2.0 + (off.h * turn.cos() + off.w * turn.abs().sin()) / 2.0;
        assert!(low <= shelf.y - LID_OFF_GAP + 1.0, "{low}");
        // A cassette that fills half its box travels half as far, less the fixed part.
        let (half, _) = lid_lifted(shelf, 0.5, 1.0);
        assert!(half.y > off.y);
    }
}
