//! slotPlus 3.3: the player's own PICO-8, and Splore, its cart browser.
//!
//! PICO-8 itself is Lexaloffle's, sold, so slotPlus doesn't ship it: a player who owns it puts
//! `pico8_64` and `pico8.dat` from its Raspberry Pi download in `Bios/`. Then the PICO-8 shelf
//! gets one more cart, first on it: Splore, PICO-8's own browser of the carts on its BBS, run by
//! PICO-8 itself. Every cart played there comes onto the shelf after (`keep_splore_carts`),
//! from then on a cart like any other, played on fake-08 with its states.

use std::path::{Path, PathBuf};

use crate::{Cart, Platform};

/// The Splore cart's stem and title.
pub const SPLORE_STEM: &str = "Splore";
/// The player's PICO-8, from the Raspberry Pi download (the 64-bit build), and its data.
pub const BINARY: &str = "pico8_64";
pub const DATA: &str = "pico8.dat";
/// What native PICO-8 keeps (config, log, cart data, Splore's downloads), shared with fake-08,
/// whose cart data is here too: `Saves/PICO8`.
/// How PICO-8 draws its screen when Splore starts: the largest whole multiple of its 128
/// pixels (384, a border all round), or the full height of the panel (480, with soft edges
/// where 128 doesn't go into it). Picked on the Splore cart's board, START on the shelf.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SploreScreen {
    Integer,
    Fill,
}

impl SploreScreen {
    /// In the order of the board's sockets, left to right.
    pub const BOTH: [SploreScreen; 2] = [SploreScreen::Integer, SploreScreen::Fill];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            SploreScreen::Integer => "Integer",
            SploreScreen::Fill => "Fill",
        }
    }

    pub fn of(fill: bool) -> Self {
        match fill {
            true => SploreScreen::Fill,
            false => SploreScreen::Integer,
        }
    }
}

pub fn home(root: &Path) -> PathBuf {
    root.join("Saves").join(Platform::Pico8.dir_name())
}

/// The player's `pico8_64`, when it's on the card with its `pico8.dat` beside it.
pub fn native(root: &Path) -> Option<PathBuf> {
    let bios = root.join("Bios");
    let binary = bios.join(BINARY);
    (binary.is_file() && bios.join(DATA).is_file()).then_some(binary)
}

/// The Splore cart, when the player's PICO-8 is on the card.
pub fn splore_cart(root: &Path) -> Option<Cart> {
    let binary = native(root)?;
    Some(Cart {
        platform: Platform::Pico8,
        stem: SPLORE_STEM.to_string(),
        rom: binary,
        label: None,
        title: SPLORE_STEM.to_string(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    })
}

pub fn is_splore(cart: &Cart) -> bool {
    cart.platform == Platform::Pico8
        && cart.stem == SPLORE_STEM
        && cart.rom.file_name().is_some_and(|n| n == BINARY)
}

/// When slot stepped aside for the player's own PICO-8 (unix seconds), and for which cart
/// (Splore, or one from the shelf), so the time spent there counts as that cart's play time
/// once slot is back.
const SINCE: &str = "splore-since.txt";

/// Note that the player's PICO-8 starts now, for the cart with this stem.
pub fn mark_started(root: &Path, now: u64, stem: &str) {
    let home = home(root);
    let _ = std::fs::create_dir_all(&home);
    let _ = std::fs::write(home.join(SINCE), format!("{now}\n{stem}\n"));
}

/// Back from the player's PICO-8: the seconds spent there, if slot stepped aside for it (at
/// most a day, in case the clock jumped), and the stem of the cart they count for (Splore's
/// when the note doesn't say). The note is gone after.
pub fn take_played(root: &Path, now: u64) -> Option<(u64, String)> {
    let path = home(root).join(SINCE);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let mut lines = text.lines();
    let since: u64 = lines.next()?.trim().parse().ok()?;
    let stem = lines
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(SPLORE_STEM);
    Some((
        now.saturating_sub(since).min(24 * 60 * 60),
        stem.to_string(),
    ))
}

/// Where the carts already brought onto the shelf are noted, one per line: the cart's id, and
/// the time of the note Splore wrote when it was last played.
const KEPT: &str = "splore-kept.txt";

/// Bring the carts played in Splore onto the shelf, as `<title>.p8.png` in `Games/PICO8`. Splore
/// keeps every cart it shows in `bbs/carts`, browsing included, but writes a `temp-<id>.nfo` (the
/// cart's id and revision, and its title) only for one that was run, so that note is what marks a
/// cart to bring. A cart comes once, and again only when it's played again later: one deleted
/// from the shelf stays gone until then, and a cart of the player's own by that name is never
/// written over. (After plorpOS's `splore_keep`.) The names of the carts brought.
pub fn keep_splore_carts(root: &Path) -> Vec<String> {
    let home = home(root);
    let carts = home.join("bbs").join("carts");
    let Ok(entries) = std::fs::read_dir(&carts) else {
        return Vec::new();
    };
    let kept_path = home.join(KEPT);
    let mut kept: Vec<(String, u64)> = std::fs::read_to_string(&kept_path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (id, at) = l.split_once(' ')?;
            Some((id.to_string(), at.trim().parse().ok()?))
        })
        .collect();
    let shelf = root.join("Games").join(Platform::Pico8.dir_name());
    let mut brought = Vec::new();
    let mut changed = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(key) = name
            .strip_prefix("temp-")
            .and_then(|n| n.strip_suffix(".nfo"))
            .filter(|k| !k.is_empty())
        else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let field = |f: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(f))
                .map(|v| v.trim().to_string())
        };
        let Some(lid) = field("lid:").filter(|l| !l.is_empty() && !l.contains('/')) else {
            continue;
        };
        let at = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        let before = kept.iter().position(|(k, _)| k == key);
        if before.is_some_and(|i| kept[i].1 >= at) {
            continue;
        }
        let from = carts.join(format!("{lid}.p8.png"));
        if !from.is_file() {
            continue;
        }
        let title = file_name(&field("title:").unwrap_or_default()).unwrap_or_else(|| lid.clone());
        let to = shelf.join(format!("{title}.p8.png"));
        // The first time a cart is seen, one of the player's own by that name stays as it is.
        let theirs = before.is_none() && to.exists();
        if !theirs {
            let _ = std::fs::create_dir_all(&shelf);
            if std::fs::copy(&from, &to).is_ok() {
                brought.push(title);
            }
        }
        match before {
            Some(i) => kept[i].1 = at,
            None => kept.push((key.to_string(), at)),
        }
        changed = true;
    }
    if changed {
        let text: String = kept.iter().map(|(k, at)| format!("{k} {at}\n")).collect();
        let _ = std::fs::write(&kept_path, text);
    }
    brought
}

/// A cart's title as a file name the card takes: no path or reserved characters, no trailing
/// dot or space.
fn file_name(title: &str) -> Option<String> {
    let kept: String = title
        .chars()
        .filter(|c| *c >= ' ' && !"/\\:*?\"<>|".contains(*c))
        .collect();
    let kept = kept.trim_end_matches(['.', ' ']).trim_start();
    (!kept.is_empty()).then(|| kept.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Bios")).unwrap();
        d
    }

    #[test]
    fn the_time_in_splore_is_read_back_once() {
        let d = card();
        assert_eq!(take_played(d.path(), 100), None);
        mark_started(d.path(), 1_000, SPLORE_STEM);
        assert_eq!(
            take_played(d.path(), 1_600),
            Some((600, SPLORE_STEM.into()))
        );
        assert_eq!(take_played(d.path(), 1_700), None, "only once");
        mark_started(d.path(), 1_000, "celeste");
        assert_eq!(
            take_played(d.path(), 999_999),
            Some((24 * 60 * 60, "celeste".into())),
            "a jumped clock"
        );
        // A note from before carts other than Splore were played there.
        std::fs::write(home(d.path()).join(SINCE), "1000\n").unwrap();
        assert_eq!(take_played(d.path(), 1_060), Some((60, SPLORE_STEM.into())));
    }

    #[test]
    fn splore_is_there_only_with_both_files() {
        let d = card();
        assert!(splore_cart(d.path()).is_none());
        std::fs::write(d.path().join("Bios/pico8_64"), b"").unwrap();
        assert!(splore_cart(d.path()).is_none(), "no pico8.dat");
        std::fs::write(d.path().join("Bios/pico8.dat"), b"").unwrap();
        let cart = splore_cart(d.path()).expect("Splore");
        assert!(is_splore(&cart));
        assert_eq!(cart.platform, Platform::Pico8);
    }

    #[test]
    fn splore_keeps_the_shell_picked_for_it_in_cart_studio() {
        let d = card();
        std::fs::write(d.path().join("Bios/pico8_64"), b"").unwrap();
        std::fs::write(d.path().join("Bios/pico8.dat"), b"").unwrap();
        let splore = |d: &Path| {
            crate::scan(d)
                .unwrap()
                .into_iter()
                .find(is_splore)
                .expect("Splore on the shelf")
        };
        assert_eq!(
            splore(d.path()).shell,
            None,
            "its own blue, drawn by slot-ui"
        );
        std::fs::create_dir_all(d.path().join("Labels")).unwrap();
        std::fs::write(
            d.path().join(crate::LABELS_SHELL_FILE),
            "Splore = auto ff0000 solid\n",
        )
        .unwrap();
        let shell = splore(d.path()).shell.expect("the picked shell");
        assert_eq!(shell.colour, [0xff, 0, 0]);
    }

    fn played(d: &Path, key: &str, lid: &str, title: &str) {
        let carts = home(d).join("bbs/carts");
        std::fs::create_dir_all(&carts).unwrap();
        std::fs::write(carts.join(format!("{lid}.p8.png")), lid.as_bytes()).unwrap();
        std::fs::write(
            carts.join(format!("temp-{key}.nfo")),
            format!("lid:{lid}\ntitle:{title}\n"),
        )
        .unwrap();
    }

    #[test]
    fn carts_played_in_splore_come_onto_the_shelf_once() {
        let d = card();
        played(d.path(), "celeste", "celeste-0", "Celeste: Classic");
        // Browsed, never run: no note.
        let carts = home(d.path()).join("bbs/carts");
        std::fs::write(carts.join("browsed-0.p8.png"), b"x").unwrap();
        assert_eq!(
            keep_splore_carts(d.path()),
            vec!["Celeste Classic".to_string()]
        );
        let shelf = d.path().join("Games/PICO8");
        assert!(shelf.join("Celeste Classic.p8.png").is_file());
        assert_eq!(std::fs::read_dir(&shelf).unwrap().count(), 1);
        // Deleted from the shelf: it stays gone, as long as it isn't played again.
        std::fs::remove_file(shelf.join("Celeste Classic.p8.png")).unwrap();
        assert!(keep_splore_carts(d.path()).is_empty());
        assert!(!shelf.join("Celeste Classic.p8.png").exists());
    }

    #[test]
    fn a_cart_of_the_players_own_by_that_name_is_left_alone() {
        let d = card();
        let shelf = d.path().join("Games/PICO8");
        std::fs::create_dir_all(&shelf).unwrap();
        std::fs::write(shelf.join("Celeste.p8.png"), b"mine").unwrap();
        played(d.path(), "celeste", "celeste-1", "Celeste");
        assert!(keep_splore_carts(d.path()).is_empty());
        assert_eq!(
            std::fs::read(shelf.join("Celeste.p8.png")).unwrap(),
            b"mine"
        );
    }

    #[test]
    fn a_title_with_no_usable_characters_goes_by_the_carts_id() {
        let d = card();
        played(d.path(), "x", "abc-2", "???");
        assert_eq!(keep_splore_carts(d.path()), vec!["abc-2".to_string()]);
    }
}
