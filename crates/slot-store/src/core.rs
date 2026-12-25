use std::collections::HashMap;
use std::path::Path;

use crate::Platform;

pub const SELECTED_CORE_FILE: &str = "Config/selected_core.txt";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Core {
    #[default]
    Mgba,
    Gpsp,
    /// armGBA, called arqGBA since its 2.2: a recompiler for the GBA with a Game Boy core beside it.
    Armgba,
    Gambatte,
    Cygne,
    Pokemini,
    Lynx,
    #[cfg(feature = "nds")]
    Dsperate,
}

impl Core {
    #[cfg(not(feature = "nds"))]
    pub const ALL: [Core; 7] = [
        Core::Mgba,
        Core::Gpsp,
        Core::Armgba,
        Core::Gambatte,
        Core::Cygne,
        Core::Pokemini,
        Core::Lynx,
    ];
    #[cfg(feature = "nds")]
    pub const ALL: [Core; 8] = [
        Core::Mgba,
        Core::Gpsp,
        Core::Armgba,
        Core::Gambatte,
        Core::Cygne,
        Core::Pokemini,
        Core::Lynx,
        Core::Dsperate,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Core::Mgba => "mgba",
            Core::Gpsp => "gpsp",
            Core::Armgba => "armgba",
            Core::Gambatte => "gambatte",
            Core::Cygne => "cygne",
            Core::Pokemini => "pokemini",
            Core::Lynx => "lynx",
            #[cfg(feature = "nds")]
            Core::Dsperate => "dsperate",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            Core::Mgba => "mGBA",
            Core::Gpsp => "gpSP",
            Core::Armgba => "armGBA",
            Core::Gambatte => "Gambatte",
            Core::Cygne => "Beetle Cygne",
            Core::Pokemini => "PokeMini",
            Core::Lynx => "Beetle Lynx",
            #[cfg(feature = "nds")]
            Core::Dsperate => "DSperate",
        }
    }

    pub fn parse(s: &str) -> Option<Core> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mgba" => Some(Core::Mgba),
            "gpsp" => Some(Core::Gpsp),
            "armgba" => Some(Core::Armgba),
            "gambatte" => Some(Core::Gambatte),
            "cygne" => Some(Core::Cygne),
            "pokemini" => Some(Core::Pokemini),
            "lynx" => Some(Core::Lynx),
            #[cfg(feature = "nds")]
            "dsperate" => Some(Core::Dsperate),
            _ => None,
        }
    }

    pub fn runs(self, platform: Platform) -> bool {
        match self {
            #[cfg(feature = "nds")]
            _ if platform == Platform::Nds => self == Core::Dsperate,
            Core::Mgba => !matches!(platform, Platform::Ws | Platform::Pm | Platform::Lynx),
            Core::Gpsp => platform.hardware() == Platform::Gba,
            Core::Armgba => matches!(
                platform,
                Platform::Gba | Platform::Gbav | Platform::Gb | Platform::Gbc
            ),
            Core::Gambatte => matches!(platform, Platform::Gb | Platform::Gbc),
            Core::Cygne => platform == Platform::Ws,
            Core::Pokemini => platform == Platform::Pm,
            Core::Lynx => platform == Platform::Lynx,
            #[cfg(feature = "nds")]
            Core::Dsperate => false,
        }
    }

    /// The cores on a cart's board, in its order. A GBA cart's three are in a triangle, bottom
    /// left, top and bottom right; a Game Boy cart's are in a row along its foot.
    pub fn board(platform: Platform) -> &'static [Core] {
        match platform {
            Platform::Gba | Platform::Gbav => &[Core::Mgba, Core::Armgba, Core::Gpsp],
            Platform::Gb | Platform::Gbc => &[Core::Mgba, Core::Armgba, Core::Gambatte],
            Platform::Ws => &[Core::Cygne],
            Platform::Pm => &[Core::Pokemini],
            Platform::Lynx => &[Core::Lynx],
            #[cfg(feature = "nds")]
            Platform::Nds => &[Core::Dsperate],
        }
    }
}

pub fn read_selected_cores(root: &Path) -> HashMap<String, Core> {
    crate::ini::read(root, SELECTED_CORE_FILE)
        .into_iter()
        .filter_map(|(stem, name)| Core::parse(&name).map(|core| (stem, core)))
        .collect()
}

pub fn core_for_platform(root: &Path, stem: &str, platform: Platform, gb_core: Core) -> Core {
    let mut lines = crate::ini::read(root, SELECTED_CORE_FILE);
    lines
        .remove(&core_key(platform, stem))
        .or_else(|| lines.remove(stem))
        .as_deref()
        .and_then(Core::parse)
        .filter(|core| core.runs(platform))
        .unwrap_or_else(|| match platform {
            Platform::Gb | Platform::Gbc if gb_core.runs(platform) => gb_core,
            Platform::Ws => Core::Cygne,
            Platform::Pm => Core::Pokemini,
            Platform::Lynx => Core::Lynx,
            #[cfg(feature = "nds")]
            Platform::Nds => Core::Dsperate,
            _ => Core::Mgba,
        })
}

pub fn write_selected_core(
    root: &Path,
    platform: Platform,
    stem: &str,
    core: Core,
) -> std::io::Result<()> {
    crate::ini::edit(root, SELECTED_CORE_FILE, |text| {
        let bare = crate::ini::set(&text, stem, None)?;
        crate::ini::set(&bare, &core_key(platform, stem), Some(core.as_str()))
    })
}

fn core_key(platform: Platform, stem: &str) -> String {
    format!("{}/{stem}", platform.dir_name())
}
