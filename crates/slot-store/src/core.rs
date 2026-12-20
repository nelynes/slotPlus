use std::collections::HashMap;
use std::path::Path;

use crate::Platform;

pub const SELECTED_CORE_FILE: &str = "Config/selected_core.txt";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Core {
    #[default]
    Mgba,
    Gpsp,
    Gambatte,
    // slotPlus's systems, one core each.
    Cygne,
    Lynx,
    Gearsystem,
    Ngp,
    Pce,
    Pokemini,
    /// slotPlus: PokeDaisy over armGBA, for the PokeDaisy shelf's Game Boy Advance games.
    PokedaisyGba,
    /// slotPlus: PokeDaisy over mGBA, for its Game Boy and Game Boy Color games.
    PokedaisyGbc,
    Dsperate,
    /// slotPlus: the music cart's player, built into slotPlus. Never offered in the picker.
    Music,
    /// slotPlus 3.3: armGBA, a GBA recompiler with mGBA's picture and sound, the third
    /// choice for Game Boy Advance games. Last here so the others keep their numbers.
    Armgba,
    /// slotPlus 3.3: fake-08, the open PICO-8 player, for the PICO-8 shelf.
    Fake08,
    /// slotPlus 3.3: the player's own PICO-8 (`Bios/pico8_64`), which slot steps aside for,
    /// the PICO-8 board's second choice. Only when it's on the card (`core_for_platform`).
    Pico8,
    /// slotPlus (GKD): FCEUmm, for the NES shelf's NES, Famicom and Disk System games.
    Fceumm,
    /// slotPlus (GKD): snes9x, the SNES shelf's default where there is speed to spare.
    Snes9x,
    /// slotPlus: snes9x2010, lighter, the SNES board's second socket (and the default on
    /// slower handhelds, if the shelf comes to them).
    Snes9x2010,
    /// slotPlus (GKD): arqN64, the Nintendo 64 shelf's core.
    ArqN64,
    /// slotPlus (GKD): PicoDrive, for the Master System, Genesis and 32X shelves.
    PicoDrive,
    /// slotPlus (GKD): arqSNES, tried as the SNES board's second socket (2026-12-16) and
    /// backlogged by the user the same day (its chip firmware files made for a poor
    /// experience). Known by name; runs nothing and isn't packaged.
    ArqSnes,
    /// slotPlus 3.4: PokeDaisy over DSperate, for the PokeDaisy shelf's DS games.
    PokedaisyNds,
}

impl Core {
    pub const ALL: [Core; 22] = [
        Core::Mgba,
        Core::Gpsp,
        Core::Armgba,
        Core::Gambatte,
        Core::Cygne,
        Core::Lynx,
        Core::Gearsystem,
        Core::Ngp,
        Core::Pce,
        Core::Fceumm,
        Core::Snes9x,
        Core::Snes9x2010,
        Core::ArqN64,
        Core::PicoDrive,
        Core::ArqSnes,
        Core::Dsperate,
        Core::Pokemini,
        Core::PokedaisyGba,
        Core::PokedaisyGbc,
        Core::PokedaisyNds,
        Core::Fake08,
        Core::Pico8,
    ];

    /// slotPlus 3.3: every core in the order of its number (`index`), for lists looked up
    /// by it. `ALL` is in the picker's order, which no longer matches since armGBA came in
    /// last with a number of its own and sits beside gpSP.
    pub const BY_INDEX: [Core; 23] = [
        Core::Mgba,
        Core::Gpsp,
        Core::Gambatte,
        Core::Cygne,
        Core::Lynx,
        Core::Gearsystem,
        Core::Ngp,
        Core::Pce,
        Core::Pokemini,
        Core::PokedaisyGba,
        Core::PokedaisyGbc,
        Core::Dsperate,
        Core::Music,
        Core::Armgba,
        Core::Fake08,
        Core::Pico8,
        Core::Fceumm,
        Core::Snes9x,
        Core::Snes9x2010,
        Core::ArqN64,
        Core::PicoDrive,
        Core::ArqSnes,
        Core::PokedaisyNds,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Core::Mgba => "mgba",
            Core::Gpsp => "gpsp",
            Core::Gambatte => "gambatte",
            Core::Cygne => "cygne",
            Core::Lynx => "lynx",
            Core::Gearsystem => "gearsystem",
            Core::Ngp => "ngp",
            Core::Pce => "pce",
            Core::Pokemini => "pokemini",
            Core::PokedaisyGba => "pokedaisy_gba",
            Core::PokedaisyGbc => "pokedaisy_gbc",
            Core::Dsperate => "dsperate",
            Core::Music => "music",
            Core::Armgba => "armgba",
            Core::Fake08 => "fake08",
            Core::Pico8 => "pico8",
            Core::Fceumm => "fceumm",
            Core::Snes9x => "snes9x",
            Core::Snes9x2010 => "snes9x2010",
            Core::ArqSnes => "arqsnes",
            Core::ArqN64 => "arqn64",
            Core::PicoDrive => "picodrive",
            Core::PokedaisyNds => "pokedaisy_ds",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            Core::Mgba => "mGBA",
            Core::Gpsp => "gpSP",
            Core::Gambatte => "Gambatte",
            Core::Cygne => "Beetle Cygne",
            Core::Lynx => "Beetle Lynx",
            Core::Gearsystem => "Gearsystem",
            Core::Ngp => "Beetle NeoPop",
            Core::Pce => "Beetle PCE Fast",
            Core::Pokemini => "PokeMini",
            Core::PokedaisyGba | Core::PokedaisyGbc | Core::PokedaisyNds => "PokeDaisy",
            Core::Dsperate => "DSperate",
            Core::Music => "slotPlus Music",
            Core::Armgba => "armGBA",
            Core::Fake08 => "fake-08",
            Core::Pico8 => "PICO-8",
            Core::Fceumm => "FCEUmm",
            Core::Snes9x => "Snes9x",
            Core::Snes9x2010 => "Snes9x 2010",
            Core::ArqSnes => "arqSNES",
            Core::ArqN64 => "arqN64",
            Core::PicoDrive => "PicoDrive",
        }
    }

    pub fn parse(s: &str) -> Option<Core> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mgba" => Some(Core::Mgba),
            "gpsp" => Some(Core::Gpsp),
            "gambatte" => Some(Core::Gambatte),
            "cygne" => Some(Core::Cygne),
            "lynx" => Some(Core::Lynx),
            "gearsystem" => Some(Core::Gearsystem),
            "ngp" => Some(Core::Ngp),
            "pce" => Some(Core::Pce),
            "pokemini" => Some(Core::Pokemini),
            "pokedaisy_gba" => Some(Core::PokedaisyGba),
            "pokedaisy_gbc" => Some(Core::PokedaisyGbc),
            "dsperate" => Some(Core::Dsperate),
            "music" => Some(Core::Music),
            "armgba" => Some(Core::Armgba),
            "fake08" => Some(Core::Fake08),
            "pico8" => Some(Core::Pico8),
            "fceumm" => Some(Core::Fceumm),
            "snes9x" => Some(Core::Snes9x),
            "snes9x2010" => Some(Core::Snes9x2010),
            "arqsnes" => Some(Core::ArqSnes),
            "arqn64" => Some(Core::ArqN64),
            "picodrive" => Some(Core::PicoDrive),
            "pokedaisy_ds" => Some(Core::PokedaisyNds),
            _ => None,
        }
    }

    pub fn runs(self, platform: Platform) -> bool {
        match self {
            #[cfg(feature = "nds")]
            _ if platform == Platform::Nds => self == Core::Dsperate,
            Core::Mgba => matches!(
                platform,
                Platform::Gba | Platform::Gbav | Platform::Gb | Platform::Gbc
            ),
            Core::Gpsp => platform.hardware() == Platform::Gba && !platform.is_pokedaisy(),
            // slotPlus 3.3: armGBA has a Game Boy core of its own (arqGB) beside its GBA one.
            Core::Armgba => matches!(
                platform,
                Platform::Gba | Platform::Gbav | Platform::Gb | Platform::Gbc
            ),
            Core::Gambatte => matches!(platform, Platform::Gb | Platform::Gbc),
            Core::Cygne => platform == Platform::Ws,
            Core::Lynx => platform == Platform::Lynx,
            // slotPlus (GKD): and the Master System, beside PicoDrive.
            Core::Gearsystem => matches!(platform, Platform::Gg | Platform::Sms),
            Core::Ngp => platform == Platform::Ngp,
            Core::Pce => platform == Platform::Tg16,
            Core::Fceumm => platform == Platform::Nes,
            Core::Snes9x | Core::Snes9x2010 => platform == Platform::Snes,
            // slotPlus (GKD): backlogged (the user, 2026-12-16): a game set to it plays on
            // the shelf's default.
            Core::ArqSnes => false,
            Core::ArqN64 => platform == Platform::N64,
            Core::PicoDrive => matches!(platform, Platform::Sms | Platform::Md | Platform::Sega32x),
            Core::Dsperate => platform == Platform::Nds,
            Core::Pokemini => platform == Platform::Pm,
            Core::PokedaisyGba => platform == Platform::PdGba,
            Core::PokedaisyGbc => matches!(platform, Platform::PdGb | Platform::PdGbc),
            Core::PokedaisyNds => platform == Platform::PdNds,
            Core::Fake08 | Core::Pico8 => platform == Platform::Pico8,
            Core::Music => false,
        }
    }

    /// slotPlus 3.4: whether it's DSperate underneath (the DS shelf's, or PokeDaisy's DS core),
    /// so DS games' thread layout, speed and a frame ahead apply to it.
    pub fn is_dsperate(self) -> bool {
        matches!(self, Core::Dsperate | Core::PokedaisyNds)
    }

    /// slotPlus 3.3: whether games played on it have save states: not on the player's own
    /// PICO-8, which slot steps aside for.
    pub fn keeps_states(self) -> bool {
        self != Core::Pico8
    }

    pub fn pair(platform: Platform) -> [Core; 2] {
        match platform {
            Platform::Gba | Platform::Gbav => [Core::Mgba, Core::Gpsp],
            Platform::Gb | Platform::Gbc => [Core::Mgba, Core::Gambatte],
            // slotPlus 3.3: fake-08, or the player's own PICO-8 when it's on the card.
            Platform::Pico8 => [Core::Fake08, Core::Pico8],
            // slotPlus (GKD): snes9x and the lighter snes9x2010.
            Platform::Snes => [Core::Snes9x, Core::Snes9x2010],
            // slotPlus (GKD): the Master System on PicoDrive (as plorpOS) or Gearsystem.
            Platform::Sms => [Core::PicoDrive, Core::Gearsystem],
            // slotPlus: one core, so both sockets hold it.
            other => [Core::default_for(other); 2],
        }
    }

    /// slotPlus 3.3: the cores on a cart's board, in the board's order. A Game Boy
    /// Advance cart's has three, in a triangle: mGBA bottom left, armGBA at the top and
    /// gpSP bottom right; a Game Boy or Game Boy Color cart's three are mGBA, armGBA and
    /// Gambatte. Every other cart's is `pair`'s two.
    pub fn board(platform: Platform) -> Vec<Core> {
        match platform {
            Platform::Gba | Platform::Gbav => vec![Core::Mgba, Core::Armgba, Core::Gpsp],
            Platform::Gb | Platform::Gbc => vec![Core::Mgba, Core::Armgba, Core::Gambatte],
            other => Core::pair(other).to_vec(),
        }
    }

    /// slotPlus: the cores that run a platform, in the picker's order.
    pub fn choices(platform: Platform) -> Vec<Core> {
        Core::ALL.into_iter().filter(|c| c.runs(platform)).collect()
    }

    /// slotPlus: a game's core when nothing is chosen. The Game Boy family's is the
    /// card's choice (see `core_for_platform`); this is mGBA for them.
    pub fn default_for(platform: Platform) -> Core {
        match platform {
            Platform::Gba | Platform::Gb | Platform::Gbc | Platform::Gbav => Core::Mgba,
            Platform::Ws => Core::Cygne,
            Platform::Lynx => Core::Lynx,
            Platform::Gg => Core::Gearsystem,
            Platform::Ngp => Core::Ngp,
            Platform::Tg16 => Core::Pce,
            Platform::Nes => Core::Fceumm,
            Platform::Snes => Core::Snes9x,
            Platform::N64 => Core::ArqN64,
            Platform::Sms | Platform::Md | Platform::Sega32x => Core::PicoDrive,
            Platform::Pm => Core::Pokemini,
            Platform::PdGba => Core::PokedaisyGba,
            Platform::PdGb | Platform::PdGbc => Core::PokedaisyGbc,
            Platform::PdNds => Core::PokedaisyNds,
            Platform::Nds => Core::Dsperate,
            Platform::Pico8 => Core::Fake08,
        }
    }
}

pub fn read_selected_cores(root: &Path) -> HashMap<String, Core> {
    crate::ini::read(root, SELECTED_CORE_FILE)
        .into_iter()
        // slotPlus 3.3: not a system's default (`GBA/*`).
        .filter(|(key, _)| !key.ends_with("/*"))
        .filter_map(|(stem, name)| Core::parse(&name).map(|core| (stem, core)))
        .collect()
}

pub fn core_for_platform(root: &Path, stem: &str, platform: Platform, gb_core: Core) -> Core {
    let core = chosen_core(root, stem, platform, gb_core);
    // slotPlus (GKD): a Satellaview memory pack always plays on Snes9x, which starts the
    // pack's game. arqSNES puts it in the BS-X cartridge as the console did, and starts
    // that instead (the user, 2026-12-16).
    if core == Core::ArqSnes && is_memory_pack(root, stem, platform) {
        return Core::Snes9x;
    }
    core
}

/// slotPlus (GKD): whether a game is a Satellaview memory pack: an SNES game whose file is a
/// `.bs`.
pub fn is_memory_pack(root: &Path, stem: &str, platform: Platform) -> bool {
    platform == Platform::Snes
        && root
            .join("Games")
            .join(platform.dir_name())
            .join(format!("{stem}.bs"))
            .is_file()
}

fn chosen_core(root: &Path, stem: &str, platform: Platform, gb_core: Core) -> Core {
    let mut lines = crate::ini::read(root, SELECTED_CORE_FILE);
    lines
        .remove(&core_key(platform, stem))
        .or_else(|| lines.remove(stem))
        .as_deref()
        .and_then(Core::parse)
        .filter(|core| core.runs(platform))
        // slotPlus 3.3: a cart left on the player's own PICO-8 plays on fake-08 once that's gone.
        .filter(|core| *core != Core::Pico8 || crate::pico8::native(root).is_some())
        // slotPlus 3.3: the system's own default, from Settings → Play → Default Cores.
        .or_else(|| system_default(&lines, root, platform))
        .unwrap_or_else(|| match platform {
            Platform::Gb | Platform::Gbc if gb_core.runs(platform) => gb_core,
            other => Core::default_for(other),
        })
}

pub fn write_selected_core(
    root: &Path,
    platform: Platform,
    stem: &str,
    core: Core,
) -> std::io::Result<()> {
    let path = root.join(SELECTED_CORE_FILE);
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let bare = crate::ini::set(&existing, stem, None)?;
    let out = crate::ini::set(&bare, &core_key(platform, stem), Some(core.as_str()))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    crate::atomic::atomic_write(&path, out.as_bytes())
}

/// slotPlus 3.3: the key a system's default core is kept under in `selected_core.txt`, beside
/// its carts' own: `GBA/*` (no file on the card can be named `*`).
fn default_key(platform: Platform) -> String {
    core_key(platform, "*")
}

fn system_default(
    lines: &HashMap<String, String>,
    root: &Path,
    platform: Platform,
) -> Option<Core> {
    lines
        .get(&default_key(platform))
        .and_then(|name| Core::parse(name))
        .filter(|core| core.runs(platform))
        .filter(|core| *core != Core::Pico8 || crate::pico8::native(root).is_some())
}

/// slotPlus 3.3: the core a system's carts play on when none has been picked for one, if the
/// player has set one (Settings → Play → Default Cores).
pub fn default_core(root: &Path, platform: Platform) -> Option<Core> {
    system_default(&crate::ini::read(root, SELECTED_CORE_FILE), root, platform)
}

/// slotPlus 3.3: one core for a whole system, now and later: it becomes the system's default,
/// and every cart of that system picked one at a time (`stems`, and any other entry under the
/// system's folder) gives its own choice up for it.
pub fn write_default_core(
    root: &Path,
    platform: Platform,
    core: Core,
    stems: &[&str],
) -> std::io::Result<()> {
    let path = root.join(SELECTED_CORE_FILE);
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let prefix = core_key(platform, "");
    let mut out = existing.clone();
    for (key, _) in crate::ini::parse(&existing) {
        if key.starts_with(&prefix) {
            out = crate::ini::set(&out, &key, None)?;
        }
    }
    for stem in stems {
        out = crate::ini::set(&out, stem, None)?;
    }
    out = crate::ini::set(&out, &default_key(platform), Some(core.as_str()))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    crate::atomic::atomic_write(&path, out.as_bytes())
}

fn core_key(platform: Platform, stem: &str) -> String {
    format!("{}/{stem}", platform.dir_name())
}

#[cfg(test)]
mod by_index_tests {
    use super::*;

    #[test]
    fn by_index_holds_every_core_at_its_own_number() {
        for (i, c) in Core::BY_INDEX.iter().enumerate() {
            assert_eq!(c.index(), i, "{c:?}");
        }
        for c in Core::ALL {
            assert!(Core::BY_INDEX.contains(&c));
        }
    }

    #[test]
    fn a_gba_board_and_a_game_boy_board_have_three_cores_each() {
        assert_eq!(
            Core::board(Platform::Gba),
            [Core::Mgba, Core::Armgba, Core::Gpsp]
        );
        assert_eq!(
            Core::board(Platform::Gbc),
            [Core::Mgba, Core::Armgba, Core::Gambatte]
        );
        assert_eq!(
            Core::choices(Platform::Gb),
            [Core::Mgba, Core::Armgba, Core::Gambatte]
        );
        assert!(Core::Armgba.runs(Platform::Gba));
        assert!(!Core::Armgba.runs(Platform::PdGba));
        assert!(Core::Armgba.runs(Platform::Gb));
        assert!(Core::Armgba.runs(Platform::Gbc));
        assert!(!Core::Armgba.runs(Platform::PdGb));
        assert_eq!(Core::parse("armgba"), Some(Core::Armgba));
    }
}
