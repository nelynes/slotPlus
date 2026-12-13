use std::io::Read;
use std::path::Path;

use slot_store::Cart;

pub fn rom_crc(path: &Path) -> std::io::Result<u32> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = crc32fast::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024];
    // slotPlus (GKD): No-Intro lists a Disk System disk without the 16-byte fwNES header
    // ("FDS" 0x1a) many copies carry, and the art set files it so; an NES cart keeps its
    // iNES header, as No-Intro lists it.
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("fds"))
    {
        let mut head = [0u8; 16];
        let n = read_up_to(&mut file, &mut head)?;
        if !(n == 16 && head.starts_with(b"FDS\x1a")) {
            hasher.update(&head[..n]);
        }
    }
    // slotPlus (GKD): No-Intro lists SNES carts without the 512-byte header copiers added,
    // which a file carries when its size is 512 past a whole kilobyte.
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("smc") || e.eq_ignore_ascii_case("sfc"))
        && file.metadata()?.len() % 1024 == 512
    {
        let mut head = [0u8; 512];
        read_up_to(&mut file, &mut head)?;
    }
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finalize());
        }
        hasher.update(&buf[..n]);
    }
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

const CRC_CACHE: &str = "Cache/art/crc.txt";

static CRC_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn stamp(rom: &Path) -> std::io::Result<(u64, u64)> {
    let meta = std::fs::metadata(rom)?;
    let secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    Ok((meta.len(), secs))
}

pub fn remembered_crcs(root: &Path, roms: &[&Path]) -> Vec<Option<u32>> {
    let text = {
        let _held = CRC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::read_to_string(root.join(CRC_CACHE)).unwrap_or_default()
    };
    let lines: std::collections::HashMap<&str, &str> = text
        .lines()
        .filter_map(|l| Some((l.split('\t').next()?, l)))
        .collect();
    roms.iter()
        .map(|rom| {
            let (len, secs) = stamp(rom).ok()?;
            let key = rom.strip_prefix(root).unwrap_or(rom).to_string_lossy();
            cached_line(lines.get(key.as_ref())?, &key, len, secs)
        })
        .collect()
}

pub fn cached_crc(root: &Path, rom: &Path) -> std::io::Result<u32> {
    let (len, secs) = stamp(rom)?;
    let key = rom
        .strip_prefix(root)
        .unwrap_or(rom)
        .to_string_lossy()
        .into_owned();
    let path = root.join(CRC_CACHE);
    {
        let _held = CRC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if let Some(crc) = text.lines().find_map(|l| cached_line(l, &key, len, secs)) {
            return Ok(crc);
        }
    }
    let crc = rom_crc(rom)?;
    let _held = CRC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut out: String = text
        .lines()
        .filter(|l| l.split('\t').next() != Some(key.as_str()) && l.split('\t').count() == 4)
        .map(|l| format!("{l}\n"))
        .collect();
    out.push_str(&format!("{key}\t{len}\t{secs}\t{crc:08x}\n"));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    super::make::write_replacing(&path, out.as_bytes())?;
    Ok(crc)
}

fn cached_line(line: &str, key: &str, len: u64, secs: u64) -> Option<u32> {
    let mut parts = line.split('\t');
    let (Some(k), Some(l), Some(s), Some(c), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    if k != key || l.parse::<u64>().ok()? != len || s.parse::<u64>().ok()? != secs {
        return None;
    }
    u32::from_str_radix(c, 16).ok()
}

pub fn missing_art(root: &Path) -> Vec<Cart> {
    slot_store::scan(root)
        .unwrap_or_default()
        .into_iter()
        .filter(|c| c.label.is_none())
        .collect()
}
