use slot::art::index::ArtIndex;

#[test]
fn a_crc_key_finds_its_entry() {
    let index = ArtIndex::parse(
        r#"{"31CB6526":{"support-texture":"GB/support-texture/31CB6526.png","wheel":"GB/wheel/31CB6526.png","look":{"ground":"473d88","sure":false,"band":null}}}"#,
    )
    .unwrap();
    let entry = index.get(0x31CB6526).unwrap();
    assert_eq!(
        entry.real.as_deref(),
        Some("GB/support-texture/31CB6526.png")
    );
    assert_eq!(entry.logo.as_deref(), Some("GB/wheel/31CB6526.png"));
    assert!(entry.look.is_none());
}

#[test]
fn a_sure_look_keeps_ground_and_band() {
    let index = ArtIndex::parse(
        r#"{"00787832":{"wheel":"GBA/wheel/00787832.png","look":{"ground":"f9ca06","sure":true,"band":{"colour":"a67700","edge":"top","size":0.077}}}}"#,
    )
    .unwrap();
    let look = index.get(0x00787832).unwrap().look.as_ref().unwrap();
    assert_eq!(look.ground, [0xf9, 0xca, 0x06]);
    assert!(look.band.is_some());
}

#[test]
fn a_crc_inside_crcs_finds_the_extra() {
    let index = ArtIndex::parse(
        r#"{"gba-video-x":{"crcs":["1029FC8D","6443554B"],"wheel":"GBA/wheel/gba-video-x.png"}}"#,
    )
    .unwrap();
    let entry = index.get(0x6443554B).unwrap();
    assert_eq!(entry.logo.as_deref(), Some("GBA/wheel/gba-video-x.png"));
    assert!(index.get(0x1029FC8D).is_some());
}

#[test]
fn a_bad_band_drops_the_whole_look() {
    let index = ArtIndex::parse(
        r#"{"00787832":{"look":{"ground":"f9ca06","sure":true,"band":{"colour":"a67700","edge":"middle","size":0.077}}}}"#,
    )
    .unwrap();
    assert!(index.get(0x00787832).unwrap().look.is_none());
}

#[test]
fn junk_is_none() {
    assert!(ArtIndex::parse("<html>").is_none());
}

#[test]
fn an_entry_reads_its_box() {
    let index = ArtIndex::parse(r#"{"00038342":{"box-3D":"NDS/box-3D/00038342.png"}}"#).unwrap();
    assert_eq!(
        index.get(0x00038342).unwrap().boxed.as_deref(),
        Some("NDS/box-3D/00038342.png")
    );
}

/// slotPlus (GKD): the art set's NES and SNES folders aren't on its Pages site, so their
/// files are fetched from the repository; every other folder, and slot's own set, as before.
#[test]
fn nes_and_snes_art_comes_from_the_repository() {
    use slot::art::jobs::{PLUS_ART_BASE, PLUS_ART_RAW};
    let json = r#"{
        "11111111": {"support-texture": "NES/support-texture/11111111.png", "wheel": "NES/wheel/11111111.png"},
        "22222222": {"support-texture": "SNES/support-texture/22222222.png"},
        "33333333": {"support-texture": "GG/support-texture/33333333.png"},
        "44444444": {"support-texture": "SMS/support-texture/44444444.png"},
        "55555555": {"support-texture": "Genesis/support-texture/55555555.png"},
        "66666666": {"support-texture": "32X/support-texture/66666666.png"}
    }"#;
    let plus = ArtIndex::parse_at(json, PLUS_ART_BASE).unwrap();
    let real = |crc| plus.get(crc).unwrap().real.clone().unwrap();
    assert_eq!(
        real(0x11111111),
        format!("{PLUS_ART_RAW}NES/support-texture/11111111.png")
    );
    assert_eq!(
        plus.get(0x11111111).unwrap().logo.clone().unwrap(),
        format!("{PLUS_ART_RAW}NES/wheel/11111111.png")
    );
    assert_eq!(
        real(0x22222222),
        format!("{PLUS_ART_RAW}SNES/support-texture/22222222.png")
    );
    assert_eq!(
        real(0x33333333),
        format!("{PLUS_ART_BASE}GG/support-texture/33333333.png")
    );
    // The Master System, Genesis and 32X folders too (harvested from 2026-12-15).
    for (crc, folder) in [
        (0x44444444, "SMS"),
        (0x55555555, "Genesis"),
        (0x66666666, "32X"),
    ] {
        assert_eq!(
            real(crc),
            format!("{PLUS_ART_RAW}{folder}/support-texture/{crc:08x}.png")
        );
    }
    let other = ArtIndex::parse_at(json, "https://example.org/").unwrap();
    assert_eq!(
        other.get(0x11111111).unwrap().real.clone().unwrap(),
        "https://example.org/NES/support-texture/11111111.png"
    );
}
