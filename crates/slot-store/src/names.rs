//! slotPlus 3.4: names the player gave carts on the handheld. A name changes only what the
//! cart is called on the shelf and where it sorts; the game's file, its save and everything
//! else keyed by the file's name stay as they are. Kept one a line in `Config/cart_names.txt`:
//! the game's path from the card's root, a tab, then its name.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

pub const NAMES_FILE: &str = "Config/cart_names.txt";

/// Every card's names seen this run, by the game's full path.
static NAMES: RwLock<Option<HashMap<PathBuf, String>>> = RwLock::new(None);

fn read(root: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(root.join(NAMES_FILE))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (path, name) = line.split_once('\t')?;
            let name = name.trim();
            (!path.is_empty() && !name.is_empty()).then(|| (path.to_string(), name.to_string()))
        })
        .collect()
}

fn relative(root: &Path, rom: &Path) -> Option<String> {
    let rel = rom.strip_prefix(root).ok()?;
    let parts: Vec<_> = rel
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Read the card's names (on each scan), in place of what was known of this card before.
pub fn load(root: &Path) {
    let mut names = NAMES.write().unwrap_or_else(|e| e.into_inner());
    let map = names.get_or_insert_with(HashMap::new);
    map.retain(|path, _| !path.starts_with(root));
    for (rel, name) in read(root) {
        map.insert(root.join(rel), name);
    }
}

/// The name the player gave the game at `rom`, if any.
pub fn name_of(rom: &Path) -> Option<String> {
    let names = NAMES.read().unwrap_or_else(|e| e.into_inner());
    names.as_ref()?.get(rom).cloned()
}

/// Give the game at `rom` a name, or (`None`) take its name away.
pub fn set(root: &Path, rom: &Path, name: Option<&str>) -> io::Result<()> {
    let rel = relative(root, rom).ok_or_else(|| io::Error::other("not on the card"))?;
    let name = name.map(str::trim).filter(|n| !n.is_empty());
    let mut all: Vec<(String, String)> =
        read(root).into_iter().filter(|(p, _)| *p != rel).collect();
    if let Some(name) = name {
        all.push((rel, name.replace(['\t', '\n', '\r'], " ")));
    }
    all.sort();
    let path = root.join(NAMES_FILE);
    if all.is_empty() {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    } else {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text: String = all.iter().map(|(p, n)| format!("{p}\t{n}\n")).collect();
        crate::atomic_write(&path, text.as_bytes())?;
    }
    load(root);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_kept_on_the_card_and_taken_away_again() {
        let dir = tempfile::tempdir().unwrap();
        let rom = dir
            .path()
            .join("Games/GBA/Pokemon - Emerald Version (USA, Europe).gba");
        assert_eq!(name_of(&rom), None);
        set(dir.path(), &rom, Some("  Emerald  ")).unwrap();
        assert_eq!(name_of(&rom).as_deref(), Some("Emerald"));
        let text = std::fs::read_to_string(dir.path().join(NAMES_FILE)).unwrap();
        assert_eq!(
            text,
            "Games/GBA/Pokemon - Emerald Version (USA, Europe).gba\tEmerald\n"
        );
        set(dir.path(), &rom, Some("")).unwrap();
        assert_eq!(name_of(&rom), None);
        assert!(!dir.path().join(NAMES_FILE).exists());
    }

    #[test]
    fn loading_a_card_reads_what_is_on_it() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("Config")).unwrap();
        std::fs::write(
            dir.path().join(NAMES_FILE),
            "Games/GB/Tetris.gb\tBlocks\nbroken line\n",
        )
        .unwrap();
        load(dir.path());
        assert_eq!(
            name_of(&dir.path().join("Games/GB/Tetris.gb")).as_deref(),
            Some("Blocks")
        );
    }
}
