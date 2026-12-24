use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

pub const CART_SHELL_FILE: &str = "Config/cart_shell.txt";
pub const LABELS_SHELL_FILE: &str = "Labels/cart_shell.txt";

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Outline {
    Auto,
    Notched,
    Rounded,
    /// slotPlus (GKD): an NES game in the Game Pak or the Famicom cassette, whatever its
    /// region; and a SNES game in the US cart or the Super Famicom cart. Never a disk card's
    /// or a memory pack's, which keep their own.
    Nes,
    Famicom,
    Snes,
    SuperFamicom,
    /// slotPlus (GKD): a Genesis game in the Genesis cart or Japan's Mega Drive cart.
    Genesis,
    MegaDrive,
    /// slotPlus (GKD): a Master System game on a cartridge or a Sega Card.
    MasterSystem,
    SegaCard,
    /// slotPlus (GKD): the makers' own shapes (from slot. for Android): Namco's and Konami's
    /// Famicom cassettes; EA's, Accolade's and Codemasters' Genesis carts, Virtua Racing's and
    /// Sonic & Knuckles'; Japan's Master System cart; the Game Gear cart or Codemasters'.
    FamicomNamco,
    FamicomKonami,
    GenesisEa,
    GenesisAccolade,
    GenesisCodemasters,
    GenesisVr,
    GenesisSk,
    MasterSystemJapan,
    GameGear,
    GameGearCodemasters,
    /// slotPlus (GKD): Tengen's own black NES cart, and Bandai's own Famicom cassette.
    Tengen,
    FamicomBandai,
    /// slotPlus (GKD): Camerica's gold and silver NES cart, and the tall Famicom cassette of
    /// Bandai's Family Trainer games.
    Camerica,
    FamicomBandaiTall,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ShellFinish {
    Solid,
    Clear,
    Glitter,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ShellChoice {
    pub outline: Outline,
    pub colour: [u8; 3],
    pub finish: ShellFinish,
    /// slotPlus: a two-tone cart's back half, when it is not `colour` (a Famicom Mini cart's
    /// cream back behind its red front). Written as a fourth word.
    pub back: Option<[u8; 3]>,
}

fn hex_colour(hex: &str) -> Option<[u8; 3]> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([0, 2, 4].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)))
}

impl ShellChoice {
    pub fn parse(value: &str) -> Option<ShellChoice> {
        let mut words = value.split_whitespace();
        let outline = match words.next()? {
            "auto" => Outline::Auto,
            "notched" => Outline::Notched,
            "rounded" => Outline::Rounded,
            "nes" => Outline::Nes,
            "famicom" => Outline::Famicom,
            "snes" => Outline::Snes,
            "sfc" => Outline::SuperFamicom,
            "genesis" => Outline::Genesis,
            "megadrive" => Outline::MegaDrive,
            "mastersystem" => Outline::MasterSystem,
            "segacard" => Outline::SegaCard,
            "famicomnamco" => Outline::FamicomNamco,
            "famicomkonami" => Outline::FamicomKonami,
            "genesisea" => Outline::GenesisEa,
            "genesisaccolade" => Outline::GenesisAccolade,
            "genesiscodemasters" => Outline::GenesisCodemasters,
            "genesisvr" => Outline::GenesisVr,
            "genesissk" => Outline::GenesisSk,
            "mastersystemjapan" => Outline::MasterSystemJapan,
            "gamegear" => Outline::GameGear,
            "gamegearcodemasters" => Outline::GameGearCodemasters,
            "tengen" => Outline::Tengen,
            "famicombandai" => Outline::FamicomBandai,
            "camerica" => Outline::Camerica,
            "famicombandaitall" => Outline::FamicomBandaiTall,
            _ => return None,
        };
        let colour = hex_colour(words.next()?)?;
        let finish = match words.next()? {
            "solid" => ShellFinish::Solid,
            "clear" => ShellFinish::Clear,
            "glitter" => ShellFinish::Glitter,
            _ => return None,
        };
        let back = match words.next() {
            Some(hex) => Some(hex_colour(hex)?),
            None => None,
        };
        words.next().is_none().then_some(ShellChoice {
            outline,
            colour,
            finish,
            back,
        })
    }

    pub fn to_value(&self) -> String {
        let outline = match self.outline {
            Outline::Auto => "auto",
            Outline::Notched => "notched",
            Outline::Rounded => "rounded",
            Outline::Nes => "nes",
            Outline::Famicom => "famicom",
            Outline::Snes => "snes",
            Outline::SuperFamicom => "sfc",
            Outline::Genesis => "genesis",
            Outline::MegaDrive => "megadrive",
            Outline::MasterSystem => "mastersystem",
            Outline::SegaCard => "segacard",
            Outline::FamicomNamco => "famicomnamco",
            Outline::FamicomKonami => "famicomkonami",
            Outline::GenesisEa => "genesisea",
            Outline::GenesisAccolade => "genesisaccolade",
            Outline::GenesisCodemasters => "genesiscodemasters",
            Outline::GenesisVr => "genesisvr",
            Outline::GenesisSk => "genesissk",
            Outline::MasterSystemJapan => "mastersystemjapan",
            Outline::GameGear => "gamegear",
            Outline::GameGearCodemasters => "gamegearcodemasters",
            Outline::Tengen => "tengen",
            Outline::FamicomBandai => "famicombandai",
            Outline::Camerica => "camerica",
            Outline::FamicomBandaiTall => "famicombandaitall",
        };
        let finish = match self.finish {
            ShellFinish::Solid => "solid",
            ShellFinish::Clear => "clear",
            ShellFinish::Glitter => "glitter",
        };
        let [r, g, b] = self.colour;
        match self.back {
            Some([br, bg, bb]) => {
                format!("{outline} {r:02x}{g:02x}{b:02x} {finish} {br:02x}{bg:02x}{bb:02x}")
            }
            None => format!("{outline} {r:02x}{g:02x}{b:02x} {finish}"),
        }
    }
}

pub fn key(stem: &str) -> String {
    stem.nfc().collect()
}

pub fn choices(text: &str) -> HashMap<String, ShellChoice> {
    crate::ini::parse(text)
        .into_iter()
        .filter_map(|(stem, value)| Some((key(&stem), ShellChoice::parse(&value)?)))
        .collect()
}

pub fn layered(system: &str, labels: &str) -> HashMap<String, ShellChoice> {
    let mut out = choices(system);
    for (stem, value) in crate::ini::parse(labels) {
        if value.trim() == "auto" {
            out.remove(&key(&stem));
        } else if let Some(choice) = ShellChoice::parse(&value) {
            out.insert(key(&stem), choice);
        }
    }
    out
}

pub fn write_choice(
    root: &std::path::Path,
    stem: &str,
    choice: Option<&ShellChoice>,
) -> std::io::Result<()> {
    let path = root.join(LABELS_SHELL_FILE);
    let mut text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let want = key(stem);
    let others: Vec<String> = crate::ini::parse(&text)
        .into_keys()
        .filter(|k| key(k) == want && *k != want)
        .collect();
    for raw in others {
        text = crate::ini::set(&text, &raw, None)?;
    }
    let system = std::fs::read_to_string(root.join(CART_SHELL_FILE)).unwrap_or_default();
    let value = match choice {
        Some(c) => Some(c.to_value()),
        None => choices(&system)
            .contains_key(&want)
            .then(|| "auto".to_string()),
    };
    let out = crate::ini::set(&text, &want, value.as_deref())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    crate::atomic::atomic_write(&path, out.as_bytes())
}
