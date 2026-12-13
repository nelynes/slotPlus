//! slotPlus (GKD): what the SNES shelf knows of a game from its file: which of its three
//! media it came on.

use std::path::Path;

/// What a game on the SNES shelf came on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Media {
    /// The US cart, square-cornered and lavender grey.
    Snes,
    /// The rounded light grey cart of Japan's Super Famicom, which Europe's SNES shared.
    SuperFamicom,
    /// A Satellaview memory pack: any `.bs`.
    Pack,
}

/// Regions whose carts were the rounded Super Famicom shape.
const ROUNDED: [&str; 16] = [
    "Japan", "J", "JP", "Europe", "E", "EU", "Germany", "France", "Spain", "Italy",
    "Netherlands", "Sweden", "Australia", "UK", "Scandinavia", "Asia",
];
/// Regions whose carts were the US shape; a name that also lists one of these is a US cart.
const SQUARE: [&str; 6] = ["USA", "U", "US", "World", "Canada", "Brazil"];

/// The media a game came on, from its file name alone: `.bs` is a memory pack; a name whose
/// bracketed regions are Japan's or Europe's (and not also the USA's) is a Super Famicom
/// cart; anything else is a US SNES cart.
pub fn media_of(rom: &Path) -> Media {
    let ext = rom.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ext.eq_ignore_ascii_case("bs") {
        return Media::Pack;
    }
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let rounded = stem
        .split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .any(|tag| {
            let regions: Vec<&str> = tag.split(',').map(str::trim).collect();
            regions.iter().any(|r| ROUNDED.contains(r)) && !regions.iter().any(|r| SQUARE.contains(r))
        });
    match rounded {
        true => Media::SuperFamicom,
        false => Media::Snes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(name: &str) -> Media {
        media_of(Path::new(name))
    }

    #[test]
    fn a_games_region_picks_its_cart() {
        assert_eq!(media("Super Mario World (USA).sfc"), Media::Snes);
        assert_eq!(media("Super Metroid (Japan, USA) (En).sfc"), Media::Snes);
        assert_eq!(media("Chrono Trigger.sfc"), Media::Snes);
        assert_eq!(media("Hoshi no Kirby - Super Deluxe (Japan).sfc"), Media::SuperFamicom);
        assert_eq!(media("International Superstar Soccer (Europe).sfc"), Media::SuperFamicom);
        assert_eq!(media("Lufia (Germany).sfc"), Media::SuperFamicom);
        assert_eq!(media("Mother 2 (J) [T+Eng].smc"), Media::SuperFamicom);
        assert_eq!(media("Street Fighter II (USA, Europe).sfc"), Media::Snes);
        assert_eq!(media("BS Zelda no Densetsu (Japan).bs"), Media::Pack);
    }
}
