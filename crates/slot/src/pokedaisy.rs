//! slotPlus: what slotPlus reads of PokeDaisy's own settings.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Where the PokeDaisy cores keep their settings: `pokedaisy/settings.ini` in the save
/// directory slotPlus gives them, `Saves/`. The companion's SETTINGS writes it as they change.
pub fn settings_file(root: &Path) -> PathBuf {
    crate::root::saves_dir(root)
        .join("pokedaisy")
        .join("settings.ini")
}

/// Whether the settings set FLIGHT AREA to ANYWHERE: `flightanywhere=1` (or `flyanywhere=1`,
/// as older builds wrote it). PokeDaisy's own apps pause RetroAchievements then, since flying
/// ahead could reach a set's places early.
pub fn flies_anywhere(settings: &str) -> bool {
    settings.lines().any(|line| {
        let Some((key, value)) = line.split_once('=') else {
            return false;
        };
        matches!(key.trim(), "flightanywhere" | "flyanywhere") && value.trim() == "1"
    })
}

/// slotPlus (GKD): the quick menu as a grid (`quickgrid=1`) unless a layout was already chosen.
/// The ring's icons overlap on the GKD's 800x720 canvas (the user, 2026-12-11).
pub fn grid_quick_menu_unless_chosen(root: &Path) {
    let file = settings_file(root);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let Some(text) = with_grid_quick_menu(&text) else {
        return;
    };
    let written = file
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&file, text));
    match written {
        Ok(()) => eprintln!("slot: pokedaisy: quick menu set to grid"),
        Err(e) => eprintln!("slot: pokedaisy: quick menu grid not written: {e}"),
    }
}

/// The settings with `quickgrid=1` added, or None when they already name a layout.
pub fn with_grid_quick_menu(settings: &str) -> Option<String> {
    let chosen = settings.lines().any(|line| {
        line.split_once('=')
            .is_some_and(|(k, _)| k.trim() == "quickgrid")
    });
    if chosen {
        return None;
    }
    let mut text = settings.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str("quickgrid=1\n");
    Some(text)
}

/// A check of the settings file that reads it again only when it has changed.
pub fn flying_anywhere(root: &Path) -> impl FnMut() -> bool + Send {
    let file = settings_file(root);
    let mut seen: Option<SystemTime> = None;
    let mut anywhere = false;
    move || {
        let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        if modified != seen {
            seen = modified;
            anywhere = std::fs::read_to_string(&file).is_ok_and(|text| flies_anywhere(&text));
        }
        anywhere
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quick_menu_is_made_a_grid_only_when_no_layout_was_chosen() {
        assert_eq!(with_grid_quick_menu("").as_deref(), Some("quickgrid=1\n"));
        assert_eq!(
            with_grid_quick_menu("screen=2\nzoom=1").as_deref(),
            Some("screen=2\nzoom=1\nquickgrid=1\n")
        );
        assert_eq!(
            with_grid_quick_menu("tabs=31\nquickgrid=0\nlcd=0\n"),
            None,
            "a ring kept"
        );
        assert_eq!(with_grid_quick_menu("quickgrid=1\n"), None);
    }

    #[test]
    fn flight_area_anywhere_is_read_from_either_key() {
        assert!(flies_anywhere("flyclassic=0\nflightanywhere=1\nflyon=0\n"));
        assert!(flies_anywhere("flyanywhere=1"));
        assert!(!flies_anywhere("flyclassic=0\nflightanywhere=0\nflyon=1\n"));
        assert!(!flies_anywhere(""));
    }

    #[test]
    fn the_check_follows_the_file_as_the_companion_rewrites_it() {
        let d = tempfile::tempdir().unwrap();
        let mut anywhere = flying_anywhere(d.path());
        assert!(!anywhere(), "no settings yet");
        let file = settings_file(d.path());
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "flightanywhere=1\n").unwrap();
        assert!(anywhere());
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&file, "flightanywhere=0\n").unwrap();
        assert!(!anywhere());
    }
}
