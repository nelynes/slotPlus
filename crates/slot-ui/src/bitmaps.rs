use std::sync::OnceLock;

use slot_gfx::OUT_W;

use crate::art::decode_png_bytes;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mould {
    Gba,
    Notched,
    Rounded,
    Ws,
    Lynx,
    Gg,
    Ngp,
    Tg16,
    Nds,
    Pm,
    /// slotPlus 3.3: the PICO-8 cart, a fantasy cartridge (assets/src/carts.py pico8).
    Pico8,
    /// slotPlus (GKD): the NES Game Pak.
    Nes,
    /// slotPlus (GKD): the Famicom cassette, drawn on the Game Pak's canvas at its true size.
    Fc,
    /// slotPlus (GKD): the Famicom Disk System's disk card, on the same canvas.
    Disk,
    /// slotPlus (GKD): the US SNES cart.
    Snes,
    /// slotPlus (GKD): the rounded Super Famicom cart (Japan's, and Europe's SNES's), on the
    /// same canvas.
    Sfc,
    /// slotPlus (GKD): the Satellaview memory pack, at its true size in the foot of the SNES
    /// cart's canvas.
    Pack,
    /// slotPlus (GKD): the N64 Game Pak, one cart for every region.
    N64,
    /// slotPlus (GKD): the Master System cartridge.
    Sms,
    /// slotPlus (GKD): the Genesis and Mega Drive cartridge, one shape for every region.
    Md,
    /// slotPlus (GKD): Japan's Mega Drive cartridge, with its ribbed ears, on the Genesis
    /// cart's canvas.
    Mdj,
    /// slotPlus (GKD): the 32X cartridge, on the Genesis cart's canvas.
    X32,
    /// slotPlus (GKD): the Sega Card (Japan's Sega My Card), standing in the Master System
    /// cartridge's canvas at its size beside it.
    SmsCard,
    /// slotPlus (GKD): the other shapes some makers' games came in, from slot. for Android:
    /// Namco's and Konami's Famicom cassettes; EA's, Accolade's and Codemasters' Genesis
    /// carts, Virtua Racing's and Sonic & Knuckles'; Japan's Master System cart; Codemasters'
    /// Game Gear cart. Each stands in its system's box and keeps that system's board.
    FcNamco,
    FcKonami,
    MdEa,
    MdAccolade,
    MdCodemasters,
    MdVr,
    MdSk,
    SmsJp,
    GgCodemasters,
    /// slotPlus (GKD): Tengen's own black NES cart, the Game Pak's size, drawn with its label
    /// upright and so with its contacts at the top. It turns over to go in.
    Tengen,
    /// slotPlus (GKD): Bandai's own Famicom cassette, with the Famicom's board.
    FcBandai,
    /// slotPlus (GKD): Camerica's plated NES cart, drawn and turned as Tengen's is, on its board.
    Camerica,
    /// slotPlus (GKD): the tall Famicom cassette of Bandai's Family Trainer games.
    FcTall,
    #[cfg(feature = "nds")]
    Ds,
}

impl Mould {
    pub const ALL: [Mould; 36] = [
        Mould::Gba,
        Mould::Notched,
        Mould::Rounded,
        Mould::Ws,
        Mould::Lynx,
        Mould::Gg,
        Mould::Ngp,
        Mould::Tg16,
        Mould::Nds,
        Mould::Pm,
        Mould::Pico8,
        Mould::Nes,
        Mould::Fc,
        Mould::Disk,
        Mould::Snes,
        Mould::Sfc,
        Mould::Pack,
        Mould::N64,
        Mould::Sms,
        Mould::Md,
        Mould::Mdj,
        Mould::X32,
        Mould::SmsCard,
        Mould::FcNamco,
        Mould::FcKonami,
        Mould::MdEa,
        Mould::MdAccolade,
        Mould::MdCodemasters,
        Mould::MdVr,
        Mould::MdSk,
        Mould::SmsJp,
        Mould::GgCodemasters,
        Mould::Tengen,
        Mould::FcBandai,
        Mould::Camerica,
        Mould::FcTall,
    ];

    /// The shapes slotPlus adds to Slot's three, each its own set of art.
    pub const EXTRA: [Mould; 33] = [
        Mould::Ws,
        Mould::Lynx,
        Mould::Gg,
        Mould::Ngp,
        Mould::Tg16,
        Mould::Nds,
        Mould::Pm,
        Mould::Pico8,
        Mould::Nes,
        Mould::Fc,
        Mould::Disk,
        Mould::Snes,
        Mould::Sfc,
        Mould::Pack,
        Mould::N64,
        Mould::Sms,
        Mould::Md,
        Mould::Mdj,
        Mould::X32,
        Mould::SmsCard,
        Mould::FcNamco,
        Mould::FcKonami,
        Mould::MdEa,
        Mould::MdAccolade,
        Mould::MdCodemasters,
        Mould::MdVr,
        Mould::MdSk,
        Mould::SmsJp,
        Mould::GgCodemasters,
        Mould::Tengen,
        Mould::FcBandai,
        Mould::Camerica,
        Mould::FcTall,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The size the mould's art is drawn at.
    pub fn size(self) -> (u32, u32) {
        match self {
            Mould::Gba => (GBA_CART_W, GBA_CART_H),
            Mould::Notched | Mould::Rounded => (GB_CART_W, GB_CART_H),
            Mould::Ws => (WS_CART_W, WS_CART_H),
            Mould::Lynx => (LYNX_CART_W, LYNX_CART_H),
            Mould::Gg | Mould::GgCodemasters => (GG_CART_W, GG_CART_H),
            Mould::Ngp => (NGP_CART_W, NGP_CART_H),
            Mould::Tg16 => (TG16_CART_W, TG16_CART_H),
            Mould::Nds => (NDS_CART_W, NDS_CART_H),
            Mould::Pm => (PM_CART_W, PM_CART_H),
            Mould::Pico8 => (PICO8_CART_W, PICO8_CART_H),
            Mould::Nes
            | Mould::Fc
            | Mould::Disk
            | Mould::FcNamco
            | Mould::FcKonami
            | Mould::FcBandai
            | Mould::FcTall
            | Mould::Tengen
            | Mould::Camerica => (NES_CART_W, NES_CART_H),
            Mould::Snes | Mould::Sfc | Mould::Pack => (SNES_CART_W, SNES_CART_H),
            Mould::N64 => (N64_CART_W, N64_CART_H),
            Mould::Sms | Mould::SmsCard | Mould::SmsJp => (SMS_CART_W, SMS_CART_H),
            Mould::Md
            | Mould::Mdj
            | Mould::X32
            | Mould::MdEa
            | Mould::MdAccolade
            | Mould::MdCodemasters
            | Mould::MdVr
            | Mould::MdSk => (MD_CART_W, MD_CART_H),
        }
    }
}

pub const GBA_CART_W: u32 = 360;
pub const GBA_CART_H: u32 = 212;
pub const GB_CART_W: u32 = 312;
pub const GB_CART_H: u32 = 337;
/// A WonderSwan cart: a wide 66 x 41 mm shell, as wide as a GBA cart is.
pub const WS_CART_W: u32 = 352;
pub const WS_CART_H: u32 = 211;
/// An Atari Lynx card, nearly square, at the Game Boy pak's width.
pub const LYNX_CART_W: u32 = 312;
pub const LYNX_CART_H: u32 = 328;
/// A Game Gear pak, a little wider than it is tall, at the WonderSwan's width.
/// slotPlus (GKD): the NES Game Pak's art, as assets/src/carts.py draws it.
pub const NES_CART_W: u32 = 304;
pub const NES_CART_H: u32 = 343;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const NES_TOP: u32 = 5;
/// slotPlus (GKD): the US SNES cart, at the NES pak's scale (assets/src/carts.py snes).
pub const SNES_CART_W: u32 = 304;
pub const SNES_CART_H: u32 = 203;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const SNES_TOP: u32 = 11;
/// slotPlus (GKD): the N64 Game Pak, 116 x 75 mm at the NES pak's scale
/// (assets/src/carts.py n64).
pub const N64_CART_W: u32 = 304;
pub const N64_CART_H: u32 = 196;
/// slotPlus (GKD): the Master System cartridge, 107 x 70 mm at the NES pak's scale
/// (assets/src/carts.py sms).
pub const SMS_CART_W: u32 = 272;
pub const SMS_CART_H: u32 = 314;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const SMS_TOP: u32 = 136;
/// slotPlus (GKD): the Genesis cartridge, 108 x 68 mm at the NES pak's scale
/// (assets/src/carts.py md).
pub const MD_CART_W: u32 = 274;
pub const MD_CART_H: u32 = 269;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const MD_TOP: u32 = 97;
pub const GG_CART_W: u32 = 352;
pub const GG_CART_H: u32 = 414;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const GG_TOP: u32 = 85;
/// A NeoGeo Pocket pak, a little wider than it is tall, at the Game Boy pak's width.
pub const NGP_CART_W: u32 = 312;
pub const NGP_CART_H: u32 = 280;
/// slotPlus (GKD): how far the box grew at its top when the fronts from slot. for Android
/// came in (assets/src/android_fronts.py): what was drawn on the old box sits this much lower.
pub const NGP_TOP: u32 = 12;
/// A TurboGrafx-16 TurboChip: a HuCard the size of a credit card, 86 x 54 mm.
pub const TG16_CART_W: u32 = 214;
pub const TG16_CART_H: u32 = 337;
/// A Nintendo DS game card, 33 x 35 mm, a touch taller than it is wide.
pub const NDS_CART_W: u32 = 288;
pub const NDS_CART_H: u32 = 304;
/// A Pokémon mini cart: wider than tall, a raised hood across the top and the label
/// below it. tools/cart_art/pokemini.py draws it.
pub const PM_CART_W: u32 = 300;
pub const PM_CART_H: u32 = 262;
/// slotPlus 3.3: a PICO-8 cart, a fantasy one: portrait, about a Game Boy pak's height, a
/// ribbed grip along the top and one tall label well. assets/src/carts.py pico8 draws it.
pub const PICO8_CART_W: u32 = 264;
pub const PICO8_CART_H: u32 = 336;
pub const BOARD_W: u32 = GBA_CART_W;
pub const BOARD_H: u32 = GBA_CART_H;
pub const SOCKET_W: u32 = 64;
pub const SOCKET_H: u32 = 46;
pub const CHIP_W: u32 = 59;
pub const CHIP_H: u32 = 41;
pub const GB_CHIP_W: u32 = 59;
pub const GB_CHIP_H: u32 = 92;
pub const SLOT_W: u32 = OUT_W;
pub const SLOT_H: u32 = 58;
pub const PORT_W: u32 = OUT_W;
pub const PORT_H: u32 = SLOT_H;
pub const PLUG_W: u32 = 92;
pub const PLUG_H: u32 = 244;
pub const ADAPTER_W: u32 = 290;
pub const ADAPTER_H: u32 = 180;
pub const STICKER_W: u32 = 660;
pub const STICKER_H: u32 = 228;

const GBA_CART_PNG: &[u8] = include_bytes!("../../../assets/gba_cart.png");
const GB_CART_PNG: &[u8] = include_bytes!("../../../assets/gb_cart.png");
const GBC_CART_PNG: &[u8] = include_bytes!("../../../assets/gbc_cart.png");
const GBA_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gba_interior.png");
const GB_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gb_interior.png");
const GBC_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gbc_interior.png");
const GB_BOARD_PNG: &[u8] = include_bytes!("../../../assets/gb_board.png");
const GB_BOARD_EMPTY_PNG: &[u8] = include_bytes!("../../../assets/gb_board_empty.png");
/// slotPlus 3.3: the empty board, three sockets along its foot (`assets/src/gb_board_three.py`).
const GB_BOARD_THREE_PNG: &[u8] = include_bytes!("../../../assets/gb_board_three.png");
const GB_CHIP_PNG: &[u8] = include_bytes!("../../../assets/gb_chip.png");
const BOARD_PNG: &[u8] = include_bytes!("../../../assets/board.png");
const UPDATE_CART_PNG: &[u8] = include_bytes!("../../../assets/update_cart.png");
const BASEOS_CART_PNG: &[u8] = include_bytes!("../../../assets/baseos_cart.png");
const BASEDOS_CART_PNG: &[u8] = include_bytes!("../../../assets/basedos_cart.png");
const SOCKET_PNG: &[u8] = include_bytes!("../../../assets/socket.png");
const CHIP_PNG: &[u8] = include_bytes!("../../../assets/chip.png");
const SLOT_BACK_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_dark.png");
const SLOT_BACK_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_light.png");
const SLOT_FRONT_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_dark.png");
const SLOT_FRONT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_front_light.png");
const SLOT_PLUGGED_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_plugged_dark.png");
const SLOT_PLUGGED_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_plugged_light.png");
const SLOT_WS_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_ws_back.png");
const SLOT_WS_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_ws_front.png");
const SLOT_WS_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_ws_plugged.png");
const SLOT_FDS_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_fds_back.png");
const SLOT_FDS_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_fds_front.png");
const SLOT_FDS_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_fds_plugged.png");
const SLOT_NES_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_nes_back.png");
const SLOT_NES_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_nes_front.png");
const SLOT_NES_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_nes_plugged.png");
const SLOT_SNES_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_snes_back.png");
const SLOT_SNES_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_snes_front.png");
const SLOT_SNES_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_snes_plugged.png");
const SLOT_MD_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_md_back.png");
const SLOT_MD_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_md_front.png");
const SLOT_MD_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_md_plugged.png");
const SLOT_SMS_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_sms_back.png");
const SLOT_SMS_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_sms_front.png");
const SLOT_SMS_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_sms_plugged.png");
const SLOT_N64_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_n64_back.png");
const SLOT_N64_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_n64_front.png");
const SLOT_N64_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_n64_plugged.png");
const SLOT_GG_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_gg_back.png");
const SLOT_GG_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_gg_front.png");
const SLOT_GG_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_gg_plugged.png");
const SLOT_NGP_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_ngp_back.png");
const SLOT_NGP_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_ngp_front.png");
const SLOT_NGP_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_ngp_plugged.png");
const SLOT_TG16_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_tg16_back.png");
const SLOT_TG16_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_tg16_front.png");
const SLOT_TG16_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_tg16_plugged.png");
const SLOT_NDS_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_nds_back.png");
const SLOT_NDS_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_nds_front.png");
const SLOT_NDS_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_nds_plugged.png");
const SLOT_LYNX_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_lynx_back.png");
const SLOT_LYNX_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_lynx_front.png");
const SLOT_LYNX_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_lynx_plugged.png");
const SLOT_PM_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_pm_back.png");
const SLOT_PM_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_pm_front.png");
const SLOT_PM_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_pm_plugged.png");
const SLOT_PD_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_pd_back.png");
const SLOT_PD_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_pd_front.png");
const SLOT_PD_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_pd_plugged.png");
const SLOT_P8_BACK_PNG: &[u8] = include_bytes!("../../../assets/slot_p8_back.png");
const SLOT_P8_FRONT_PNG: &[u8] = include_bytes!("../../../assets/slot_p8_front.png");
const SLOT_P8_PLUGGED_PNG: &[u8] = include_bytes!("../../../assets/slot_p8_plugged.png");
const PORT_DARK_PNG: &[u8] = include_bytes!("../../../assets/link_port_dark.png");
const PORT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/link_port_light.png");
const PLUG_HOST_PNG: &[u8] = include_bytes!("../../../assets/link_plug_host.png");
const PLUG_JOIN_PNG: &[u8] = include_bytes!("../../../assets/link_plug_join.png");
const ADAPTER_PNG: &[u8] = include_bytes!("../../../assets/link_adapter.png");
const STICKER_PNG: &[u8] = include_bytes!("../../../assets/sticker.png");
// The slotPlus moulds, drawn by `assets/src/carts.py` in the style of the hand drawn ones.
const WS_CART_PNG: &[u8] = include_bytes!("../../../assets/ws_cart.png");
const WS_SHELL_PNG: &[u8] = include_bytes!("../../../assets/ws_neutral.png");
const WS_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/ws_neutral.png");
const WS_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/ws_interior.png");
const WS_BOARD_PNG: &[u8] = include_bytes!("../../../assets/ws_board.png");
const LYNX_CART_PNG: &[u8] = include_bytes!("../../../assets/lynx_cart.png");
const LYNX_SHELL_PNG: &[u8] = include_bytes!("../../../assets/lynx_neutral.png");
const LYNX_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/lynx_clear.png");
const LYNX_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/lynx_interior.png");
const LYNX_BOARD_PNG: &[u8] = include_bytes!("../../../assets/lynx_board.png");
const DISK_CART_PNG: &[u8] = include_bytes!("../../../assets/disk_cart.png");
const SNES_CART_PNG: &[u8] = include_bytes!("../../../assets/snes_cart.png");
const SNES_SHELL_PNG: &[u8] = include_bytes!("../../../assets/snes_neutral.png");
const SNES_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/snes_neutral.png");
const SNES_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/snes_interior.png");
const SNES_BOARD_PNG: &[u8] = include_bytes!("../../../assets/snes_board.png");
const SFC_CART_PNG: &[u8] = include_bytes!("../../../assets/sfc_cart.png");
const SFC_SHELL_PNG: &[u8] = include_bytes!("../../../assets/sfc_neutral.png");
const SFC_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/sfc_neutral.png");
const SFC_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/sfc_interior.png");
const SFC_BOARD_PNG: &[u8] = include_bytes!("../../../assets/sfc_board.png");
const N64_CART_PNG: &[u8] = include_bytes!("../../../assets/n64_cart.png");
const N64_SHELL_PNG: &[u8] = include_bytes!("../../../assets/n64_neutral.png");
const N64_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/n64_clear.png");
const N64_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/n64_interior.png");
const N64_BOARD_PNG: &[u8] = include_bytes!("../../../assets/n64_board.png");
const SMS_CART_PNG: &[u8] = include_bytes!("../../../assets/sms_cart.png");
const SMS_JP_CART_PNG: &[u8] = include_bytes!("../../../assets/sms_jp_cart.png");
const SMS_SHELL_PNG: &[u8] = include_bytes!("../../../assets/sms_neutral.png");
const SMS_JP_SHELL_PNG: &[u8] = include_bytes!("../../../assets/sms_jp_neutral.png");
const SMS_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/sms_neutral.png");
const SMS_JP_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/sms_jp_neutral.png");
const SMS_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/sms_interior.png");
const SMS_JP_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/sms_jp_interior.png");
const SMS_BOARD_PNG: &[u8] = include_bytes!("../../../assets/sms_board.png");
const SMS_JP_BOARD_PNG: &[u8] = include_bytes!("../../../assets/sms_board.png");
const MD_CART_PNG: &[u8] = include_bytes!("../../../assets/md_cart.png");
const MD_SHELL_PNG: &[u8] = include_bytes!("../../../assets/md_neutral.png");
const MD_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/md_neutral.png");
const MD_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/md_interior.png");
const MD_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const MDJ_CART_PNG: &[u8] = include_bytes!("../../../assets/mdj_cart.png");
/// The yellow tab on the side of EA's cart, in its own colour.
const MD_EA_DECAL_PNG: &[u8] = include_bytes!("../../../assets/md_ea_decal.png");
const MD_EA_CART_PNG: &[u8] = include_bytes!("../../../assets/md_ea_cart.png");
const MD_ACCOLADE_CART_PNG: &[u8] = include_bytes!("../../../assets/md_accolade_cart.png");
const MD_CODEMASTERS_CART_PNG: &[u8] = include_bytes!("../../../assets/md_codemasters_cart.png");
const MD_VR_CART_PNG: &[u8] = include_bytes!("../../../assets/md_vr_cart.png");
const MD_SK_CART_PNG: &[u8] = include_bytes!("../../../assets/md_sk_cart.png");
const MDJ_SHELL_PNG: &[u8] = include_bytes!("../../../assets/mdj_neutral.png");
const MD_EA_SHELL_PNG: &[u8] = include_bytes!("../../../assets/md_ea_neutral.png");
const MD_ACCOLADE_SHELL_PNG: &[u8] = include_bytes!("../../../assets/md_accolade_neutral.png");
const MD_CODEMASTERS_SHELL_PNG: &[u8] =
    include_bytes!("../../../assets/md_codemasters_neutral.png");
const MD_VR_SHELL_PNG: &[u8] = include_bytes!("../../../assets/md_vr_neutral.png");
const MD_SK_SHELL_PNG: &[u8] = include_bytes!("../../../assets/md_sk_neutral.png");
const MDJ_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/mdj_neutral.png");
const MD_EA_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/md_ea_neutral.png");
const MD_ACCOLADE_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/md_accolade_neutral.png");
const MD_CODEMASTERS_CLEAR_PNG: &[u8] =
    include_bytes!("../../../assets/md_codemasters_neutral.png");
const MD_VR_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/md_vr_neutral.png");
const MD_SK_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/md_sk_neutral.png");
const MDJ_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/mdj_interior.png");
const MD_EA_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/md_ea_interior.png");
const MD_ACCOLADE_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/md_accolade_interior.png");
const MD_CODEMASTERS_INTERIOR_PNG: &[u8] =
    include_bytes!("../../../assets/md_codemasters_interior.png");
const MD_VR_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/md_vr_interior.png");
const MD_SK_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/md_sk_interior.png");
const MDJ_BOARD_PNG: &[u8] = include_bytes!("../../../assets/mdj_board.png");
const MD_EA_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const MD_ACCOLADE_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const MD_CODEMASTERS_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const MD_VR_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const MD_SK_BOARD_PNG: &[u8] = include_bytes!("../../../assets/md_board.png");
const X32_CART_PNG: &[u8] = include_bytes!("../../../assets/x32_cart.png");
const X32_SHELL_PNG: &[u8] = include_bytes!("../../../assets/x32_neutral.png");
const X32_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/x32_clear.png");
const X32_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/x32_interior.png");
const X32_BOARD_PNG: &[u8] = include_bytes!("../../../assets/x32_board.png");
const PACK_CART_PNG: &[u8] = include_bytes!("../../../assets/pack_cart.png");
const PACK_SHELL_PNG: &[u8] = include_bytes!("../../../assets/pack_neutral.png");
const PACK_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/pack_clear.png");
const PACK_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/pack_interior.png");
const PACK_BOARD_PNG: &[u8] = include_bytes!("../../../assets/pack_board.png");
const DISK_SHELL_PNG: &[u8] = include_bytes!("../../../assets/disk_neutral.png");
const DISK_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/disk_clear.png");
const DISK_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/disk_interior.png");
const DISK_BOARD_PNG: &[u8] = include_bytes!("../../../assets/disk_board.png");
const DISK_DECAL_PNG: &[u8] = include_bytes!("../../../assets/disk_decal.png");
const FC_CART_PNG: &[u8] = include_bytes!("../../../assets/fc_cart.png");
const FC_NAMCO_CART_PNG: &[u8] = include_bytes!("../../../assets/fc_namco_cart.png");
const FC_KONAMI_CART_PNG: &[u8] = include_bytes!("../../../assets/fc_konami_cart.png");
const FC_SHELL_PNG: &[u8] = include_bytes!("../../../assets/fc_neutral.png");
const FC_NAMCO_SHELL_PNG: &[u8] = include_bytes!("../../../assets/fc_namco_neutral.png");
const FC_KONAMI_SHELL_PNG: &[u8] = include_bytes!("../../../assets/fc_konami_neutral.png");
const FC_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/fc_neutral.png");
const FC_NAMCO_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/fc_namco_neutral.png");
const FC_KONAMI_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/fc_konami_neutral.png");
const FC_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/fc_interior.png");
const FC_NAMCO_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/fc_namco_interior.png");
const FC_KONAMI_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/fc_konami_interior.png");
const FC_BOARD_PNG: &[u8] = include_bytes!("../../../assets/fc_board.png");
const FC_NAMCO_BOARD_PNG: &[u8] = include_bytes!("../../../assets/fc_board.png");
const FC_KONAMI_BOARD_PNG: &[u8] = include_bytes!("../../../assets/fc_board.png");
const FC_BANDAI_CART_PNG: &[u8] = include_bytes!("../../../assets/fc_bandai_cart.png");
const FC_BANDAI_SHELL_PNG: &[u8] = include_bytes!("../../../assets/fc_bandai_neutral.png");
const FC_BANDAI_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/fc_bandai_interior.png");
const CAMERICA_CART_PNG: &[u8] = include_bytes!("../../../assets/camerica_cart.png");
const CAMERICA_SHELL_PNG: &[u8] = include_bytes!("../../../assets/camerica_neutral.png");
const CAMERICA_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/camerica_interior.png");
const FC_TALL_CART_PNG: &[u8] = include_bytes!("../../../assets/fc_tall_cart.png");
const FC_TALL_SHELL_PNG: &[u8] = include_bytes!("../../../assets/fc_tall_neutral.png");
const FC_TALL_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/fc_tall_interior.png");
const TENGEN_CART_PNG: &[u8] = include_bytes!("../../../assets/tengen_cart.png");
const TENGEN_SHELL_PNG: &[u8] = include_bytes!("../../../assets/tengen_neutral.png");
const TENGEN_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/tengen_neutral.png");
const TENGEN_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/tengen_interior.png");
const TENGEN_BOARD_PNG: &[u8] = include_bytes!("../../../assets/tengen_board.png");
const NES_CART_PNG: &[u8] = include_bytes!("../../../assets/nes_cart.png");
const NES_SHELL_PNG: &[u8] = include_bytes!("../../../assets/nes_neutral.png");
const NES_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/nes_neutral.png");
const NES_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/nes_interior.png");
const NES_BOARD_PNG: &[u8] = include_bytes!("../../../assets/nes_board.png");
const GG_CART_PNG: &[u8] = include_bytes!("../../../assets/gg_cart.png");
const GG_CODEMASTERS_CART_PNG: &[u8] = include_bytes!("../../../assets/gg_codemasters_cart.png");
const GG_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gg_neutral.png");
const GG_CODEMASTERS_SHELL_PNG: &[u8] =
    include_bytes!("../../../assets/gg_codemasters_neutral.png");
const GG_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gg_neutral.png");
const GG_CODEMASTERS_CLEAR_PNG: &[u8] =
    include_bytes!("../../../assets/gg_codemasters_neutral.png");
const GG_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gg_interior.png");
const GG_CODEMASTERS_INTERIOR_PNG: &[u8] =
    include_bytes!("../../../assets/gg_codemasters_interior.png");
const GG_BOARD_PNG: &[u8] = include_bytes!("../../../assets/gg_board.png");
const GG_CODEMASTERS_BOARD_PNG: &[u8] = include_bytes!("../../../assets/gg_board.png");
const NGP_CART_PNG: &[u8] = include_bytes!("../../../assets/ngp_cart.png");
const NGP_SHELL_PNG: &[u8] = include_bytes!("../../../assets/ngp_neutral.png");
const NGP_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/ngp_neutral.png");
const NGP_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/ngp_interior.png");
const NGP_BOARD_PNG: &[u8] = include_bytes!("../../../assets/ngp_board.png");
const TG16_CART_PNG: &[u8] = include_bytes!("../../../assets/tg16_cart.png");
const TG16_SHELL_PNG: &[u8] = include_bytes!("../../../assets/tg16_neutral.png");
const TG16_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/tg16_clear.png");
const TG16_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/tg16_interior.png");
const TG16_BOARD_PNG: &[u8] = include_bytes!("../../../assets/tg16_board.png");
const TG16_DECAL_PNG: &[u8] = include_bytes!("../../../assets/tg16_decal.png");
const SMSCARD_CART_PNG: &[u8] = include_bytes!("../../../assets/smscard_cart.png");
const SMSCARD_SHELL_PNG: &[u8] = include_bytes!("../../../assets/smscard_neutral.png");
const SMSCARD_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/smscard_clear.png");
const SMSCARD_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/smscard_interior.png");
const SMSCARD_BOARD_PNG: &[u8] = include_bytes!("../../../assets/smscard_board.png");
const SMSCARD_DECAL_PNG: &[u8] = include_bytes!("../../../assets/smscard_decal.png");
const NDS_CART_PNG: &[u8] = include_bytes!("../../../assets/nds_cart.png");
const NDS_SHELL_PNG: &[u8] = include_bytes!("../../../assets/nds_neutral.png");
const NDS_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/nds_clear.png");
const NDS_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/nds_interior.png");
const NDS_BOARD_PNG: &[u8] = include_bytes!("../../../assets/nds_board.png");
const PM_CART_PNG: &[u8] = include_bytes!("../../../assets/pm_cart.png");
const PM_SHELL_PNG: &[u8] = include_bytes!("../../../assets/pm_neutral.png");
const PM_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/pm_clear.png");
const PM_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/pm_interior.png");
const PM_BOARD_PNG: &[u8] = include_bytes!("../../../assets/pm_board.png");
const PM_DECAL_PNG: &[u8] = include_bytes!("../../../assets/pm_decal.png");
const PICO8_CART_PNG: &[u8] = include_bytes!("../../../assets/pico8_cart.png");
const PICO8_SHELL_PNG: &[u8] = include_bytes!("../../../assets/pico8_neutral.png");
const PICO8_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/pico8_clear.png");
const PICO8_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/pico8_interior.png");
const PICO8_BOARD_PNG: &[u8] = include_bytes!("../../../assets/pico8_board.png");
const WS_DECAL_PNG: &[u8] = include_bytes!("../../../assets/ws_decal.png");
const LYNX_DECAL_PNG: &[u8] = include_bytes!("../../../assets/lynx_decal.png");
/// slotPlus: what is printed on the back of a HuCard (assets/src/hucard_back.py).
const TG16_BACK_PNG: &[u8] = include_bytes!("../../../assets/tg16_back.png");

/// slotPlus: the label on a disk card's B side (assets/src/disk_side_b.py).
const DISK_SIDE_B_PNG: &[u8] = include_bytes!("../../../assets/disk_side_b.png");

/// slotPlus (GKD): the memory pack's own label, written on by slot (assets/src/
/// satellaview_labels.py).
const PACK_LABEL_PNG: &[u8] = include_bytes!("../../../assets/pack_label.png");

pub fn pack_label() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PACK_LABEL_PNG, crate::cart::PACK_LABEL_W, crate::cart::PACK_LABEL_H, &P)
}

/// slotPlus (GKD): the Satellaview adapter cart, whole: shell, colour and label
/// (`bsx_adapter.png`, assets/src/carts.py bsx). Only ever drawn docking a memory pack.
const BSX_ADAPTER_PNG: &[u8] = include_bytes!("../../../assets/bsx_adapter.png");
pub const BSX_W: u32 = 304;
pub const BSX_H: u32 = 294;

pub fn bsx_adapter() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BSX_ADAPTER_PNG, BSX_W, BSX_H, &P)
}

/// slotPlus (GKD): the 32X, the unit a 32X cart goes into, whole and in its own colour
/// (`x32_adapter.png`, assets/src/carts.py x32_adapter). Only ever drawn docking a 32X cart.
const X32_ADAPTER_PNG: &[u8] = include_bytes!("../../../assets/x32_adapter.png");
pub const X32A_W: u32 = 420;
pub const X32A_H: u32 = 210;
/// Where the 32X's head ends and its stem begins, down its picture (`X32A_HEAD` in carts.py).
pub const X32A_HEAD_FOOT: u32 = 142;

pub fn x32_adapter() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(X32_ADAPTER_PNG, X32A_W, X32A_H, &P)
}

/// slotPlus: a disk card's B-side label, at the card's label size.
pub fn disk_side_b() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(DISK_SIDE_B_PNG, crate::cart::DISK_LABEL_W, crate::cart::DISK_LABEL_H, &P)
}

/// slotPlus: the print on the back of a HuCard, on transparency, at the card's size.
pub fn hucard_back_print() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    let (w, h) = Mould::Tg16.size();
    load(TG16_BACK_PNG, w, h, &P)
}

/// What a slotPlus mould draws over its shell untinted: the gold contacts, and on a
/// WonderSwan the bare board below the shoulder. A Game Gear or NeoGeo Pocket shows nothing; a
/// TurboChip shows its contact strip.
pub fn extra_decal(mould: Mould) -> Option<&'static [u8]> {
    let (bytes, slot) = decal_source(mould)?;
    let (w, h) = mould.size();
    Some(load(bytes, w, h, slot))
}

/// A mould's decal at `k` times its box, from its own art where that is drawn larger.
pub fn extra_decal_at(mould: Mould, k: u32) -> Option<std::sync::Arc<Vec<u8>>> {
    static KEPT: std::sync::Mutex<Vec<Kept>> = std::sync::Mutex::new(Vec::new());
    let (bytes, _) = decal_source(mould)?;
    let (w, h) = mould.size();
    Some(kept(&KEPT, (mould.index(), false, k), || {
        picture_at(bytes, w * k, h * k)
    }))
}

/// A stored picture decoded and resized to `w` by `h`.
fn picture_at(bytes: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (rgba, sw, sh) = decode_png_bytes(bytes).expect("a template png decodes");
    match (sw, sh) == (w, h) {
        true => rgba,
        false => scale(&rgba, sw, sh, w, h),
    }
}

/// The adapter cart and the 32X unit at the face's scale, with their size in pixels: they are
/// drawn beside a cart's face, so want its detail.
pub fn bsx_adapter_scaled() -> (Vec<u8>, u32, u32) {
    let k = face_scale();
    (
        picture_at(BSX_ADAPTER_PNG, BSX_W * k, BSX_H * k),
        BSX_W * k,
        BSX_H * k,
    )
}

pub fn x32_adapter_scaled() -> (Vec<u8>, u32, u32) {
    let k = face_scale();
    (
        picture_at(X32_ADAPTER_PNG, X32A_W * k, X32A_H * k),
        X32A_W * k,
        X32A_H * k,
    )
}

fn decal_source(mould: Mould) -> Option<(&'static [u8], &'static OnceLock<Vec<u8>>)> {
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, slot) = match mould {
        Mould::Ws => (WS_DECAL_PNG, &WS),
        Mould::Lynx => (LYNX_DECAL_PNG, &LYNX),
        Mould::Tg16 => (TG16_DECAL_PNG, &TG16),
        Mould::SmsCard => (SMSCARD_DECAL_PNG, &SMSCARD),
        Mould::MdEa => (MD_EA_DECAL_PNG, &MD_EA),
        Mould::Pm => (PM_DECAL_PNG, &PM),
        Mould::Disk => (DISK_DECAL_PNG, &DISK),
        _ => return None,
    };
    Some((bytes, slot))
}

/// A slotPlus mould's silhouette (its alpha is the cart's outline).
pub fn extra_cart(mould: Mould) -> &'static [u8] {
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static GG: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static NES: OnceLock<Vec<u8>> = OnceLock::new();
    static FC: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_NAMCO: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_KONAMI: OnceLock<Vec<u8>> = OnceLock::new();
    static TENGEN: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_BANDAI: OnceLock<Vec<u8>> = OnceLock::new();
    static CAMERICA: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_TALL: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK: OnceLock<Vec<u8>> = OnceLock::new();
    static SNES: OnceLock<Vec<u8>> = OnceLock::new();
    static SFC: OnceLock<Vec<u8>> = OnceLock::new();
    static N64: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_JP: OnceLock<Vec<u8>> = OnceLock::new();
    static MD: OnceLock<Vec<u8>> = OnceLock::new();
    static MDJ: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_ACCOLADE: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_VR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_SK: OnceLock<Vec<u8>> = OnceLock::new();
    static X32: OnceLock<Vec<u8>> = OnceLock::new();
    static PACK: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, slot) = match mould {
        Mould::Ws => (WS_CART_PNG, &WS),
        Mould::Lynx => (LYNX_CART_PNG, &LYNX),
        Mould::Gg => (GG_CART_PNG, &GG),
        Mould::GgCodemasters => (GG_CODEMASTERS_CART_PNG, &GG_CODEMASTERS),
        Mould::Nes => (NES_CART_PNG, &NES),
        Mould::Fc => (FC_CART_PNG, &FC),
        Mould::FcNamco => (FC_NAMCO_CART_PNG, &FC_NAMCO),
        Mould::FcKonami => (FC_KONAMI_CART_PNG, &FC_KONAMI),
        Mould::Tengen => (TENGEN_CART_PNG, &TENGEN),
        Mould::FcBandai => (FC_BANDAI_CART_PNG, &FC_BANDAI),
        Mould::Camerica => (CAMERICA_CART_PNG, &CAMERICA),
        Mould::FcTall => (FC_TALL_CART_PNG, &FC_TALL),
        Mould::Disk => (DISK_CART_PNG, &DISK),
        Mould::Snes => (SNES_CART_PNG, &SNES),
        Mould::Sfc => (SFC_CART_PNG, &SFC),
        Mould::N64 => (N64_CART_PNG, &N64),
        Mould::Sms => (SMS_CART_PNG, &SMS),
        Mould::SmsJp => (SMS_JP_CART_PNG, &SMS_JP),
        Mould::Md => (MD_CART_PNG, &MD),
        Mould::Mdj => (MDJ_CART_PNG, &MDJ),
        Mould::MdEa => (MD_EA_CART_PNG, &MD_EA),
        Mould::MdAccolade => (MD_ACCOLADE_CART_PNG, &MD_ACCOLADE),
        Mould::MdCodemasters => (MD_CODEMASTERS_CART_PNG, &MD_CODEMASTERS),
        Mould::MdVr => (MD_VR_CART_PNG, &MD_VR),
        Mould::MdSk => (MD_SK_CART_PNG, &MD_SK),
        Mould::X32 => (X32_CART_PNG, &X32),
        Mould::Pack => (PACK_CART_PNG, &PACK),
        Mould::Ngp => (NGP_CART_PNG, &NGP),
        Mould::Tg16 => (TG16_CART_PNG, &TG16),
        Mould::SmsCard => (SMSCARD_CART_PNG, &SMSCARD),
        Mould::Nds => (NDS_CART_PNG, &NDS),
        Mould::Pm => (PM_CART_PNG, &PM),
        Mould::Pico8 => (PICO8_CART_PNG, &PICO8),
        other => panic!("{other:?} is not a slotPlus mould"),
    };
    let (w, h) = mould.size();
    load(bytes, w, h, slot)
}

/// The back plastic of a slotPlus mould, coloured by the game like the other interiors.
pub fn extra_interior(mould: Mould) -> &'static [u8] {
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static GG: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static NES: OnceLock<Vec<u8>> = OnceLock::new();
    static FC: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_NAMCO: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_KONAMI: OnceLock<Vec<u8>> = OnceLock::new();
    static TENGEN: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_BANDAI: OnceLock<Vec<u8>> = OnceLock::new();
    static CAMERICA: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_TALL: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK: OnceLock<Vec<u8>> = OnceLock::new();
    static SNES: OnceLock<Vec<u8>> = OnceLock::new();
    static SFC: OnceLock<Vec<u8>> = OnceLock::new();
    static N64: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_JP: OnceLock<Vec<u8>> = OnceLock::new();
    static MD: OnceLock<Vec<u8>> = OnceLock::new();
    static MDJ: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_ACCOLADE: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_VR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_SK: OnceLock<Vec<u8>> = OnceLock::new();
    static X32: OnceLock<Vec<u8>> = OnceLock::new();
    static PACK: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, slot) = match mould {
        Mould::Ws => (WS_INTERIOR_PNG, &WS),
        Mould::Lynx => (LYNX_INTERIOR_PNG, &LYNX),
        Mould::Gg => (GG_INTERIOR_PNG, &GG),
        Mould::GgCodemasters => (GG_CODEMASTERS_INTERIOR_PNG, &GG_CODEMASTERS),
        Mould::Nes => (NES_INTERIOR_PNG, &NES),
        Mould::Fc => (FC_INTERIOR_PNG, &FC),
        Mould::FcNamco => (FC_NAMCO_INTERIOR_PNG, &FC_NAMCO),
        Mould::FcKonami => (FC_KONAMI_INTERIOR_PNG, &FC_KONAMI),
        Mould::Tengen => (TENGEN_INTERIOR_PNG, &TENGEN),
        Mould::FcBandai => (FC_BANDAI_INTERIOR_PNG, &FC_BANDAI),
        Mould::Camerica => (CAMERICA_INTERIOR_PNG, &CAMERICA),
        Mould::FcTall => (FC_TALL_INTERIOR_PNG, &FC_TALL),
        Mould::Disk => (DISK_INTERIOR_PNG, &DISK),
        Mould::Snes => (SNES_INTERIOR_PNG, &SNES),
        Mould::Sfc => (SFC_INTERIOR_PNG, &SFC),
        Mould::N64 => (N64_INTERIOR_PNG, &N64),
        Mould::Sms => (SMS_INTERIOR_PNG, &SMS),
        Mould::SmsJp => (SMS_JP_INTERIOR_PNG, &SMS_JP),
        Mould::Md => (MD_INTERIOR_PNG, &MD),
        Mould::Mdj => (MDJ_INTERIOR_PNG, &MDJ),
        Mould::MdEa => (MD_EA_INTERIOR_PNG, &MD_EA),
        Mould::MdAccolade => (MD_ACCOLADE_INTERIOR_PNG, &MD_ACCOLADE),
        Mould::MdCodemasters => (MD_CODEMASTERS_INTERIOR_PNG, &MD_CODEMASTERS),
        Mould::MdVr => (MD_VR_INTERIOR_PNG, &MD_VR),
        Mould::MdSk => (MD_SK_INTERIOR_PNG, &MD_SK),
        Mould::X32 => (X32_INTERIOR_PNG, &X32),
        Mould::Pack => (PACK_INTERIOR_PNG, &PACK),
        Mould::Ngp => (NGP_INTERIOR_PNG, &NGP),
        Mould::Tg16 => (TG16_INTERIOR_PNG, &TG16),
        Mould::SmsCard => (SMSCARD_INTERIOR_PNG, &SMSCARD),
        Mould::Nds => (NDS_INTERIOR_PNG, &NDS),
        Mould::Pm => (PM_INTERIOR_PNG, &PM),
        Mould::Pico8 => (PICO8_INTERIOR_PNG, &PICO8),
        other => panic!("{other:?} is not a slotPlus mould"),
    };
    let (w, h) = mould.size();
    load(bytes, w, h, slot)
}

/// The board a clear slotPlus cart's plastic is drawn over.
pub fn extra_board(mould: Mould) -> &'static [u8] {
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static GG: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static NES: OnceLock<Vec<u8>> = OnceLock::new();
    static FC: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_NAMCO: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_KONAMI: OnceLock<Vec<u8>> = OnceLock::new();
    static TENGEN: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_BANDAI: OnceLock<Vec<u8>> = OnceLock::new();
    static CAMERICA: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_TALL: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK: OnceLock<Vec<u8>> = OnceLock::new();
    static SNES: OnceLock<Vec<u8>> = OnceLock::new();
    static SFC: OnceLock<Vec<u8>> = OnceLock::new();
    static N64: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_JP: OnceLock<Vec<u8>> = OnceLock::new();
    static MD: OnceLock<Vec<u8>> = OnceLock::new();
    static MDJ: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_ACCOLADE: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_VR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_SK: OnceLock<Vec<u8>> = OnceLock::new();
    static X32: OnceLock<Vec<u8>> = OnceLock::new();
    static PACK: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, slot) = match mould {
        Mould::Ws => (WS_BOARD_PNG, &WS),
        Mould::Lynx => (LYNX_BOARD_PNG, &LYNX),
        Mould::Gg => (GG_BOARD_PNG, &GG),
        Mould::GgCodemasters => (GG_CODEMASTERS_BOARD_PNG, &GG_CODEMASTERS),
        Mould::Nes => (NES_BOARD_PNG, &NES),
        Mould::Fc => (FC_BOARD_PNG, &FC),
        Mould::FcNamco => (FC_NAMCO_BOARD_PNG, &FC_NAMCO),
        Mould::FcKonami => (FC_KONAMI_BOARD_PNG, &FC_KONAMI),
        Mould::Tengen => (TENGEN_BOARD_PNG, &TENGEN),
        Mould::FcBandai => (FC_BOARD_PNG, &FC_BANDAI),
        Mould::Camerica => (TENGEN_BOARD_PNG, &CAMERICA),
        Mould::FcTall => (FC_BOARD_PNG, &FC_TALL),
        Mould::Disk => (DISK_BOARD_PNG, &DISK),
        Mould::Snes => (SNES_BOARD_PNG, &SNES),
        Mould::Sfc => (SFC_BOARD_PNG, &SFC),
        Mould::N64 => (N64_BOARD_PNG, &N64),
        Mould::Sms => (SMS_BOARD_PNG, &SMS),
        Mould::SmsJp => (SMS_JP_BOARD_PNG, &SMS_JP),
        Mould::Md => (MD_BOARD_PNG, &MD),
        Mould::Mdj => (MDJ_BOARD_PNG, &MDJ),
        Mould::MdEa => (MD_EA_BOARD_PNG, &MD_EA),
        Mould::MdAccolade => (MD_ACCOLADE_BOARD_PNG, &MD_ACCOLADE),
        Mould::MdCodemasters => (MD_CODEMASTERS_BOARD_PNG, &MD_CODEMASTERS),
        Mould::MdVr => (MD_VR_BOARD_PNG, &MD_VR),
        Mould::MdSk => (MD_SK_BOARD_PNG, &MD_SK),
        Mould::X32 => (X32_BOARD_PNG, &X32),
        Mould::Pack => (PACK_BOARD_PNG, &PACK),
        Mould::Ngp => (NGP_BOARD_PNG, &NGP),
        Mould::Tg16 => (TG16_BOARD_PNG, &TG16),
        Mould::SmsCard => (SMSCARD_BOARD_PNG, &SMSCARD),
        Mould::Nds => (NDS_BOARD_PNG, &NDS),
        Mould::Pm => (PM_BOARD_PNG, &PM),
        Mould::Pico8 => (PICO8_BOARD_PNG, &PICO8),
        other => panic!("{other:?} is not a slotPlus mould"),
    };
    let (w, h) = mould.size();
    load(bytes, w, h, slot)
}

fn load(bytes: &'static [u8], w: u32, h: u32, slot: &'static OnceLock<Vec<u8>>) -> &'static [u8] {
    slot.get_or_init(|| {
        let (mut rgba, sw, sh) = decode_png_bytes(bytes).expect("a template png decodes");
        if sh == h && sw > w {
            rgba = crop_centre(&rgba, sw, sh, w);
        } else if (sw, sh) != (w, h) {
            rgba = scale(&rgba, sw, sh, w, h);
        }
        // Transparent pixels are often stored as white. The cart is sampled with a linear
        // filter, which would pull that white in along every edge.
        bleed(&mut rgba, w, h);
        rgba
    })
}

/// Copy an opaque neighbour's colour into each transparent pixel, leaving its alpha at 0.
fn bleed(rgba: &mut [u8], w: u32, h: u32) {
    let src = rgba.to_vec();
    let (w, h) = (w as i32, h as i32);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if src[i + 3] != 0 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let n = ((ny * w + nx) * 4) as usize;
                if src[n + 3] == 0 {
                    continue;
                }
                rgba[i..i + 3].copy_from_slice(&src[n..n + 3]);
                break;
            }
        }
    }
}

fn crop_centre(src: &[u8], sw: u32, sh: u32, w: u32) -> Vec<u8> {
    let left = ((sw - w) / 2) as usize;
    let mut out = Vec::with_capacity((w * sh * 4) as usize);
    for row in src.chunks_exact(sw as usize * 4) {
        out.extend_from_slice(&row[left * 4..(left + w as usize) * 4]);
    }
    out
}

/// Resize an RGBA picture: an average of the pixels each new one covers when it gets smaller
/// (art drawn at three times a cart's size, shown at its size), a blend of the four nearest
/// when it gets larger. Colour is weighted by alpha, so transparent pixels' stray colour never
/// bleeds in.
pub(crate) fn scale(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    if w == 0 || h == 0 || sw == 0 || sh == 0 {
        return out;
    }
    let px = |x: u32, y: u32| {
        let i = ((y.min(sh - 1) * sw + x.min(sw - 1)) * 4) as usize;
        [src[i], src[i + 1], src[i + 2], src[i + 3]]
    };
    if w <= sw && h <= sh {
        for y in 0..h {
            let (y0, y1) = (y * sh / h, ((y + 1) * sh).div_ceil(h).max(y * sh / h + 1));
            for x in 0..w {
                let (x0, x1) = (x * sw / w, ((x + 1) * sw).div_ceil(w).max(x * sw / w + 1));
                let (mut c, mut a, mut n) = ([0u64; 3], 0u64, 0u64);
                for sy in y0..y1.min(sh) {
                    for sx in x0..x1.min(sw) {
                        let p = px(sx, sy);
                        for k in 0..3 {
                            c[k] += u64::from(p[k]) * u64::from(p[3]);
                        }
                        a += u64::from(p[3]);
                        n += 1;
                    }
                }
                let to = ((y * w + x) * 4) as usize;
                if a > 0 {
                    for k in 0..3 {
                        out[to + k] = ((c[k] + a / 2) / a) as u8;
                    }
                }
                out[to + 3] = ((a + n / 2) / n.max(1)) as u8;
            }
        }
        return out;
    }
    for y in 0..h {
        let fy = ((y as f32 + 0.5) * sh as f32 / h as f32 - 0.5).max(0.0);
        let (y0, ty) = (fy as u32, fy.fract());
        for x in 0..w {
            let fx = ((x as f32 + 0.5) * sw as f32 / w as f32 - 0.5).max(0.0);
            let (x0, tx) = (fx as u32, fx.fract());
            let quad = [
                (px(x0, y0), (1.0 - tx) * (1.0 - ty)),
                (px(x0 + 1, y0), tx * (1.0 - ty)),
                (px(x0, y0 + 1), (1.0 - tx) * ty),
                (px(x0 + 1, y0 + 1), tx * ty),
            ];
            let a: f32 = quad.iter().map(|(p, k)| f32::from(p[3]) * k).sum();
            let to = ((y * w + x) * 4) as usize;
            if a > 0.0 {
                for c in 0..3 {
                    let v: f32 = quad
                        .iter()
                        .map(|(p, k)| f32::from(p[c]) * f32::from(p[3]) * k)
                        .sum();
                    out[to + c] = (v / a).round().min(255.0) as u8;
                }
            }
            out[to + 3] = a.round().min(255.0) as u8;
        }
    }
    out
}

/// One channel resized as `scale` does a picture's alpha.
pub(crate) fn scale_mask(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let rgba: Vec<u8> = src.iter().flat_map(|&v| [0, 0, 0, v]).collect();
    scale(&rgba, sw, sh, w, h)
        .chunks_exact(4)
        .map(|p| p[3])
        .collect()
}

/// slotPlus (GKD): how many pixels a cart's face is drawn with for each of its box's: 1 as
/// Slot draws them; 3 where the panel shows the difference (the GKD's 1600x1440, where a
/// shelf cart covers about three panel pixels per box pixel). The fronts from slot. for
/// Android are drawn at 3; the others, and labels, are resized to it.
static FACE_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

pub fn set_face_scale(k: u32) {
    FACE_SCALE.store(k.clamp(1, 4), std::sync::atomic::Ordering::Relaxed);
}

pub fn face_scale() -> u32 {
    FACE_SCALE.load(std::sync::atomic::Ordering::Relaxed)
}

type Kept = (usize, bool, u32, std::sync::Arc<Vec<u8>>);

/// The last few pictures made at a face scale above 1, most recent first: a shelf uses one or
/// two at a time, and each is several megabytes.
fn kept(
    store: &'static std::sync::Mutex<Vec<Kept>>,
    key: (usize, bool, u32),
    make: impl FnOnce() -> Vec<u8>,
) -> std::sync::Arc<Vec<u8>> {
    const KEEP: usize = 8;
    let mut all = store.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = all.iter().position(|k| (k.0, k.1, k.2) == key) {
        let hit = all.remove(at);
        all.insert(0, hit);
        return all[0].3.clone();
    }
    let made = std::sync::Arc::new(make());
    all.insert(0, (key.0, key.1, key.2, made.clone()));
    all.truncate(KEEP);
    made
}

/// A mould's shell at `k` times its size: from its own art where that is drawn larger than
/// the box, else its box-sized art enlarged.
pub fn shell_asset_at(mould: Mould, clear: bool, k: u32) -> std::sync::Arc<Vec<u8>> {
    static KEPT: std::sync::Mutex<Vec<Kept>> = std::sync::Mutex::new(Vec::new());
    kept(&KEPT, (mould.index(), clear, k), || {
        let Some((bytes, w, h, _)) = shell_source(mould, clear) else {
            return shell_asset(mould, clear).to_vec();
        };
        let (rgba, sw, sh) = decode_png_bytes(bytes).expect("a template png decodes");
        let (w, h) = (w * k, h * k);
        let mut rgba = match (sw, sh) == (w, h) {
            true => rgba,
            false => scale(&rgba, sw, sh, w, h),
        };
        bleed(&mut rgba, w, h);
        rgba
    })
}

pub fn gba_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_CART_PNG, GBA_CART_W, GBA_CART_H, &P)
}

pub fn gb_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gbc_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The inside of a GBA cart, from `assets/gba_interior.png`. Same size as the cart and
/// the board, so the carousel can stack the three 1:1. Its colour is set by the game, with the
/// same overlay blend the shells use.
pub fn gba_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_INTERIOR_PNG, BOARD_W, BOARD_H, &P)
}

/// The back of a Game Boy pak, from `assets/gb_interior.png`.
pub fn gb_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The back of a Game Boy Color pak, from `assets/gbc_interior.png`.
pub fn gbc_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The Game Boy PCB, from `assets/gb_board.png`, drawn between the pak's back and front plastic.
pub fn gb_board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gb_board_empty() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_EMPTY_PNG, GB_CART_W, GB_CART_H, &P)
}

/// slotPlus 3.3: a Game Boy or Game Boy Color cart's board, with a socket for each of its
/// three cores (mGBA, armGBA, Gambatte).
pub fn gb_board_three() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_THREE_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gb_chip() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_CHIP_PNG, GB_CHIP_W, GB_CHIP_H, &P)
}

pub fn update_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(UPDATE_CART_PNG, BOARD_W, BOARD_H, &P)
}

pub fn baseos_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BASEOS_CART_PNG, BOARD_W, BOARD_H, &P)
}

/// Drawn by assets/src/basedos_cart.py.
pub fn basedos_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BASEDOS_CART_PNG, BOARD_W, BOARD_H, &P)
}

pub fn board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BOARD_PNG, BOARD_W, BOARD_H, &P)
}

pub fn socket() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SOCKET_PNG, SOCKET_W, SOCKET_H, &P)
}

pub fn chip() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(CHIP_PNG, CHIP_W, CHIP_H, &P)
}

/// A system's own cart slot, for Cart Slot set to Bespoke: the back, front and
/// plugged strips, the size of Slot's and with its mouth in the same place, in
/// the handheld's own colours. A system without one keeps Slot's.
///
/// Each is `assets/slot_<system>_{back,front,plugged}.png`, added here as it is
/// drawn.
/// tools/slot_art draws them.
pub fn bespoke_slot(platform: slot_store::Platform) -> Option<[&'static [u8]; 3]> {
    use slot_store::Platform;
    match platform {
        // The pearl white WonderSwan, the WonderSwan Color's too.
        Platform::Ws => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_WS_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_WS_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_WS_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus (GKD): the front-loading NES, its door up; the power light comes on in
        // the plugged strip.
        Platform::Nes => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_NES_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_NES_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_NES_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus (GKD): the US SNES from above: its slot, POWER, RESET and EJECT, and the
        // power light that comes on in the plugged strip.
        Platform::Snes => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_SNES_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_SNES_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_SNES_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus (GKD): the charcoal N64 from above: the slot in its lighter grey surround
        // on the hump, the vents in front of it, POWER and RESET on the wings, and the power
        // light that comes on in the plugged strip.
        Platform::N64 => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_N64_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_N64_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_N64_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus (GKD): the black Master System from above: its slot in a raised frame, the
        // red panel in front with RESET and PAUSE. It has no power light.
        Platform::Sms => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_SMS_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_SMS_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_SMS_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus (GKD): the first Genesis from above: the slot in its glossy disc and ring,
        // the red strip in front with the power light (lit in the plugged strip), the vent
        // grille, RESET and the power switch. 32X carts go in here too, on the same shelf.
        Platform::Md => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_MD_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_MD_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_MD_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The grey Game Gear.
        Platform::Gg => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_GG_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_GG_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_GG_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The carbon Neo Geo Pocket Color.
        Platform::Ngp => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_NGP_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_NGP_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_NGP_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The TurboExpress, the TurboGrafx-16's handheld.
        Platform::Tg16 => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_TG16_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_TG16_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_TG16_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The grey Lynx II.
        Platform::Lynx => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_LYNX_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_LYNX_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_LYNX_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The silver DS Lite.
        Platform::Nds => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_NDS_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_NDS_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_NDS_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // The blue Pokémon mini.
        Platform::Pm => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_PM_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_PM_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_PM_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus's own for the PokeDaisy shelf, a meadow with daisies, for any of its three
        // systems' carts (and, from 3.4, its DS cards).
        Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_PD_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_PD_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_PD_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        // slotPlus 3.3: slotPlus's own for the PICO-8 shelf, the back of a made-up console
        // for its fantasy carts: dark, a ribbed grip like the carts', a row of pixels.
        Platform::Pico8 => {
            static B: OnceLock<Vec<u8>> = OnceLock::new();
            static F: OnceLock<Vec<u8>> = OnceLock::new();
            static P: OnceLock<Vec<u8>> = OnceLock::new();
            Some([
                load(SLOT_P8_BACK_PNG, SLOT_W, SLOT_H, &B),
                load(SLOT_P8_FRONT_PNG, SLOT_W, SLOT_H, &F),
                load(SLOT_P8_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
            ])
        }
        _ => None,
    }
}

/// slotPlus (GKD): the Famicom Disk System drive that rises over the NES slot for a disk
/// card: the slot's inside, its face, and the whole strip a menu shows with a disk in.
/// tools/slot_art/diskdrive.py draws them.
pub fn disk_drive_slot() -> [&'static [u8]; 3] {
    static B: OnceLock<Vec<u8>> = OnceLock::new();
    static F: OnceLock<Vec<u8>> = OnceLock::new();
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    [
        load(SLOT_FDS_BACK_PNG, SLOT_W, SLOT_H, &B),
        load(SLOT_FDS_FRONT_PNG, SLOT_W, SLOT_H, &F),
        load(SLOT_FDS_PLUGGED_PNG, SLOT_W, SLOT_H, &P),
    ]
}

/// Whether a system's own cart slot is pale plastic, so the battery and clock
/// printed over it take the light theme's ink whatever the theme.
pub fn bespoke_slot_light(platform: slot_store::Platform) -> bool {
    matches!(
        platform,
        slot_store::Platform::Ws
            | slot_store::Platform::Nds
            | slot_store::Platform::Nes
            | slot_store::Platform::Snes
    )
}

#[cfg(feature = "nds")]
const MOUTH_SPAN: (usize, usize) = (232, 488);
#[cfg(feature = "nds")]
const MOUTH_CUTS: [(usize, usize); 2] = [(276, 329), (391, 445)];
#[cfg(feature = "nds")]
pub const DS_MOUTH_W: u32 = 149;

#[cfg(feature = "nds")]
fn narrowed(src: &[u8]) -> Vec<u8> {
    let w = SLOT_W as usize;
    let (left, right) = MOUTH_SPAN;
    let kept: Vec<usize> = (left..right)
        .filter(|x| !MOUTH_CUTS.iter().any(|(a, b)| (*a..*b).contains(x)))
        .collect();
    let start = (left + right - kept.len()) / 2;
    let gap = start - left;
    let mut out = src.to_vec();
    for y in 0..SLOT_H as usize {
        let px = |x: usize| (y * w + x) * 4;
        for x in left..start {
            let from = px(x - gap);
            out[px(x)..px(x) + 4].copy_from_slice(&src[from..from + 4]);
        }
        for (i, &sx) in kept.iter().enumerate() {
            let from = px(sx);
            out[px(start + i)..px(start + i) + 4].copy_from_slice(&src[from..from + 4]);
        }
        for x in start + kept.len()..right {
            let from = px(x + gap);
            out[px(x)..px(x) + 4].copy_from_slice(&src[from..from + 4]);
        }
    }
    out
}

#[cfg(feature = "nds")]
pub fn ds_slot_back() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_back()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_front() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_front()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_back_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_back_light()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_front_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_front_light()))
}

pub fn slot_back() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_BACK_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_back_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_BACK_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_front() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_FRONT_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_front_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_FRONT_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_plugged() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_PLUGGED_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_plugged_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_PLUGGED_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn link_port() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_DARK_PNG, PORT_W, PORT_H, &P)
}

pub fn link_port_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_LIGHT_PNG, PORT_W, PORT_H, &P)
}

pub fn link_plug_host() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_HOST_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_plug_join() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_JOIN_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_adapter() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(ADAPTER_PNG, ADAPTER_W, ADAPTER_H, &P)
}

pub fn sticker() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(STICKER_PNG, STICKER_W, STICKER_H, &P)
}

// Shells are hand drawn. There is no Game Boy clear file yet, so a clear Game Boy pak uses
// the neutral shell at 80%.
const GBA_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gba_neutral.png");
const GB_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gbc_neutral.png");
const GBA_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gba_clear.png");
const GB_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gbc_clear.png");

/// The neutral shell asset for a mould, opaque or the separate clear one. The game's colour is
/// blended onto it by the caller.
#[cfg(feature = "nds")]
pub const DS_CART_W: u32 = 200;
#[cfg(feature = "nds")]
pub const DS_CART_H: u32 = 212;
#[cfg(feature = "nds")]
const DS_CORNER: f32 = 12.0;
#[cfg(feature = "nds")]
const DS_RIDGE_TOP: u32 = 5;
#[cfg(feature = "nds")]
const DS_RIDGE_BOTTOM: u32 = 19;

#[cfg(feature = "nds")]
pub fn ds_cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| {
        let (w, h) = (DS_CART_W as f32, DS_CART_H as f32);
        let mut out = Vec::with_capacity((DS_CART_W * DS_CART_H) as usize);
        for y in 0..DS_CART_H {
            for x in 0..DS_CART_W {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = px.clamp(DS_CORNER, w - DS_CORNER);
                let cy = py.clamp(DS_CORNER, h - DS_CORNER);
                let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
                let cover = (DS_CORNER + 0.5 - d).clamp(0.0, 1.0);
                out.push((cover * 255.0).round() as u8);
            }
        }
        out
    })
}

#[cfg(feature = "nds")]
pub fn ds_cart() -> &'static [u8] {
    static PAINT: OnceLock<Vec<u8>> = OnceLock::new();
    PAINT.get_or_init(|| {
        let mask = ds_cart_mask();
        let mut out = Vec::with_capacity(mask.len() * 4);
        for (i, cover) in mask.iter().enumerate() {
            let (x, y) = (i as u32 % DS_CART_W, i as u32 / DS_CART_W);
            let ridge = (DS_RIDGE_TOP..DS_RIDGE_BOTTOM).contains(&y)
                && (16..DS_CART_W - 16).contains(&x)
                && (y - DS_RIDGE_TOP) % 4 < 2;
            let grey = if ridge { 104 } else { 128 };
            out.extend_from_slice(&[grey, grey, grey, *cover]);
        }
        out
    })
}

pub fn shell_asset(mould: Mould, clear: bool) -> &'static [u8] {
    match shell_source(mould, clear) {
        Some((bytes, w, h, slot)) => load(bytes, w, h, slot),
        #[cfg(feature = "nds")]
        None => ds_cart(),
        #[cfg(not(feature = "nds"))]
        None => unreachable!("every mould has shell art"),
    }
}

type ShellSource = (&'static [u8], u32, u32, &'static OnceLock<Vec<u8>>);

/// A mould's shell art as stored, the box it fills, and where its decoded pixels are kept.
fn shell_source(mould: Mould, clear: bool) -> Option<ShellSource> {
    static GBA: OnceLock<Vec<u8>> = OnceLock::new();
    static GB: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC: OnceLock<Vec<u8>> = OnceLock::new();
    static GBA_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GB_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static WS_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GG: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static NES: OnceLock<Vec<u8>> = OnceLock::new();
    static FC: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_NAMCO: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_KONAMI: OnceLock<Vec<u8>> = OnceLock::new();
    static TENGEN: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_BANDAI: OnceLock<Vec<u8>> = OnceLock::new();
    static CAMERICA: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_TALL: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static NES_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_NAMCO_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_KONAMI_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static TENGEN_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_BANDAI_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static CAMERICA_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static FC_TALL_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static SNES: OnceLock<Vec<u8>> = OnceLock::new();
    static SFC: OnceLock<Vec<u8>> = OnceLock::new();
    static N64: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_JP: OnceLock<Vec<u8>> = OnceLock::new();
    static MD: OnceLock<Vec<u8>> = OnceLock::new();
    static MDJ: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_ACCOLADE: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_VR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_SK: OnceLock<Vec<u8>> = OnceLock::new();
    static X32: OnceLock<Vec<u8>> = OnceLock::new();
    static PACK: OnceLock<Vec<u8>> = OnceLock::new();
    static SNES_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static SFC_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static N64_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static SMS_JP_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MDJ_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_EA_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_ACCOLADE_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_CODEMASTERS_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_VR_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static MD_SK_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static X32_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static PACK_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static DISK_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static PM_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    let source: ShellSource = match (mould, clear) {
        (Mould::Pico8, false) => (PICO8_SHELL_PNG, PICO8_CART_W, PICO8_CART_H, &PICO8),
        (Mould::Pico8, true) => (PICO8_CLEAR_PNG, PICO8_CART_W, PICO8_CART_H, &PICO8_CLEAR),
        (Mould::Pm, false) => (PM_SHELL_PNG, PM_CART_W, PM_CART_H, &PM),
        (Mould::Pm, true) => (PM_CLEAR_PNG, PM_CART_W, PM_CART_H, &PM_CLEAR),
        (Mould::Ws, false) => (WS_SHELL_PNG, WS_CART_W, WS_CART_H, &WS),
        (Mould::Ws, true) => (WS_CLEAR_PNG, WS_CART_W, WS_CART_H, &WS_CLEAR),
        (Mould::Lynx, false) => (LYNX_SHELL_PNG, LYNX_CART_W, LYNX_CART_H, &LYNX),
        (Mould::Lynx, true) => (LYNX_CLEAR_PNG, LYNX_CART_W, LYNX_CART_H, &LYNX_CLEAR),
        (Mould::Gg, false) => (GG_SHELL_PNG, GG_CART_W, GG_CART_H, &GG),
        (Mould::GgCodemasters, false) => (
            GG_CODEMASTERS_SHELL_PNG,
            GG_CART_W,
            GG_CART_H,
            &GG_CODEMASTERS,
        ),
        (Mould::Gg, true) => (GG_CLEAR_PNG, GG_CART_W, GG_CART_H, &GG_CLEAR),
        (Mould::GgCodemasters, true) => (
            GG_CODEMASTERS_CLEAR_PNG,
            GG_CART_W,
            GG_CART_H,
            &GG_CODEMASTERS_CLEAR,
        ),
        (Mould::Nes, false) => (NES_SHELL_PNG, NES_CART_W, NES_CART_H, &NES),
        (Mould::Nes, true) => (NES_CLEAR_PNG, NES_CART_W, NES_CART_H, &NES_CLEAR),
        (Mould::Fc, false) => (FC_SHELL_PNG, NES_CART_W, NES_CART_H, &FC),
        (Mould::FcNamco, false) => (FC_NAMCO_SHELL_PNG, NES_CART_W, NES_CART_H, &FC_NAMCO),
        (Mould::FcKonami, false) => (FC_KONAMI_SHELL_PNG, NES_CART_W, NES_CART_H, &FC_KONAMI),
        (Mould::Tengen, false) => (TENGEN_SHELL_PNG, NES_CART_W, NES_CART_H, &TENGEN),
        (Mould::Tengen, true) => (TENGEN_CLEAR_PNG, NES_CART_W, NES_CART_H, &TENGEN_CLEAR),
        (Mould::Camerica, false) => (CAMERICA_SHELL_PNG, NES_CART_W, NES_CART_H, &CAMERICA),
        (Mould::Camerica, true) => (CAMERICA_SHELL_PNG, NES_CART_W, NES_CART_H, &CAMERICA_CLEAR),
        (Mould::FcTall, false) => (FC_TALL_SHELL_PNG, NES_CART_W, NES_CART_H, &FC_TALL),
        (Mould::FcTall, true) => (FC_TALL_SHELL_PNG, NES_CART_W, NES_CART_H, &FC_TALL_CLEAR),
        (Mould::FcBandai, false) => (FC_BANDAI_SHELL_PNG, NES_CART_W, NES_CART_H, &FC_BANDAI),
        (Mould::FcBandai, true) => (
            FC_BANDAI_SHELL_PNG,
            NES_CART_W,
            NES_CART_H,
            &FC_BANDAI_CLEAR,
        ),
        (Mould::Fc, true) => (FC_CLEAR_PNG, NES_CART_W, NES_CART_H, &FC_CLEAR),
        (Mould::FcNamco, true) => (FC_NAMCO_CLEAR_PNG, NES_CART_W, NES_CART_H, &FC_NAMCO_CLEAR),
        (Mould::FcKonami, true) => (
            FC_KONAMI_CLEAR_PNG,
            NES_CART_W,
            NES_CART_H,
            &FC_KONAMI_CLEAR,
        ),
        (Mould::Disk, false) => (DISK_SHELL_PNG, NES_CART_W, NES_CART_H, &DISK),
        (Mould::Disk, true) => (DISK_CLEAR_PNG, NES_CART_W, NES_CART_H, &DISK_CLEAR),
        (Mould::Snes, false) => (SNES_SHELL_PNG, SNES_CART_W, SNES_CART_H, &SNES),
        (Mould::Snes, true) => (SNES_CLEAR_PNG, SNES_CART_W, SNES_CART_H, &SNES_CLEAR),
        (Mould::Sfc, false) => (SFC_SHELL_PNG, SNES_CART_W, SNES_CART_H, &SFC),
        (Mould::Sfc, true) => (SFC_CLEAR_PNG, SNES_CART_W, SNES_CART_H, &SFC_CLEAR),
        (Mould::N64, false) => (N64_SHELL_PNG, N64_CART_W, N64_CART_H, &N64),
        (Mould::N64, true) => (N64_CLEAR_PNG, N64_CART_W, N64_CART_H, &N64_CLEAR),
        (Mould::Sms, false) => (SMS_SHELL_PNG, SMS_CART_W, SMS_CART_H, &SMS),
        (Mould::SmsJp, false) => (SMS_JP_SHELL_PNG, SMS_CART_W, SMS_CART_H, &SMS_JP),
        (Mould::Sms, true) => (SMS_CLEAR_PNG, SMS_CART_W, SMS_CART_H, &SMS_CLEAR),
        (Mould::SmsJp, true) => (SMS_JP_CLEAR_PNG, SMS_CART_W, SMS_CART_H, &SMS_JP_CLEAR),
        (Mould::Md, false) => (MD_SHELL_PNG, MD_CART_W, MD_CART_H, &MD),
        (Mould::Md, true) => (MD_CLEAR_PNG, MD_CART_W, MD_CART_H, &MD_CLEAR),
        (Mould::Mdj, false) => (MDJ_SHELL_PNG, MD_CART_W, MD_CART_H, &MDJ),
        (Mould::MdEa, false) => (MD_EA_SHELL_PNG, MD_CART_W, MD_CART_H, &MD_EA),
        (Mould::MdAccolade, false) => (MD_ACCOLADE_SHELL_PNG, MD_CART_W, MD_CART_H, &MD_ACCOLADE),
        (Mould::MdCodemasters, false) => (
            MD_CODEMASTERS_SHELL_PNG,
            MD_CART_W,
            MD_CART_H,
            &MD_CODEMASTERS,
        ),
        (Mould::MdVr, false) => (MD_VR_SHELL_PNG, MD_CART_W, MD_CART_H, &MD_VR),
        (Mould::MdSk, false) => (MD_SK_SHELL_PNG, MD_CART_W, MD_CART_H, &MD_SK),
        (Mould::Mdj, true) => (MDJ_CLEAR_PNG, MD_CART_W, MD_CART_H, &MDJ_CLEAR),
        (Mould::MdEa, true) => (MD_EA_CLEAR_PNG, MD_CART_W, MD_CART_H, &MD_EA_CLEAR),
        (Mould::MdAccolade, true) => (
            MD_ACCOLADE_CLEAR_PNG,
            MD_CART_W,
            MD_CART_H,
            &MD_ACCOLADE_CLEAR,
        ),
        (Mould::MdCodemasters, true) => (
            MD_CODEMASTERS_CLEAR_PNG,
            MD_CART_W,
            MD_CART_H,
            &MD_CODEMASTERS_CLEAR,
        ),
        (Mould::MdVr, true) => (MD_VR_CLEAR_PNG, MD_CART_W, MD_CART_H, &MD_VR_CLEAR),
        (Mould::MdSk, true) => (MD_SK_CLEAR_PNG, MD_CART_W, MD_CART_H, &MD_SK_CLEAR),
        (Mould::X32, false) => (X32_SHELL_PNG, MD_CART_W, MD_CART_H, &X32),
        (Mould::X32, true) => (X32_CLEAR_PNG, MD_CART_W, MD_CART_H, &X32_CLEAR),
        (Mould::Pack, false) => (PACK_SHELL_PNG, SNES_CART_W, SNES_CART_H, &PACK),
        (Mould::Pack, true) => (PACK_CLEAR_PNG, SNES_CART_W, SNES_CART_H, &PACK_CLEAR),
        (Mould::Ngp, false) => (NGP_SHELL_PNG, NGP_CART_W, NGP_CART_H, &NGP),
        (Mould::Ngp, true) => (NGP_CLEAR_PNG, NGP_CART_W, NGP_CART_H, &NGP_CLEAR),
        (Mould::Tg16, false) => (TG16_SHELL_PNG, TG16_CART_W, TG16_CART_H, &TG16),
        (Mould::Tg16, true) => (TG16_CLEAR_PNG, TG16_CART_W, TG16_CART_H, &TG16_CLEAR),
        (Mould::SmsCard, false) => (SMSCARD_SHELL_PNG, SMS_CART_W, SMS_CART_H, &SMSCARD),
        (Mould::SmsCard, true) => (SMSCARD_CLEAR_PNG, SMS_CART_W, SMS_CART_H, &SMSCARD_CLEAR),
        (Mould::Nds, false) => (NDS_SHELL_PNG, NDS_CART_W, NDS_CART_H, &NDS),
        (Mould::Nds, true) => (NDS_CLEAR_PNG, NDS_CART_W, NDS_CART_H, &NDS_CLEAR),
        (Mould::Gba, false) => (GBA_SHELL_PNG, GBA_CART_W, GBA_CART_H, &GBA),
        (Mould::Notched, false) => (GB_SHELL_PNG, GB_CART_W, GB_CART_H, &GB),
        (Mould::Rounded, false) => (GBC_SHELL_PNG, GB_CART_W, GB_CART_H, &GBC),
        (Mould::Gba, true) => (GBA_CLEAR_PNG, GBA_CART_W, GBA_CART_H, &GBA_CLEAR),
        (Mould::Notched, true) => (GB_CLEAR_PNG, GB_CART_W, GB_CART_H, &GB_CLEAR),
        (Mould::Rounded, true) => (GBC_CLEAR_PNG, GB_CART_W, GB_CART_H, &GBC_CLEAR),
        #[cfg(feature = "nds")]
        (Mould::Ds, _) => return None,
    };
    Some(source)
}

/// Footer buttons. Each file is already the footer height.
#[derive(Copy, Clone)]
pub(crate) enum ButtonLegend {
    A,
    B,
    Left,
    Right,
    Select,
    X,
    Y,
    L1,
    R1,
    Start,
    Menu,
}

const BUTTON_LEGEND_PNG: [&[u8]; 11] = [
    include_bytes!("../../../assets/buttonlegend_round_a.png"),
    include_bytes!("../../../assets/buttonlegend_round_b.png"),
    include_bytes!("../../../assets/buttonlegend_dpad_left.png"),
    include_bytes!("../../../assets/buttonlegend_dpad_right.png"),
    include_bytes!("../../../assets/buttonlegend_long_select.png"),
    include_bytes!("../../../assets/buttonlegend_round_x.png"),
    include_bytes!("../../../assets/buttonlegend_round_y.png"),
    include_bytes!("../../../assets/buttonlegend_square_l1.png"),
    include_bytes!("../../../assets/buttonlegend_square_r1.png"),
    include_bytes!("../../../assets/buttonlegend_long_start.png"),
    include_bytes!("../../../assets/buttonlegend_round_menu.png"),
];

pub(crate) fn button_legend(which: ButtonLegend) -> (&'static [u8], u32, u32) {
    static ALL: OnceLock<Vec<(Vec<u8>, u32, u32)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        BUTTON_LEGEND_PNG
            .iter()
            .map(|bytes| {
                let (mut rgba, w, h) = decode_png_bytes(bytes).expect("a button legend decodes");
                bleed(&mut rgba, w, h);
                (rgba, w, h)
            })
            .collect()
    });
    let (rgba, w, h) = &all[which as usize];
    (rgba, *w, *h)
}
