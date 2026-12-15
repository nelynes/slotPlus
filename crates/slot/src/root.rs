use std::path::{Path, PathBuf};

use slot_store::{Core, Platform};

pub const DIRS: &[&str] = &[
    "BIOS",
    "Bezels",
    "Bezels/GBA",
    "Bezels/GB",
    "Bezels/GBC",
    "Bezels/WS",
    "Bezels/Lynx",
    "Bezels/GG",
    "Bezels/NGP",
    "Bezels/TG16",
    "Bezels/NDS",
    "Bezels/PokeMini",
    "Cache",
    "Cache/romm",
    "Config",
    "Games",
    "Games/GBA",
    "Games/GBAV",
    "Games/GB",
    "Games/GBC",
    "Games/WS",
    "Games/Lynx",
    "Games/GG",
    "Games/NGP",
    "Games/TG16",
    "Games/PokeMini",
    "Games/PokeDaisy",
    "Games/NDS",
    // slotPlus 3.3.2: an empty folder shows no shelf, and RomM and Gamebit need it there.
    "Games/PICO8",
    "Guides",
    "Guides/GBA",
    "Guides/GBAV",
    "Guides/GB",
    "Guides/GBC",
    "Guides/WS",
    "Guides/Lynx",
    "Guides/GG",
    "Guides/NGP",
    "Guides/TG16",
    "Guides/NDS",
    "Guides/PokeMini",
    "Labels",
    "Labels/GBA",
    "Labels/GBAV",
    "Labels/GB",
    "Labels/GBC",
    "Labels/WS",
    "Labels/Lynx",
    "Labels/GG",
    "Labels/PokeMini",
    "Labels/PokeDaisy",
    "Logs",
    "Labels/NGP",
    "Labels/TG16",
    "Labels/NDS",
    "Overlays",
    "Overlays/GBA",
    "Overlays/GB",
    "Overlays/GBC",
    "Saves",
    "Saves/GBA",
    "Saves/GBAV",
    "Saves/GB",
    "Saves/GBC",
    "Saves/WS",
    "Saves/Lynx",
    "Saves/GG",
    "Saves/NGP",
    "Saves/TG16",
    "Saves/PokeMini",
    "Saves/NDS",
    "States",
    "States/GBA",
    "States/GBAV",
    "States/GB",
    "States/GBC",
    "States/WS",
    "States/Lynx",
    "States/GG",
    "States/NGP",
    "States/TG16",
    "States/PokeMini",
    "States/PokeDaisy",
    "States/NDS",
    "System",
    "Wallpapers",
];

pub fn ensure(root: &Path) {
    for sub in DIRS {
        let _ = std::fs::create_dir_all(root.join(sub));
    }
    // slotPlus (GKD): the NES shelf's folders, where it is offered.
    if slot_store::Platform::Nes.offered() {
        for sub in ["Games/NES", "Labels/NES", "Saves/NES", "States/NES"] {
            let _ = std::fs::create_dir_all(root.join(sub));
        }
    }
    // slotPlus (GKD): and the SNES shelf's.
    if slot_store::Platform::Snes.offered() {
        for sub in ["Games/SNES", "Labels/SNES", "Saves/SNES", "States/SNES"] {
            let _ = std::fs::create_dir_all(root.join(sub));
        }
    }
    // slotPlus (GKD): and the Nintendo 64, Master System, Genesis and 32X shelves'.
    for platform in [
        slot_store::Platform::N64,
        slot_store::Platform::Sms,
        slot_store::Platform::Md,
        slot_store::Platform::Sega32x,
    ] {
        if platform.offered() {
            let dir = platform.dir_name();
            for top in ["Games", "Labels", "Saves", "States"] {
                let _ = std::fs::create_dir_all(root.join(top).join(dir));
            }
        }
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

const GB_BIOS: (&str, usize) = ("gb_bios.bin", 0x100);
const GBC_BIOS: (&str, usize) = ("gbc_bios.bin", 0x900);

pub fn bios_crc(root: &Path, platform: Platform, core: Core) -> u32 {
    let (name, len) = match (platform.hardware(), core) {
        (Platform::Gba, Core::Mgba | Core::Gpsp | Core::Armgba) if has_real_bios(root) => {
            (BIOS_FILE, BIOS_BYTES as usize)
        }
        (Platform::Gb, Core::Mgba | Core::Gambatte) => GB_BIOS,
        (Platform::Gbc, Core::Mgba | Core::Gambatte) => GBC_BIOS,
        _ => return 0,
    };
    match std::fs::read(bios_dir(root).join(name)) {
        Ok(bytes) if bytes.len() >= len => crc32fast::hash(&bytes[..len]),
        _ => 0,
    }
}

pub fn logs_dir(root: &Path) -> PathBuf {
    root.join("Logs")
}

pub fn saves_dir(root: &Path) -> PathBuf {
    root.join("Saves")
}
