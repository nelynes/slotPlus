//! Background library preparation. A fingerprint avoids re-reading unchanged ROMs at boot.
//!
//! slotPlus: the index is kept in memory and written to the card in batches (`flush_due`,
//! `flush`) rather than after every ROM. Sets are downloaded only when the player asks, from
//! Settings → RetroAchievements → Download Achievement Sets (`crate::scan`), which records in
//! the index whether each ROM has a set, so the shelf can show a trophy without reading any
//! set itself.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use slot_store::Platform;

use crate::storage;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    size: u64,
    modified_ns: u128,
    hash: String,
    #[serde(default)]
    checked_at: u64,
    #[serde(default)]
    badge_version: u8,
    /// slotPlus: the last scan found an achievement set for this ROM.
    #[serde(default)]
    has_set: bool,
    /// slotPlus: the game's award (0 none, 1 beaten, 2 mastered) as last worked out, and by
    /// which rules (0: work it out again, from the set and the unlocks on the card).
    #[serde(default)]
    award: u8,
    #[serde(default)]
    award_rules: u8,
}

type Index = BTreeMap<PathBuf, Entry>;

/// The index as last read or changed, for the one card it belongs to, and how much of it
/// has not reached the card yet.
struct Cached {
    path: PathBuf,
    index: Index,
    dirty: usize,
    since: Instant,
}

static CACHE: Mutex<Option<Cached>> = Mutex::new(None);

/// Changes written together: after this many, or this long after the first unsaved one.
const FLUSH_AFTER: usize = 16;
const FLUSH_WITHIN: Duration = Duration::from_secs(30);

fn with_index<T>(dir: &Path, f: impl FnOnce(&mut Index, &mut bool) -> T) -> T {
    let path = dir.join("library.json");
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.as_ref().is_none_or(|c| c.path != path) {
        if let Some(old) = cache.take() {
            write_out(&old);
        }
        *cache = Some(Cached {
            index: storage::read(&path).unwrap_or_default(),
            path,
            dirty: 0,
            since: Instant::now(),
        });
    }
    let cached = cache.as_mut().expect("just filled");
    let mut changed = false;
    let out = f(&mut cached.index, &mut changed);
    if changed {
        if cached.dirty == 0 {
            cached.since = Instant::now();
        }
        cached.dirty += 1;
    }
    out
}

fn write_out(cached: &Cached) {
    if cached.dirty > 0 {
        // Fingerprinting is a convenience cache; a failure here must not stop identification.
        let _ = storage::write(&cached.path, &cached.index);
    }
}

/// Write the index if enough has changed, or for long enough. Cheap to call every pass.
pub(crate) fn flush_due() {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = cache.as_mut() {
        if c.dirty >= FLUSH_AFTER || (c.dirty > 0 && c.since.elapsed() >= FLUSH_WITHIN) {
            write_out(c);
            c.dirty = 0;
        }
    }
}

/// Write whatever has changed now: at power off.
pub(crate) fn flush() {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = cache.as_mut() {
        write_out(c);
        c.dirty = 0;
    }
}

fn fingerprint(path: &Path) -> Result<(u64, u128), String> {
    let metadata = path.metadata().map_err(|_| "Cannot read ROM metadata")?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Ok((metadata.len(), modified))
}

pub(crate) fn hash(dir: &Path, path: &Path) -> Result<String, String> {
    let (size, modified_ns) = fingerprint(path)?;
    let known = with_index(dir, |index, _| {
        index
            .get(path)
            .filter(|e| e.size == size && e.modified_ns == modified_ns && modified_ns != 0)
            .map(|e| e.hash.clone())
    });
    if let Some(hash) = known {
        return Ok(hash);
    }
    let hash = content_hash(path)?;
    with_index(dir, |index, changed| {
        index.insert(
            path.into(),
            Entry {
                size,
                modified_ns,
                hash: hash.clone(),
                checked_at: 0,
                badge_version: 0,
                has_set: false,
                award: 0,
                award_rules: 0,
            },
        );
        *changed = true;
    });
    Ok(hash)
}

/// slotPlus: a ROM's hash if the index already knows it and the file hasn't changed. Never
/// reads the ROM.
pub(crate) fn known_hash(dir: &Path, path: &Path) -> Option<String> {
    let (size, modified_ns) = fingerprint(path).ok()?;
    with_index(dir, |index, _| {
        index
            .get(path)
            .filter(|e| e.size == size && e.modified_ns == modified_ns && modified_ns != 0)
            .map(|e| e.hash.clone())
    })
}

/// ROMs whose fingerprinted hash still matches the file on the card. Reads only.
pub(crate) fn indexed(dir: &Path) -> Vec<(PathBuf, String)> {
    let index = with_index(dir, |index, _| index.clone());
    index
        .into_iter()
        .filter(|(path, e)| {
            e.modified_ns != 0 && fingerprint(path).ok() == Some((e.size, e.modified_ns))
        })
        .map(|(path, e)| (path, e.hash))
        .collect()
}

/// The systems slot tracks achievements for, in the order a scan visits them. slotPlus: the
/// PokeDaisy shelf counts as one, its three systems' games together (`PdGba` is its shelf),
/// and 3.4 adds the DS (checked on the emulator's thread, see `Tracked::check_live`).
pub(crate) const SYSTEMS: [Platform; 16] = [
    Platform::Gb,
    Platform::Gbc,
    Platform::Gba,
    Platform::Ws,
    Platform::Lynx,
    Platform::Gg,
    Platform::Ngp,
    Platform::Tg16,
    Platform::PdGba,
    // slotPlus (GKD): the NES shelf, where it is offered: carts and Disk System disks.
    Platform::Nes,
    // slotPlus (GKD): the SNES shelf, where it is offered: carts and Satellaview packs.
    Platform::Snes,
    // slotPlus (GKD): the N64 shelf, where it is offered.
    Platform::N64,
    // slotPlus (GKD): the Master System, Genesis and 32X, where they are offered. 32X games
    // sit on the Genesis shelf but keep their own folder, and are scanned from it.
    Platform::Sms,
    Platform::Md,
    Platform::Sega32x,
    Platform::Nds,
];

/// slotPlus (GKD): whether a system in `SYSTEMS` is tracked now: all but the N64 while N64
/// achievements are off (`crate::N64_ACHIEVEMENTS`).
pub(crate) fn tracking(platform: Platform) -> bool {
    platform != Platform::N64 || crate::N64_ACHIEVEMENTS
}

/// slotPlus (GKD): whether a ROM is one of a tracked system's, by its extension: not an N64
/// game's while N64 achievements are off. (No other system shares the N64's extensions.)
pub(crate) fn tracked_rom(path: &Path) -> bool {
    !SYSTEMS.iter().any(|&p| !tracking(p) && p.accepts(path))
}

/// slotPlus: a system's RetroAchievements console ID (rcheevos rc_consoles.h). The
/// WonderSwan and WonderSwan Color share one, as do the NeoGeo Pocket and Pocket Color.
pub(crate) fn console_of(platform: Platform) -> u32 {
    match platform {
        Platform::Gb => 4,
        Platform::Gba | Platform::Gbav => 5,
        Platform::Gbc => 6,
        // A Disk System disk is console 81 to RetroAchievements; it is found by its hash all
        // the same, and its memory is read the NES's way (`slot_retro`'s `nes_layout`).
        Platform::Nes => 7,
        // slotPlus (GKD): a Satellaview game is a SNES game to RetroAchievements too.
        Platform::Snes => 3,
        Platform::N64 => slot_retro::N64_CONSOLE,
        // slotPlus (GKD): the Sega systems, on PicoDrive (and Gearsystem for the Master System).
        Platform::Md => 1,
        Platform::Sega32x => 10,
        Platform::Sms => 11,
        Platform::Tg16 => 8,
        Platform::Lynx => 13,
        Platform::Ngp => 14,
        Platform::Gg => 15,
        Platform::Nds => 18,
        Platform::Ws => 53,
        // Not tracked: no SYSTEMS entry, so never scanned or loaded.
        Platform::Pm => 24,
        // RetroAchievements has no PICO-8 sets; not tracked either.
        Platform::Pico8 => 0,
        // A PokeDaisy game is its own system's, for RetroAchievements as for everything else.
        Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => {
            console_of(platform.hardware())
        }
    }
}

/// Each tracked system that has games on the card, with its ROMs in name order. Hidden
/// files and anything the shelf wouldn't show are left out.
pub(crate) fn roms(root: &Path) -> Vec<(Platform, Vec<PathBuf>)> {
    SYSTEMS
        .into_iter()
        // slotPlus (GKD): a home console's games only where its shelf is offered.
        .filter(|p| p.offered())
        .filter(|&p| tracking(p))
        .filter_map(|platform| {
            let mut paths: Vec<PathBuf> =
                std::fs::read_dir(root.join("Games").join(platform.dir_name()))
                    .into_iter()
                    .flatten()
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|path| {
                        path.is_file()
                            && in_folder(platform, path)
                            && !path
                                .file_name()
                                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
                    })
                    .collect();
            paths.sort();
            (!paths.is_empty()).then_some((platform, paths))
        })
        .collect()
}

/// slotPlus: whether a file in `platform`'s folder is a game its folder holds: one of the
/// PokeDaisy folder's three systems', or (any other folder) its own system's. slotPlus (GKD):
/// by folder, not shelf, since 32X games share the Genesis shelf but not its folder.
pub(crate) fn in_folder(platform: Platform, path: &Path) -> bool {
    Platform::ALL
        .into_iter()
        .any(|p| p.dir_name() == platform.dir_name() && p.accepts(path))
}

/// Record what a scan found for a ROM already hashed into the index.
pub(crate) fn checked(dir: &Path, path: &Path, now: u64, has_set: bool) {
    with_index(dir, |index, changed| {
        if let Some(entry) = index.get_mut(path) {
            entry.checked_at = now;
            entry.badge_version = SET_RULES;
            entry.has_set = has_set;
            // The set may have changed: work the award out again.
            entry.award_rules = 0;
            *changed = true;
        }
    });
}

/// slotPlus: how awards are worked out (`crate::Award::of`). Bump to work every one out
/// again.
const AWARD_RULES: u8 = 1;

/// slotPlus: an achievement was earned for the ROMs with this hash: work their award out
/// again next time.
pub(crate) fn forget_award(dir: &Path, hash: &str) {
    with_index(dir, |index, changed| {
        for entry in index.values_mut().filter(|e| e.hash == hash) {
            entry.award_rules = 0;
            *changed = true;
        }
    });
}

/// slotPlus: the beaten and mastered games among the ROMs with a set. Reads the cached set
/// only for a ROM whose award isn't worked out yet (or was forgotten by an unlock), and
/// keeps the answer in the index.
pub(crate) fn awards(dir: &Path) -> HashMap<PathBuf, crate::Award> {
    let sets = with_sets(dir);
    let here: BTreeMap<u32, storage::Unlock> =
        storage::read(&dir.join("unlocks.json")).unwrap_or_default();
    let mut out = HashMap::new();
    let worked = with_index(dir, |index, changed| {
        let mut worked = false;
        for path in &sets {
            let Some(entry) = index.get_mut(path) else {
                continue;
            };
            if entry.award_rules < AWARD_RULES {
                let award = storage::read::<(storage::Game, BTreeSet<u32>)>(
                    &dir.join(format!("{}.json", entry.hash)),
                )
                .ok()
                .and_then(|(game, online)| {
                    crate::Award::of(&game, |id| online.contains(&id) || here.contains_key(&id))
                });
                entry.award = award.map_or(0, |a| a as u8);
                entry.award_rules = AWARD_RULES;
                *changed = true;
                worked = true;
            }
            if let Some(award) = crate::Award::from_u8(entry.award) {
                out.insert(path.clone(), award);
            }
        }
        worked
    });
    if worked {
        flush();
    }
    out
}

/// slotPlus: which rules an entry's `has_set` was judged by. 3: RetroAchievements' notices
/// and stand-in games don't count.
const SET_RULES: u8 = 3;

/// ROMs whose last scan found a set, still unchanged on the card, with the set still cached.
/// A verdict from older rules is judged again from the cached set, once.
pub(crate) fn with_sets(dir: &Path) -> HashSet<PathBuf> {
    let (index, rejudged) = with_index(dir, |index, changed| {
        let mut rejudged = false;
        for entry in index
            .values_mut()
            .filter(|e| e.has_set && e.badge_version < SET_RULES)
        {
            entry.has_set = crate::storage::read::<(
                crate::storage::Game,
                std::collections::BTreeSet<u32>,
            )>(&dir.join(format!("{}.json", entry.hash)))
            .is_ok_and(|(game, _)| crate::scan::has_set(&game));
            entry.badge_version = SET_RULES;
            *changed = true;
            rejudged = true;
        }
        (index.clone(), rejudged)
    });
    if rejudged {
        flush();
    }
    index
        .into_iter()
        .filter(|(path, e)| {
            e.has_set
                // slotPlus (GKD): not a game of a system that isn't tracked now (the N64's,
                // while N64 achievements are off), though its set was found before.
                && tracked_rom(path)
                && e.modified_ns != 0
                && fingerprint(path).ok() == Some((e.size, e.modified_ns))
                && dir.join(format!("{}.json", e.hash)).exists()
        })
        .map(|(path, _)| path)
        .collect()
}

/// slotPlus: a PC Engine HuCard with a 512-byte copier's header, told by its size as
/// rcheevos does: `size & 512`.
fn pce_header(path: &Path, size: u64) -> bool {
    size & 512 != 0
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pce"))
}

/// slotPlus (GKD): a SNES dump 512 bytes past a multiple of 8 KB carries a copier's header,
/// which rcheevos rc_hash_snes leaves out.
fn snes_header(path: &Path, size: u64) -> bool {
    size % 0x2000 == 512
        && path.extension().is_some_and(|e| {
            ["sfc", "smc", "bs", "swc", "fig"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        })
}

/// slotPlus (GKD): an N64 dump's byte order, from its first word: the console's own (.z64,
/// `80 37 12 40`), each pair of bytes swapped (.v64) or each word reversed (.n64).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum N64Order {
    Z64,
    V64,
    N64,
}

fn n64_order(head: &[u8]) -> N64Order {
    match head.get(..4) {
        Some([0x37, 0x80, 0x40, 0x12]) => N64Order::V64,
        Some([0x40, 0x12, 0x37, 0x80]) => N64Order::N64,
        _ => N64Order::Z64,
    }
}

fn to_z64(order: N64Order, bytes: &mut [u8]) {
    match order {
        N64Order::Z64 => {}
        N64Order::V64 => bytes.chunks_exact_mut(2).for_each(|p| p.swap(0, 1)),
        N64Order::N64 => bytes.chunks_exact_mut(4).for_each(|w| w.reverse()),
    }
}

fn is_n64_rom(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["z64", "n64", "v64"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn read_up_to(file: &mut std::fs::File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut got = 0;
    while got < buf.len() {
        match file.read(&mut buf[got..])? {
            0 => break,
            n => got += n,
        }
    }
    Ok(got)
}

/// slotPlus 3.4: a DS game as RetroAchievements knows it (rcheevos `rc_hash_nintendo_ds`): not
/// the whole file, but its 352-byte header, its ARM9 and ARM7 code and its 2560-byte icon and
/// title block, each where the header says. A SuperCard's 512-byte header is skipped. Reads
/// only those pieces, so a big cart never has to be read whole.
pub(crate) fn ds_hash(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|_| "Cannot open ROM")?;
    let mut header = [0u8; 512];
    file.read_exact(&mut header)
        .map_err(|_| "Failed to read header")?;
    let mut offset = 0u64;
    if header[..4] == [0x2E, 0x00, 0x00, 0xEA] && header[0xB0..0xB4] == [0x44, 0x46, 0x96, 0] {
        offset = 512;
        file.read_exact(&mut header)
            .map_err(|_| "Failed to read header")?;
    }
    let word = |at: usize| {
        u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]])
    };
    let (arm9_addr, arm9_size) = (word(0x20), word(0x2C));
    let (arm7_addr, arm7_size) = (word(0x30), word(0x3C));
    let icon_addr = word(0x68);
    if u64::from(arm9_size) + u64::from(arm7_size) > 16 * 1024 * 1024 {
        return Err("Not a DS ROM".into());
    }
    let mut md5 = md5::Context::new();
    md5.consume(&header[..0x160]);
    // A block cut short by the end of the file is hashed as rcheevos does: whole, the rest
    // zeros (and the icon block always 0xA00 bytes).
    let mut block = |file: &mut std::fs::File, at: u32, len: usize| -> Result<(), String> {
        let mut buffer = vec![0u8; len];
        file.seek(std::io::SeekFrom::Start(u64::from(at) + offset))
            .map_err(|_| "Cannot read ROM")?;
        let mut got = 0;
        while got < len {
            match file.read(&mut buffer[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(_) => return Err("Cannot read ROM".into()),
            }
        }
        md5.consume(&buffer);
        Ok(())
    };
    block(&mut file, arm9_addr, arm9_size as usize)?;
    block(&mut file, arm7_addr, arm7_size as usize)?;
    block(&mut file, icon_addr, 0xA00)?;
    Ok(format!("{:x}", md5.compute()))
}

pub(crate) fn content_hash(path: &Path) -> Result<String, String> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("nds"))
    {
        return ds_hash(path);
    }
    let size = path
        .metadata()
        .map_err(|_| "Cannot read ROM metadata")?
        .len();
    if size == 0 || size > 64 * 1024 * 1024 {
        return Err("Unsupported ROM size".into());
    }
    let mut file = std::fs::File::open(path).map_err(|_| "Cannot open ROM")?;
    let mut buffer = [0; 64 * 1024];
    let mut md5 = md5::Context::new();
    // slotPlus (GKD): an N64 dump is hashed in the console's own byte order (.z64), whatever
    // the file's, as rcheevos rc_hash_n64 does: told by the first word.
    if is_n64_rom(path) {
        let mut order = None;
        loop {
            let n = read_up_to(&mut file, &mut buffer).map_err(|_| "Cannot read ROM")?;
            if n == 0 {
                break;
            }
            let order = *order.get_or_insert_with(|| n64_order(&buffer[..n]));
            to_z64(order, &mut buffer[..n - n % 4]);
            md5.consume(&buffer[..n]);
        }
        return Ok(format!("{:x}", md5.compute()));
    }
    // slotPlus: RetroAchievements hashes a Lynx game without its 64-byte "LYNX" header
    // (rcheevos rc_hash), which .lnx files carry and .lyx ones don't.
    let mut head = [0; 64];
    let read = file.read(&mut head).map_err(|_| "Cannot read ROM")?;
    // slotPlus (GKD): an NES cart's iNES header and a Disk System disk's fwNES header are
    // left out (rcheevos rc_hash_nes).
    let nes = read == 64 && (head.starts_with(b"NES\x1a") || head.starts_with(b"FDS\x1a"));
    if nes {
        md5.consume(&head[16..]);
    } else if pce_header(path, size) || snes_header(path, size) {
        // A HuCard dump 512 bytes past a multiple of 8 KB carries a copier's header, which
        // rcheevos rc_hash_pce leaves out (as the core does).
        file.seek(std::io::SeekFrom::Start(512))
            .map_err(|_| "Cannot read ROM")?;
    } else if !(read == 64 && head.starts_with(b"LYNX\0")) {
        md5.consume(&head[..read]);
    }
    loop {
        let n = file.read(&mut buffer).map_err(|_| "Cannot read ROM")?;
        if n == 0 {
            break;
        }
        md5.consume(&buffer[..n]);
    }
    Ok(format!("{:x}", md5.compute()))
}

/// Test hooks: an entry's trophy verdict and the rules it was judged by.
#[cfg(test)]
pub(crate) fn set_verdict(dir: &Path, path: &Path, has_set: bool, rules: u8) {
    with_index(dir, |index, changed| {
        let entry = index.get_mut(path).expect("indexed");
        entry.has_set = has_set;
        entry.badge_version = rules;
        *changed = true;
    });
}

#[cfg(test)]
pub(crate) fn verdict(dir: &Path, path: &Path) -> Option<(bool, u8)> {
    with_index(dir, |index, _| {
        index.get(path).map(|e| (e.has_set, e.badge_version))
    })
}

#[cfg(test)]
mod ds_tests {
    use super::*;

    /// A made-up DS ROM: a patterned file whose header points at an ARM9 block, an ARM7
    /// block and an icon block cut short by the end of the file.
    fn rom() -> Vec<u8> {
        let mut rom: Vec<u8> = (0..0x4000u32).map(|i| (i * 7 + 3) as u8).collect();
        for (at, value) in [
            (0x20, 0x1000u32),
            (0x2C, 0x800),
            (0x30, 0x2000),
            (0x3C, 0x400),
        ] {
            rom[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        rom[0x68..0x6C].copy_from_slice(&0x3800u32.to_le_bytes());
        rom
    }

    // Worked out apart from slot, with Python's hashlib, the way rcheevos hashes a DS game.
    const EXPECTED: &str = "2c4bfa23cb247582a03fc474a4c76e70";

    #[test]
    fn a_ds_game_is_hashed_as_retroachievements_does() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Game.nds");
        std::fs::write(&path, rom()).unwrap();
        assert_eq!(ds_hash(&path).unwrap(), EXPECTED);
        assert_eq!(content_hash(&path).unwrap(), EXPECTED);
    }

    #[test]
    fn a_supercard_header_is_skipped() {
        let mut file = vec![0u8; 512];
        file[..4].copy_from_slice(&[0x2E, 0, 0, 0xEA]);
        file[0xB0..0xB4].copy_from_slice(&[0x44, 0x46, 0x96, 0]);
        file.extend(rom());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Game.nds");
        std::fs::write(&path, file).unwrap();
        assert_eq!(ds_hash(&path).unwrap(), EXPECTED);
    }

    #[test]
    fn a_file_that_is_not_a_ds_game_is_refused() {
        let mut rom = rom();
        rom[0x2C..0x30].copy_from_slice(&0x0100_0000u32.to_le_bytes());
        rom[0x3C..0x40].copy_from_slice(&1u32.to_le_bytes());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Game.nds");
        std::fs::write(&path, rom).unwrap();
        assert!(ds_hash(&path).is_err());
    }
}
