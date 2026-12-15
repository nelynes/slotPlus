//! slotPlus (GKD): what the Genesis shelf knows of a game from its file: which of its two
//! cart shapes it came in.

use std::path::Path;

/// Regions whose carts were Japan's Mega Drive shape, with the ribbed ears.
const JAPANESE: [&str; 6] = ["Japan", "J", "JP", "Asia", "Korea", "Taiwan"];
/// Regions whose carts were the Genesis shape (Europe's Mega Drive shared it); a name that
/// also lists one of these is a Genesis cart.
const WESTERN: [&str; 9] = [
    "USA",
    "U",
    "US",
    "World",
    "Europe",
    "E",
    "EU",
    "Brazil",
    "Australia",
];

/// Whether a game came in Japan's Mega Drive cart, from its file name alone: one of its
/// bracketed region lists is Japan's or Asia's and not also the USA's or Europe's.
pub fn is_japanese(rom: &Path) -> bool {
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    stem.split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .any(|tag| {
            let regions: Vec<&str> = tag.split(',').map(str::trim).collect();
            regions.iter().any(|r| JAPANESE.contains(r))
                && !regions.iter().any(|r| WESTERN.contains(r))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_games_region_picks_its_cart() {
        assert!(is_japanese(Path::new("Alien Soldier (Japan).md")));
        assert!(is_japanese(Path::new(
            "Some Game (Japan, Korea) (Rev A).md"
        )));
        assert!(!is_japanese(Path::new("Some Game (USA).md")));
        assert!(!is_japanese(Path::new("Some Game (Europe).md")));
        assert!(!is_japanese(Path::new("Some Game (Japan, USA).md")));
        assert!(!is_japanese(Path::new("Some Game (World).md")));
        assert!(!is_japanese(Path::new("Some Game.md")));
    }
}
