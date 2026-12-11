const NAMES: [&str; 48] = [
    "Grayscale",
    "DMG Green",
    "GB Pocket",
    "GB Light",
    "GBC Brown ↑",
    "GBC Red ↑A",
    "GBC Dark Brown ↑B",
    "GBC Pale Yellow ↓",
    "GBC Orange ↓A",
    "GBC Yellow ↓B",
    "GBC Blue ←",
    "GBC Dark Blue ←A",
    "GBC Gray ←B",
    "GBC Green →",
    "GBC Dark Green →A",
    "GBC Reverse →B",
    "SGB 1-A",
    "SGB 1-B",
    "SGB 1-C",
    "SGB 1-D",
    "SGB 1-E",
    "SGB 1-F",
    "SGB 1-G",
    "SGB 1-H",
    "SGB 2-A",
    "SGB 2-B",
    "SGB 2-C",
    "SGB 2-D",
    "SGB 2-E",
    "SGB 2-F",
    "SGB 2-G",
    "SGB 2-H",
    "SGB 3-A",
    "SGB 3-B",
    "SGB 3-C",
    "SGB 3-D",
    "SGB 3-E",
    "SGB 3-F",
    "SGB 3-G",
    "SGB 3-H",
    "SGB 4-A",
    "SGB 4-B",
    "SGB 4-C",
    "SGB 4-D",
    "SGB 4-E",
    "SGB 4-F",
    "SGB 4-G",
    "SGB 4-H",
];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct GbPalette(u8);

impl GbPalette {
    pub const COUNT: usize = NAMES.len();
    pub const DEFAULT: GbPalette = GbPalette(1);

    pub fn all() -> impl Iterator<Item = GbPalette> {
        (0..Self::COUNT as u8).map(GbPalette)
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }

    pub fn core_name(self) -> &'static str {
        NAMES[self.index()]
    }

    pub fn gambatte_name(self) -> &'static str {
        const GBC: [&str; 12] = [
            "GBC - Brown",
            "GBC - Red",
            "GBC - Dark Brown",
            "GBC - Pastel Mix",
            "GBC - Orange",
            "GBC - Yellow",
            "GBC - Blue",
            "GBC - Dark Blue",
            "GBC - Grayscale",
            "GBC - Green",
            "GBC - Dark Green",
            "GBC - Inverted",
        ];
        const SGB: [&str; 32] = [
            "SGB - 1A", "SGB - 1B", "SGB - 1C", "SGB - 1D", "SGB - 1E", "SGB - 1F", "SGB - 1G",
            "SGB - 1H", "SGB - 2A", "SGB - 2B", "SGB - 2C", "SGB - 2D", "SGB - 2E", "SGB - 2F",
            "SGB - 2G", "SGB - 2H", "SGB - 3A", "SGB - 3B", "SGB - 3C", "SGB - 3D", "SGB - 3E",
            "SGB - 3F", "SGB - 3G", "SGB - 3H", "SGB - 4A", "SGB - 4B", "SGB - 4C", "SGB - 4D",
            "SGB - 4E", "SGB - 4F", "SGB - 4G", "SGB - 4H",
        ];
        match self.index() {
            0 => "GBC - Grayscale",
            1 => "GB - DMG",
            2 => "GB - Pocket",
            3 => "GB - Light",
            i @ 4..=15 => GBC[i - 4],
            i => SGB[i - 16],
        }
    }

    pub fn label(self) -> &'static str {
        let name = self.core_name();
        match name.find(['↑', '↓', '←', '→']) {
            Some(at) => name[..at].trim_end(),
            None => name,
        }
    }

    pub fn next(self) -> GbPalette {
        GbPalette(((self.index() + 1) % Self::COUNT) as u8)
    }

    pub fn prev(self) -> GbPalette {
        GbPalette(((self.index() + Self::COUNT - 1) % Self::COUNT) as u8)
    }

    pub fn parse(name: &str) -> Option<GbPalette> {
        Self::all().find(|p| p.core_name() == name)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GbColors {
    Auto,
    /// slotPlus 3.3: a game made for the Super Game Boy runs on one (mGBA's), which colours it
    /// as the game asks; any other game, or on another core, shows as Auto.
    Sgb,
    Palette(GbPalette),
}

impl GbColors {
    /// Auto, Super Game Boy, then the palettes, the Palette row's order.
    pub fn all() -> impl Iterator<Item = GbColors> {
        [GbColors::Auto, GbColors::Sgb]
            .into_iter()
            .chain(GbPalette::all().map(GbColors::Palette))
    }

    pub const COUNT: usize = GbPalette::COUNT + 2;

    pub fn index(self) -> usize {
        match self {
            GbColors::Auto => 0,
            GbColors::Sgb => 1,
            GbColors::Palette(p) => p.index() + 2,
        }
    }

    fn at(index: usize) -> GbColors {
        match index % Self::COUNT {
            0 => GbColors::Auto,
            1 => GbColors::Sgb,
            n => GbColors::Palette(GbPalette((n - 2) as u8)),
        }
    }

    pub fn next(self) -> GbColors {
        Self::at(self.index() + 1)
    }

    pub fn prev(self) -> GbColors {
        Self::at(self.index() + Self::COUNT - 1)
    }

    /// slotPlus 3.3: the looks armGBA can give an original Game Boy game: Auto (coloured by
    /// the Game Boy Color it runs on), then Grayscale, DMG Green, GB Pocket and GB Light (an
    /// original Game Boy's or Pocket's screen), the first of `NAMES`.
    pub const ARMGBA: usize = 5;

    /// slotPlus 3.3: this choice as armGBA shows it: one of its five, or Auto for the Super
    /// Game Boy or a Game Boy Color or Super Game Boy palette it hasn't got.
    pub fn on_armgba(self) -> GbColors {
        match self {
            GbColors::Palette(p) if p.index() + 1 < Self::ARMGBA => self,
            _ => GbColors::Auto,
        }
    }

    /// slotPlus 3.3: which of armGBA's five this is, 0 for Auto.
    pub fn armgba_index(self) -> usize {
        match self.on_armgba() {
            GbColors::Palette(p) => p.index() + 1,
            _ => 0,
        }
    }

    /// slotPlus 3.3: the next or previous of armGBA's five, round and round.
    pub fn step_on_armgba(self, right: bool) -> GbColors {
        let at = self.armgba_index();
        let to = match right {
            true => (at + 1) % Self::ARMGBA,
            false => (at + Self::ARMGBA - 1) % Self::ARMGBA,
        };
        match to {
            0 => GbColors::Auto,
            n => GbColors::Palette(GbPalette((n - 1) as u8)),
        }
    }

    /// slotPlus 3.3: this choice as a game shows it that can't take the Super Game Boy (one
    /// not made for it, or on a core without one): Auto.
    pub fn without_sgb(self) -> GbColors {
        match self {
            GbColors::Sgb => GbColors::Auto,
            other => other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GbColors::Auto => "Auto",
            GbColors::Sgb => "Super Game Boy",
            GbColors::Palette(p) => p.label(),
        }
    }

    /// The name mGBA's `mgba_gb_colors` takes. The Super Game Boy starts on its own first
    /// palette, until the game sends its colours.
    pub fn core_name(self) -> &'static str {
        match self {
            GbColors::Auto => "Auto",
            GbColors::Sgb => "SGB 1-A",
            GbColors::Palette(p) => p.core_name(),
        }
    }
}
