mod common;

use std::time::{Duration, Instant};

use slot::app::Phase;
use slot::session::Session;
use slot_input::{Btn, RawEvent};
use slot_store::music::MUSIC_STEM;
use slot_store::{Core, Platform};

fn song(path: &std::path::Path) {
    // A short, quiet WAV.
    let (rate, frames) = (22_050u32, 2_205u32);
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + frames * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [
        16u32.to_le_bytes().to_vec(),
        1u16.to_le_bytes().to_vec(),
        1u16.to_le_bytes().to_vec(),
    ] {
        b.extend_from_slice(&v);
    }
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(frames * 2).to_le_bytes());
    b.extend(std::iter::repeat_n(0u8, (frames * 2) as usize));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b).unwrap();
}

#[test]
fn the_cart_sits_on_the_gba_shelf_only_when_there_is_music() {
    let d = common::tmp_root_with_carts(&["Emerald"]);
    let carts = slot_store::scan_shelf(d.path(), Platform::Gba).unwrap();
    assert!(!carts.iter().any(|c| c.stem == MUSIC_STEM));
    song(&d.path().join("Music/Album/01 Song.wav"));
    let carts = slot_store::scan_shelf(d.path(), Platform::Gba).unwrap();
    let music = carts
        .iter()
        .find(|c| c.stem == MUSIC_STEM)
        .expect("the cart");
    assert!(slot_store::music::is_music(music));
    assert_eq!(carts.len(), 2, "beside the games");
    assert!(!slot_store::scan_shelf(d.path(), Platform::Gb)
        .unwrap()
        .iter()
        .any(|c| c.stem == MUSIC_STEM));
}

#[test]
fn it_plays_on_its_own_player_and_no_core_is_needed() {
    let d = common::tmp_root_with_carts(&[]);
    song(&d.path().join("Music/01 Song.wav"));
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    assert_eq!(s.app().shelf_stems(), vec![MUSIC_STEM]);
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(s.app().core(), Core::Music);
    assert!(s.emu().is_some(), "the player is running");
}

/// slotPlus 3.4: Book-On sits beside Play-On whenever there are audiobooks, and plays on
/// the same built-in player.
#[test]
fn book_on_sits_on_the_gba_shelf_with_audiobooks_and_plays_on_the_built_in_player() {
    use slot_store::music::BOOKS_STEM;
    let d = common::tmp_root_with_carts(&[]);
    let carts = slot_store::scan_shelf(d.path(), Platform::Gba).unwrap();
    assert!(!carts.iter().any(|c| c.stem == BOOKS_STEM));
    song(&d.path().join("Audiobooks/A Book/01 Chapter.wav"));
    let carts = slot_store::scan_shelf(d.path(), Platform::Gba).unwrap();
    let books = carts
        .iter()
        .find(|c| c.stem == BOOKS_STEM)
        .expect("Book-On");
    assert!(slot_store::music::is_books(books));
    assert_eq!(slot_ui::label_text(books), "Book-On, Audiobook Cart");

    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    assert_eq!(s.app().shelf_stems(), vec![BOOKS_STEM]);
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(s.app().core(), Core::Music);
    assert!(s.emu().is_some(), "the player is running");
}

/// slotPlus 3.4: Book-On and Play-On sit together at the end of the shelf, after the games,
/// not among the S games their file names would put them with.
#[test]
fn the_audio_carts_sit_together_at_the_end_of_the_shelf() {
    use slot_store::music::BOOKS_STEM;
    let d = common::tmp_root_with_carts(&["Silent Scope", "Sonic Advance", "Zelda"]);
    song(&d.path().join("Music/01 Song.wav"));
    song(&d.path().join("Audiobooks/A Book/01 Chapter.wav"));
    let stems: Vec<String> = slot_store::scan_shelf(d.path(), Platform::Gba)
        .unwrap()
        .into_iter()
        .map(|c| c.stem)
        .collect();
    assert_eq!(
        stems,
        vec![
            "Silent Scope",
            "Sonic Advance",
            "Zelda",
            BOOKS_STEM,
            MUSIC_STEM
        ]
    );
}
