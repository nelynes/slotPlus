use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Platform {
    #[default]
    Gba,
    Gb,
    Gbc,
    Gbav,
    Ws,
    /// The Pokémon mini: a black-and-white screen of 96x64.
    Pm,
    Lynx,
    #[cfg(feature = "nds")]
    Nds,
}

impl Platform {
    #[cfg(not(feature = "nds"))]
    pub const ALL: [Platform; 7] = [
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Ws,
        Platform::Pm,
        Platform::Lynx,
    ];
    #[cfg(feature = "nds")]
    pub const ALL: [Platform; 8] = [
        Platform::Nds,
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Ws,
        Platform::Pm,
        Platform::Lynx,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Platform::Gba => "Game Boy Advance",
            Platform::Gb => "Game Boy",
            Platform::Gbc => "Game Boy Color",
            Platform::Gbav => "Game Boy Advance Video",
            Platform::Ws => "WonderSwan",
            Platform::Pm => "Pokémon mini",
            Platform::Lynx => "Atari Lynx",
            #[cfg(feature = "nds")]
            Platform::Nds => "Nintendo DS",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Platform::Gba => "GBA",
            Platform::Gb => "GB",
            Platform::Gbc => "GBC",
            Platform::Gbav => "GBAV",
            Platform::Ws => "WS",
            Platform::Pm => "PokeMini",
            Platform::Lynx => "Lynx",
            #[cfg(feature = "nds")]
            Platform::Nds => "NDS",
        }
    }

    pub fn hardware(self) -> Platform {
        match self {
            Platform::Gbav => Platform::Gba,
            p => p,
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Platform::Gba | Platform::Gbav => &["gba"],
            Platform::Gb | Platform::Gbc => &["gb", "gbc"],
            Platform::Ws => &["ws", "wsc"],
            Platform::Pm => &["min"],
            Platform::Lynx => &["lnx", "lyx"],
            #[cfg(feature = "nds")]
            Platform::Nds => &["nds"],
        }
    }

    pub fn picture(self) -> (u32, u32) {
        match self {
            Platform::Gba | Platform::Gbav => (240, 160),
            Platform::Gb | Platform::Gbc => (160, 144),
            Platform::Ws => (224, 144),
            Platform::Pm => (96, 64),
            Platform::Lynx => (160, 102),
            #[cfg(feature = "nds")]
            Platform::Nds => (256, 192),
        }
    }

    /// The buffer the core's picture is centred in. A WonderSwan or Lynx game can be turned on
    /// its side, so its buffer holds the picture either way up.
    pub fn buffer(self) -> (u32, u32) {
        match self {
            Platform::Ws => (224, 224),
            Platform::Lynx => (160, 160),
            _ => (240, 160),
        }
    }

    pub fn accepts(self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                self.extensions()
                    .iter()
                    .any(|k| ext.eq_ignore_ascii_case(k))
            })
    }
}
