//! slotPlus 3.4: games on the card that PokeDaisy supports, outside the PokeDaisy shelf, and
//! moving or copying one onto it ("Add Game to PokeDaisy" on the shelf).
//!
//! The rules are PokeDaisy's own (its CompanionSupport.isSupported, as its website's ROM
//! check has them): a GBA Ruby, Sapphire or LeafGreen by its game code and revision; FireRed,
//! Emerald and their hacks by the SHA-1 of the whole file (or Hasep by its own table); a Game
//! Boy or Game Boy Color game by its SHA-1; a DS cart by its code and revision. The tables are
//! `data/pokedaisy_roms.txt`, from PokeDaisy's source. Only Pokémon carts are hashed, and once:
//! the hash is kept in `Cache/pokedaisy_sha1.txt` against its size and time.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::{atomic_write, Cart, Platform};

/// The list, from PokeDaisy's own `website/src/data/compat.json` (`tools/pokedaisy_list.py`
/// writes it, and says what each line is).
const LIST: &str = include_str!("../data/pokedaisy_roms.txt");

const HASHES: &str = "Cache/pokedaisy_sha1.txt";

/// A trimmed or save-patched dump of a retail FireRed or Emerald: bytes up to `end`, with
/// `ranges` zeroed, hash to `sha1`; it is then the retail cart `retail`.
#[derive(Clone, Debug)]
struct Dump {
    code: String,
    rev: u8,
    end: usize,
    ranges: Vec<(usize, usize)>,
    sha1: String,
    retail: String,
}

/// A hack carrying its own table of addresses (Hasep): any build, by its table's magic.
#[derive(Clone, Debug)]
struct Table {
    code: String,
    min_size: u64,
    magic: Vec<u8>,
    format: u16,
    layout: u16,
    search: usize,
    title: String,
}

#[derive(Clone, Debug, Default)]
pub struct List {
    max: u64,
    base: HashMap<String, String>,
    hack_codes: HashMap<String, String>,
    retail: HashMap<String, (Vec<u8>, String)>,
    titles: HashMap<String, String>,
    hacks: HashMap<String, String>,
    dumps: Vec<Dump>,
    tables: Vec<Table>,
    gb: HashMap<String, String>,
    ds: HashMap<(String, u8), String>,
}

impl List {
    pub fn parse(text: &str) -> List {
        let mut list = List {
            max: 16 << 20,
            ..List::default()
        };
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
            let mut words = rest.split(' ');
            let mut word = || words.next().unwrap_or("").to_string();
            match kind {
                "max" => list.max = word().parse().unwrap_or(list.max),
                "base" | "hackcode" | "title" | "hack" | "gb" => {
                    let key = word();
                    let title = rest[key.len()..].trim().to_string();
                    let map = match kind {
                        "base" => &mut list.base,
                        "hackcode" => &mut list.hack_codes,
                        "title" => &mut list.titles,
                        "hack" => &mut list.hacks,
                        _ => &mut list.gb,
                    };
                    map.insert(key, title);
                }
                "retail" => {
                    let (code, revs) = (word(), word());
                    let title = words.collect::<Vec<_>>().join(" ");
                    let revs = revs.split(',').filter_map(|r| r.parse().ok()).collect();
                    list.retail.insert(code, (revs, title));
                }
                "ds" => {
                    let (code, rev) = (word(), word());
                    let title = words.collect::<Vec<_>>().join(" ");
                    if let Ok(rev) = rev.parse() {
                        list.ds.insert((code, rev), title);
                    }
                }
                "dump" => {
                    let (code, rev, end, ranges, sha1, retail) =
                        (word(), word(), word(), word(), word(), word());
                    let ranges = ranges
                        .split(';')
                        .filter_map(|r| {
                            let (a, z) = r.split_once('-')?;
                            Some((a.parse().ok()?, z.parse().ok()?))
                        })
                        .collect();
                    if let (Ok(rev), Ok(end)) = (rev.parse(), end.parse()) {
                        list.dumps.push(Dump {
                            code,
                            rev,
                            end,
                            ranges,
                            sha1,
                            retail,
                        });
                    }
                }
                "table" => {
                    let (code, min, magic, format, layout, search) =
                        (word(), word(), word(), word(), word(), word());
                    let title = words.collect::<Vec<_>>().join(" ");
                    if let (Ok(min_size), Ok(format), Ok(layout), Ok(search)) =
                        (min.parse(), format.parse(), layout.parse(), search.parse())
                    {
                        list.tables.push(Table {
                            code,
                            min_size,
                            magic: magic.into_bytes(),
                            format,
                            layout,
                            search,
                            title,
                        });
                    }
                }
                _ => {}
            }
        }
        list
    }

    pub fn shipped() -> List {
        List::parse(LIST)
    }

    pub fn is_empty(&self) -> bool {
        self.retail.is_empty() && self.base.is_empty() && self.gb.is_empty() && self.ds.is_empty()
    }
}

/// What a file's header says, as PokeDaisy reads it: a Game Boy cart (by its logo), a DS cart
/// (by its logo's checksum) with its code and revision, or a GBA cart's code and revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Header {
    Gb { title: String },
    Nds { code: String, rev: u8 },
    Gba { code: String, rev: u8 },
}

pub fn header_of(rom: &Path) -> Option<Header> {
    let mut head = vec![0u8; 0x200];
    let mut file = std::fs::File::open(rom).ok()?;
    let got = file.read(&mut head).ok()?;
    head.truncate(got);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    if head.len() >= 0x150 && head[0x104..0x108] == [0xce, 0xed, 0x66, 0x66] {
        let title = &head[0x134..0x144];
        let end = title.iter().position(|b| *b == 0).unwrap_or(title.len());
        return Some(Header::Gb {
            title: text(&title[..end]).trim().to_ascii_uppercase(),
        });
    }
    if head.len() >= 0x160 && head[0x15c] == 0x56 && head[0x15d] == 0xcf {
        return Some(Header::Nds {
            code: text(&head[0x0c..0x10]),
            rev: head[0x1e],
        });
    }
    let code = head.get(0xac..0xb0)?;
    code.iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        .then(|| Header::Gba {
            code: text(code),
            rev: head[0xbc],
        })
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

/// Header titles of Pokémon carts on the Game Boy, as PokeDaisy lists a game it doesn't
/// read: only these are hashed, never the shelf's other games.
const GB_TITLES: [&str; 2] = ["POKEMON", "PM_"];

/// A retail dump's hash, with its patchable bytes zeroed (PokeDaisy's RetailDumps).
fn dump_sha1(rom: &Path, dump: &Dump) -> Option<String> {
    use sha1::{Digest, Sha1};
    let mut bytes = std::fs::read(rom).ok()?;
    bytes.truncate(dump.end);
    for &(a, z) in &dump.ranges {
        let z = z.min(bytes.len());
        if a < z {
            bytes[a..z].fill(0);
        }
    }
    Some(
        Sha1::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

/// Hasep's own table of addresses (PokeDaisy's tableHackOf).
fn has_table(rom: &Path, t: &Table) -> bool {
    let mut head = vec![0u8; t.search];
    let Ok(mut file) = std::fs::File::open(rom) else {
        return false;
    };
    let Ok(got) = file.read(&mut head) else {
        return false;
    };
    head.truncate(got);
    let n = t.magic.len();
    (0..head.len().saturating_sub(20)).step_by(4).any(|i| {
        head.get(i..i + n) == Some(&t.magic[..]) && {
            let u16_at = |o: usize| u16::from_le_bytes([head[i + o], head[i + o + 1]]);
            u16_at(8) == t.format && u16_at(10) == t.layout && u16_at(12) >= 8
        }
    })
}

/// What PokeDaisy calls this game, if it supports it: PokeDaisy's own rules (its website's
/// `verdict`, the same as its app's CompanionSupport.isSupported).
fn supported(list: &List, hashes: &mut Hashes, root: &Path, cart: &Cart) -> Option<String> {
    if !matches!(
        cart.platform,
        Platform::Gba | Platform::Gb | Platform::Gbc | Platform::Nds
    ) {
        return None;
    }
    let size = std::fs::metadata(&cart.rom).ok()?.len();
    match header_of(&cart.rom)? {
        Header::Gb { title } => {
            if !GB_TITLES.iter().any(|t| title.starts_with(t)) {
                return None;
            }
            list.gb.get(&hashes.sha1(root, &cart.rom)?).cloned()
        }
        Header::Nds { code, rev } => list.ds.get(&(code, rev)).cloned(),
        Header::Gba { code, rev } => {
            if let Some((revs, title)) = list.retail.get(&code) {
                if size > list.max {
                    // A hack edited into the retail game in place (Royal Sapphire), by its hash.
                    return list.hacks.get(&hashes.sha1(root, &cart.rom)?).cloned();
                }
                return revs.contains(&rev).then(|| title.clone());
            }
            let own = list.hack_codes.contains_key(&code);
            if !own && !list.base.contains_key(&code) {
                return None;
            }
            if let Some(t) = list
                .tables
                .iter()
                .find(|t| t.code == code && size > t.min_size && has_table(&cart.rom, t))
            {
                return Some(t.title.clone());
            }
            let sha1 = hashes.sha1(root, &cart.rom)?;
            if let Some(hack) = list.hacks.get(&sha1) {
                return Some(hack.clone());
            }
            if own || size > list.max {
                return None;
            }
            if let Some(title) = list.titles.get(&sha1) {
                return Some(title.clone());
            }
            let dump = list
                .dumps
                .iter()
                .find(|d| d.code == code && d.rev == rev && size >= d.end as u64)?;
            (dump_sha1(&cart.rom, dump)? == dump.sha1)
                .then(|| list.titles.get(&dump.retail).cloned())
                .flatten()
        }
    }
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
    fn pokedaisys_own_rules_pick_the_games() {
        let d = tempfile::tempdir().unwrap();
        let games = d.path().join("Games/GBA");
        let emerald = gba(&games, "Emerald.gba", b"BPEE", 0, 0);
        let hack = gba(&games, "Unbound.gba", b"BPRE", 0, 7);
        let other_hack = gba(&games, "Other.gba", b"BPRE", 0, 9);
        let ruby = gba(&games, "Ruby.gba", b"AXVE", 1, 0);
        let ruby_rev9 = gba(&games, "Ruby9.gba", b"AXVE", 9, 0);
        let other = gba(&games, "Metroid.gba", b"AMTE", 0, 0);
        let (emerald_sha, hack_sha) = (sha1_of(&emerald).unwrap(), sha1_of(&hack).unwrap());
        let list = List::parse(&format!(
            "# test\nbase BPEE Pokémon Emerald\nbase BPRE Pokémon FireRed\n\
             retail AXVE 0,1 Pokémon Ruby\ntitle {emerald_sha} Pokémon Emerald\n\
             hack {hack_sha} Unbound v2.1\nds CPUE 0 Pokémon Platinum\n"
        ));
        let carts: Vec<Cart> = [emerald, hack, other_hack, ruby, ruby_rev9, other]
            .into_iter()
            .map(|r| cart(Platform::Gba, r))
            .collect();
        let found = candidates(d.path(), &list, &carts);
        let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
        // A FireRed nobody knows the hash of is an unknown hack; Ruby's revision 9 isn't
        // one PokeDaisy reads; Metroid isn't a Pokémon game.
        assert_eq!(names, ["Pokémon Emerald", "Unbound v2.1", "Pokémon Ruby"]);
        assert_eq!(found[0].bytes, 0x200);
        // The hashes are kept, and a game already on the PokeDaisy shelf isn't offered.
        assert!(d.path().join(HASHES).is_file());
        std::fs::create_dir_all(d.path().join("Games/PokeDaisy")).unwrap();
        std::fs::write(d.path().join("Games/PokeDaisy/Emerald.gba"), b"x").unwrap();
        let found = candidates(d.path(), &list, &carts);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn ds_carts_by_code_and_revision() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("Games/NDS");
        std::fs::create_dir_all(&dir).unwrap();
        let nds = |name: &str, code: &[u8; 4], rev: u8| {
            let mut rom = vec![0u8; 0x200];
            rom[0x0c..0x10].copy_from_slice(code);
            rom[0x1e] = rev;
            rom[0x15c] = 0x56;
            rom[0x15d] = 0xcf;
            let path = dir.join(name);
            std::fs::write(&path, rom).unwrap();
            cart(Platform::Nds, path)
        };
        let carts = [
            nds("Platinum.nds", b"CPUE", 0),
            nds("Plat1.nds", b"CPUE", 1),
        ];
        let list = List::parse("ds CPUE 0 Pokémon Platinum\n");
        let found = candidates(d.path(), &list, &carts);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Pokémon Platinum");
    }

    #[test]
    fn the_shipped_list_is_filled() {
        let list = List::shipped();
        assert!(!list.is_empty());
        assert!(list.retail.contains_key("AXVE") && list.base.contains_key("BPRE"));
        assert!(list.gb.len() > 20 && list.ds.len() > 20 && !list.hacks.is_empty());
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
