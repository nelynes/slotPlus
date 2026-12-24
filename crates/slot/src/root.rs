use std::path::{Path, PathBuf};

pub const DIRS: &[&str] = &[
    "BIOS",
    "Games",
    "Games/GBA",
    "Games/GBAV",
    "Games/GB",
    "Games/GBC",
    "Games/WS",
    "Games/PokeMini",
    "Games/Lynx",
    #[cfg(feature = "nds")]
    "Games/NDS",
    "Guides",
    "Guides/GBA",
    "Guides/GBAV",
    "Guides/GB",
    "Guides/GBC",
    "Guides/WS",
    "Guides/PokeMini",
    "Guides/Lynx",
    "Labels",
    "Labels/GBA",
    "Labels/GBAV",
    "Labels/GB",
    "Labels/GBC",
    "Labels/WS",
    "Labels/PokeMini",
    "Labels/Lynx",
    #[cfg(feature = "nds")]
    "Labels/NDS",
    "Overlays",
    #[cfg(feature = "nds")]
    "Overlays/NDS",
    "Saves",
    "Saves/GBA",
    "Saves/GBAV",
    "Saves/GB",
    "Saves/GBC",
    "Saves/WS",
    "Saves/PokeMini",
    "Saves/Lynx",
    #[cfg(feature = "nds")]
    "Saves/NDS",
    "System",
    "Wallpapers",
];

pub fn card_root() -> PathBuf {
    std::env::var_os("SLOT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/mnt/sdcard"))
}

/// Where an Android handheld keeps its games: the first card with a `Roms` or `Games` folder, or
/// else internal storage. There it is `Slot`, unless that has no games and there is a `Roms` or
/// `Games` folder beside it, which makes internal storage itself the card.
pub fn android_root(storage: &Path) -> PathBuf {
    let mut volumes: Vec<PathBuf> = std::fs::read_dir(storage)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| !matches!(e.file_name().to_str(), Some("emulated" | "self")))
        .map(|e| e.path())
        .filter(|p| slot_store::library_folder(p).is_some())
        .collect();
    volumes.sort();
    volumes
        .into_iter()
        .next()
        .unwrap_or_else(|| internal_root(&storage.join("emulated/0")))
}

fn internal_root(internal: &Path) -> PathBuf {
    let own = internal.join("Slot");
    match !has_games(&own) && slot_store::library_folder(internal).is_some() {
        true => internal.to_path_buf(),
        false => own,
    }
}

/// Whether any system's folder in the library has something in it. `ensure` makes them all, so an
/// empty one says nothing.
fn has_games(root: &Path) -> bool {
    let within = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten().flatten();
    slot_store::library_folder(root)
        .is_some_and(|games| within(root.join(games)).any(|e| within(e.path()).next().is_some()))
}

pub fn ensure(root: &Path) {
    let games = slot_store::games_folder(root);
    for sub in DIRS {
        let dir = match cfg!(target_os = "android") {
            true => {
                let parts: Vec<&str> = sub
                    .split('/')
                    .map(|part| if part == "Games" { &games } else { part })
                    .collect();
                slot_store::folded(root, &parts)
            }
            false => root.join(sub),
        };
        let _ = std::fs::create_dir_all(dir);
    }
    move_label_cache(root);
    crate::romm::install::sweep(root);
    if let Err(e) = slot_store::move_config(root) {
        eprintln!("slot: config: {e}");
    }
}

pub fn move_label_cache(root: &Path) {
    let old = root.join("System/Cache");
    let labels = old.join("Labels");
    let new = root.join("Cache/Labels");
    if labels.is_dir() && !new.exists() {
        let _ = std::fs::create_dir_all(root.join("Cache"));
        let _ = std::fs::rename(&labels, &new);
    }
    if old.exists() {
        let _ = std::fs::remove_dir_all(&old);
    }
}

pub fn sweep_temps(root: &Path) {
    for sub in ["Config", "Saves", "States"] {
        slot_store::sweep_temps(&root.join(sub));
    }
}

pub fn bios_dir(root: &Path) -> PathBuf {
    root.join("BIOS")
}

/// Whether the Lynx's boot ROM is there. Its games only start through it, and the core shows an
/// empty screen without it.
pub fn has_lynx_boot(root: &Path) -> bool {
    std::fs::metadata(bios_dir(root).join("lynxboot.img")).is_ok_and(|m| m.len() >= 512)
}

const BIOS_FILE: &str = "gba_bios.bin";

const BIOS_BYTES: u64 = 16 * 1024;
const BIOS_FIRST_BYTE: u8 = 0x18;

pub fn has_real_bios(root: &Path) -> bool {
    let Ok(mut f) = std::fs::File::open(bios_dir(root).join(BIOS_FILE)) else {
        return false;
    };
    if !f.metadata().is_ok_and(|m| m.len() == BIOS_BYTES) {
        return false;
    }
    let mut first = [0u8; 1];
    std::io::Read::read_exact(&mut f, &mut first).is_ok() && first[0] == BIOS_FIRST_BYTE
}

pub fn logs_dir(root: &Path) -> PathBuf {
    root.join("Logs")
}

pub fn saves_dir(root: &Path) -> PathBuf {
    root.join("Saves")
}
