use std::path::Path;

use slot_store::gb::Class;
use slot_store::{Cart, Platform, ShellFinish};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Finish {
    Solid,
    Translucent,
    Glitter,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Shell {
    pub colour: [u8; 3],
    pub finish: Finish,
    /// The back half's colour on a two-tone cart; `None` when it matches the front.
    pub back: Option<[u8; 3]>,
}

impl Shell {
    /// The colour of the back half: what shows round the board when the cart is opened.
    pub fn back_colour(&self) -> [u8; 3] {
        self.back.unwrap_or(self.colour)
    }
}

pub const DEFAULT_SHELL: Shell = Shell {
    colour: [0x35, 0x35, 0x3a],
    finish: Finish::Solid,
    back: None,
};

const fn shell(colour: [u8; 3], finish: Finish) -> Shell {
    Shell {
        colour,
        finish,
        back: None,
    }
}

const fn two_tone(front: [u8; 3], back: [u8; 3]) -> Shell {
    Shell {
        colour: front,
        finish: Finish::Solid,
        back: Some(back),
    }
}

/// slotPlus: the Famicom Mini carts (Japan's Famicom Mini series, header codes `F..J`) came in
/// the Famicom's two colours: a deep red front and a muted white back.
pub const FAMICOM_MINI_SHELL: Shell = two_tone([0x8e, 0x1b, 0x2b], [0xe2, 0xdb, 0xc8]);

const EXACT: &[(&str, Shell)] = &[
    ("AXV", shell([0xc2, 0x33, 0x2e], Finish::Translucent)),
    ("AXP", shell([0x2f, 0x5c, 0xc0], Finish::Translucent)),
    ("BPE", shell([0x39, 0x9c, 0x3c], Finish::Translucent)),
    ("BPR", shell([0xd8, 0x52, 0x24], Finish::Solid)),
    ("BPG", shell([0x63, 0xb0, 0x44], Finish::Solid)),
    ("U3I", CLEAR),
    ("U32", CLEAR),
    ("U33", CLEAR),
    ("V49", shell([0xa9, 0x51, 0x3b], Finish::Solid)),
    ("KYGE", YOSHI),
    ("KYGP", YOSHI),
    ("RZW", shell([0x5f, 0x62, 0x64], Finish::Translucent)),
    ("RZWJ", shell([0xec, 0xee, 0xe8], Finish::Solid)),
];

const CLEAR: Shell = shell([0xd9, 0xdb, 0xd8], Finish::Translucent);
const YOSHI: Shell = shell([0x2f, 0x8f, 0x4e], Finish::Solid);

const FAMILY: &[(u8, Shell)] = &[(b'M', shell([0xc6, 0xc6, 0xc9], Finish::Solid))];

pub const DMG_SHELL: Shell = shell([0x9a, 0x97, 0x8f], Finish::Solid);

/// A WonderSwan Color cart: frosted smoke-clear plastic with the board showing through.
pub const WS_SHELL: Shell = shell([0x3a, 0x3a, 0x40], Finish::Translucent);

/// A WonderSwan cart for the original black-and-white handheld: solid black plastic.
pub const WS_MONO_SHELL: Shell = shell([0x1e, 0x1e, 0x21], Finish::Solid);

pub const LYNX_SHELL: Shell = shell([0x32, 0x3f, 0x41], Finish::Solid);

pub const GG_SHELL: Shell = shell([0x1e, 0x1e, 0x21], Finish::Solid);

pub const NGP_SHELL: Shell = shell([0x24, 0x25, 0x29], Finish::Solid);

/// A TurboGrafx-16 HuCard: white card stock.
pub const TG16_SHELL: Shell = shell([0xe8, 0xe8, 0xe4], Finish::Solid);

/// A Nintendo DS game card: dark grey plastic.
pub const NDS_SHELL: Shell = shell([0x3a, 0x3b, 0x3f], Finish::Solid);

/// A Pokémon mini cart: frosted clear plastic, the board showing through under the hood.
pub const PM_SHELL: Shell = shell([0xdc, 0xdf, 0xe2], Finish::Translucent);
/// slotPlus 3.3: a PICO-8 cart's fantasy plastic, a warm light grey.
pub const PICO8_SHELL: Shell = shell([0xd8, 0xd2, 0xc6], Finish::Solid);
/// slotPlus 3.3: the Splore cart stands out from them in clear blue (the user's pick).
pub const SPLORE_SHELL: Shell = shell([0x2f, 0x5c, 0xc0], Finish::Translucent);

pub const DUAL_MODE_SHELL: Shell = shell([0x33, 0x30, 0x31], Finish::Solid);

pub const GB_CLEAR_SHELL: Shell = shell([0x7c, 0x7a, 0x8a], Finish::Translucent);

const GB_CODES: &[(&str, Shell)] = &[
    ("AAU", shell([0xb3, 0x8b, 0x3a], Finish::Solid)),
    ("AAUJ", DUAL_MODE_SHELL),
    ("AAX", shell([0xa9, 0xaa, 0xa7], Finish::Solid)),
    ("AAXJ", DUAL_MODE_SHELL),
    ("BYT", CRYSTAL),
    ("BXT", CRYSTAL),
    ("KTN", KIRBY),
    ("KKK", KIRBY),
    ("KCE", shell([0x1f, 0x9f, 0xb6], Finish::Translucent)),
    ("VCA", shell([0xf0, 0xa9, 0x5e], Finish::Translucent)),
    ("VPHJ", shell([0xe2, 0xb4, 0x13], Finish::Solid)),
    ("BMG", DUAL_MODE_SHELL),
];

const GB_OVERSEAS_TITLES: &[(&str, Shell)] = &[
    ("POKEMON RED", shell([0xc0, 0x28, 0x2c], Finish::Solid)),
    ("POKEMON BLU", shell([0x2b, 0x3a, 0x88], Finish::Solid)),
    ("POKEMON YEL", shell([0xe9, 0xa8, 0x26], Finish::Solid)),
];

const CRYSTAL: Shell = shell([0x86, 0xb9, 0xbf], Finish::Glitter);
const KIRBY: Shell = shell([0xec, 0x94, 0xb4], Finish::Translucent);

pub fn shell_for(cart: &Cart) -> Shell {
    if let Some(shell) = chosen_shell(cart) {
        return shell;
    }
    default_shell(cart)
}

/// A cart's own shell, whatever colour the player chose: for an NES or SNES game, the one
/// of the cart shape it is drawn in (`mould_of`), which the player may have chosen.
pub fn default_shell(cart: &Cart) -> Shell {
    match cart.platform {
        Platform::Gba | Platform::Gbav | Platform::PdGba => gba_shell_for(&gba_code(cart)),
        Platform::Ws => ws_shell_for(&cart.rom),
        Platform::Lynx => LYNX_SHELL,
        Platform::Gg => listed_shell(cart, crate::cart::mould_of(cart)).unwrap_or(GG_SHELL),
        Platform::Ngp => NGP_SHELL,
        Platform::Tg16 => TG16_SHELL,
        Platform::Nes => nes_shell_for(cart, crate::cart::mould_of(cart)),
        Platform::Snes => match crate::cart::mould_of(cart) {
            crate::bitmaps::Mould::Pack => PACK_SHELL,
            mould => listed_shell(cart, mould).unwrap_or(match mould {
                crate::bitmaps::Mould::Snes => SNES_SHELL,
                _ => SFC_SHELL,
            }),
        },
        Platform::N64 => n64_shell_for(&cart.rom),
        // slotPlus (GKD): black plastic, as most Sega carts were; stand-ins until they're drawn.
        Platform::Sms if crate::cart::mould_of(cart) == crate::bitmaps::Mould::SmsCard => {
            SMSCARD_SHELL
        }
        Platform::Sms => listed_shell(cart, crate::cart::mould_of(cart)).unwrap_or(SMS_SHELL),
        Platform::Md => listed_shell(cart, crate::cart::mould_of(cart)).unwrap_or(MD_SHELL),
        Platform::Sega32x => MD_SHELL,
        Platform::Nds | Platform::PdNds => NDS_SHELL,
        Platform::Pm => PM_SHELL,
        Platform::Pico8 if slot_store::pico8::is_splore(cart) => SPLORE_SHELL,
        Platform::Pico8 => PICO8_SHELL,
        Platform::Gb | Platform::Gbc | Platform::PdGb | Platform::PdGbc => gb_shell_for(&cart.rom),
    }
}

/// A `.wsc` game came on a WonderSwan Color cart, frosted clear; a `.ws` game
/// on the original black one.
/// slotPlus (GKD): the NES Game Pak's grey, the gold of the two Zeldas, a Famicom cassette's
/// yellow (Super Mario Bros. 3's, the default the user chose, 2026-12-12) and a disk card's.
/// slotPlus (GKD): the US SNES cart's grey, a little lavender, as the user's photographs.
pub const SNES_SHELL: Shell = shell([0x96, 0x92, 0xa8], Finish::Solid);
/// slotPlus (GKD): the Super Famicom cart's light grey, as the user's photographs.
pub const SFC_SHELL: Shell = shell([0xc6, 0xc6, 0xca], Finish::Solid);
/// slotPlus (GKD): the Satellaview memory pack's darker grey.
pub const PACK_SHELL: Shell = shell([0x8c, 0x8e, 0x94], Finish::Solid);
/// slotPlus (GKD): the N64 Game Pak's cool grey, as the user's photographs.
pub const N64_SHELL: Shell = shell([0x9a, 0x9c, 0xa2], Finish::Solid);
pub const N64_BLACK_SHELL: Shell = shell([0x2a, 0x2a, 0x2e], Finish::Solid);
/// slotPlus (GKD): the Master System cartridge's black.
pub const SMS_SHELL: Shell = shell([0x26, 0x26, 0x2a], Finish::Solid);
/// slotPlus (GKD): a Sega Card's off-white, as the user's reference photograph.
pub const SMSCARD_SHELL: Shell = shell([0xec, 0xeb, 0xe6], Finish::Solid);
/// slotPlus (GKD): the Genesis cartridge's black.
pub const MD_SHELL: Shell = shell([0x24, 0x24, 0x27], Finish::Solid);

/// Most N64 games came on grey carts. Some came in their own colours, by the game's name
/// (the English names; Japan's carts were grey): the two Zeldas' gold carts, and Turok 2's
/// black one.
const N64_SHELLS: &[(&str, Shell)] = &[
    ("legend of zelda, the - ocarina of time", NES_GOLD_SHELL),
    ("legend of zelda, the - majora's mask", NES_GOLD_SHELL),
    ("turok 2 - seeds of evil", N64_BLACK_SHELL),
];

fn n64_shell_for(rom: &Path) -> Shell {
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let name = stem.to_ascii_lowercase();
    N64_SHELLS
        .iter()
        .find(|(start, _)| name.starts_with(start))
        .map_or(N64_SHELL, |&(_, shell)| shell)
}
pub const NES_SHELL: Shell = shell([0x8c, 0x8c, 0x8e], Finish::Solid);
/// Tengen's own cart: black, as slot. for Android's list has its games.
pub const TENGEN_SHELL: Shell = shell([0x29, 0x2c, 0x30], Finish::Solid);
/// Camerica's plated carts, gold at first and silver later (the user's photographs).
pub const CAMERICA_GOLD_SHELL: Shell = shell([0xc4, 0xae, 0x62], Finish::Solid);
pub const CAMERICA_SILVER_SHELL: Shell = shell([0xa9, 0xab, 0xae], Finish::Solid);
pub const NES_GOLD_SHELL: Shell = shell([0xc9, 0xa2, 0x3c], Finish::Solid);
pub const FAMICOM_SHELL: Shell = shell([0xf2, 0xa9, 0x1c], Finish::Solid);
pub const DISK_SHELL: Shell = shell([0xf0, 0xb4, 0x1e], Finish::Solid);

/// Famicom cassettes came in many colours, a game at a time. These, by the start of the
/// game's name, are from the user's photographs (2026-12-12) and come first; then the lists
/// of `crate::shapes`; the rest take `FAMICOM_SHELL`.
const FAMICOM_SHELLS: &[(&str, [u8; 3])] = &[
    ("super mario bros. (", [0xf0, 0xc2, 0x2e]),
    ("zelda no densetsu", [0x1f, 0x9a, 0x5e]),
    ("air fortress", [0x1f, 0x6f, 0xd0]),
    // The yellow itself, which the lists have a darker orange.
    ("super mario bros. 3", [0xf2, 0xa9, 0x1c]),
    // The user's photographs of 2 and 5 (2026-12-24); 1 and 3 from the plastic that shows at
    // the corners of their labels' scans.
    ("family trainer 1 ", [0x48, 0xb8, 0x58]),
    ("family trainer 2 ", [0x1f, 0x94, 0x98]),
    ("family trainer 3 ", [0xee, 0xa4, 0xbe]),
    ("family trainer 5 ", [0xde, 0xdc, 0x60]),
];

fn famicom_shell_for(rom: &Path) -> Option<Shell> {
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let name = stem.to_ascii_lowercase();
    FAMICOM_SHELLS
        .iter()
        .find(|(start, _)| name.starts_with(start))
        .map(|&(_, colour)| shell(colour, Finish::Solid))
}

/// Nearly every disk card was yellow. Five games came on blue ones (the user, 2026-12-12):
/// both Golf courses, the two Famicom Grand Prix games and Tokimeki High School.
pub const DISK_BLUE_SHELL: Shell = shell([0x2f, 0x5f, 0xd8], Finish::Solid);
const BLUE_DISKS: &[&str] = &[
    "golf - japan course",
    "golf - us course",
    "famicom grand prix - f1 race",
    "famicom grand prix ii - 3d hot rally",
    "nakayama miho no tokimeki high school",
    "tokimeki high school",
];

fn disk_shell_for(rom: &Path) -> Shell {
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let name = stem.to_ascii_lowercase();
    match BLUE_DISKS.iter().any(|start| name.starts_with(start)) {
        true => DISK_BLUE_SHELL,
        false => DISK_SHELL,
    }
}

fn nes_shell_for(cart: &Cart, mould: crate::bitmaps::Mould) -> Shell {
    use crate::bitmaps::Mould;
    let rom = cart.rom.as_path();
    match mould {
        Mould::Nes if slot_store::nes::gold_pak(rom) => NES_GOLD_SHELL,
        Mould::Nes => listed_shell(cart, mould).unwrap_or(NES_SHELL),
        Mould::Disk => disk_shell_for(rom),
        Mould::Camerica => match crate::shapes::silver_camerica(&cart.stem) {
            true => CAMERICA_SILVER_SHELL,
            false => CAMERICA_GOLD_SHELL,
        },
        Mould::Tengen => listed_shell(cart, mould).unwrap_or(TENGEN_SHELL),
        // The cassettes photographed first, then the lists', then the yellow.
        _ => famicom_shell_for(rom)
            .or_else(|| listed_shell(cart, mould))
            .unwrap_or(FAMICOM_SHELL),
    }
}

/// slotPlus (GKD): the colour this game's cart was in `mould`'s shape, where the lists of
/// `crate::shapes` know it.
fn listed_shell(cart: &Cart, mould: crate::bitmaps::Mould) -> Option<Shell> {
    let (colour, glitter) = crate::shapes::own_colour(mould, &cart.stem)?;
    Some(shell(
        colour,
        if glitter {
            Finish::Glitter
        } else {
            Finish::Solid
        },
    ))
}

fn ws_shell_for(rom: &Path) -> Shell {
    match rom.extension().and_then(|e| e.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("wsc") => WS_SHELL,
        _ => WS_MONO_SHELL,
    }
}

pub fn indexed_shell(cart: &Cart) -> Option<Shell> {
    if let Some(shell) = chosen_shell(cart) {
        return Some(shell);
    }
    match cart.platform.hardware() {
        Platform::Gba | Platform::Gbav => match cart.code.is_empty() {
            false => Some(gba_shell_for(&cart.code)),
            true => slot_store::header_index::peek_gba_code(&cart.rom).map(|c| gba_shell_for(&c)),
        },
        #[cfg(feature = "nds")]
        Platform::Nds => None,
        Platform::Gb | Platform::Gbc => slot_store::header_index::peek_gb_header(&cart.rom)
            .map(|h| gb_shell_from(h.as_ref(), &cart.rom)),
        // slotPlus's systems need no header.
        _ => Some(shell_for(cart)),
    }
}

fn gba_code(cart: &Cart) -> String {
    match cart.code.is_empty() {
        false => cart.code.clone(),
        true => slot_store::header_index::gba_code(&cart.rom),
    }
}

fn chosen_shell(cart: &Cart) -> Option<Shell> {
    let choice = cart.shell?;
    let finish = match choice.finish {
        ShellFinish::Solid => Finish::Solid,
        ShellFinish::Clear => Finish::Translucent,
        ShellFinish::Glitter => Finish::Glitter,
    };
    Some(Shell {
        colour: choice.colour,
        finish,
        back: choice.back,
    })
}

pub fn gba_shell_for(code: &str) -> Shell {
    let b = code.as_bytes();
    if b.len() == 4 && b[0] == b'F' && b[3] == b'J' {
        return FAMICOM_MINI_SHELL;
    }
    lookup(code, EXACT, FAMILY)
}

fn gb_shell_for(rom: &Path) -> Shell {
    gb_shell_from(slot_store::gb::cached_header(rom).as_ref(), rom)
}

fn gb_shell_from(h: Option<&slot_store::gb::Header>, rom: &Path) -> Shell {
    let Some(h) = h else {
        return flag_shell(slot_store::gb::class(rom));
    };
    let by_title = || {
        GB_OVERSEAS_TITLES
            .iter()
            .find(|(t, _)| !h.japan && *t == h.title)
            .map(|(_, s)| *s)
    };
    by_code(&h.code, GB_CODES)
        .or_else(by_title)
        .unwrap_or_else(|| flag_shell(h.class()))
}

fn flag_shell(class: Class) -> Shell {
    match class {
        Class::Original => DMG_SHELL,
        Class::DualMode => DUAL_MODE_SHELL,
        Class::ColourOnly => GB_CLEAR_SHELL,
    }
}

pub fn table_keys() -> Vec<&'static str> {
    EXACT.iter().map(|(k, _)| *k).collect()
}

pub fn gba_plastics() -> Vec<[u8; 3]> {
    let mut colours = vec![
        DEFAULT_SHELL.colour,
        FAMILY[0].1.colour,
        FAMICOM_MINI_SHELL.colour,
        FAMICOM_MINI_SHELL.back_colour(),
    ];
    colours.extend(EXACT.iter().map(|(_, s)| s.colour));
    unique(colours)
}

pub fn gb_plastics() -> Vec<[u8; 3]> {
    let mut colours = vec![
        DMG_SHELL.colour,
        DUAL_MODE_SHELL.colour,
        GB_CLEAR_SHELL.colour,
    ];
    colours.extend(
        GB_CODES
            .iter()
            .chain(GB_OVERSEAS_TITLES)
            .map(|(_, s)| s.colour),
    );
    unique(colours)
}

fn unique(colours: Vec<[u8; 3]>) -> Vec<[u8; 3]> {
    let mut out = Vec::new();
    for colour in colours {
        if !out.contains(&colour) {
            out.push(colour);
        }
    }
    out
}

pub fn gb_table_shells() -> Vec<Shell> {
    GB_CODES
        .iter()
        .chain(GB_OVERSEAS_TITLES)
        .map(|(_, s)| *s)
        .collect()
}

pub fn lookup_order_is_exact_then_family_then_default() -> bool {
    const A: Shell = shell([1, 1, 1], Finish::Solid);
    const B: Shell = shell([2, 2, 2], Finish::Solid);
    let exact = [("MSK", A)];
    let family = [(b'M', B)];
    lookup("MSKE", &exact, &family) == A
        && lookup("MPOE", &exact, &family) == B
        && lookup("ZZZZ", &exact, &family) == DEFAULT_SHELL
}

fn lookup(code: &str, exact: &[(&str, Shell)], family: &[(u8, Shell)]) -> Shell {
    if let Some(s) = by_code(code, exact) {
        return s;
    }
    if let Some(first) = code.as_bytes().first() {
        if let Some((_, s)) = family.iter().find(|(k, _)| k == first) {
            return *s;
        }
    }
    DEFAULT_SHELL
}

fn by_code(code: &str, table: &[(&str, Shell)]) -> Option<Shell> {
    let whole: String = code.chars().take(4).collect();
    let prefix: String = code.chars().take(3).collect();
    [whole, prefix]
        .iter()
        .find_map(|key| table.iter().find(|(k, _)| k == key).map(|(_, s)| *s))
}

pub fn shell_presets() -> Vec<(&'static str, Shell)> {
    const GBA: &[(&str, &str)] = &[
        ("Pokémon Ruby", "AXV"),
        ("Pokémon Sapphire", "AXP"),
        ("Pokémon Emerald", "BPE"),
        ("Pokémon FireRed", "BPR"),
        ("Pokémon LeafGreen", "BPG"),
        ("Boktai clear", "U3I"),
        ("Drill Dozer red", "V49"),
        ("Yoshi green", "KYGE"),
        ("WarioWare smoke", "RZW"),
        ("Made in Wario white", "RZWJ"),
    ];
    const GB: &[(&str, &str)] = &[
        ("Pokémon Gold", "AAU"),
        ("Pokémon Silver", "AAX"),
        ("Pokémon Crystal", "BYT"),
        ("Kirby pink", "KTN"),
        ("Command Master turquoise", "KCE"),
        ("Chee-Chai Alien orange", "VCA"),
        ("Pinball yellow", "VPHJ"),
    ];
    let mut out = vec![
        ("Game Boy grey", DMG_SHELL),
        ("Game Boy black", DUAL_MODE_SHELL),
        ("Game Boy Color clear", GB_CLEAR_SHELL),
        ("Advance charcoal", DEFAULT_SHELL),
        ("Advance Video grey", FAMILY[0].1),
        ("Famicom Mini red and white", FAMICOM_MINI_SHELL),
        ("Camerica gold", CAMERICA_GOLD_SHELL),
        ("Camerica silver", CAMERICA_SILVER_SHELL),
    ];
    out.extend(
        GBA.iter()
            .filter_map(|(n, k)| Some((*n, by_code(k, EXACT)?))),
    );
    out.extend(
        GB.iter()
            .filter_map(|(n, k)| Some((*n, by_code(k, GB_CODES)?))),
    );
    out.extend(
        [
            ("Pokémon Red", "POKEMON RED"),
            ("Pokémon Blue", "POKEMON BLU"),
            ("Pokémon Yellow", "POKEMON YEL"),
        ]
        .iter()
        .filter_map(|(n, t)| {
            let s = GB_OVERSEAS_TITLES.iter().find(|(k, _)| k == t)?.1;
            Some((*n, s))
        }),
    );
    out
}
