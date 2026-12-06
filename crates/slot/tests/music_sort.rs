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
            .map(|e| (e.path().to_path_buf(), library::tags_of(e)))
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
        .map(|e| (e.path().to_path_buf(), library::tags_of(e)))
        .collect();
    library::sort(&mut e, Sort::Year, &years);
    let names: Vec<_> = e.iter().map(Entry::name).collect();
    assert_eq!(names, ["c", "a", "b"]);
}

#[test]
fn artist_and_album_orders_group_songs_by_their_tags_in_track_order() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    // File names in the opposite order to the tags, so the tags are what sort them.
    for (f, to) in [
        ("tag_zed_blue_2.mp3", "a.mp3"),
        ("tag_abba_gold_1.flac", "b.flac"),
        ("tag_abba_arrival_3.mp3", "c.mp3"),
        ("cover.mp3", "0 untagged.mp3"),
    ] {
        std::fs::copy(fixture(f), m.join(to)).unwrap();
    }
    let t = library::tags_of(
        &library::list(&m)
            .into_iter()
            .find(|e| e.name() == "a")
            .unwrap(),
    );
    assert_eq!(
        (t.artist.as_deref(), t.album.as_deref(), t.track),
        (Some("Zed"), Some("Blue"), Some(2)),
        "\"2/9\" reads as track 2"
    );
    let names = |by: Sort| {
        let mut e = library::list(&m);
        let tags = e
            .iter()
            .map(|e| (e.path().to_path_buf(), library::tags_of(e)))
            .collect();
        library::sort(&mut e, by, &tags);
        e.iter().map(|e| e.name().to_string()).collect::<Vec<_>>()
    };
    // Abba (either case) before Zed; within Abba, Arrival before Gold; untagged last.
    assert_eq!(names(Sort::Artist), ["c", "b", "a", "0 untagged"]);
    // Arrival, Blue, Gold; untagged last.
    assert_eq!(names(Sort::Album), ["c", "a", "b", "0 untagged"]);
}

#[test]
fn album_order_follows_track_numbers_not_file_names() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    let src = std::fs::read(fixture("tag_zed_blue_2.mp3")).unwrap();
    std::fs::write(m.join("a second.mp3"), &src).unwrap();
    std::fs::copy(fixture("tag_zed_blue_1.mp3"), m.join("z first.mp3")).unwrap();
    let mut e = library::list(&m);
    let tags = e
        .iter()
        .map(|e| (e.path().to_path_buf(), library::tags_of(e)))
        .collect();
    library::sort(&mut e, Sort::Album, &tags);
    let names: Vec<_> = e.iter().map(Entry::name).collect();
    assert_eq!(names, ["z first", "a second"]);
}

#[test]
fn sort_by_steps_through_all_five_orders() {
    let words: Vec<_> = Sort::ALL.iter().map(|s| s.text()).collect();
    assert_eq!(words, ["NAME", "NEWEST", "YEAR", "ARTIST", "ALBUM"]);
    assert_eq!(Sort::Album.step(1), Sort::Name);
    for s in Sort::ALL {
        assert_eq!(Sort::parse(s.word()), s);
    }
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
    // slotPlus 3.3: the songs go by their titles once the tags are in; these two start
    // with different letters, so Jump To is offered and Sort By is two rows down.
    std::fs::copy(fixture("tag_title_night_drive.mp3"), m.join("c.mp3")).unwrap();
    let mut p = MusicPlayer::new();
    p.load(&m).unwrap();
    let (old, new) = (
        ["Night Drive", "Year 1999", "Year 2012"],
        ["Year 2012", "Year 1999", "Night Drive"],
    );
    for _ in 0..600 {
        if names(&p) == old {
            break;
        }
        p.run_frame(ButtonMask(0));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(names(&p), old);
    for _ in 0..60 {
        p.run_frame(ButtonMask(0));
    }
    // More: Jump To, Sort By, Sleep Timer (he's on a song, so Add to Playlist first).
    tap(&mut p, ButtonMask::X);
    tap(&mut p, ButtonMask::DOWN);
    tap(&mut p, ButtonMask::DOWN);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::RIGHT);
    tap(&mut p, ButtonMask::X);
    for _ in 0..200 {
        p.run_frame(ButtonMask(0));
        if names(&p) == new {
            break;
        }
    }
    assert_eq!(names(&p), new, "2012 first");
    // The cart's save keeps it.
    let kept = p.serialize().unwrap();
    let mut q = MusicPlayer::new();
    q.load(&m).unwrap();
    q.unserialize(&kept).unwrap();
    for _ in 0..200 {
        q.run_frame(ButtonMask(0));
        if names(&q) == new {
            break;
        }
    }
    assert_eq!(names(&q), new);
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

/// slotPlus 3.3: a song is listed by its title tag; one without keeps its file's name.
#[test]
fn songs_are_listed_by_their_titles_and_sorted_by_them() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(m.join("Albums")).unwrap();
    std::fs::copy(fixture("year1999.mp3"), m.join("Albums/01.mp3")).unwrap();
    // File names in the opposite order to the titles.
    std::fs::copy(
        fixture("tag_title_night_drive.mp3"),
        m.join("01 nd_final.mp3"),
    )
    .unwrap();
    std::fs::copy(fixture("tag_title_hikari.flac"), m.join("02 track.flac")).unwrap();
    std::fs::copy(fixture("cover.mp3"), m.join("03 Abc untitled.mp3")).unwrap();
    let t = library::tags_of(
        &library::list(&m)
            .into_iter()
            .find(|e| e.name() == "01 nd_final")
            .unwrap(),
    );
    assert_eq!(t.title.as_deref(), Some("Night Drive"));
    let mut e = library::list(&m);
    let tags = e
        .iter()
        .map(|e| (e.path().to_path_buf(), library::tags_of(e)))
        .collect();
    library::titled(&mut e, &tags);
    library::sort(&mut e, Sort::Name, &tags);
    let names: Vec<_> = e.iter().map(Entry::name).collect();
    // The folder keeps its name and comes first; the songs go by title, A to Z.
    assert_eq!(
        names,
        ["Albums", "03 Abc untitled", "Night Drive", "光の街"]
    );
}

/// slotPlus 3.3: the player shows file names at once, and titles once the tags are read.
#[test]
fn the_player_names_songs_by_title_once_their_tags_are_in() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("Music");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::copy(fixture("tag_title_night_drive.mp3"), m.join("b.mp3")).unwrap();
    std::fs::copy(fixture("cover.mp3"), m.join("a.mp3")).unwrap();
    let mut p = MusicPlayer::new();
    p.load(&m).unwrap();
    for _ in 0..600 {
        if names(&p).iter().any(|n| n == "Night Drive") {
            break;
        }
        p.run_frame(ButtonMask(0));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(names(&p), ["a", "Night Drive"]);
}
