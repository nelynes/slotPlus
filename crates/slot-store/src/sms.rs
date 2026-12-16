//! slotPlus (GKD): what the Master System shelf knows of a game from its file: whether it
//! came on a Sega Card (Japan's Sega My Card) or a cartridge.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// The most a Sega Card held: 32 KB.
pub const CARD_MAX: u64 = 32 * 1024;

/// Whether a game came on a Sega Card: a licensed release (its name lists Japan, the USA or
/// Europe; not a prototype, demo or homebrew) of 32 KB or less, the most a card held. Korea's
/// and Brazil's small games were cartridges, and so are homebrew games. Kept per file, as
/// it reads the file's size.
pub fn is_card(rom: &Path) -> bool {
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, bool>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Default::default);
    if let Some(&card) = seen.lock().ok().and_then(|s| s.get(rom).copied()).as_ref() {
        return card;
    }
    let card = licensed_card_name(rom)
        && std::fs::metadata(rom).is_ok_and(|m| m.len() > 0 && m.len() <= CARD_MAX);
    if let Ok(mut s) = seen.lock() {
        s.insert(rom.to_path_buf(), card);
    }
    card
}

/// The name half of the rule: the first bracket that names regions lists Japan, the USA or
/// Europe, and nothing marks it unreleased or homebrew.
pub fn licensed_card_name(rom: &Path) -> bool {
    const REGIONS: [&str; 8] = [
        "Japan", "USA", "Europe", "Brazil", "Korea", "Taiwan", "World", "Asia",
    ];
    const UNRELEASED: [&str; 8] = [
        "Proto",
        "Beta",
        "Demo",
        "Sample",
        "Program",
        "Unl",
        "Aftermarket",
        "Homebrew",
    ];
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if UNRELEASED.iter().any(|t| stem.contains(t)) {
        return false;
    }
    let regions = stem
        .split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .map(|tag| tag.split(',').map(str::trim).collect::<Vec<_>>())
        .find(|tags| tags.iter().any(|t| REGIONS.contains(t)));
    regions.is_some_and(|tags| {
        tags.iter()
            .any(|t| matches!(*t, "Japan" | "USA" | "Europe"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_a_small_licensed_release() {
        let d = tempfile::tempdir().unwrap();
        let write = |name: &str, size: usize| {
            let p = d.path().join(name);
            std::fs::write(&p, vec![0u8; size]).unwrap();
            p
        };
        assert!(is_card(&write(
            "Teddy Boy (USA, Europe, Brazil) (En).sms",
            32768
        )));
        assert!(is_card(&write("Hang On (Japan) (En).sms", 32768)));
        assert!(!is_card(&write(
            "Alex Kidd in Miracle World (USA, Europe).sms",
            131072
        )));
        assert!(!is_card(&write(
            "Comical Machine Gun Joe (Korea) (En).sms",
            32768
        )));
        assert!(!is_card(&write("Geraldinho (Brazil) (En).sms", 32768)));
        assert!(!is_card(&write("2048 (World).sms", 32768)));
        assert!(!is_card(&write("Grazers (World) (Proto).sms", 32768)));
        assert!(!is_card(&write("Ghost House.sms", 32768)));
    }
}
