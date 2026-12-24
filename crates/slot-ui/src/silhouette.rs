use std::sync::OnceLock;

use crate::bitmaps;
use crate::cart::{CART_H, CART_W, GB_CART_H, GB_CART_W};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GbShell {
    Notched,
    Rounded,
}

pub fn silhouette(w: u32, h: u32) -> Vec<u8> {
    alpha(bitmaps::gba_cart(), w, h)
}

pub fn gb_silhouette(shell: GbShell, w: u32, h: u32) -> Vec<u8> {
    let src = match shell {
        GbShell::Notched => bitmaps::gb_cart(),
        GbShell::Rounded => bitmaps::gbc_cart(),
    };
    alpha(src, w, h)
}

fn alpha(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    debug_assert_eq!(rgba.len(), (w * h * 4) as usize);
    rgba.iter().skip(3).step_by(4).copied().collect()
}

pub(crate) fn cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| silhouette(CART_W, CART_H))
}

pub(crate) fn gb_cart_mask(shell: GbShell) -> &'static [u8] {
    static NOTCHED: OnceLock<Vec<u8>> = OnceLock::new();
    static ROUNDED: OnceLock<Vec<u8>> = OnceLock::new();
    let lock = match shell {
        GbShell::Notched => &NOTCHED,
        GbShell::Rounded => &ROUNDED,
    };
    lock.get_or_init(|| gb_silhouette(shell, GB_CART_W, GB_CART_H))
}

/// The outline of one of the moulds slotPlus adds.
pub(crate) fn extra_mask(mould: bitmaps::Mould) -> &'static [u8] {
    static WS: OnceLock<Vec<u8>> = OnceLock::new();
    static LYNX: OnceLock<Vec<u8>> = OnceLock::new();
    static GG: OnceLock<Vec<u8>> = OnceLock::new();
    static GG_CODEMASTERS: OnceLock<Vec<u8>> = OnceLock::new();
    static NGP: OnceLock<Vec<u8>> = OnceLock::new();
    static TG16: OnceLock<Vec<u8>> = OnceLock::new();
    static SMSCARD: OnceLock<Vec<u8>> = OnceLock::new();
    static NDS: OnceLock<Vec<u8>> = OnceLock::new();
    static PM: OnceLock<Vec<u8>> = OnceLock::new();
    static PICO8: OnceLock<Vec<u8>> = OnceLock::new();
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
    let lock = match mould {
        bitmaps::Mould::Ws => &WS,
        bitmaps::Mould::Lynx => &LYNX,
        bitmaps::Mould::Gg => &GG,
        bitmaps::Mould::GgCodemasters => &GG_CODEMASTERS,
        bitmaps::Mould::Ngp => &NGP,
        bitmaps::Mould::Tg16 => &TG16,
        bitmaps::Mould::SmsCard => &SMSCARD,
        bitmaps::Mould::Nds => &NDS,
        bitmaps::Mould::Pm => &PM,
        bitmaps::Mould::Pico8 => &PICO8,
        bitmaps::Mould::Nes => &NES,
        bitmaps::Mould::Fc => &FC,
        bitmaps::Mould::FcNamco => &FC_NAMCO,
        bitmaps::Mould::FcKonami => &FC_KONAMI,
        bitmaps::Mould::Tengen => &TENGEN,
        bitmaps::Mould::FcBandai => &FC_BANDAI,
        bitmaps::Mould::Camerica => &CAMERICA,
        bitmaps::Mould::FcTall => &FC_TALL,
        bitmaps::Mould::Disk => &DISK,
        bitmaps::Mould::Snes => &SNES,
        bitmaps::Mould::Sfc => &SFC,
        bitmaps::Mould::N64 => &N64,
        bitmaps::Mould::Sms => &SMS,
        bitmaps::Mould::SmsJp => &SMS_JP,
        bitmaps::Mould::Md => &MD,
        bitmaps::Mould::Mdj => &MDJ,
        bitmaps::Mould::MdEa => &MD_EA,
        bitmaps::Mould::MdAccolade => &MD_ACCOLADE,
        bitmaps::Mould::MdCodemasters => &MD_CODEMASTERS,
        bitmaps::Mould::MdVr => &MD_VR,
        bitmaps::Mould::MdSk => &MD_SK,
        bitmaps::Mould::X32 => &X32,
        bitmaps::Mould::Pack => &PACK,
        other => panic!("{other:?} is not a slotPlus mould"),
    };
    lock.get_or_init(|| {
        let (w, h) = mould.size();
        alpha(bitmaps::extra_cart(mould), w, h)
    })
}
