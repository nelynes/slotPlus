//! slotPlus music cart: album covers, found and kept as plorpOS's Muse keeps them.

use slot::music::player::MusicPlayer;
use slot_retro::{ButtonMask, RetroCore};

fn write_wav(path: &std::path::Path, secs: u32) {
    let (rate, frames) = (8_000u32, 8_000u32 * secs);
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + frames * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(frames * 2).to_le_bytes());
    b.extend(std::iter::repeat_n(0u8, (frames * 2) as usize));
    std::fs::write(path, b).unwrap();
}

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/music")
        .join(name)
}

#[test]
fn the_cover_a_song_carries_is_read_from_mp3_flac_and_m4a() {
    use slot::music::cover;
    for (file, ext) in [
        ("cover.mp3", "jpg"),
        ("cover.flac", "png"),
        ("cover.m4a", "jpg"),
    ] {
        let (bytes, got) = cover::carried(&fixture(file)).unwrap_or_else(|| panic!("{file}"));
        assert_eq!(got, ext, "{file}");
        assert!(bytes.len() > 100, "{file}");
    }
}

#[test]
fn a_carried_cover_is_kept_beside_the_album_where_muse_keeps_it() {
    use slot::music::cover;
    let d = tempfile::tempdir().unwrap();
    let top = d.path().join("Music");
    let album = top.join("Artist/Album");
    std::fs::create_dir_all(&album).unwrap();
    std::fs::copy(fixture("cover.mp3"), album.join("01 One.mp3")).unwrap();
    std::fs::copy(fixture("cover.mp3"), album.join("02 Two.mp3")).unwrap();
    let found = cover::find(&top, &album.join("02 Two.mp3")).unwrap();
    assert_eq!(found, top.join("Artist/.media/Album.jpg"));
    assert!(found.is_file());
    let px = cover::load(&found).unwrap();
    assert_eq!(px.len(), cover::SIDE * cover::SIDE);
    // A kept cover is used as it is, before anything the songs carry.
    std::fs::write(&found, b"").unwrap();
    std::fs::copy(fixture("cover.flac"), album.join("03 Three.flac")).unwrap();
    std::fs::remove_file(album.join("01 One.mp3")).unwrap();
    std::fs::remove_file(album.join("02 Two.mp3")).unwrap();
    // (An empty kept file doesn't count, so the FLAC's picture is kept as a PNG.)
    assert_eq!(
        cover::find(&top, &album.join("03 Three.flac")),
        Some(top.join("Artist/.media/Album.png"))
    );
}

#[test]
fn an_album_whose_songs_carry_no_cover_uses_a_picture_in_its_folder() {
    use slot::music::cover;
    let d = tempfile::tempdir().unwrap();
    let top = d.path().join("Music");
    let album = top.join("Mixtape");
    std::fs::create_dir_all(&album).unwrap();
    write_wav(&album.join("01 A.wav"), 1);
    assert_eq!(cover::find(&top, &album.join("01 A.wav")), None);
    let pic = album.join("cover.png");
    let (bytes, _) = cover::carried(&fixture("cover.flac")).unwrap();
    std::fs::write(&pic, bytes).unwrap();
    assert_eq!(
        cover::find(&top, &album.join("01 A.wav")),
        Some(pic.clone())
    );
    assert!(cover::load(&pic).is_some());
    // Nothing is written beside a folder picture: it's read where it is.
    assert!(!top.join(".media").exists());
}

#[test]
fn the_playing_albums_cover_shows_in_the_bottom_right() {
    let d = tempfile::tempdir().unwrap();
    let top = d.path().join("Music");
    let album = top.join("Covered");
    std::fs::create_dir_all(&album).unwrap();
    write_wav(&album.join("01 A.wav"), 2);
    let (bytes, _) = slot::music::cover::carried(&fixture("cover.flac")).unwrap();
    std::fs::write(album.join("folder.png"), bytes).unwrap();
    let mut p = MusicPlayer::new();
    p.load(&top).unwrap();
    let corner = |p: &MusicPlayer| {
        let px = p.video_xrgb8888();
        // The middle of where the cover goes.
        let (x, y) = (240 - 4 - 26, 150 - 4 - 26);
        let at = (y * 240 + x) * 4;
        [px[at], px[at + 1], px[at + 2]]
    };
    let before = corner(&p);
    // Into the folder, then play its song.
    p.run_frame(ButtonMask(ButtonMask::A));
    for _ in 0..90 {
        p.run_frame(ButtonMask(0));
    }
    p.run_frame(ButtonMask(ButtonMask::A));
    for _ in 0..300 {
        p.run_frame(ButtonMask(0));
        if corner(&p) != before {
            break;
        }
    }
    assert_ne!(corner(&p), before, "the cover is drawn");
}
