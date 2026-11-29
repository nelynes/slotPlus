//! slotPlus music cart: Sort By and Jump To, as in plorpOS's Muse.

use slot::music::library::{self, Entry, Sort};
use slot::music::player::MusicPlayer;
use slot_retro::{ButtonMask, RetroCore};

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/music")
        .join(name)
}

#[test]
fn a_songs_year_comes_from_its_tags() {
    assert_eq!(
        slot::music::decode::year(&fixture("year1999.mp3")),
        Some(1999)
    );
    assert_eq!(
        slot::music::decode::year(&fixture("year2012.mp3")),
        Some(2012)
    );
    assert_eq!(
        slot::music::decode::year(&fixture("year2005.flac")),
        Some(2005)
    );
    assert_eq!(slot::music::decode::year(&fixture("cover.mp3")), None);
}

#[test]
fn sort_by_puts_folders_first_and_orders_each_kind_by_name_newest_or_year() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(m.join("Zed Album")).unwrap();
    std::fs::copy(fixture("year1999.mp3"), m.join("Zed Album/01.mp3")).unwrap();
    std::fs::create_dir_all(m.join("Abba Album")).unwrap();
    std::fs::copy(fixture("year2012.mp3"), m.join("Abba Album/01.mp3")).unwrap();
    std::fs::copy(fixture("year1999.mp3"), m.join("b old.mp3")).unwrap();
    std::fs::copy(fixture("year2005.flac"), m.join("a mid.flac")).unwrap();
    std::fs::copy(fixture("cover.mp3"), m.join("c undated.mp3")).unwrap();
    // Newest added: "c undated" last written.
    let now = std::time::SystemTime::now();
    for (name, ago) in [
        ("b old.mp3", 300),
        ("a mid.flac", 200),
        ("c undated.mp3", 100),
    ] {
        let f = std::fs::File::options()
            .write(true)
            .open(m.join(name))
            .unwrap();
        f.set_modified(now - std::time::Duration::from_secs(ago))
            .unwrap();
    }
    let names = |by: Sort| {
        let mut e = library::list(&m);
        let years = e
            .iter()
            .map(|e| (e.path().to_path_buf(), library::year_of(e)))
            .collect();
        library::sort(&mut e, by, &years);
        e.iter().map(|e| e.name().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(
        names(Sort::Name),
        ["Abba Album", "Zed Album", "a mid", "b old", "c undated"]
    );
    assert_eq!(
        names(Sort::Year),
        ["Abba Album", "Zed Album", "a mid", "b old", "c undated"]
    );
    let year = names(Sort::Year);
    assert_eq!(&year[..2], ["Abba Album", "Zed Album"], "2012 before 1999");
    assert_eq!(names(Sort::Added)[2..], ["c undated", "a mid", "b old"]);
}

#[test]
fn year_order_puts_the_newest_first_and_the_undated_last() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::copy(fixture("year1999.mp3"), m.join("a.mp3")).unwrap();
    std::fs::copy(fixture("cover.mp3"), m.join("b.mp3")).unwrap();
    std::fs::copy(fixture("year2012.mp3"), m.join("c.mp3")).unwrap();
    let mut e = library::list(&m);
    let years = e
        .iter()
        .map(|e| (e.path().to_path_buf(), library::year_of(e)))
        .collect();
    library::sort(&mut e, Sort::Year, &years);
    let names: Vec<_> = e.iter().map(Entry::name).collect();
    assert_eq!(names, ["c", "a", "b"]);
}

#[test]
fn initials_file_digits_under_hash_and_letters_as_capitals() {
    assert_eq!(library::initial("01 Highway"), '#');
    assert_eq!(library::initial("road trip"), 'R');
    assert_eq!(library::initial("(Live) Encore"), 'L');
    assert_eq!(library::initial("éclair"), 'É');
}

fn tap(p: &mut MusicPlayer, b: u16) {
    p.run_frame(ButtonMask(b));
    p.run_frame(ButtonMask(0));
}

fn names(p: &MusicPlayer) -> Vec<String> {
    p.entries().iter().map(|e| e.name().to_string()).collect()
}

#[test]
fn more_sorts_the_stairs_by_year_once_the_years_are_read_and_keeps_the_choice() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::copy(fixture("year1999.mp3"), m.join("a.mp3")).unwrap();
    std::fs::copy(fixture("year2012.mp3"), m.join("b.mp3")).unwrap();
    let mut p = MusicPlayer::new();
    p.load(&m).unwrap();
    assert_eq!(names(&p), ["a", "b"]);
    // More: Jump To, Sort By, Sleep Timer (he's on a song, so Add to Playlist first).
    tap(&mut p, ButtonMask::X);
    tap(&mut p, ButtonMask::DOWN);
    tap(&mut p, ButtonMask::DOWN);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::X);
    for _ in 0..200 {
        p.run_frame(ButtonMask(0));
        if names(&p) == ["b", "a"] {
            break;
        }
    }
    assert_eq!(names(&p), ["b", "a"], "2012 first");
    // The cart's save keeps it.
    let kept = p.serialize().unwrap();
    let mut q = MusicPlayer::new();
    q.load(&m).unwrap();
    q.unserialize(&kept).unwrap();
    for _ in 0..200 {
        q.run_frame(ButtonMask(0));
        if names(&q) == ["b", "a"] {
            break;
        }
    }
    assert_eq!(names(&q), ["b", "a"]);
}

#[test]
fn jump_to_takes_him_to_the_first_step_under_a_letter() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    for n in ["Apple", "Avocado", "Banana", "Cherry", "Date"] {
        std::fs::copy(fixture("cover.mp3"), m.join(format!("{n}.mp3"))).unwrap();
    }
    let mut p = MusicPlayer::new();
    p.load(&m).unwrap();
    assert_eq!(p.cursor(), 0);
    // More on Apple: Add to Playlist, Jump To < A >. Right twice: C.
    tap(&mut p, ButtonMask::X);
    tap(&mut p, ButtonMask::DOWN);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::A);
    for _ in 0..120 {
        p.run_frame(ButtonMask(0));
    }
    assert_eq!(p.entries()[p.cursor()].name(), "Cherry");
}
