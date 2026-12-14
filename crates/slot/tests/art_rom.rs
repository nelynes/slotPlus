use slot::art::rom::{cached_crc, missing_art, rom_crc};

#[test]
fn crc_of_known_bytes() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("check.bin");
    std::fs::write(&p, b"123456789").unwrap();
    assert_eq!(rom_crc(&p).unwrap(), 0xCBF43926);
}

#[test]
fn crc_streams_a_large_file() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("big.gba");
    let bytes = vec![0xA5u8; 3 * 1024 * 1024 + 17];
    std::fs::write(&p, &bytes).unwrap();
    assert_eq!(rom_crc(&p).unwrap(), crc32fast::hash(&bytes));
}

#[test]
fn only_carts_without_labels_are_missing() {
    let d = tempfile::tempdir().unwrap();
    for dir in ["Games/GBA", "Labels/GBA"] {
        std::fs::create_dir_all(d.path().join(dir)).unwrap();
    }
    std::fs::write(d.path().join("Games/GBA/A.gba"), vec![0u8; 0x200]).unwrap();
    std::fs::write(d.path().join("Games/GBA/B.gba"), vec![0u8; 0x200]).unwrap();
    std::fs::write(d.path().join("Labels/GBA/B.png"), b"png").unwrap();
    let stems: Vec<String> = missing_art(d.path()).into_iter().map(|c| c.stem).collect();
    assert_eq!(stems, vec!["A".to_string()]);
}

fn rom_at(root: &std::path::Path, bytes: &[u8]) -> std::path::PathBuf {
    std::fs::create_dir_all(root.join("Games/NDS")).unwrap();
    let p = root.join("Games/NDS/Kart.nds");
    std::fs::write(&p, bytes).unwrap();
    p
}

fn mtime(p: &std::path::Path) -> std::time::SystemTime {
    std::fs::metadata(p).unwrap().modified().unwrap()
}

#[test]
fn a_second_lookup_does_not_read_the_rom() {
    let d = tempfile::tempdir().unwrap();
    let p = rom_at(d.path(), b"first bytes!");
    let first = cached_crc(d.path(), &p).unwrap();
    assert_eq!(first, crc32fast::hash(b"first bytes!"));
    let when = mtime(&p);
    std::fs::write(&p, b"other bytes!").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&p)
        .unwrap()
        .set_modified(when)
        .unwrap();
    assert_eq!(
        cached_crc(d.path(), &p).unwrap(),
        first,
        "the ROM was read again"
    );
}

#[test]
fn a_changed_rom_is_read_again() {
    let d = tempfile::tempdir().unwrap();
    let p = rom_at(d.path(), b"first bytes!");
    cached_crc(d.path(), &p).unwrap();
    std::fs::write(&p, b"a longer set of bytes").unwrap();
    assert_eq!(
        cached_crc(d.path(), &p).unwrap(),
        crc32fast::hash(b"a longer set of bytes")
    );
}

#[test]
fn a_corrupt_cache_line_is_ignored() {
    let d = tempfile::tempdir().unwrap();
    let p = rom_at(d.path(), b"first bytes!");
    std::fs::create_dir_all(d.path().join("Cache/art")).unwrap();
    std::fs::write(
        d.path().join("Cache/art/crc.txt"),
        "Games/NDS/Kart.nds\tnope\n\n\t\t\t\n",
    )
    .unwrap();
    assert_eq!(
        cached_crc(d.path(), &p).unwrap(),
        crc32fast::hash(b"first bytes!")
    );
}

#[test]
fn the_cache_keeps_other_roms() {
    let d = tempfile::tempdir().unwrap();
    let a = rom_at(d.path(), b"aaaa");
    let b = d.path().join("Games/NDS/Other.nds");
    std::fs::write(&b, b"bbbb").unwrap();
    cached_crc(d.path(), &a).unwrap();
    cached_crc(d.path(), &b).unwrap();
    let text = std::fs::read_to_string(d.path().join("Cache/art/crc.txt")).unwrap();
    assert_eq!(text.lines().count(), 2, "{text}");
}

/// slotPlus (GKD): a Disk System disk is checksummed without the 16-byte fwNES header many
/// copies carry, as No-Intro (and so the art set) lists it; an NES cart keeps its header.
#[test]
fn a_disk_is_checksummed_without_its_fwnes_header() {
    let d = tempfile::tempdir().unwrap();
    let body = b"side A, side B".repeat(500);
    let mut headered = b"FDS\x1a\x02".to_vec();
    headered.resize(16, 0);
    headered.extend_from_slice(&body);
    std::fs::write(d.path().join("Headered.fds"), &headered).unwrap();
    std::fs::write(d.path().join("Bare.fds"), &body).unwrap();
    std::fs::write(d.path().join("Cart.nes"), &headered).unwrap();
    let want = crc32fast::hash(&body);
    assert_eq!(
        slot::art::rom::rom_crc(&d.path().join("Headered.fds")).unwrap(),
        want
    );
    assert_eq!(
        slot::art::rom::rom_crc(&d.path().join("Bare.fds")).unwrap(),
        want
    );
    assert_eq!(
        slot::art::rom::rom_crc(&d.path().join("Cart.nes")).unwrap(),
        crc32fast::hash(&headered)
    );
}

/// slotPlus (GKD): an SNES cart is checksummed without a copier's 512-byte header, as
/// No-Intro (and so the art set) lists it.
#[test]
fn an_snes_cart_is_checksummed_without_a_copier_header() {
    let d = tempfile::tempdir().unwrap();
    let body = vec![0x5au8; 64 * 1024];
    let mut headered = vec![0u8; 512];
    headered.extend_from_slice(&body);
    std::fs::write(d.path().join("Headered.smc"), &headered).unwrap();
    std::fs::write(d.path().join("Bare.sfc"), &body).unwrap();
    let want = crc32fast::hash(&body);
    for name in ["Headered.smc", "Bare.sfc"] {
        assert_eq!(slot::art::rom::rom_crc(&d.path().join(name)).unwrap(), want, "{name}");
    }
}

/// slotPlus (GKD): the art set files an N64 cart under its checksum in `.z64` order, as
/// No-Intro lists it; a `.v64` or `.n64` dump of the same cart finds the same art.
#[test]
fn an_n64_dump_is_checksummed_in_z64_order_whatever_its_own() {
    let d = tempfile::tempdir().unwrap();
    // Longer than one read, and not a whole number of reads.
    let mut z64 = vec![0x80, 0x37, 0x12, 0x40];
    z64.extend((0..(200 * 1024 + 4) as u32).map(|i| (i * 7 + i / 251) as u8));
    let v64: Vec<u8> = z64.chunks(2).flat_map(|p| [p[1], p[0]]).collect();
    let n64: Vec<u8> = z64.chunks(4).flat_map(|w| [w[3], w[2], w[1], w[0]]).collect();
    let want = crc32fast::hash(&z64);
    for (name, bytes) in [("A.z64", &z64), ("A.v64", &v64), ("A.n64", &n64)] {
        let p = d.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        assert_eq!(rom_crc(&p).unwrap(), want, "{name}");
    }
    // A .z64 named file that is in fact byte-swapped is put right by its first word.
    let p = d.path().join("B.z64");
    std::fs::write(&p, &v64).unwrap();
    assert_eq!(rom_crc(&p).unwrap(), want);
}

/// A remembered checksum of an N64 dump from before the byte-order fix is worked out again.
#[test]
fn an_n64_checksum_remembered_from_before_is_worked_out_again() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Games/N64")).unwrap();
    std::fs::create_dir_all(d.path().join("Cache/art")).unwrap();
    let z64: Vec<u8> = [0x80u8, 0x37, 0x12, 0x40].into_iter().chain(0..=255).collect();
    let n64: Vec<u8> = z64.chunks(4).flat_map(|w| [w[3], w[2], w[1], w[0]]).collect();
    let rom = d.path().join("Games/N64/Kart.n64");
    std::fs::write(&rom, &n64).unwrap();
    let meta = std::fs::metadata(&rom).unwrap();
    let secs = meta
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let stale = crc32fast::hash(&n64);
    std::fs::write(
        d.path().join("Cache/art/crc.txt"),
        format!("Games/N64/Kart.n64\t{}\t{secs}\t{stale:08x}\n", meta.len()),
    )
    .unwrap();
    assert_eq!(cached_crc(d.path(), &rom).unwrap(), crc32fast::hash(&z64));
    // And the new one is kept, marked.
    let cache = std::fs::read_to_string(d.path().join("Cache/art/crc.txt")).unwrap();
    assert!(cache.trim_end().ends_with('z'), "{cache}");
}
