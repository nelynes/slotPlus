//! slotPlus 3.3 (#44): games that link with each other though they're different carts, as on
//! hardware: the Pokémon games of a generation (and Game Boy Gen 1 with Gen 2, through Gold,
//! Silver and Crystal's Time Capsule). They link on armGBA's Separate link, where each handheld
//! runs only its own game and save and only what the games send over the cable crosses.
//!
//! An armGBA invite for such a game carries its family's tag where a same-cart invite carries
//! the game's CRC, and a joiner answers with any game of the family.

use slot_store::Platform;

use crate::link_kind::LinkKind;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Family {
    /// Ruby, Sapphire, Emerald, FireRed and LeafGreen.
    PokemonGba = 1,
    /// Red, Blue, Green and Yellow; Gold, Silver and Crystal.
    PokemonGb = 2,
}

/// The tag's top half: "LF", link family. A ROM's CRC landing on one of these is a one in
/// two billion chance, and only matters for an armGBA invite of the same system.
const TAG: u32 = 0x4C46_0000;

/// Gen 3's game codes, the first three letters.
const GEN3: [&str; 5] = ["AXV", "AXP", "BPE", "BPR", "BPG"];
/// Gen 3's games with the Wireless Adapter: Emerald, FireRed and LeafGreen. Ruby and Sapphire
/// trade only by cable.
const GEN3_WIRELESS: [&str; 3] = ["BPE", "BPR", "BPG"];
/// The Game Boy games' header titles, as they start.
const GB_TITLES: [&str; 7] = [
    "POKEMON RED",
    "POKEMON BLUE",
    "POKEMON GREEN",
    "POKEMON YELLOW",
    "POKEMON_GLD",
    "POKEMON_SLV",
    "PM_CRYSTAL",
];

impl Family {
    pub fn tag(self) -> u32 {
        TAG | self as u32
    }

    pub fn from_tag(crc: u32) -> Option<Family> {
        match crc {
            c if c == Family::PokemonGba.tag() => Some(Family::PokemonGba),
            c if c == Family::PokemonGb.tag() => Some(Family::PokemonGb),
            _ => None,
        }
    }

    /// The family of a cart, from its header: a GBA cart's game code, a Game Boy cart's title.
    pub fn of(platform: Platform, code: &str, title: &str) -> Option<Family> {
        match platform.hardware() {
            Platform::Gba => GEN3
                .iter()
                .any(|p| code.starts_with(p))
                .then_some(Family::PokemonGba),
            Platform::Gb | Platform::Gbc => GB_TITLES
                .iter()
                .any(|t| title.starts_with(t))
                .then_some(Family::PokemonGb),
            _ => None,
        }
    }

    /// Whether a game of the family can take a link of this kind: Ruby and Sapphire have no
    /// Wireless Adapter.
    pub fn takes(self, code: &str, kind: LinkKind) -> bool {
        match (self, kind) {
            (Family::PokemonGba, LinkKind::Wireless) => {
                GEN3_WIRELESS.iter().any(|p| code.starts_with(p))
            }
            _ => true,
        }
    }

    /// The systems its games are on, for a search of the card.
    pub fn platforms(self) -> &'static [Platform] {
        match self {
            Family::PokemonGba => &[Platform::Gba],
            Family::PokemonGb => &[Platform::Gb, Platform::Gbc],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generations_are_told_by_their_headers() {
        for code in ["AXVE", "AXPE", "BPEE", "BPRE", "BPGE", "BPEJ"] {
            assert_eq!(
                Family::of(Platform::Gba, code, "POKEMON"),
                Some(Family::PokemonGba)
            );
        }
        assert_eq!(Family::of(Platform::Gba, "AMKE", "MARIOKART"), None);
        for title in [
            "POKEMON RED",
            "POKEMON YELLOW",
            "POKEMON_GLDAAUE",
            "PM_CRYSTAL",
        ] {
            assert_eq!(
                Family::of(Platform::Gbc, "", title),
                Some(Family::PokemonGb),
                "{title}"
            );
        }
        assert_eq!(Family::of(Platform::Gb, "", "POKEMON PINBALL"), None);
        assert_eq!(Family::of(Platform::Gb, "", "TETRIS"), None);
    }

    #[test]
    fn a_tag_comes_back_as_its_family() {
        for f in [Family::PokemonGba, Family::PokemonGb] {
            assert_eq!(Family::from_tag(f.tag()), Some(f));
        }
        assert_eq!(Family::from_tag(0x1234_5678), None);
    }

    #[test]
    fn ruby_and_sapphire_take_only_the_cable() {
        let gen3 = Family::PokemonGba;
        assert!(gen3.takes("AXVE", LinkKind::Cable));
        assert!(!gen3.takes("AXVE", LinkKind::Wireless));
        assert!(gen3.takes("BPEE", LinkKind::Wireless));
        assert!(Family::PokemonGb.takes("", LinkKind::Cable));
    }
}
