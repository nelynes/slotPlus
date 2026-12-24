use slot_store::gb::Class;
pub use slot_store::{clean_label, label_tags};
use slot_store::{Cart, Outline, Platform};

use crate::art;
use crate::bitmaps::{self, Mould};
use crate::board::{BOARD_H, BOARD_W};
use crate::shell::{shell_for, Finish, Shell};
use crate::silhouette::{cart_mask, extra_mask, gb_cart_mask, GbShell};
use crate::text;

pub const CART_W: u32 = 360;
pub const CART_H: u32 = (CART_W * SEATED_H + SEATED_W / 2) / SEATED_W;

pub const GB_CART_W: u32 = 312;

pub const GB_CART_H: u32 = (GB_CART_W * GB_SEATED_H + SEATED_W / 2) / SEATED_W;

/// The GBA cart's label box, as drawn in `assets/gba_neutral.png`: x 48..312, y 50..186
/// of 360x212.
pub const fn label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 133 + 500) / 1000,
        (h * 236 + 500) / 1000,
        (w * 867 + 500) / 1000,
        (h * 877 + 500) / 1000,
    )
}

pub const LABEL_WELL: [u8; 3] = [0x8d, 0x8d, 0x90];

pub const LABEL_X: u32 = label_panel(CART_W, CART_H).0;
pub const LABEL_Y: u32 = label_panel(CART_W, CART_H).1;
pub const LABEL_W: u32 = label_panel(CART_W, CART_H).2 - LABEL_X;
pub const LABEL_H: u32 = label_panel(CART_W, CART_H).3 - LABEL_Y;

pub const GB_LABEL_X: u32 = 44;
pub const GB_LABEL_Y: u32 = 95;
pub const GB_LABEL_W: u32 = 223;
pub const GB_LABEL_H: u32 = 199;

/// The Game Boy Color pak's label box: exactly the flat label well drawn in
/// `assets/gbc_neutral.png`, x 45..267, y 110..308 of 312x337. It is the same 223x199
/// well as the Game Boy's (x 44..266, y 95..293), 1px right and 15px lower.
pub const GBC_LABEL_X: u32 = 45;
pub const GBC_LABEL_Y: u32 = 110;
pub const GBC_LABEL_W: u32 = 223;
pub const GBC_LABEL_H: u32 = 199;

// WonderSwan: the label fills the face between the oval nameplate at the top
// and the shoulder above the exposed contacts.
pub use crate::bitmaps::{LYNX_CART_H, LYNX_CART_W, PM_CART_H, PM_CART_W, WS_CART_H, WS_CART_W};

// Pokémon mini: the label under the hood, about 1.82:1 as the real ones are, with its
// bottom corners well rounded, as tools/cart_art/pokemini.py draws it.
pub const PM_LABEL_X: u32 = 26;
pub const PM_LABEL_Y: u32 = 104;
pub const PM_LABEL_W: u32 = 248;
pub const PM_LABEL_H: u32 = 136;
const PM_LABEL_TOP_R: u32 = 6;
const PM_LABEL_BOTTOM_R: u32 = 26;

// slotPlus 3.3: PICO-8, one tall well for the label (the cart's picture in a dark window, its
// name and author on a strip below), as assets/src/carts.py pico8 draws it.
/// slotPlus (GKD): the NES Game Pak's tall label, as `NES_LABEL` in assets/src/carts.py.
pub const NES_LABEL_X: u32 = 123;
pub const NES_LABEL_Y: u32 = 0;
pub const NES_LABEL_W: u32 = 141;
pub const NES_LABEL_H: u32 = 233;
/// Whether a cart is drawn as Bandai's own Famicom cassette.
pub fn is_bandai(cart: &Cart) -> bool {
    mould_of(cart) == Mould::FcBandai
}

/// Whether a cart is drawn as Tengen's own.
pub fn is_tengen(cart: &Cart) -> bool {
    mould_of(cart) == Mould::Tengen
}

/// Whether a cart is drawn as Camerica's own.
pub fn is_camerica(cart: &Cart) -> bool {
    mould_of(cart) == Mould::Camerica
}

/// Whether a cart is drawn as Bandai's tall Famicom cassette.
pub fn is_bandai_tall(cart: &Cart) -> bool {
    mould_of(cart) == Mould::FcTall
}

/// An NES cart whose label reads with its contacts at the top, Tengen's or Camerica's: the
/// board inside is turned with it.
pub(crate) fn reads_turned(mould: Mould) -> bool {
    matches!(mould, Mould::Tengen | Mould::Camerica)
}

/// slotPlus (GKD): Camerica's cart's label, as `CAMERICA_LABEL` in carts.py.
pub const CAMERICA_LABEL_X: u32 = 72;
pub const CAMERICA_LABEL_Y: u32 = 91;
pub const CAMERICA_LABEL_W: u32 = 160;
pub const CAMERICA_LABEL_H: u32 = 190;
/// slotPlus (GKD): the label of Bandai's tall cassette, as `TALL_LABEL` in carts.py, stood on
/// the foot of the shelf's box.
pub const FC_TALL_LABEL_X: u32 = 46;
pub const FC_TALL_LABEL_Y: u32 = 122;
pub const FC_TALL_LABEL_W: u32 = 212;
pub const FC_TALL_LABEL_H: u32 = 139;
/// slotPlus (GKD): Tengen's cart's nearly square label, as `TENGEN_LABEL` in carts.py.
pub const TENGEN_LABEL_X: u32 = 35;
pub const TENGEN_LABEL_Y: u32 = 103;
pub const TENGEN_LABEL_W: u32 = 234;
pub const TENGEN_LABEL_H: u32 = 232;
/// slotPlus (GKD): the disk card's label, `DISK_LABEL` in carts.py moved by `DISK_AT`, and
/// the card's own height on the pak's canvas.
pub const DISK_LABEL_X: u32 = 77;
pub const DISK_LABEL_Y: u32 = 242 + bitmaps::NES_TOP;
pub const DISK_LABEL_W: u32 = 150;
pub const DISK_LABEL_H: u32 = 60;
pub const DISK_CARD_H: u32 = 228;
/// slotPlus (GKD): the US SNES cart's wide label, as `SNES_LABEL` in carts.py.
pub const SNES_LABEL_X: u32 = 61;
pub const SNES_LABEL_Y: u32 = 8;
pub const SNES_LABEL_W: u32 = 180;
pub const SNES_LABEL_H: u32 = 82;
/// slotPlus (GKD): the Super Famicom cart's label, `SFC_LABEL` in carts.py: wide and high,
/// the shape of Japan's and Europe's scans (600x209).
pub const SFC_LABEL_X: u32 = 26;
pub const SFC_LABEL_Y: u32 = 10;
pub const SFC_LABEL_W: u32 = 253;
pub const SFC_LABEL_H: u32 = 87;
/// slotPlus (GKD): the N64 Game Pak's tall label on its raised middle, `N64_LABEL` in
/// carts.py: 140 by 161, the shape of the label scans (522x600).
pub const N64_LABEL_X: u32 = 82;
pub const N64_LABEL_Y: u32 = 18;
pub const N64_LABEL_W: u32 = 140;
pub const N64_LABEL_H: u32 = 161;
/// slotPlus (GKD): the Master System cartridge's label, a strip along its top edge,
/// `SMS_LABEL` in carts.py: 256 by 37, the shape of the label scans (600x87).
pub const SMS_LABEL_X: u32 = 7;
pub const SMS_LABEL_Y: u32 = 143;
pub const SMS_LABEL_W: u32 = 258;
pub const SMS_LABEL_H: u32 = 37;
/// slotPlus (GKD): the label wells of the makers' own shapes, from slot. for Android's
/// (assets/src/android_fronts.py prints them).
pub const FC_NAMCO_LABEL_X: u32 = 27;
pub const FC_NAMCO_LABEL_Y: u32 = 193;
pub const FC_NAMCO_LABEL_W: u32 = 246;
pub const FC_NAMCO_LABEL_H: u32 = 121;
pub const FC_KONAMI_LABEL_X: u32 = 39;
pub const FC_KONAMI_LABEL_Y: u32 = 107;
pub const FC_KONAMI_LABEL_W: u32 = 188;
pub const FC_KONAMI_LABEL_H: u32 = 140;
/// slotPlus (GKD): the label of Bandai's own cassette, `BANDAI_LABEL` in carts.py: 2.33 times
/// as wide as it is high, as on the user's photograph.
pub const FC_BANDAI_LABEL_X: u32 = 43;
pub const FC_BANDAI_LABEL_Y: u32 = 211;
pub const FC_BANDAI_LABEL_W: u32 = 218;
pub const FC_BANDAI_LABEL_H: u32 = 93;
pub const MD_EA_LABEL_X: u32 = 68;
pub const MD_EA_LABEL_Y: u32 = 14;
pub const MD_EA_LABEL_W: u32 = 191;
pub const MD_EA_LABEL_H: u32 = 211;
pub const MD_ACCOLADE_LABEL_X: u32 = 52;
pub const MD_ACCOLADE_LABEL_Y: u32 = 19;
pub const MD_ACCOLADE_LABEL_W: u32 = 201;
pub const MD_ACCOLADE_LABEL_H: u32 = 194;
pub const MD_CODEMASTERS_LABEL_X: u32 = 60;
pub const MD_CODEMASTERS_LABEL_Y: u32 = 53;
pub const MD_CODEMASTERS_LABEL_W: u32 = 188;
pub const MD_CODEMASTERS_LABEL_H: u32 = 185;
pub const MD_VR_LABEL_X: u32 = 44;
pub const MD_VR_LABEL_Y: u32 = 42;
pub const MD_VR_LABEL_W: u32 = 218;
pub const MD_VR_LABEL_H: u32 = 104;
pub const MD_SK_LABEL_X: u32 = 29;
pub const MD_SK_LABEL_Y: u32 = 125;
pub const MD_SK_LABEL_W: u32 = 242;
pub const MD_SK_LABEL_H: u32 = 25;
pub const SMS_JP_LABEL_X: u32 = 25;
pub const SMS_JP_LABEL_Y: u32 = 2;
pub const SMS_JP_LABEL_W: u32 = 221;
pub const SMS_JP_LABEL_H: u32 = 182;
pub const GG_CODEMASTERS_LABEL_X: u32 = 46;
pub const GG_CODEMASTERS_LABEL_Y: u32 = 19;
pub const GG_CODEMASTERS_LABEL_W: u32 = 261;
pub const GG_CODEMASTERS_LABEL_H: u32 = 333;
/// slotPlus (GKD): the Sega Card's label, from the top of the card down to its dark panel
/// (`SMSCARD_LABEL` in assets/src/carts.py, from the card's corner at `SMSCARD_AT`). 100 by 82,
/// the shape of Japan's label scans.
pub const SMSCARD_LABEL_X: u32 = 86;
pub const SMSCARD_LABEL_Y: u32 = 8 + bitmaps::SMS_TOP;
pub const SMSCARD_LABEL_W: u32 = 100;
pub const SMSCARD_LABEL_H: u32 = 82;
/// slotPlus (GKD): the Genesis cartridge's big label, running over its top edge, `MD_LABEL`
/// in carts.py: 202 by 158, the shape of the label scans (600x469).
pub const MD_LABEL_X: u32 = 42;
pub const MD_LABEL_Y: u32 = 85;
pub const MD_LABEL_W: u32 = 190;
pub const MD_LABEL_H: u32 = 157;
/// slotPlus (GKD): Japan's Mega Drive cartridge's label, `MDJ_LABEL` in carts.py: 204 by
/// 153, the shape of the label scans (600x450).
pub const MDJ_LABEL_X: u32 = 35;
pub const MDJ_LABEL_Y: u32 = 85;
pub const MDJ_LABEL_W: u32 = 204;
pub const MDJ_LABEL_H: u32 = 154;
/// slotPlus (GKD): the 32X cartridge's label, well rounded and clear of every edge,
/// `X32_LABEL` in carts.py: 186 by 110, the shape of the label scans (600x354).
pub const X32_LABEL_X: u32 = 44;
pub const X32_LABEL_Y: u32 = 16 + bitmaps::MD_TOP;
pub const X32_LABEL_W: u32 = 186;
pub const X32_LABEL_H: u32 = 110;
pub const FC_CASSETTE_H: u32 = 182;
/// slotPlus (GKD): the Satellaview memory pack's label, `PACK_LABEL` in carts.py scaled to
/// the pack's true size and moved to where it stands on the SNES cart's canvas (`PACK_AT`,
/// 75 by 45). About 4.3:1.
pub const PACK_LABEL_X: u32 = 92;
pub const PACK_LABEL_Y: u32 = 51 + bitmaps::SNES_TOP;
pub const PACK_LABEL_W: u32 = 120;
pub const PACK_LABEL_H: u32 = 28;
/// slotPlus (GKD): how tall the memory pack stands in the foot of the SNES cart's canvas.
pub const PACK_H: u32 = 147;
/// slotPlus (GKD): the Famicom cassette's wide label, `FC_LABEL` in carts.py moved by `FC_AT`.
pub const FC_LABEL_X: u32 = 34;
pub const FC_LABEL_Y: u32 = 180;
pub const FC_LABEL_W: u32 = 236;
pub const FC_LABEL_H: u32 = 117;
pub const PICO8_LABEL_X: u32 = 24;
pub const PICO8_LABEL_Y: u32 = 34;
pub const PICO8_LABEL_W: u32 = 216;
pub const PICO8_LABEL_H: u32 = 282;

/// Whether a point of a mould's label box is on the label: a Pokémon mini label has
/// rounded corners, every other label fills its box.
fn on_label_at(mould: Mould, x: u32, y: u32, w: u32, h: u32) -> bool {
    if mould != Mould::Pm {
        return true;
    }
    let r = if y < h / 2 {
        PM_LABEL_TOP_R
    } else {
        PM_LABEL_BOTTOM_R
    };
    let cx = if x < r {
        r
    } else if x >= w - r {
        w - r
    } else {
        return true;
    };
    let cy = if y < r {
        r
    } else if y >= h - r {
        h - r
    } else {
        return true;
    };
    let (dx, dy) = (x as f32 + 0.5 - cx as f32, y as f32 + 0.5 - cy as f32);
    dx * dx + dy * dy <= (r * r) as f32
}

pub const fn ws_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 40 + 500) / 1000,
        (h * 140 + 500) / 1000,
        (w * 960 + 500) / 1000,
        (h * 765 + 500) / 1000,
    )
}

pub const WS_LABEL_X: u32 = 11;
pub const WS_LABEL_Y: u32 = 29;
pub const WS_LABEL_W: u32 = 331;
pub const WS_LABEL_H: u32 = 121;

// Atari Lynx (curved-lip card): the label runs nearly edge to edge below the
// lip, down to the clear strip over the contacts.
pub const fn lynx_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 45 + 500) / 1000,
        (h * 255 + 500) / 1000,
        (w * 955 + 500) / 1000,
        (h * 835 + 500) / 1000,
    )
}

pub const LYNX_LABEL_X: u32 = lynx_label_panel(LYNX_CART_W, LYNX_CART_H).0;
pub const LYNX_LABEL_Y: u32 = lynx_label_panel(LYNX_CART_W, LYNX_CART_H).1;
pub const LYNX_LABEL_W: u32 = lynx_label_panel(LYNX_CART_W, LYNX_CART_H).2 - LYNX_LABEL_X;
pub const LYNX_LABEL_H: u32 = lynx_label_panel(LYNX_CART_W, LYNX_CART_H).3 - LYNX_LABEL_Y;

// Game Gear: a nearly square pak. A raised hood with grip ridges runs over
// the top and down the sides to the flanges, the label sits in the U it
// leaves, and the SEGA plaque sits at the foot.
pub use crate::bitmaps::{GG_CART_H, GG_CART_W};

pub const fn gg_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 88 + 500) / 1000,
        (h * 145 + 500) / 1000,
        (w * 912 + 500) / 1000,
        (h * 755 + 500) / 1000,
    )
}

pub const GG_LABEL_X: u32 = 32;
pub const GG_LABEL_Y: u32 = 123;
pub const GG_LABEL_W: u32 = 289;
pub const GG_LABEL_H: u32 = 209;

// NeoGeo Pocket: a ridged cap across the top, the wide label in a recessed
// frame, and below a seam two plaques with a down arrow between them.
pub use crate::bitmaps::{NGP_CART_H, NGP_CART_W};

pub const fn ngp_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 115 + 500) / 1000,
        (h * 215 + 500) / 1000,
        (w * 905 + 500) / 1000,
        (h * 712 + 500) / 1000,
    )
}

pub const NGP_LABEL_X: u32 = 31;
pub const NGP_LABEL_Y: u32 = 66;
pub const NGP_LABEL_W: u32 = 252;
pub const NGP_LABEL_H: u32 = 138;

// TurboGrafx-16 HuCard: a portrait card with its contacts and a dark panel
// across the top; the game art fills the lower half, square-cornered.
pub use crate::bitmaps::{TG16_CART_H, TG16_CART_W};

pub const fn tg16_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 60 + 500) / 1000,
        (h * 420 + 500) / 1000,
        (w * 955 + 500) / 1000,
        (h * 905 + 500) / 1000,
    )
}

pub const TG16_LABEL_X: u32 = tg16_label_panel(TG16_CART_W, TG16_CART_H).0;
pub const TG16_LABEL_Y: u32 = tg16_label_panel(TG16_CART_W, TG16_CART_H).1;
pub const TG16_LABEL_W: u32 = tg16_label_panel(TG16_CART_W, TG16_CART_H).2 - TG16_LABEL_X;
pub const TG16_LABEL_H: u32 = tg16_label_panel(TG16_CART_W, TG16_CART_H).3 - TG16_LABEL_Y;

// Nintendo DS game card: the portrait label sits in a shallow recess over
// most of the face, above a little arrow at the foot.
pub use crate::bitmaps::{NDS_CART_H, NDS_CART_W};

pub const fn nds_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 100 + 500) / 1000,
        (h * 45 + 500) / 1000,
        (w * 900 + 500) / 1000,
        (h * 870 + 500) / 1000,
    )
}

pub const NDS_LABEL_X: u32 = nds_label_panel(NDS_CART_W, NDS_CART_H).0;
pub const NDS_LABEL_Y: u32 = nds_label_panel(NDS_CART_W, NDS_CART_H).1;
pub const NDS_LABEL_W: u32 = nds_label_panel(NDS_CART_W, NDS_CART_H).2 - NDS_LABEL_X;
pub const NDS_LABEL_H: u32 = nds_label_panel(NDS_CART_W, NDS_CART_H).3 - NDS_LABEL_Y;

const PAD: u32 = 10;
const MAX_LINES: usize = 3;
const MIN_PX: f32 = 10.0;

pub struct CartFace {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

struct Spec {
    w: u32,
    h: u32,
    label: (u32, u32, u32, u32),
    mask: &'static [u8],
    mould: Mould,
    paint: &'static [u8],
}

enum Shape {
    Gba,
    Gb(GbShell),
    Extra(Mould),
    #[cfg(feature = "nds")]
    Ds,
}

impl Shape {
    fn of(mould: Mould) -> Shape {
        match mould {
            Mould::Gba => Shape::Gba,
            Mould::Notched => Shape::Gb(GbShell::Notched),
            Mould::Rounded => Shape::Gb(GbShell::Rounded),
            extra => Shape::Extra(extra),
        }
    }
}

/// The mould a cart is drawn from: the GBA cart, the Game Boy pak notched or
/// rounded, or one of the shapes slotPlus adds.
fn outline_of(cart: &Cart) -> Option<Outline> {
    cart.shell.map(|c| c.outline)
}

/// slotPlus (GKD): the cart shapes a game can be given in Cart Studio, its region's first
/// (after Automatic): an NES game's Game Pak and Famicom cassette, a SNES game's US cart and
/// Super Famicom cart. None for a disk card or a memory pack, which are their own things,
/// nor for systems with one shape (the Game Boy's two paks are offered on their own).
pub fn shape_choices(cart: &Cart) -> Option<&'static [Outline]> {
    match (cart.platform, cart_media_fixed(cart)) {
        (_, true) => None,
        (Platform::Nes, false) => Some(&[
            Outline::Nes,
            Outline::Famicom,
            Outline::FamicomNamco,
            Outline::FamicomKonami,
            Outline::FamicomBandai,
            Outline::FamicomBandaiTall,
            Outline::Tengen,
            Outline::Camerica,
        ]),
        (Platform::Snes, false) => Some(&[Outline::Snes, Outline::SuperFamicom]),
        (Platform::Md, false) => Some(&[
            Outline::Genesis,
            Outline::MegaDrive,
            Outline::GenesisEa,
            Outline::GenesisAccolade,
            Outline::GenesisCodemasters,
            Outline::GenesisVr,
            Outline::GenesisSk,
        ]),
        (Platform::Sms, false) => Some(&[
            Outline::MasterSystem,
            Outline::MasterSystemJapan,
            Outline::SegaCard,
        ]),
        (Platform::Gg, false) => Some(&[Outline::GameGear, Outline::GameGearCodemasters]),
        _ => None,
    }
}

fn cart_media_fixed(cart: &Cart) -> bool {
    match cart.platform {
        Platform::Nes => slot_store::nes::media_of(&cart.rom) == slot_store::nes::Media::Disk,
        Platform::Snes => slot_store::snes::media_of(&cart.rom) == slot_store::snes::Media::Pack,
        _ => false,
    }
}

/// slotPlus (GKD): whether a label fits a cart the player gave a shape in Cart Studio. A
/// Game Pak label is tall, a cassette's wide, and a US SNES label squarer than a Super
/// Famicom one, so a label made for the other shape is left off (the cart wears its
/// title instead) until one made for this shape is chosen. A cart left on Automatic wears
/// whatever label it has, as before.
pub fn label_fits(cart: &Cart, sw: u32, sh: u32) -> bool {
    // slotPlus (GKD): Sonic & Knuckles' label is a strip along the lock-on flap. A picture far
    // from that shape (a box's front) showed as a sliver of its middle; the cart is written
    // on instead (the user, 2026-12-20), as slot. for Android does.
    if mould_of(cart) == Mould::MdSk && sw > 0 && sh > 0 {
        let (lw, lh) = label_size(cart);
        let off = ((sw as f32 / sh as f32) / (lw as f32 / lh as f32))
            .ln()
            .abs();
        return off < 1.6f32.ln();
    }
    let chosen = matches!(
        outline_of(cart),
        Some(Outline::Nes | Outline::Famicom | Outline::Snes | Outline::SuperFamicom)
    );
    if !chosen || sw == 0 || sh == 0 {
        return true;
    }
    let (lw, lh) = label_size(cart);
    let off = ((sw as f32 / sh as f32) / (lw as f32 / lh as f32))
        .ln()
        .abs();
    let room = match cart.platform {
        Platform::Nes => 0.6,
        _ => 0.15,
    };
    off < room
}

/// Whether a mould is a Famicom cassette: Nintendo's, Namco's, Konami's or Bandai's.
pub fn is_cassette(mould: Mould) -> bool {
    matches!(
        mould,
        Mould::Fc | Mould::FcNamco | Mould::FcKonami | Mould::FcBandai | Mould::FcTall
    )
}

/// What an NES game came on: as its name's region says, and a fan translation that names no
/// region as the Famicom game it is.
fn nes_media(cart: &Cart) -> slot_store::nes::Media {
    match slot_store::nes::media_of(&cart.rom) {
        slot_store::nes::Media::Nes if crate::shapes::translated_famicom(&cart.stem) => {
            slot_store::nes::Media::Famicom
        }
        media => media,
    }
}

/// The maker's own shape a game came in (`crate::shapes`), if it did.
fn own_shape(cart: &Cart) -> Option<Mould> {
    let famicom =
        cart.platform == Platform::Nes && nes_media(cart) == slot_store::nes::Media::Famicom;
    let japanese = cart.platform == Platform::Md && slot_store::md::is_japanese(&cart.rom);
    crate::shapes::own_shape(cart.platform, &cart.stem, famicom, japanese)
}

pub fn mould_of(cart: &Cart) -> Mould {
    match cart.platform {
        Platform::Ws => Mould::Ws,
        Platform::Lynx => Mould::Lynx,
        // slotPlus (GKD): the Game Gear cart, or Codemasters' taller one: the shape chosen in
        // Cart Studio, else by the game.
        Platform::Gg => match outline_of(cart) {
            Some(Outline::GameGear) => Mould::Gg,
            Some(Outline::GameGearCodemasters) => Mould::GgCodemasters,
            _ => own_shape(cart).unwrap_or(Mould::Gg),
        },
        Platform::Ngp => Mould::Ngp,
        Platform::Tg16 => Mould::Tg16,
        // slotPlus (GKD): the Game Pak, the Famicom cassette or the disk card.
        // The player can choose the Game Pak or the cassette in Cart Studio.
        Platform::Nes => match (nes_media(cart), outline_of(cart)) {
            (slot_store::nes::Media::Disk, _) => Mould::Disk,
            (_, Some(Outline::Nes)) => Mould::Nes,
            (_, Some(Outline::Famicom)) => Mould::Fc,
            (_, Some(Outline::FamicomNamco)) => Mould::FcNamco,
            (_, Some(Outline::FamicomKonami)) => Mould::FcKonami,
            (_, Some(Outline::FamicomBandai)) => Mould::FcBandai,
            (_, Some(Outline::FamicomBandaiTall)) => Mould::FcTall,
            (_, Some(Outline::Tengen)) => Mould::Tengen,
            (_, Some(Outline::Camerica)) => Mould::Camerica,
            // Tengen's own black cart and Camerica's gold and silver one, by the game.
            (slot_store::nes::Media::Nes, _) => own_shape(cart).unwrap_or(Mould::Nes),
            // Namco's, Konami's and Bandai's own cassettes, by the game.
            (slot_store::nes::Media::Famicom, _) => own_shape(cart).unwrap_or(Mould::Fc),
        },
        // slotPlus 3.4: PokeDaisy's DS games are DS cards too.
        Platform::Nds | Platform::PdNds => Mould::Nds,
        Platform::Pm => Mould::Pm,
        Platform::Pico8 => Mould::Pico8,
        // slotPlus (GKD): the US SNES cart, the rounded Super Famicom cart, or a
        // Satellaview memory pack.
        // The player can choose the US cart or the Super Famicom cart in Cart Studio.
        Platform::Snes => match (slot_store::snes::media_of(&cart.rom), outline_of(cart)) {
            (slot_store::snes::Media::Pack, _) => Mould::Pack,
            (_, Some(Outline::Snes)) => Mould::Snes,
            (_, Some(Outline::SuperFamicom)) => Mould::Sfc,
            (slot_store::snes::Media::Snes, _) => Mould::Snes,
            (slot_store::snes::Media::SuperFamicom, _) => Mould::Sfc,
        },
        // slotPlus (GKD): the N64 Game Pak, the same in every region.
        Platform::N64 => Mould::N64,
        // slotPlus (GKD): the Master System cartridge, or a Sega Card (Japan's Sega My Card):
        // the shape chosen in Cart Studio, else a card for a licensed game of 32 KB or less.
        Platform::Sms => match outline_of(cart) {
            Some(Outline::MasterSystem) => Mould::Sms,
            Some(Outline::SegaCard) => Mould::SmsCard,
            Some(Outline::MasterSystemJapan) => Mould::SmsJp,
            _ if slot_store::sms::is_card(&cart.rom) => Mould::SmsCard,
            // Japan's taller cart, by the game's region.
            _ => own_shape(cart).unwrap_or(Mould::Sms),
        },
        // slotPlus (GKD): the Genesis cartridge, or Japan's Mega Drive one: the shape chosen
        // in Cart Studio, else the game's region.
        Platform::Md => match (outline_of(cart), slot_store::md::is_japanese(&cart.rom)) {
            (Some(Outline::Genesis), _) => Mould::Md,
            (Some(Outline::MegaDrive), _) => Mould::Mdj,
            (Some(Outline::GenesisEa), _) => Mould::MdEa,
            (Some(Outline::GenesisAccolade), _) => Mould::MdAccolade,
            (Some(Outline::GenesisCodemasters), _) => Mould::MdCodemasters,
            (Some(Outline::GenesisVr), _) => Mould::MdVr,
            (Some(Outline::GenesisSk), _) => Mould::MdSk,
            (_, true) => Mould::Mdj,
            // EA's, Accolade's and Codemasters' own carts and the two one-offs, by the game.
            (_, false) => own_shape(cart).unwrap_or(Mould::Md),
        },
        // slotPlus (GKD): the 32X cartridge.
        Platform::Sega32x => Mould::X32,
        _ => match gb_shell_of(cart) {
            None => Mould::Gba,
            Some(GbShell::Notched) => Mould::Notched,
            Some(GbShell::Rounded) => Mould::Rounded,
        },
    }
}

/// Whether a platform's carts go into the slot upside down. A HuCard is drawn
/// as it is printed, contacts at the top, so it turns end over end before it
/// goes in contacts first, and turns back when it comes out.
pub fn inserts_turned(cart: &Cart) -> bool {
    // slotPlus (GKD): a disk card is drawn label upright, and goes in window first. Tengen's
    // NES cart has its label the other way up from a Game Pak's, contacts at the top.
    cart.platform == Platform::Tg16 || matches!(
            mould_of(cart),
            Mould::Disk | Mould::Tengen | Mould::Camerica
        )
}

/// slotPlus (GKD): how far up its box a cart rides as it seats, as a share of the box. The
/// Famicom cassette stands in the foot of the Game Pak's box with the top empty, so it seats
/// that much higher and its top shows in the slot as a pak's does. A disk card has turned
/// over by then, which puts it at the top of the box already.
pub fn seated_lift(cart: &Cart) -> f32 {
    let mould = mould_of(cart);
    mould_top(mould) as f32 / mould.size().1 as f32
}

/// How much of its box's height a cart fills, standing on its foot.
pub fn mould_filled(mould: Mould) -> f32 {
    let h = mould.size().1;
    let rows = match mould {
        Mould::Disk => DISK_CARD_H,
        Mould::Pack => PACK_H,
        other => h - mould_top(other),
    };
    rows as f32 / h as f32
}

/// The empty rows above a cart in its system's box, which is as tall as the system's tallest
/// cart (`art` in assets/src/android_fronts.py's output; the carts we kept moved down by the
/// box's growth). A disk card has turned over by the time it seats, so counts none.
pub fn mould_top(mould: Mould) -> u32 {
    match mould {
        Mould::Fc => bitmaps::NES_CART_H - FC_CASSETTE_H,
        Mould::Snes => 8,
        Mould::Pack => bitmaps::SNES_TOP,
        Mould::Md | Mould::Mdj => 85,
        Mould::X32 => bitmaps::MD_TOP,
        Mould::Sms => 140,
        Mould::SmsCard => bitmaps::SMS_TOP,
        Mould::Gg => 57,
        Mould::FcNamco => 164,
        Mould::FcKonami => 85,
        Mould::FcBandai => 165,
        Mould::FcTall => 81,
        Mould::MdEa => 14,
        Mould::MdAccolade => 19,
        Mould::MdCodemasters => 53,
        Mould::MdSk => 79,
        _ => 0,
    }
}

/// The mould a platform's carts are drawn from when the cart is not known. A
/// Game Boy platform's carts take the notched pak's size either way.
pub fn mould_for(platform: Platform) -> Mould {
    match platform {
        Platform::Gba | Platform::Gbav => Mould::Gba,
        Platform::Gb | Platform::Gbc => Mould::Notched,
        Platform::Ws => Mould::Ws,
        Platform::Lynx => Mould::Lynx,
        Platform::Gg => Mould::Gg,
        Platform::Ngp => Mould::Ngp,
        Platform::Tg16 => Mould::Tg16,
        // slotPlus (GKD): the NES Game Pak; the Famicom cassette and disk card are to come.
        Platform::Nes => Mould::Nes,
        // slotPlus (GKD): the US SNES cart; the Super Famicom cart and the Satellaview's memory
        // pack are to come.
        Platform::Snes => Mould::Snes,
        // slotPlus (GKD): the N64 Game Pak, the same in every region.
        Platform::N64 => Mould::N64,
        // slotPlus (GKD): the Master System, Genesis and 32X cartridges.
        Platform::Sms => Mould::Sms,
        Platform::Md => Mould::Md,
        Platform::Sega32x => Mould::X32,
        Platform::Nds => Mould::Nds,
        Platform::Pm => Mould::Pm,
        Platform::Pico8 => Mould::Pico8,
        // slotPlus: a PokeDaisy cart is its own system's cart.
        Platform::PdGba => Mould::Gba,
        Platform::PdGb | Platform::PdGbc => Mould::Notched,
        Platform::PdNds => Mould::Nds,
    }
}

#[cfg(feature = "nds")]
pub const DS_LABEL_X: u32 = 15;
#[cfg(feature = "nds")]
pub const DS_LABEL_Y: u32 = 23;
#[cfg(feature = "nds")]
pub const DS_LABEL_W: u32 = 170;
#[cfg(feature = "nds")]
pub const DS_LABEL_H: u32 = 184;
#[cfg(feature = "nds")]
const DS_LABEL: (u32, u32, u32, u32) = (DS_LABEL_X, DS_LABEL_Y, DS_LABEL_W, DS_LABEL_H);

pub fn folder_gb_shell(cart: &Cart) -> Option<GbShell> {
    match cart.platform {
        #[cfg(feature = "nds")]
        Platform::Nds => None,
        Platform::Gb | Platform::Gbc | Platform::PdGb | Platform::PdGbc => {
            Some(match cart.shell.map(|c| c.outline) {
                Some(Outline::Notched) => GbShell::Notched,
                Some(Outline::Rounded) => GbShell::Rounded,
                _ if cart.platform.hardware() == Platform::Gbc => GbShell::Rounded,
                _ => GbShell::Notched,
            })
        }
        // The GBA, and slotPlus's systems: no Game Boy pak.
        _ => None,
    }
}

pub fn folder_is_clear(cart: &Cart) -> bool {
    cart.shell
        .is_some_and(|c| c.finish != slot_store::ShellFinish::Solid)
}

pub fn shelf_shape(cart: &Cart) -> (Option<GbShell>, bool) {
    let clear = |shell: Option<Shell>| match shell {
        Some(s) => s.finish != Finish::Solid,
        None => folder_is_clear(cart),
    };
    let shell = crate::shell::indexed_shell(cart);
    let outline = cart.shell.map(|c| c.outline);
    let shape = match (cart.platform, outline) {
        // slotPlus: only the Game Boy family has a pak shape to find.
        (p, _) if !matches!(p.hardware(), Platform::Gb | Platform::Gbc) => None,
        (_, Some(Outline::Notched)) => Some(GbShell::Notched),
        (_, Some(Outline::Rounded)) => Some(GbShell::Rounded),
        _ => match slot_store::header_index::peek_gb_header(&cart.rom).flatten() {
            Some(h) if h.class() == Class::ColourOnly => Some(GbShell::Rounded),
            Some(_) => Some(GbShell::Notched),
            None => folder_gb_shell(cart),
        },
    };
    (shape, clear(shell))
}

pub fn gb_shell_of(cart: &Cart) -> Option<GbShell> {
    match cart.platform {
        Platform::Gba
        | Platform::Gbav
        | Platform::Ws
        | Platform::Lynx
        | Platform::Gg
        | Platform::Ngp
        | Platform::Tg16
        | Platform::Nes
        | Platform::Snes
        | Platform::N64
        | Platform::Sms
        | Platform::Md
        | Platform::Sega32x
        | Platform::Nds
        | Platform::Pm
        | Platform::Pico8
        | Platform::PdGba
        | Platform::PdNds => None,
        Platform::Gb | Platform::Gbc | Platform::PdGb | Platform::PdGbc => {
            Some(match cart.shell.map(|c| c.outline) {
                Some(Outline::Notched) => GbShell::Notched,
                Some(Outline::Rounded) => GbShell::Rounded,
                _ => match slot_store::gb::cached_class(&cart.rom) {
                    Class::ColourOnly => GbShell::Rounded,
                    Class::Original | Class::DualMode => GbShell::Notched,
                },
            })
        }
    }
}

fn shape_of(cart: &Cart) -> Shape {
    Shape::of(mould_of(cart))
}

/// slotPlus: a cart's label well and its art's size, in the art's pixels, whatever its mould.
pub fn label_well(cart: &Cart) -> [u32; 4] {
    let (x, y, w, h) = spec(shape_of(cart)).label;
    [x, y, w, h]
}

pub fn cart_art_size(cart: &Cart) -> (u32, u32) {
    let s = spec(shape_of(cart));
    (s.w, s.h)
}

/// The same for a platform's usual mould, when there is no cart to ask.
pub fn platform_label_well(platform: Platform) -> [u32; 4] {
    let (x, y, w, h) = spec(Shape::of(mould_for(platform))).label;
    [x, y, w, h]
}

pub fn platform_art_size(platform: Platform) -> (u32, u32) {
    let s = spec(Shape::of(mould_for(platform)));
    (s.w, s.h)
}

/// The label box of a mould, as fractions of the cart.
pub fn mould_label_rect(mould: Mould) -> (f32, f32, f32, f32) {
    let s = spec(Shape::of(mould));
    let (x, y, w, h) = s.label;
    (
        x as f32 / s.w as f32,
        y as f32 / s.h as f32,
        w as f32 / s.w as f32,
        h as f32 / s.h as f32,
    )
}

fn spec(shape: Shape) -> Spec {
    match shape {
        Shape::Gba => Spec {
            w: CART_W,
            h: CART_H,
            label: (LABEL_X, LABEL_Y, LABEL_W, LABEL_H),
            mask: cart_mask(),
            mould: Mould::Gba,
            paint: bitmaps::gba_cart(),
        },
        Shape::Gb(shell) => Spec {
            w: GB_CART_W,
            h: GB_CART_H,
            label: match shell {
                GbShell::Notched => (GB_LABEL_X, GB_LABEL_Y, GB_LABEL_W, GB_LABEL_H),
                GbShell::Rounded => (GBC_LABEL_X, GBC_LABEL_Y, GBC_LABEL_W, GBC_LABEL_H),
            },
            mask: gb_cart_mask(shell),
            mould: match shell {
                GbShell::Notched => Mould::Notched,
                GbShell::Rounded => Mould::Rounded,
            },
            paint: match shell {
                GbShell::Notched => bitmaps::gb_cart(),
                GbShell::Rounded => bitmaps::gbc_cart(),
            },
        },
        Shape::Extra(mould) => {
            let (w, h) = mould.size();
            Spec {
                w,
                h,
                label: match mould {
                    Mould::Ws => (WS_LABEL_X, WS_LABEL_Y, WS_LABEL_W, WS_LABEL_H),
                    Mould::Gg => (GG_LABEL_X, GG_LABEL_Y, GG_LABEL_W, GG_LABEL_H),
                    Mould::Ngp => (NGP_LABEL_X, NGP_LABEL_Y, NGP_LABEL_W, NGP_LABEL_H),
                    Mould::Tg16 => (TG16_LABEL_X, TG16_LABEL_Y, TG16_LABEL_W, TG16_LABEL_H),
                    Mould::Nds => (NDS_LABEL_X, NDS_LABEL_Y, NDS_LABEL_W, NDS_LABEL_H),
                    Mould::Pm => (PM_LABEL_X, PM_LABEL_Y, PM_LABEL_W, PM_LABEL_H),
                    Mould::Pico8 => (PICO8_LABEL_X, PICO8_LABEL_Y, PICO8_LABEL_W, PICO8_LABEL_H),
                    Mould::Nes => (NES_LABEL_X, NES_LABEL_Y, NES_LABEL_W, NES_LABEL_H),
                    Mould::Fc => (FC_LABEL_X, FC_LABEL_Y, FC_LABEL_W, FC_LABEL_H),
                    Mould::Disk => (DISK_LABEL_X, DISK_LABEL_Y, DISK_LABEL_W, DISK_LABEL_H),
                    Mould::Snes => (SNES_LABEL_X, SNES_LABEL_Y, SNES_LABEL_W, SNES_LABEL_H),
                    Mould::Sfc => (SFC_LABEL_X, SFC_LABEL_Y, SFC_LABEL_W, SFC_LABEL_H),
                    Mould::Pack => (PACK_LABEL_X, PACK_LABEL_Y, PACK_LABEL_W, PACK_LABEL_H),
                    Mould::N64 => (N64_LABEL_X, N64_LABEL_Y, N64_LABEL_W, N64_LABEL_H),
                    Mould::Sms => (SMS_LABEL_X, SMS_LABEL_Y, SMS_LABEL_W, SMS_LABEL_H),
                    Mould::Md => (MD_LABEL_X, MD_LABEL_Y, MD_LABEL_W, MD_LABEL_H),
                    Mould::Mdj => (MDJ_LABEL_X, MDJ_LABEL_Y, MDJ_LABEL_W, MDJ_LABEL_H),
                    Mould::Camerica => (
                        CAMERICA_LABEL_X,
                        CAMERICA_LABEL_Y,
                        CAMERICA_LABEL_W,
                        CAMERICA_LABEL_H,
                    ),
                    Mould::FcTall => (
                        FC_TALL_LABEL_X,
                        FC_TALL_LABEL_Y,
                        FC_TALL_LABEL_W,
                        FC_TALL_LABEL_H,
                    ),
                    Mould::Tengen => (
                        TENGEN_LABEL_X,
                        TENGEN_LABEL_Y,
                        TENGEN_LABEL_W,
                        TENGEN_LABEL_H,
                    ),
                    Mould::FcNamco => (
                        FC_NAMCO_LABEL_X,
                        FC_NAMCO_LABEL_Y,
                        FC_NAMCO_LABEL_W,
                        FC_NAMCO_LABEL_H,
                    ),
                    Mould::FcKonami => (
                        FC_KONAMI_LABEL_X,
                        FC_KONAMI_LABEL_Y,
                        FC_KONAMI_LABEL_W,
                        FC_KONAMI_LABEL_H,
                    ),
                    Mould::FcBandai => (
                        FC_BANDAI_LABEL_X,
                        FC_BANDAI_LABEL_Y,
                        FC_BANDAI_LABEL_W,
                        FC_BANDAI_LABEL_H,
                    ),
                    Mould::MdEa => (MD_EA_LABEL_X, MD_EA_LABEL_Y, MD_EA_LABEL_W, MD_EA_LABEL_H),
                    Mould::MdAccolade => (
                        MD_ACCOLADE_LABEL_X,
                        MD_ACCOLADE_LABEL_Y,
                        MD_ACCOLADE_LABEL_W,
                        MD_ACCOLADE_LABEL_H,
                    ),
                    Mould::MdCodemasters => (
                        MD_CODEMASTERS_LABEL_X,
                        MD_CODEMASTERS_LABEL_Y,
                        MD_CODEMASTERS_LABEL_W,
                        MD_CODEMASTERS_LABEL_H,
                    ),
                    Mould::MdVr => (MD_VR_LABEL_X, MD_VR_LABEL_Y, MD_VR_LABEL_W, MD_VR_LABEL_H),
                    Mould::MdSk => (MD_SK_LABEL_X, MD_SK_LABEL_Y, MD_SK_LABEL_W, MD_SK_LABEL_H),
                    Mould::SmsJp => (
                        SMS_JP_LABEL_X,
                        SMS_JP_LABEL_Y,
                        SMS_JP_LABEL_W,
                        SMS_JP_LABEL_H,
                    ),
                    Mould::GgCodemasters => (
                        GG_CODEMASTERS_LABEL_X,
                        GG_CODEMASTERS_LABEL_Y,
                        GG_CODEMASTERS_LABEL_W,
                        GG_CODEMASTERS_LABEL_H,
                    ),
                    Mould::X32 => (X32_LABEL_X, X32_LABEL_Y, X32_LABEL_W, X32_LABEL_H),
                    Mould::SmsCard => (
                        SMSCARD_LABEL_X,
                        SMSCARD_LABEL_Y,
                        SMSCARD_LABEL_W,
                        SMSCARD_LABEL_H,
                    ),
                    _ => (LYNX_LABEL_X, LYNX_LABEL_Y, LYNX_LABEL_W, LYNX_LABEL_H),
                },
                mask: extra_mask(mould),
                mould,
                paint: bitmaps::extra_cart(mould),
            }
        }
        #[cfg(feature = "nds")]
        Shape::Ds => Spec {
            w: bitmaps::DS_CART_W,
            h: bitmaps::DS_CART_H,
            label: DS_LABEL,
            mask: bitmaps::ds_cart_mask(),
            mould: Mould::Ds,
            paint: bitmaps::ds_cart(),
        },
    }
}

pub const SEATED_W: u32 = 240;
const SEATED_H: u32 = 141;
const GB_SEATED_H: u32 = 259;
/// tools/slot_art/dslite.py cuts its slot to this width.
pub const NDS_SEATED_W: u32 = 168;

pub fn seated_box(platform: Platform) -> (u32, u32) {
    match platform.hardware() {
        Platform::Gba | Platform::Gbav => (SEATED_W, SEATED_H),
        #[cfg(feature = "nds")]
        Platform::Nds => (
            (SEATED_H * bitmaps::DS_CART_W + bitmaps::DS_CART_H / 2) / bitmaps::DS_CART_H,
            SEATED_H,
        ),
        Platform::Gb | Platform::Gbc => (SEATED_W, GB_SEATED_H),
        // A DS card is far smaller than the others, so it seats narrower, in a
        // DS Lite slot narrowed to match.
        Platform::Nds => {
            let (w, h) = mould_for(Platform::Nds).size();
            (NDS_SEATED_W, (h * NDS_SEATED_W + w / 2) / w)
        }
        // The others are drawn at the seated width already scaled, so their seated
        // height follows from their own aspect.
        other => {
            let (w, h) = mould_for(other).size();
            (SEATED_W, (h * SEATED_W + w / 2) / w)
        }
    }
}

pub fn cart_box(platform: Platform) -> (u32, u32) {
    let s = spec(Shape::of(mould_for(platform)));
    (s.w, s.h)
}

/// The shadow of any mould's outline, drawn under a cart that is fading.
pub fn mould_shadow(mould: Mould) -> CartFace {
    let s = spec(Shape::of(mould));
    shadow(s.w, s.h, s.mask)
}

/// The board a clear cart of any mould is drawn over.
pub fn mould_backing(mould: Mould) -> CartFace {
    match Shape::of(mould) {
        Shape::Gba => cart_backing(None),
        Shape::Gb(shell) => cart_backing(Some(shell)),
        Shape::Extra(mould) => {
            let s = spec(Shape::Extra(mould));
            let mut rgba = bitmaps::extra_board(mould).to_vec();
            for (px, cover) in rgba.chunks_exact_mut(4).zip(s.mask) {
                px[3] = ((px[3] as u32 * *cover as u32 + 127) / 255) as u8;
            }
            CartFace {
                rgba,
                w: s.w,
                h: s.h,
            }
        }
    }
}

pub fn cart_shadow() -> CartFace {
    shadow(CART_W, CART_H, cart_mask())
}

pub fn gb_cart_shadow(shell: GbShell) -> CartFace {
    shadow(GB_CART_W, GB_CART_H, gb_cart_mask(shell))
}

fn shadow(w: u32, h: u32, mask: &[u8]) -> CartFace {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for cover in mask {
        rgba.extend_from_slice(&[0, 0, 0, *cover]);
    }
    CartFace { rgba, w, h }
}

pub fn cart_face(cart: &Cart) -> CartFace {
    let art = cart.label.as_deref().and_then(|p| label_art(cart, p));
    cart_face_with(cart, art)
}

/// A cart's label art at its label size. Most labels fill their box, cropped to
/// it. A HuCard label is printed on the card under its dark panel, and real
/// ones come in different heights: it spans the box's width at its own shape,
/// sits on the box's foot, and leaves the card showing above it.
pub fn label_art(cart: &Cart, path: &std::path::Path) -> Option<Vec<u8>> {
    let (lw, lh) = label_size(cart);
    if let Some((sw, sh)) = art::png_size(path) {
        if !label_fits(cart, sw, sh) {
            return None;
        }
    }
    match mould_of(cart) {
        // slotPlus (GKD): a Sega Card's label is printed from the card's top down: Japan's
        // fill the box, and the West's title strips leave the card showing below them.
        Mould::SmsCard => art::fit_top(path, lw, lh),
        // Bandai's fills its well: the scans of it are mostly saved at the other cassettes'
        // proportions, a little squeezed, and a Family Trainer's a lot.
        Mould::FcBandai => art::fill_near(path, lw, lh, 1.18),
        Mould::FcTall => art::fill_near(path, lw, lh, 1.45),
        // A Famicom cassette's label shows whole, in the middle of its well.
        Mould::Fc | Mould::FcNamco | Mould::FcKonami => art::fit_mid(path, lw, lh),
        m if label_on_card(m) => art::fit_bottom(path, lw, lh),
        _ => art::cover(path, lw, lh),
    }
}

/// Whether a mould's label is printed straight on the card, with the card's own
/// plastic, in the shell's colour, wherever the art leaves it showing.
pub fn label_on_card(mould: Mould) -> bool {
    matches!(mould, Mould::Tg16 | Mould::SmsCard)
}

pub fn is_clear(cart: &Cart) -> bool {
    shell_for(cart).finish != Finish::Solid
}

/// Whether the shelf draws this cart's coloured interior under its plastic: any clear cart.
pub fn shows_interior(cart: &Cart) -> bool {
    is_clear(cart)
}

/// The back plastic, with the game's colour blended onto it by the same overlay as the shells, at
/// 80% opacity. A GBA cart uses `gba_interior.png`, a Game Boy pak `gb_interior.png`, and a Game
/// Boy Color pak `gbc_interior.png`. Same size as that cart's board and face.
pub fn cart_interior(cart: &Cart) -> CartFace {
    // The inside of the back half, so a two-tone cart's back colour.
    let colour = shell_for(cart).back_colour();
    let (src, w, h, mask) = match Shape::of(mould_of(cart)) {
        Shape::Extra(mould) => {
            let s = spec(Shape::Extra(mould));
            (bitmaps::extra_interior(mould), s.w, s.h, Some(s.mask))
        }
        Shape::Gba => (bitmaps::gba_interior(), BOARD_W, BOARD_H, None),
        Shape::Gb(shell) => {
            let s = spec(Shape::Gb(shell));
            let src = match shell {
                GbShell::Notched => bitmaps::gb_interior(),
                GbShell::Rounded => bitmaps::gbc_interior(),
            };
            (src, s.w, s.h, Some(s.mask))
        }
    };
    let mut rgba = src.to_vec();
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        if let Some(mask) = mask {
            px[3] = ((px[3] as u32 * mask[i] as u32 + 127) / 255) as u8;
        }
        if px[3] == 0 {
            continue;
        }
        for c in 0..3 {
            px[c] = overlay(px[c], colour[c]);
        }
        px[3] = ((u32::from(px[3]) * u32::from(CLEAR_ALPHA) + 127) / 255) as u8;
    }
    CartFace { rgba, w, h }
}

/// The board a clear cart's plastic is drawn over, between the back and front shells. A GBA cart
/// gets `board.png`. A pak gets `gb_board.png`, cut to the notched or rounded outline.
pub fn cart_backing(shell: Option<GbShell>) -> CartFace {
    let Some(shell) = shell else {
        return CartFace {
            rgba: bitmaps::board().to_vec(),
            w: BOARD_W,
            h: BOARD_H,
        };
    };
    gb_backing(bitmaps::gb_board(), shell)
}

pub fn gb_backing(board: &[u8], shell: GbShell) -> CartFace {
    let s = spec(Shape::Gb(shell));
    let mut rgba = board.to_vec();
    for (px, cover) in rgba.chunks_exact_mut(4).zip(s.mask) {
        px[3] = ((px[3] as u32 * *cover as u32 + 127) / 255) as u8;
    }
    CartFace {
        rgba,
        w: s.w,
        h: s.h,
    }
}

/// The size a cart's label art is wanted at: its label box at the face's scale
/// (`bitmaps::face_scale`), so a scan keeps its detail where the screen can show it.
pub fn label_size(cart: &Cart) -> (u32, u32) {
    let (_, _, lw, lh) = spec(shape_of(cart)).label;
    let k = bitmaps::face_scale();
    (lw * k, lh * k)
}

pub fn bare_face(cart: &Cart) -> CartFace {
    let s = spec(shape_of(cart));
    let mut face = shell_face_of(&s, &shell_for(cart), true);
    clip_to_silhouette(&s, &mut face);
    face
}

pub fn text_label(cart: &Cart, colour: [u8; 3]) -> Vec<u8> {
    generated_label(&spec(shape_of(cart)), &label_text(cart), colour)
}

fn hand_parts(s: &Spec, cart: &Cart) -> Option<(CartFace, crate::hand::Written)> {
    let font = crate::hand::hand_font()?;
    let face = shell_face_of(s, &shell_for(cart), true);
    let (lx, ly, lw, lh) = s.label;
    let c = (((ly + lh / 2) * s.w + lx + lw / 2) * 4) as usize;
    let recess = [face.rgba[c], face.rgba[c + 1], face.rgba[c + 2]];
    let written = font.write(&label_text(cart), &cart.tags, &cart.stem, lw, lh, recess);
    Some((face, written))
}

fn ink_rgba(colour: [u8; 3], coverage: &[u8]) -> Vec<u8> {
    coverage
        .iter()
        .flat_map(|a| [colour[0], colour[1], colour[2], *a])
        .collect()
}

fn handwritten(s: &Spec, cart: &Cart) -> Option<CartFace> {
    #[cfg(feature = "nds")]
    if cart.platform.hardware() == Platform::Nds {
        return None;
    }
    let (face, written) = hand_parts(s, cart)?;
    // The shell at the face's scale; the writing is made at the box's size and enlarged.
    let k = bitmaps::face_scale();
    let mut face = match k {
        1 => face,
        _ => shell_face_at(s, &shell_for(cart), true, k),
    };
    paste_ink_at(s, &mut face, written.colour, &written.ink, k);
    // slotPlus: a mould's decal (the WonderSwan's and Lynx's contacts) goes on as on
    // any other face.
    decal_at(s, &mut face, k);
    clip_at(s, &mut face, k);
    Some(face)
}

pub fn writes_by_hand(cart: &Cart) -> bool {
    #[cfg(feature = "nds")]
    if cart.platform.hardware() == Platform::Nds {
        return false;
    }
    cart.label.is_none() && crate::hand::hand_font().is_some()
}

pub struct HandReveal {
    pub blank: CartFace,
    pub ink: [u8; 3],
    pub frames: Vec<(Vec<u8>, [f32; 2])>,
    pub w: u32,
    pub h: u32,
}

pub fn hand_reveal(cart: &Cart, frames: u32) -> Option<HandReveal> {
    let s = spec(shape_of(cart));
    #[cfg(feature = "nds")]
    if cart.platform.hardware() == Platform::Nds {
        return None;
    }
    let (mut blank, written) = hand_parts(&s, cart)?;
    if let Some(decal) = bitmaps::extra_decal(s.mould) {
        paste_decal(&mut blank, decal);
    }
    clip_to_silhouette(&s, &mut blank);
    let frames = crate::hand::reveal(&written, frames)
        .into_iter()
        .map(|(cov, pen)| (ink_rgba(written.colour, &cov), pen))
        .collect();
    Some(HandReveal {
        blank,
        ink: written.colour,
        frames,
        w: written.w,
        h: written.h,
    })
}

pub fn cart_face_with(cart: &Cart, art: Option<Vec<u8>>) -> CartFace {
    let s = spec(shape_of(cart));
    // slotPlus 3.4: the PokeDaisy shelf's "Add Game to PokeDaisy": only a cart's outline.
    if slot_store::pokedaisy_add::is_add_cart(cart) {
        return outline_face(&s, cart);
    }
    // slotPlus 3.3: a PICO-8 cart's label is its own picture, name and author, read from the
    // cart; never written by hand.
    let art = match cart.platform {
        Platform::Pico8 => Some(pico8_label(cart, PICO8_LABEL_W, PICO8_LABEL_H)),
        // slotPlus (GKD): a memory pack always wears slotPlus's own pack label, the title
        // written on it.
        Platform::Snes if mould_of(cart) == Mould::Pack => Some(crate::board::pack_label(cart)),
        _ => art,
    };
    if art.is_none() {
        if let Some(face) = handwritten(&s, cart) {
            return face;
        }
    }
    let k = bitmaps::face_scale();
    let mut face = shell_face_at(&s, &shell_for(cart), false, k);
    let label = match art {
        Some(rgba) => rgba,
        #[cfg(feature = "nds")]
        None if cart.platform.hardware() == Platform::Nds => banner_label(&s, cart),
        None => {
            let title = label_text(cart);
            generated_label(&s, &title, label_colour(&title))
        }
    };
    paste_label_at(&s, &mut face, &label, k);
    decal_at(&s, &mut face, k);
    clip_at(&s, &mut face, k);
    face
}

/// slotPlus 3.4: a cart drawn as its dashed outline only, with its words written inside it
/// in chalk: the shelf's "Add Game to PokeDaisy".
fn outline_face(s: &Spec, cart: &Cart) -> CartFace {
    const INK: [u8; 3] = [0xee, 0xec, 0xe6];
    let (w, h) = (s.w as usize, s.h as usize);
    let inside = |x: i64, y: i64| {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && s.mask[y as usize * w + x as usize] > 127
    };
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            if !inside(x as i64, y as i64) {
                continue;
            }
            // Within three pixels of the edge, and along a dash: 14 on, 8 off around it.
            let edge = (1..=3).any(|d| {
                [(-d, 0), (d, 0), (0, -d), (0, d)]
                    .iter()
                    .any(|(dx, dy)| !inside(x as i64 + dx, y as i64 + dy))
            });
            if edge && (x + y) % 22 < 14 {
                let o = (y * w + x) * 4;
                rgba[o..o + 3].copy_from_slice(&INK);
                rgba[o + 3] = 200;
            }
        }
    }
    let mut face = CartFace {
        rgba,
        w: s.w,
        h: s.h,
    };
    if let Some(font) = crate::hand::hand_font() {
        let (_, _, lw, lh) = s.label;
        let words = crate::lang::t("Add Game to PokeDaisy");
        let written = font.write(words, &[], &cart.stem, lw, lh, [0x30, 0x30, 0x30]);
        paste_ink_at(s, &mut face, INK, &written.ink, 1);
    }
    face
}

/// Lay a decal over the face as it is, keeping its own colour: the shell's tint
/// is already on the face beneath it.
fn paste_decal(face: &mut CartFace, decal: &[u8]) {
    for (dst, src) in face.rgba.chunks_exact_mut(4).zip(decal.chunks_exact(4)) {
        let a = u32::from(src[3]);
        if a == 0 {
            continue;
        }
        for c in 0..3 {
            dst[c] = ((u32::from(src[c]) * a + u32::from(dst[c]) * (255 - a) + 127) / 255) as u8;
        }
        dst[3] = dst[3].max(src[3]);
    }
}

/// The back of a cart: its coloured shell with no label, seen from behind, so
/// mirrored left to right and clipped to the mirrored outline.
pub fn cart_back_shell(cart: &Cart) -> CartFace {
    let s = spec(shape_of(cart));
    let shell = shell_for(cart);
    let back = Shell {
        colour: shell.back_colour(),
        ..shell
    };
    let front = shell_face(&s, &back);
    let (w, h) = (front.w as usize, front.h as usize);
    let mut rgba = vec![0u8; front.rgba.len()];
    for y in 0..h {
        for x in 0..w {
            let from = (y * w + (w - 1 - x)) * 4;
            let to = (y * w + x) * 4;
            rgba[to..to + 4].copy_from_slice(&front.rgba[from..from + 4]);
            let cover = s.mask[y * w + (w - 1 - x)] as u32;
            rgba[to + 3] = ((rgba[to + 3] as u32 * cover + 127) / 255) as u8;
        }
    }
    CartFace {
        rgba,
        w: front.w,
        h: front.h,
    }
}

fn clip_to_silhouette(s: &Spec, face: &mut CartFace) {
    for (px, cover) in face.rgba.chunks_exact_mut(4).zip(s.mask) {
        px[3] = ((px[3] as u32 * *cover as u32 + 127) / 255) as u8;
    }
}

/// `clip_to_silhouette` for a face at `k` times its box. The outline, drawn at the box's size,
/// is enlarged and counted double, so it only cuts away what is well outside it (a
/// WonderSwan's open contacts) and the larger art keeps its own sharper edge.
fn clip_at(s: &Spec, face: &mut CartFace, k: u32) {
    if k == 1 {
        return clip_to_silhouette(s, face);
    }
    let mask = bitmaps::scale_mask(s.mask, s.w, s.h, s.w * k, s.h * k);
    for (px, cover) in face.rgba.chunks_exact_mut(4).zip(&mask) {
        let cover = (u32::from(*cover) * 2).min(255);
        px[3] = ((px[3] as u32 * cover + 127) / 255) as u8;
    }
}

/// A mould's decal over a face at `k` times its box.
fn decal_at(s: &Spec, face: &mut CartFace, k: u32) {
    match k {
        1 => {
            if let Some(decal) = bitmaps::extra_decal(s.mould) {
                paste_decal(face, decal);
            }
        }
        _ => {
            if let Some(decal) = bitmaps::extra_decal_at(s.mould, k) {
                paste_decal(face, &decal);
            }
        }
    }
}

pub fn label_colour(title: &str) -> [u8; 3] {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in title.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hsv_to_rgb((h % 360) as f32, 0.52, 0.74)
}

pub fn label_text(cart: &Cart) -> String {
    // slotPlus: the music cart's name is its own, not its stem's.
    if slot_store::music::is_music(cart) {
        return slot_store::music::caption(cart).to_string();
    }
    // slotPlus 3.3: a PICO-8 cart's name is the one its code gives.
    // A picture cart's stem keeps the `.p8` of `<name>.p8.png`, which isn't shown.
    if slot_store::pico8::is_splore(cart) {
        return slot_store::pico8::SPLORE_STEM.to_string();
    }
    // slotPlus 3.4: the name the player gave it on the handheld.
    if let Some(name) = slot_store::names::name_of(&cart.rom) {
        return name;
    }
    if cart.platform == Platform::Pico8 {
        if let Some(title) = crate::pico8::cached(&cart.rom).title.clone() {
            return title;
        }
        let stem = &cart.stem;
        let bare = match stem.len() > 3 && stem[stem.len() - 3..].eq_ignore_ascii_case(".p8") {
            true => &stem[..stem.len() - 3],
            false => stem.as_str(),
        };
        return clean_label(bare);
    }
    clean_label(&cart.stem)
}

/// slotPlus 3.3: a PICO-8 cart's label, `w` by `h`: the cart's 128x128 picture at 1.5x in a dark
/// window across the top, then a gap where the well's plastic shows, then a paper strip with the
/// game's name and its author. A cart with no picture gets an empty window.
pub fn pico8_label(cart: &Cart, w: u32, h: u32) -> Vec<u8> {
    const WINDOW: [u8; 3] = [0x1e, 0x1e, 0x24];
    const PAPER: [u8; 3] = [0xf5, 0xf0, 0xe4];
    const INK: [u8; 3] = [0x28, 0x28, 0x30];
    const FAINT: [u8; 3] = [0x78, 0x74, 0x6e];
    const GAP: u32 = 8;
    // Splore's is slotPlus's own picture; it has no cart to read.
    let info = match slot_store::pico8::is_splore(cart) {
        true => std::sync::Arc::new(crate::pico8::splore()),
        false => crate::pico8::cached(&cart.rom),
    };
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let fill = |rgba: &mut [u8], y0: u32, y1: u32, c: [u8; 3]| {
        for y in y0..y1.min(h) {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
    };
    // The window: square, the label's width.
    let side = w;
    fill(&mut rgba, 0, side, WINDOW);
    let picture = crate::pico8::LABEL_PX as u32;
    let shown = side * 8 / 9;
    let margin = (side - shown) / 2;
    if let Some(label) = &info.label {
        for y in 0..shown {
            for x in 0..shown {
                let (sx, sy) = (x * picture / shown, y * picture / shown);
                let src = ((sy * picture + sx) * 4) as usize;
                let dst = (((margin + y) * w + margin + x) * 4) as usize;
                rgba[dst..dst + 4].copy_from_slice(&label[src..src + 4]);
            }
        }
    }
    // The strip, with the name and the author on it.
    let top = side + GAP;
    if top >= h {
        return rgba;
    }
    fill(&mut rgba, top, h, PAPER);
    let strip_h = h - top;
    let title = label_text(cart);
    if let Some(font) = text::label_font() {
        let author = info.author.as_deref().unwrap_or("");
        let lines = [(title.as_str(), INK, 0.56), (author, FAINT, 0.30)];
        let mut y = top;
        let has_author = !lines[1].0.is_empty();
        for (k, (words, ink, share)) in lines.into_iter().enumerate() {
            if words.is_empty() {
                continue;
            }
            let band = match (k, has_author) {
                (0, true) => strip_h * 3 / 5,
                (0, false) => strip_h,
                _ => strip_h - strip_h * 3 / 5,
            };
            let max_px = strip_h as f32 * share;
            let room = (w - 2 * PAD) as f32;
            let layout = text::fit_box(font, words, room, band as f32, 1, max_px, MIN_PX);
            let mut part = vec![0u8; (w * band * 4) as usize];
            text::draw_centred(&mut part, w, band, &layout, ink);
            for (i, px) in part.chunks_exact(4).enumerate() {
                if px[3] == 0 {
                    continue;
                }
                let d = (((y + i as u32 / w) * w + i as u32 % w) * 4) as usize;
                let a = u32::from(px[3]);
                for c in 0..3 {
                    let under = u32::from(rgba[d + c]) * (255 - a);
                    rgba[d + c] = ((u32::from(px[c]) * a + under + 127) / 255) as u8;
                }
            }
            y += band;
        }
    }
    rgba
}

fn luma(px: &[u8]) -> u32 {
    (px[0] as u32 * 77 + px[1] as u32 * 150 + px[2] as u32 * 29) >> 8
}

fn shade_of(paint: &[u8], w: u32, h: u32, label: (u32, u32, u32, u32)) -> Vec<u32> {
    let (lx, ly, lw, lh) = label;
    let mut sum = 0u64;
    let mut n = 0u64;
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if paint[i + 3] < 128 {
                continue;
            }
            let on_label = (lx..lx + lw).contains(&x) && (ly..ly + lh).contains(&y);
            if on_label {
                continue;
            }
            sum += u64::from(luma(&paint[i..]));
            n += 1;
        }
    }
    let mean = (sum / n.max(1)).max(1) as u32;
    paint
        .chunks_exact(4)
        .map(|px| (luma(px) * 256 / mean).clamp(176, 256))
        .collect()
}

/// The neutral shell asset for a mould: 50% grey plastic with the console name embossed on the
/// shoulder and the grey label box. `clear` makes the see-through variant, which is its own
/// asset with a rim and a sheen. The game's colour is blended on by `overlay`.
pub fn neutral_shell(mould: Mould, clear: bool) -> Vec<u8> {
    let s = spec(Shape::of(mould));
    assert_eq!(
        s.paint.len(),
        (s.w * s.h * 4) as usize,
        "cartridge template is not {}x{}",
        s.w,
        s.h
    );
    let shade = shade_of(s.paint, s.w, s.h, s.label);
    let mut rgba = vec![0u8; (s.w * s.h * 4) as usize];
    let inside = |x: i64, y: i64| {
        (0..i64::from(s.w)).contains(&x)
            && (0..i64::from(s.h)).contains(&y)
            && s.mask[(y * i64::from(s.w) + x) as usize] >= 128
    };
    for (i, (dst, shade)) in rgba.chunks_exact_mut(4).zip(shade).enumerate() {
        let (x, y) = ((i as u32 % s.w) as i64, (i as u32 / s.w) as i64);
        let grey = if clear {
            // Glassy plastic: flat 50% grey body, a darker rim where the walls are thick, and a
            // faint lighter diagonal sheen across the face.
            let rim = (1..=CLEAR_RIM as i64).find(|d| {
                ![(x - d, y), (x + d, y), (x, y - d), (x, y + d)]
                    .iter()
                    .all(|&(px, py)| inside(px, py))
            });
            let sheen = (x + y - i64::from(s.w) / 3).abs() < i64::from(s.w) / 14;
            match (rim, sheen) {
                (Some(_), _) => NEUTRAL - 28,
                (None, true) => NEUTRAL + 24,
                (None, false) => NEUTRAL,
            }
        } else {
            // The mould's shading (256 is unshaded) falls below 50% grey.
            NEUTRAL - ((256 - shade.min(256)) / 2) as u8
        };
        dst.copy_from_slice(&[grey, grey, grey, 255]);
    }
    let mut face = CartFace {
        rgba,
        w: s.w,
        h: s.h,
    };
    clip_to_silhouette(&s, &mut face);
    dress(&s, &mut face.rgba);
    face.rgba
}

fn dress(s: &Spec, rgba: &mut [u8]) {
    let (x0, y0, lw, lh) = s.label;
    for y in y0..y0 + lh {
        for x in x0..x0 + lw {
            let i = ((y * s.w + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                continue;
            }
            rgba[i..i + 3].copy_from_slice(&LABEL_WELL);
        }
    }
    let title = match s.mould {
        Mould::Gba => "GAME BOY ADVANCE",
        Mould::Notched => "GAME BOY",
        Mould::Rounded => "GAME BOY COLOR",
        // The slotPlus moulds carry their markings in their art.
        Mould::Ws
        | Mould::Lynx
        | Mould::Gg
        | Mould::GgCodemasters
        | Mould::Ngp
        | Mould::Tg16
        | Mould::SmsCard
        | Mould::Nds
        | Mould::Pm
        | Mould::Pico8
        | Mould::Nes
        | Mould::Fc
        | Mould::FcNamco
        | Mould::FcKonami
        | Mould::FcBandai
        | Mould::FcTall
        | Mould::Camerica
        | Mould::Tengen
        | Mould::Disk
        | Mould::Snes
        | Mould::Sfc
        | Mould::Pack
        | Mould::N64
        | Mould::Sms
        | Mould::SmsJp
        | Mould::Md
        | Mould::Mdj
        | Mould::MdEa
        | Mould::MdAccolade
        | Mould::MdCodemasters
        | Mould::MdVr
        | Mould::MdSk
        | Mould::X32 => return,
        #[cfg(feature = "nds")]
        Mould::Ds => "NINTENDO DS",
    };
    stamp_console(rgba, s.w, s.h, title, y0);
}

fn stamp_console(rgba: &mut [u8], w: u32, h: u32, title: &str, label_top: u32) {
    let Some(font) = text::label_font() else {
        return;
    };
    let band = label_top.max(1);
    let layout = text::fit_box(font, title, w as f32 * 0.72, band as f32, 2, 26.0, 9.0);
    let cov = text::coverage(w, band, &layout);
    let mut ink_top = band;
    let mut ink_bottom = 0u32;
    for y in 0..band {
        let row = &cov[(y * w) as usize..(y * w + w) as usize];
        if row.iter().any(|a| *a > 0) {
            ink_top = ink_top.min(y);
            ink_bottom = y;
        }
    }
    if ink_bottom < ink_top {
        return;
    }
    let text_h = ink_bottom - ink_top + 1;
    let dest_top = label_top.saturating_sub(3 + text_h);
    for y in ink_top..=ink_bottom {
        let dy = dest_top + (y - ink_top);
        if dy >= h {
            continue;
        }
        for x in 0..w {
            let a = cov[(y * w + x) as usize] as u32;
            if a == 0 {
                continue;
            }
            let i = ((dy * w + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                continue;
            }
            let base = [rgba[i], rgba[i + 1], rgba[i + 2]];
            let ink = relief(base);
            for c in 0..3 {
                rgba[i + c] = ((ink[c] as u32 * a + base[c] as u32 * (255 - a)) / 255) as u8;
            }
        }
    }
}

/// The embossed name is a darker grey than the plastic around it; the overlay then darkens
/// whatever colour the game sets by the same proportion.
fn relief(px: [u8; 3]) -> [u8; 3] {
    px.map(|c| (c as u32 * 3 / 5) as u8)
}

const CLEAR_RIM: u32 = 5;

/// How much of a clear shell is opaque: 80%.
const CLEAR_ALPHA: u8 = 204;

/// The neutral shell's flat plastic: 50% grey, the level that leaves the game's colour as it is.
const NEUTRAL: u8 = 128;

/// Photoshop's Overlay blend of one channel: the neutral shell is the base layer and the game's
/// colour the blend layer. A base of 50% grey gives the colour exactly, a darker base darkens it
/// toward black and a lighter base lightens it toward white, so the shell's highlights, shadows
/// and embossed console name all follow whatever colour the game sets.
pub(crate) fn overlay(base: u8, colour: u8) -> u8 {
    let (base, colour) = (i32::from(base), i32::from(colour));
    let out = if base >= i32::from(NEUTRAL) {
        colour + ((255 - colour) * (base - i32::from(NEUTRAL)) + 63) / 127
    } else {
        colour - (colour * (i32::from(NEUTRAL) - base) + 64) / i32::from(NEUTRAL)
    };
    out.clamp(0, 255) as u8
}

fn shell_face(s: &Spec, shell: &Shell) -> CartFace {
    shell_face_of(s, shell, false)
}

fn shell_face_of(s: &Spec, shell: &Shell, bare: bool) -> CartFace {
    shell_face_at(s, shell, bare, 1)
}

/// A spec with its box and label at `k` times their size, for a face drawn at that scale.
fn enlarged(s: &Spec, k: u32) -> Spec {
    let (lx, ly, lw, lh) = s.label;
    Spec {
        w: s.w * k,
        h: s.h * k,
        label: (lx * k, ly * k, lw * k, lh * k),
        ..*s
    }
}

/// The shell at `k` times its box (`bitmaps::face_scale`), `s` being the mould's own spec.
fn shell_face_at(s: &Spec, shell: &Shell, bare: bool, k: u32) -> CartFace {
    let clear = shell.finish != Finish::Solid;
    let big;
    let (s, mut rgba) = match k {
        1 => (s, bitmaps::shell_asset(s.mould, clear).to_vec()),
        _ => {
            big = enlarged(s, k);
            (&big, bitmaps::shell_asset_at(s.mould, clear, k).to_vec())
        }
    };
    assert_eq!(
        rgba.len(),
        (s.w * s.h * 4) as usize,
        "shell bitmap is not {}x{}",
        s.w,
        s.h
    );
    // The neutral asset is blended with the game's colour everywhere but the label box, which
    // stays the grey of the asset. A clear shell is its own asset with real transparency: what the
    // compositor drew underneath (the board) shows through and stays put while the shell moves.
    let (lx, ly, lw, lh) = s.label;
    let r = label_corner(s.mould) * k as f32;
    let arch = label_arch(s.mould) * k as f32;
    let boxed = !label_on_card(s.mould);
    // A cassette's label may not fill its well (`art::fit_mid`): the well is the shell's own
    // plastic, a shade down, to show above and below it.
    let cassette = is_cassette(s.mould);
    for y in 0..s.h {
        for x in 0..s.w {
            let on_label = !bare
                && boxed
                && (lx..lx + lw).contains(&x)
                && (ly..ly + lh).contains(&y)
                && label_cover(x - lx, y - ly, lw, lh, r, arch) >= 128
                && on_label_at(s.mould, (x - lx) / k, (y - ly) / k, lw / k, lh / k);
            let i = ((y * s.w + x) * 4) as usize;
            if !on_label {
                for c in 0..3 {
                    rgba[i + c] = overlay(rgba[i + c], shell.colour[c]);
                }
            } else if cassette {
                for c in 0..3 {
                    rgba[i + c] = overlay(112, shell.colour[c]);
                }
            }
            // The asset's own alpha is kept: its transparent corners and sides hold stray RGB
            // (often white), and only the alpha stops that being drawn.
            let own = u32::from(rgba[i + 3]);
            rgba[i + 3] = if on_label {
                255
            } else if clear {
                ((own * u32::from(CLEAR_ALPHA) + 127) / 255) as u8
            } else {
                own as u8
            };
        }
    }
    if shell.finish == Finish::Glitter {
        for y in 0..s.h {
            for x in 0..s.w {
                // A fleck keeps its size on the cart: `k` pixels across at `k` times.
                if !fleck(x / k, y / k) {
                    continue;
                }
                let i = ((y * s.w + x) * 4) as usize;
                if rgba[i + 3] == 0 {
                    continue;
                }
                let body = [rgba[i], rgba[i + 1], rgba[i + 2]];
                rgba[i..i + 3].copy_from_slice(&lerp(body, [0xff; 3], 100, 255));
                rgba[i + 3] = 255;
            }
        }
    }
    CartFace {
        rgba,
        w: s.w,
        h: s.h,
    }
}

fn fleck(x: u32, y: u32) -> bool {
    let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h.is_multiple_of(100)
}

fn lerp(a: [u8; 3], b: [u8; 3], num: u32, den: u32) -> [u8; 3] {
    let mut out = [0u8; 3];
    for c in 0..3 {
        out[c] = ((a[c] as u32 * (den - num) + b[c] as u32 * num) / den) as u8;
    }
    out
}

fn generated_label(s: &Spec, title: &str, bg: [u8; 3]) -> Vec<u8> {
    let (_, _, lw, lh) = s.label;
    let mut rgba = Vec::with_capacity((lw * lh * 4) as usize);
    for _ in 0..lw * lh {
        rgba.extend_from_slice(&[bg[0], bg[1], bg[2], 255]);
    }

    if let Some(font) = text::label_font() {
        let (max_px, max_h) = match s.mould {
            Mould::Gba
            | Mould::Ws
            | Mould::Lynx
            | Mould::Gg
            | Mould::GgCodemasters
            | Mould::Ngp
            | Mould::Tg16
            | Mould::SmsCard
            | Mould::Nds
            | Mould::Pm
            | Mould::Pico8
            | Mould::Nes
            | Mould::Fc
            | Mould::FcNamco
            | Mould::FcKonami
            | Mould::FcBandai
            | Mould::FcTall
            | Mould::Camerica
            | Mould::Tengen
            | Mould::Disk
            | Mould::Snes
            | Mould::Sfc
            | Mould::Pack
            | Mould::N64
            | Mould::Md
            | Mould::Mdj
            | Mould::MdEa
            | Mould::MdAccolade
            | Mould::MdCodemasters
            | Mould::MdVr
            | Mould::SmsJp
            | Mould::X32 => (lh as f32 / (MAX_LINES as f32 * 1.36), f32::INFINITY),
            // A strip one line tall: the title fills most of its height.
            Mould::Sms | Mould::MdSk => (lh as f32 * 0.62, f32::INFINITY),
            Mould::Notched | Mould::Rounded => {
                let room = (lh - 2 * PAD) as f32;
                (room / MAX_LINES as f32, room)
            }
        };
        let layout = text::fit_box(
            font,
            title,
            (lw - 2 * PAD) as f32,
            max_h,
            MAX_LINES,
            max_px,
            MIN_PX,
        );
        text::draw_centred(&mut rgba, lw, lh, &layout, ink(bg));
    }
    rgba
}

#[cfg(feature = "nds")]
fn banner_label(s: &Spec, cart: &Cart) -> Vec<u8> {
    let banner = slot_store::read_banner(&cart.rom);
    let title = banner
        .as_ref()
        .map(|b| b.title.clone())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| label_text(cart));
    let bg = label_colour(&title);
    let (_, _, lw, lh) = s.label;
    let icon_room = lh * 3 / 5;
    let top = Spec {
        label: (0, 0, lw, lh - icon_room),
        ..spec(Shape::Ds)
    };
    let text = generated_label(&top, &title, bg);
    let mut rgba = Vec::with_capacity((lw * lh * 4) as usize);
    for _ in 0..lw * icon_room {
        rgba.extend_from_slice(&[bg[0], bg[1], bg[2], 255]);
    }
    rgba.extend_from_slice(&text);
    if let Some(b) = banner {
        let scale = ((icon_room - PAD) / 32).min((lw - 2 * PAD) / 32).max(1);
        let (x0, y0) = (
            (lw - 32 * scale) / 2,
            (icon_room - 32 * scale) / 2 + PAD / 2,
        );
        for y in 0..32 * scale {
            for x in 0..32 * scale {
                let src = (((y / scale) * 32 + x / scale) * 4) as usize;
                let px = &b.icon_rgba[src..src + 4];
                if px[3] == 0 {
                    continue;
                }
                let dst = (((y0 + y) * lw + x0 + x) * 4) as usize;
                rgba[dst..dst + 4].copy_from_slice(px);
            }
        }
    }
    rgba
}

fn ink(bg: [u8; 3]) -> [u8; 3] {
    let luma = 0.2126 * bg[0] as f32 + 0.7152 * bg[1] as f32 + 0.0722 * bg[2] as f32;
    if luma > 140.0 {
        [0x1a, 0x18, 0x16]
    } else {
        [0xf4, 0xf1, 0xea]
    }
}

/// How round a mould's label corners are. A Game Gear label has rounded
/// corners that tuck inside the arches of the hood, and a NeoGeo Pocket's
/// are softly rounded too, and a DS card's a little; the others are square.
fn label_corner(mould: Mould) -> f32 {
    match mould {
        Mould::Gg => 14.0,
        Mould::Ngp => 6.0,
        Mould::Nds => 4.0,
        Mould::Pico8 => 6.0,
        Mould::Nes | Mould::Fc | Mould::FcNamco | Mould::FcKonami => 4.0,
        Mould::FcBandai => 7.0,
        Mould::FcTall => 9.0,
        Mould::Disk | Mould::Tengen | Mould::Camerica => 3.0,
        Mould::Snes => 4.0,
        Mould::Sfc => 5.0,
        Mould::Pack => 3.0,
        // A scan's own corners are rounded, about 7 on this label, with the cart's grey
        // outside them: rounder still, so none of that grey shows.
        Mould::N64 => 10.0,
        Mould::Md
        | Mould::Mdj
        | Mould::MdEa
        | Mould::MdAccolade
        | Mould::MdCodemasters
        | Mould::MdVr
        | Mould::MdSk => 5.0,
        Mould::X32 => 9.0,
        _ => 0.0,
    }
}

/// slotPlus (GKD): how far a label's top edge falls from its middle to its sides, in the
/// cart's own pixels. An N64 label's top is arched like the pak's, and a scan of one has the
/// backing paper in the corners above the arch (the user's screenshot, 2026-12-19; measured
/// on the scans: 36 of 986 rows, and a little over).
fn label_arch(mould: Mould) -> f32 {
    match mould {
        Mould::N64 => 7.0,
        _ => 0.0,
    }
}

/// How much of the label pixel at (x, y) the label's outline keeps: rounded corners of radius
/// `r` under a top edge that falls `arch` from the middle to the sides.
fn label_cover(x: u32, y: u32, w: u32, h: u32, r: f32, arch: f32) -> u32 {
    if arch <= 0.0 {
        return corner_cover(x as f32 + 0.5, y as f32 + 0.5, w as f32, h as f32, r);
    }
    let t = (x as f32 + 0.5) / (w as f32 / 2.0) - 1.0;
    let top = arch * t * t;
    let py = y as f32 + 0.5 - top;
    if py < -0.5 {
        return 0;
    }
    let edge = ((py + 0.5).clamp(0.0, 1.0) * 255.0).round() as u32;
    edge.min(corner_cover(
        x as f32 + 0.5,
        py.max(0.0),
        w as f32,
        h as f32 - top,
        r,
    ))
}

/// How much of the point (px, py) a rounded corner of radius `r` keeps.
fn corner_cover(px: f32, py: f32, w: f32, h: f32, r: f32) -> u32 {
    if r <= 0.0 {
        return 255;
    }
    let cx = px.clamp(r, w - r);
    let cy = py.clamp(r, h - r);
    let out = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r;
    ((0.5 - out).clamp(0.0, 1.0) * 255.0).round() as u32
}

/// `paste_ink` onto a face at `k` times its box, the writing (made at 1) enlarged to it.
fn paste_ink_at(s: &Spec, face: &mut CartFace, colour: [u8; 3], coverage: &[u8], k: u32) {
    let (_, _, w1, h1) = s.label;
    let grown;
    let coverage = match k {
        1 => coverage,
        _ => {
            grown = bitmaps::scale_mask(coverage, w1, h1, w1 * k, h1 * k);
            &grown[..]
        }
    };
    paste_label_at(s, face, &ink_rgba(colour, coverage), k);
    let big = enlarged(s, k);
    let s = &big;
    let (lx, ly, lw, lh) = s.label;
    for y in 0..lh {
        for x in 0..lw {
            let a = coverage[(y * lw + x) as usize] as u32;
            let d = (((y + ly) * s.w + x + lx) * 4 + 3) as usize;
            let under = face.rgba[d] as u32;
            face.rgba[d] = (a + under * (255 - a) / 255).min(255) as u8;
        }
    }
}

/// Paste a label onto a face drawn at `k` times its box. The label is at that scale too, or
/// at the box's own, when it is enlarged first (written and drawn labels are made at 1).
fn paste_label_at(s: &Spec, face: &mut CartFace, label: &[u8], k: u32) {
    let (_, _, w1, h1) = s.label;
    let big = enlarged(s, k);
    let s = &big;
    let (lx, ly, lw, lh) = s.label;
    let grown;
    let label = match k > 1 && label.len() == (w1 * h1 * 4) as usize {
        true => {
            grown = bitmaps::scale(label, w1, h1, lw, lh);
            &grown[..]
        }
        false => label,
    };
    let r = label_corner(s.mould) * k as f32;
    let arch = label_arch(s.mould) * k as f32;
    for y in 0..lh {
        for x in 0..lw {
            let src = ((y * lw + x) * 4) as usize;
            let a = (label[src + 3] as u32 * label_cover(x, y, lw, lh, r, arch) + 127) / 255;
            if a == 0 || !on_label_at(s.mould, x / k, y / k, w1, h1) {
                continue;
            }
            let d = (((y + ly) * s.w + x + lx) * 4) as usize;
            for c in 0..3 {
                face.rgba[d + c] =
                    ((label[src + c] as u32 * a + face.rgba[d + c] as u32 * (255 - a) + 127) / 255)
                        as u8;
            }
        }
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}
