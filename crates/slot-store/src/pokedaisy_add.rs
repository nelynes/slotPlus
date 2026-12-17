//! slotPlus 3.4: games on the card that PokeDaisy supports, outside the PokeDaisy shelf, and
//! moving or copying one onto it ("Add Game to PokeDaisy" on the shelf).
//!
//! PokeDaisy tells an original game by its header (the game code, and for some its revision)
//! and a ROM hack by the SHA-1 of the whole file, which most hacks need as they keep their base
//! game's code. Its list is `data/pokedaisy_roms.txt`, read from PokeDaisy's own source at the
//! commit slotPlus builds. A file is only hashed when its header is a game a hack can be built
//! on, and once: the hash is kept in `Cache/pokedaisy_sha1.txt` against its size and time.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::{atomic_write, Cart, Platform};

/// The list: one line per game, `#` comments. Original games:
/// `<system> <code> <revision or *> <name>`, with `system` one of `gb`, `gbc`, `gba` and `nds`.
/// A Game Boy game's code is its header title. Hacks: `sha1 <40 hex> <system> <name>`.
const LIST: &str = include_str!("../data/pokedaisy_roms.txt");

const HASHES: &str = "Cache/pokedaisy_sha1.txt";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Original {
    system: Platform,
    code: String,
    rev: Option<u8>,
    name: String,
}

#[derive(Clone, Debug, Default)]
pub struct List {
    originals: Vec<Original>,
    hacks: HashMap<String, (Platform, String)>,
}

fn system(word: &str) -> Option<Platform> {
    match word {
        "gb" => Some(Platform::Gb),
        "gbc" => Some(Platform::Gbc),
        "gba" => Some(Platform::Gba),
        "nds" => Some(Platform::Nds),
        _ => None,
    }
}

impl List {
    pub fn parse(text: &str) -> List {
        let mut list = List::default();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut words = line.splitn(4, char::is_whitespace);
            let (Some(a), Some(b), Some(c)) = (words.next(), words.next(), words.next()) else {
                continue;
            };
            let rest = words.next().unwrap_or("").trim().to_string();
            if a == "sha1" {
                if let (true, Some(sys)) = (b.len() == 40, system(c)) {
                    list.hacks.insert(b.to_ascii_lowercase(), (sys, rest));
                }
            } else if let Some(sys) = system(a) {
                list.originals.push(Original {
                    system: sys,
                    code: b.replace('_', " "),
                    rev: c.parse().ok(),
                    name: rest,
                });
            }
        }
        list
    }

    pub fn shipped() -> List {
        List::parse(LIST)
    }

    pub fn is_empty(&self) -> bool {
        self.originals.is_empty() && self.hacks.is_empty()
    }

    fn original(&self, system: Platform, code: &str, rev: Option<u8>) -> Option<&Original> {
        self.originals
            .iter()
            .find(|o| o.system == system && o.code == code && (o.rev.is_none() || o.rev == rev))
    }

    /// Whether a hack could be built on this game: any original of the system with its code.
    fn hack_base(&self, system: Platform, code: &str) -> bool {
        self.originals
            .iter()
            .any(|o| o.system == system && o.code == code)
    }
}

/// A game's header code and revision as PokeDaisy reads them: the GBA's game code and
/// version byte, a Game Boy game's title and version byte, the DS's game code and version.
pub fn header_of(rom: &Path, system: Platform) -> Option<(String, u8)> {
    let mut head = vec![0u8; 0x200];
    let mut file = std::fs::File::open(rom).ok()?;
    let got = file.read(&mut head).ok()?;
    head.truncate(got);
    let text = |bytes: &[u8]| {
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).trim().to_string()
    };
    match system {
        Platform::Gba => Some((text(head.get(0xac..0xb0)?), *head.get(0xbc)?)),
        Platform::Nds => Some((text(head.get(0x0c..0x10)?), *head.get(0x1e)?)),
        Platform::Gb | Platform::Gbc => Some((text(head.get(0x134..0x143)?), *head.get(0x14c)?)),
        _ => None,
    }
}

/// The SHA-1 of a whole file, as lowercase hex.
pub fn sha1_of(path: &Path) -> Option<String> {
    use sha1::{Digest, Sha1};
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((meta.len(), mtime))
}

/// Hashes already taken, by file: size, time, SHA-1.
struct Hashes {
    known: HashMap<String, (u64, u64, String)>,
    changed: bool,
}

impl Hashes {
    fn load(root: &Path) -> Hashes {
        let text = std::fs::read_to_string(root.join(HASHES)).unwrap_or_default();
        let known = text
            .lines()
            .filter_map(|l| {
                let mut f = l.splitn(4, '\t');
                let (size, time, sha, path) = (f.next()?, f.next()?, f.next()?, f.next()?);
                Some((
                    path.to_string(),
                    (size.parse().ok()?, time.parse().ok()?, sha.to_string()),
                ))
            })
            .collect();
        Hashes {
            known,
            changed: false,
        }
    }

    fn sha1(&mut self, root: &Path, rom: &Path) -> Option<String> {
        let (size, time) = stamp(rom)?;
        let key = rom
            .strip_prefix(root)
            .unwrap_or(rom)
            .to_string_lossy()
            .into_owned();
        if let Some((s, t, sha)) = self.known.get(&key) {
            if (*s, *t) == (size, time) {
                return Some(sha.clone());
            }
        }
        let sha = sha1_of(rom)?;
        self.known.insert(key, (size, time, sha.clone()));
        self.changed = true;
        Some(sha)
    }

    fn save(&self, root: &Path) {
        if !self.changed {
            return;
        }
        let mut lines: Vec<String> = self
            .known
            .iter()
            .filter(|(p, _)| root.join(p).is_file())
            .map(|(p, (s, t, sha))| format!("{s}\t{t}\t{sha}\t{p}"))
            .collect();
        lines.sort();
        let _ = std::fs::create_dir_all(root.join("Cache"));
        let _ = atomic_write(&root.join(HASHES), (lines.join("\n") + "\n").as_bytes());
    }
}

/// What PokeDaisy calls this game, if it supports it.
fn supported(list: &List, hashes: &mut Hashes, root: &Path, cart: &Cart) -> Option<String> {
    let system = match cart.platform {
        Platform::Gba | Platform::Gb | Platform::Gbc | Platform::Nds => cart.platform,
        _ => return None,
    };
    let (code, rev) = header_of(&cart.rom, system)?;
    // A Game Boy Color game sometimes sits on the Game Boy shelf, and the other way round.
    let systems = match system {
        Platform::Gb | Platform::Gbc => vec![Platform::Gb, Platform::Gbc],
        s => vec![s],
    };
    let base = systems.iter().any(|s| list.hack_base(*s, &code));
    if base && !list.hacks.is_empty() {
        if let Some(sha) = hashes.sha1(root, &cart.rom) {
            if let Some((_, name)) = list.hacks.get(&sha) {
                return Some(name.clone());
            }
        }
    }
    systems
        .iter()
        .find_map(|s| list.original(*s, &code, Some(rev)))
        .map(|o| o.name.clone())
}

/// The stem of the PokeDaisy shelf's "Add Game to PokeDaisy" cart, which is its title too.
pub const ADD_STEM: &str = "Add Game to PokeDaisy";

/// The PokeDaisy shelf's last cart while there are games to add: its file is the shelf's
/// folder, which no game is.
pub fn add_cart(root: &Path) -> Cart {
    Cart {
        platform: Platform::PdGba,
        stem: ADD_STEM.to_string(),
        rom: root.join("Games").join(Platform::PdGba.dir_name()),
        label: None,
        title: ADD_STEM.to_string(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

pub fn is_add_cart(cart: &Cart) -> bool {
    cart.platform == Platform::PdGba
        && cart.stem == ADD_STEM
        && cart
            .rom
            .file_name()
            .is_some_and(|n| n == Platform::PdGba.dir_name())
}

/// A game that can be added to the PokeDaisy shelf.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub cart: Cart,
    /// PokeDaisy's name for it.
    pub name: String,
    pub bytes: u64,
}

/// The games on the card PokeDaisy supports that aren't on its shelf yet: every cart in
/// `carts` (the card's, from every shelf) of the Game Boy, Game Boy Color, Game Boy Advance
/// and DS shelves, whose file isn't already in `Games/PokeDaisy/` by name.
pub fn candidates(root: &Path, list: &List, carts: &[Cart]) -> Vec<Candidate> {
    if list.is_empty() {
        return Vec::new();
    }
    let daisy = root.join("Games").join(Platform::PdGba.dir_name());
    let mut hashes = Hashes::load(root);
    let found = carts
        .iter()
        .filter(|c| !c.platform.is_pokedaisy())
        .filter(|c| c.rom.file_name().is_some_and(|n| !daisy.join(n).exists()))
        .filter_map(|c| {
            let name = supported(list, &mut hashes, root, c)?;
            let bytes = std::fs::metadata(&c.rom).map(|m| m.len()).unwrap_or(0);
            Some(Candidate {
                cart: c.clone(),
                name,
                bytes,
            })
        })
        .collect();
    hashes.save(root);
    found
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transfer {
    Move,
    Copy,
}

/// Where a game added to the PokeDaisy shelf goes: `Games/PokeDaisy/`, under its own name.
pub fn destination(root: &Path, rom: &Path) -> Option<PathBuf> {
    Some(
        root.join("Games")
            .join(Platform::PdGba.dir_name())
            .join(rom.file_name()?),
    )
}

/// Move or copy a game onto the PokeDaisy shelf. Its battery save is shared with its own
/// system's shelf already, and so is its play record, so only the file goes. A copy reports
/// its progress (bytes done, of all) as it goes; a move on one card is a rename. Returns the
/// new file.
pub fn transfer(
    root: &Path,
    rom: &Path,
    how: Transfer,
    mut progress: impl FnMut(u64, u64),
) -> std::io::Result<PathBuf> {
    let to = destination(root, rom)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no file name"))?;
    if to.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "already on the PokeDaisy shelf",
        ));
    }
    std::fs::create_dir_all(to.parent().unwrap_or(root))?;
    let total = std::fs::metadata(rom)?.len();
    if how == Transfer::Move && std::fs::rename(rom, &to).is_ok() {
        progress(total, total);
        return Ok(to);
    }
    // A copy, or a move the card wouldn't rename: copied in pieces beside its place, then put
    // there whole, so a power cut leaves no half a game on the shelf.
    let part = to.with_extension("part");
    let result = (|| {
        let mut from = std::fs::File::open(rom)?;
        let mut out = std::fs::File::create(&part)?;
        let mut buf = vec![0u8; 4 << 20];
        let mut done = 0u64;
        loop {
            let n = from.read(&mut buf)?;
            if n == 0 {
                break;
            }
            std::io::Write::write_all(&mut out, &buf[..n])?;
            done += n as u64;
            progress(done, total);
        }
        out.sync_all()?;
        std::fs::rename(&part, &to)
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    if how == Transfer::Move {
        std::fs::remove_file(rom)?;
    }
    Ok(to)
}

/// The PokeDaisy shelf's own platform for a game of this system.
pub fn daisy_platform(system: Platform) -> Platform {
    match system.hardware() {
        Platform::Gb => Platform::PdGb,
        Platform::Gbc => Platform::PdGbc,
        Platform::Nds => Platform::PdNds,
        _ => Platform::PdGba,
    }
}

/// A size as the pick screen shows it: "512 KB", "16 MB", "1.2 GB".
pub fn size_text(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    match bytes {
        b if b < MB => format!("{} KB", (b + 1023) / 1024),
        b if b < 1024 * MB => format!("{} MB", (b + MB / 2) / MB),
        b => format!("{:.1} GB", b as f64 / (1024 * MB) as f64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gba(dir: &Path, name: &str, code: &[u8; 4], rev: u8, fill: u8) -> PathBuf {
        let mut rom = vec![fill; 0x200];
        rom[0xac..0xb0].copy_from_slice(code);
        rom[0xbc] = rev;
        let path = dir.join(name);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(&path, rom).unwrap();
        path
    }

    fn cart(platform: Platform, rom: PathBuf) -> Cart {
        let stem = rom.file_stem().unwrap().to_string_lossy().into_owned();
        Cart {
            platform,
            stem: stem.clone(),
            rom,
            label: None,
            title: stem,
            code: String::new(),
            shell: None,
            tags: Vec::new(),
        }
    }

    #[test]
    fn originals_by_header_and_hacks_by_hash() {
        let d = tempfile::tempdir().unwrap();
        let games = d.path().join("Games/GBA");
        let emerald = gba(&games, "Emerald.gba", b"BPEE", 0, 0);
        let firered = gba(&games, "FireRed.gba", b"BPRE", 0, 0);
        let hack = gba(&games, "Unbound.gba", b"BPRE", 0, 7);
        let other = gba(&games, "Metroid.gba", b"AMTE", 0, 0);
        let hack_sha = sha1_of(&hack).unwrap();
        let list = List::parse(&format!(
            "# test\ngba BPEE * Emerald\ngba BPRE 1 FireRed (Rev 1)\nsha1 {hack_sha} gba Unbound\n"
        ));
        let carts: Vec<Cart> = [emerald, firered, hack, other]
            .into_iter()
            .map(|r| cart(Platform::Gba, r))
            .collect();
        let found = candidates(d.path(), &list, &carts);
        let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
        // FireRed rev 0 isn't on the list (only rev 1); Metroid isn't a Pokémon game.
        assert_eq!(names, ["Emerald", "Unbound"]);
        assert_eq!(found[0].bytes, 0x200);
        // The hack's hash is kept, and a game already on the PokeDaisy shelf isn't offered.
        assert!(d.path().join(HASHES).is_file());
        std::fs::create_dir_all(d.path().join("Games/PokeDaisy")).unwrap();
        std::fs::write(d.path().join("Games/PokeDaisy/Emerald.gba"), b"x").unwrap();
        let found = candidates(d.path(), &list, &carts);
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn a_move_leaves_one_and_a_copy_two() {
        let d = tempfile::tempdir().unwrap();
        let games = d.path().join("Games/GBA");
        let moved = gba(&games, "Emerald.gba", b"BPEE", 0, 1);
        let copied = gba(&games, "Ruby.gba", b"AXVE", 0, 2);
        let to = transfer(d.path(), &moved, Transfer::Move, |_, _| {}).unwrap();
        assert_eq!(to, d.path().join("Games/PokeDaisy/Emerald.gba"));
        assert!(!moved.exists() && to.is_file());
        let mut seen = 0;
        let to = transfer(d.path(), &copied, Transfer::Copy, |done, all| {
            seen = done;
            assert_eq!(all, 0x200);
        })
        .unwrap();
        assert!(copied.exists() && to.is_file());
        assert_eq!(seen, 0x200);
        assert_eq!(std::fs::read(&copied).unwrap(), std::fs::read(&to).unwrap());
        assert!(!to.with_extension("part").exists());
        // Never over a game already there.
        assert!(transfer(d.path(), &copied, Transfer::Copy, |_, _| {}).is_err());
    }

    #[test]
    fn the_add_cart_is_known_by_its_place() {
        let d = tempfile::tempdir().unwrap();
        let add = add_cart(d.path());
        assert!(is_add_cart(&add));
        let mut game = add.clone();
        game.rom = d.path().join("Games/PokeDaisy/Add Game to PokeDaisy.gba");
        assert!(!is_add_cart(&game));
    }
}
