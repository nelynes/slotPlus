//! slotPlus (GKD): what the NES shelf knows of a game from its file: which of the three
//! media it came on, and the few carts that came in a shell of their own colour.

use std::path::Path;

/// What a game on the NES shelf came on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Media {
    /// A grey NES Game Pak.
    Nes,
    /// A Famicom cassette: a `.nes` whose name carries a Japan region tag.
    Famicom,
    /// A Famicom Disk System disk card: any `.fds`.
    Disk,
}

/// The media a game came on, from its file name alone: `.fds` is a disk; a name tagged
/// `(Japan)` (alone or among other regions' names, but not beside `USA` or `World`), or the
/// older `(J)`, is a Famicom cassette; anything else is an NES Game Pak.
pub fn media_of(rom: &Path) -> Media {
    let ext = rom.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ext.eq_ignore_ascii_case("fds") {
        return Media::Disk;
    }
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    match japanese(stem) {
        true => Media::Famicom,
        false => Media::Nes,
    }
}

/// Whether any bracketed tag in the name places the game in Japan and not also in the West.
fn japanese(stem: &str) -> bool {
    stem.split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .any(|tag| {
            let regions: Vec<&str> = tag.split(',').map(str::trim).collect();
            let japan = regions.iter().any(|r| matches!(*r, "Japan" | "J" | "JP"));
            let west = regions
                .iter()
                .any(|r| matches!(*r, "USA" | "World" | "Europe" | "U" | "E"));
            japan && !west
        })
}

/// Whether an NES game came in a gold Game Pak: The Legend of Zelda and Zelda II: The
/// Adventure of Link, outside Japan (there both were disks).
pub fn gold_pak(rom: &Path) -> bool {
    if media_of(rom) != Media::Nes {
        return false;
    }
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let name = stem
        .split('(')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        "legend of zelda, the"
            | "the legend of zelda"
            | "legend of zelda"
            | "zelda ii - the adventure of link"
            | "zelda ii: the adventure of link"
            | "zelda ii the adventure of link"
            | "zelda 2 - the adventure of link"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(name: &str) -> Media {
        media_of(Path::new(name))
    }

    #[test]
    fn a_games_media_is_read_from_its_file_name() {
        assert_eq!(media("Super Mario Bros. (World).nes"), Media::Nes);
        assert_eq!(media("Mega Man 2 (USA).nes"), Media::Nes);
        assert_eq!(media("Kirby's Adventure (Europe).nes"), Media::Nes);
        assert_eq!(media("homebrew.nes"), Media::Nes);
        assert_eq!(
            media("Rockman 2 - Dr. Wily no Nazo (Japan).nes"),
            Media::Famicom
        );
        assert_eq!(media("Gimmick! (Japan) (En).nes"), Media::Famicom);
        assert_eq!(media("Akumajou Densetsu (J).nes"), Media::Famicom);
        assert_eq!(media("Some Game (Japan, Korea).nes"), Media::Famicom);
        assert_eq!(
            media("Tetris (Japan, USA).nes"),
            Media::Nes,
            "sold in the West too"
        );
        assert_eq!(media("Zelda no Densetsu (Japan).fds"), Media::Disk);
        assert_eq!(media("Metroid (Japan) (Rev 1).FDS"), Media::Disk);
        assert_eq!(
            media("Japan Cup (USA).nes"),
            Media::Nes,
            "the word alone in a title"
        );
    }

    #[test]
    fn the_two_zeldas_came_in_gold_outside_japan() {
        let gold = |name: &str| gold_pak(Path::new(name));
        assert!(gold("Legend of Zelda, The (USA).nes"));
        assert!(gold("Legend of Zelda, The (USA) (Rev 1).nes"));
        assert!(gold("Zelda II - The Adventure of Link (USA).nes"));
        assert!(gold("Legend of Zelda, The (Europe) (Rev 1).nes"));
        assert!(!gold("Legend of Zelda, The - A Link to the Past (USA).nes"));
        assert!(!gold(
            "Zelda no Densetsu 1 - The Hyrule Fantasy (Japan).nes"
        ));
        assert!(!gold("Zelda no Densetsu (Japan).fds"));
        assert!(!gold("Super Mario Bros. (World).nes"));
    }
}
