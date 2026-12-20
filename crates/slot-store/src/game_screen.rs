//! slotPlus: a game's own screen settings: the lines of the state file that shape its
//! system's picture (`slot_state::screen_keys`), kept beside the game's other choices in
//! `Config/game_screen/<system>/<game>.txt`. A game with no file follows its shelf.

use std::path::{Path, PathBuf};

use crate::Platform;

fn path(root: &Path, platform: Platform, stem: &str) -> PathBuf {
    root.join("Config")
        .join("game_screen")
        .join(platform.dir_name())
        .join(format!("{stem}.txt"))
}

/// The game's own lines, if it has any.
pub fn read(root: &Path, platform: Platform, stem: &str) -> Option<Vec<(String, String)>> {
    let text = std::fs::read_to_string(path(root, platform, stem)).ok()?;
    Some(
        text.lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

pub fn write(
    root: &Path,
    platform: Platform,
    stem: &str,
    lines: &[(String, String)],
) -> std::io::Result<()> {
    let file = path(root, platform, stem);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text: String = lines.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    crate::atomic_write(&file, text.as_bytes())
}

/// The game follows its shelf again.
pub fn forget(root: &Path, platform: Platform, stem: &str) {
    let _ = std::fs::remove_file(path(root, platform, stem));
}

/// slotPlus 3.4: a game renamed takes its own screen settings with it (`to`), and a game
/// deleted takes them away (None).
pub fn carry(root: &Path, platform: Platform, stem: &str, to: Option<&str>) {
    let from = path(root, platform, stem);
    match to {
        Some(new) if from.exists() => {
            let _ = std::fs::rename(&from, path(root, platform, new));
        }
        _ => forget(root, platform, stem),
    }
}
