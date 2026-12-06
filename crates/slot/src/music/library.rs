//! slotPlus music cart: what's in the card's `Music/` folder.
//!
//! Folders, playlists (`.m3u`) and songs are listed one folder at a time, when the player
//! opens it, so a big library costs nothing until it's browsed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use crate::music::decode::SortTags as Tags;

pub use slot_store::music::{has_music, holds_music, is_song, music_dir, MUSIC_DIR};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Folder {
        name: String,
        path: PathBuf,
    },
    /// An `.m3u` or `.m3u8` list of songs.
    Playlist {
        name: String,
        path: PathBuf,
    },
    Song {
        name: String,
        path: PathBuf,
    },
}

impl Entry {
    pub fn name(&self) -> &str {
        match self {
            Entry::Folder { name, .. }
            | Entry::Playlist { name, .. }
            | Entry::Song { name, .. } => name,
        }
    }

    pub fn path(&self) -> &Path {
        match self {
            Entry::Folder { path, .. }
            | Entry::Playlist { path, .. }
            | Entry::Song { path, .. } => path,
        }
    }
}

pub fn is_playlist(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("m3u") || e.eq_ignore_ascii_case("m3u8"))
}

/// The songs a playlist names that are on the card, in its order. Lines starting with `#`
/// are notes; a path is taken from the playlist's own folder unless it's absolute, with
/// Windows' backslashes allowed.
pub fn playlist_songs(playlist: &Path) -> Vec<PathBuf> {
    let Ok(bytes) = std::fs::read(playlist) else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let dir = playlist.parent().unwrap_or(Path::new(""));
    text.lines()
        .map(|l| l.trim().trim_start_matches('\u{feff}'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let l = l.replace('\\', "/");
            let p = Path::new(&l);
            match p.is_absolute() {
                true => p.to_path_buf(),
                false => dir.join(p),
            }
        })
        .filter(|p| is_song(p) && p.is_file())
        .collect()
}

fn hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_none_or(|n| n.starts_with('.'))
}

/// Sorts the way people number things: "2 Song" before "10 Song", case ignored.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let n = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut s = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        s.push(c);
                        it.next();
                    }
                    s
                };
                let (na, nb) = (n(&mut a), n(&mut b));
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let ord = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                let ord = x.to_lowercase().cmp(y.to_lowercase());
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// slotPlus: the order the stairs are in, as Muse's Sort By: by name, newest added first
/// (the file's date), or by year, newest first, from the songs' tags. Folders still come
/// before playlists and playlists before songs; within each, a tie goes by name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    Added,
    Year,
    /// By the artist's name, then album and track, from the tags.
    Artist,
    /// By the album's name, then track, from the tags.
    Album,
}

impl Sort {
    pub const ALL: [Sort; 5] = [
        Sort::Name,
        Sort::Added,
        Sort::Year,
        Sort::Artist,
        Sort::Album,
    ];

    pub fn step(self, by: i32) -> Sort {
        let at = Sort::ALL.iter().position(|s| *s == self).unwrap_or(0) as i32;
        Sort::ALL[(at + by).rem_euclid(Sort::ALL.len() as i32) as usize]
    }

    pub fn text(self) -> &'static str {
        match self {
            Sort::Name => "NAME",
            Sort::Added => "NEWEST",
            Sort::Year => "YEAR",
            Sort::Artist => "ARTIST",
            Sort::Album => "ALBUM",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Sort::Name => "name",
            Sort::Added => "added",
            Sort::Year => "year",
            Sort::Artist => "artist",
            Sort::Album => "album",
        }
    }

    /// Whether this order needs the songs' tags read.
    pub fn reads_tags(self) -> bool {
        matches!(self, Sort::Year | Sort::Artist | Sort::Album)
    }

    pub fn parse(s: &str) -> Sort {
        Sort::ALL
            .into_iter()
            .find(|o| o.word() == s)
            .unwrap_or_default()
    }
}

fn group(e: &Entry) -> u8 {
    match e {
        Entry::Folder { .. } => 0,
        Entry::Playlist { .. } => 1,
        Entry::Song { .. } => 2,
    }
}

fn added(p: &Path) -> std::time::SystemTime {
    p.metadata()
        .and_then(|m| m.modified())
        .unwrap_or(std::time::UNIX_EPOCH)
}

/// slotPlus: name each song by its title tag, where `tags` has one; a song without keeps its
/// file's name. Folders and playlists keep theirs. Done before sorting, so Sort By Name and
/// Jump To's letters go by the names shown.
pub fn titled(entries: &mut [Entry], tags: &HashMap<PathBuf, Tags>) {
    for e in entries.iter_mut() {
        if let Entry::Song { name, path } = e {
            if let Some(title) = tags.get(path.as_path()).and_then(|t| t.title.as_ref()) {
                *name = title.clone();
            }
        }
    }
}

/// Put a folder's steps in `by`'s order. `tags` holds the tags read so far; an entry
/// without the one the order goes by comes after those with it.
pub fn sort(entries: &mut [Entry], by: Sort, tags: &HashMap<PathBuf, Tags>) {
    let tag = |e: &Entry| tags.get(e.path());
    let year = |e: &Entry| tag(e).and_then(|t| t.year);
    // A named field first, A to Z by the same rule as names; one without it after.
    let field = |a: Option<&String>, b: Option<&String>| match (a, b) {
        (Some(x), Some(y)) => natural_cmp(&x.to_lowercase(), &y.to_lowercase()),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    };
    let album = |a: &Entry, b: &Entry| {
        field(
            tag(a).and_then(|t| t.album.as_ref()),
            tag(b).and_then(|t| t.album.as_ref()),
        )
        .then_with(|| {
            let n = |e: &Entry| tag(e).and_then(|t| t.track).unwrap_or(u32::MAX);
            n(a).cmp(&n(b))
        })
    };
    match by {
        Sort::Name => entries.sort_by(|a, b| {
            group(a)
                .cmp(&group(b))
                .then_with(|| natural_cmp(a.name(), b.name()))
        }),
        Sort::Added => {
            let mut keyed: Vec<(std::time::SystemTime, Entry)> = entries
                .iter()
                .map(|e| (added(e.path()), e.clone()))
                .collect();
            keyed.sort_by(|(ta, a), (tb, b)| {
                group(a)
                    .cmp(&group(b))
                    .then(tb.cmp(ta))
                    .then_with(|| natural_cmp(a.name(), b.name()))
            });
            for (slot, (_, e)) in entries.iter_mut().zip(keyed) {
                *slot = e;
            }
        }
        Sort::Year => entries.sort_by(|a, b| {
            group(a)
                .cmp(&group(b))
                .then_with(|| match (year(a), year(b)) {
                    (Some(x), Some(y)) => y.cmp(&x),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                })
                .then_with(|| natural_cmp(a.name(), b.name()))
        }),
        Sort::Artist => entries.sort_by(|a, b| {
            group(a)
                .cmp(&group(b))
                .then_with(|| {
                    field(
                        tag(a).and_then(|t| t.artist.as_ref()),
                        tag(b).and_then(|t| t.artist.as_ref()),
                    )
                })
                .then_with(|| album(a, b))
                .then_with(|| natural_cmp(a.name(), b.name()))
        }),
        Sort::Album => entries.sort_by(|a, b| {
            group(a)
                .cmp(&group(b))
                .then_with(|| album(a, b))
                .then_with(|| natural_cmp(a.name(), b.name()))
        }),
    }
}

/// slotPlus: the tags a step goes by: a song's own, a folder's first song's, a playlist's
/// first song's.
pub fn tags_of(e: &Entry) -> Tags {
    let song = match e {
        Entry::Song { path, .. } => Some(path.clone()),
        Entry::Folder { path, .. } => first_song(path, 3),
        Entry::Playlist { path, .. } => playlist_songs(path).into_iter().next(),
    };
    song.map(|s| crate::music::decode::sort_tags(&s))
        .unwrap_or_default()
}

/// slotPlus: the year a step goes by.
pub fn year_of(e: &Entry) -> Option<u16> {
    tags_of(e).year
}

fn first_song(dir: &Path, depth: usize) -> Option<PathBuf> {
    let here = list(dir);
    if let Some(Entry::Song { path, .. }) = here.iter().find(|e| matches!(e, Entry::Song { .. })) {
        return Some(path.clone());
    }
    if depth == 0 {
        return None;
    }
    here.iter().find_map(|e| match e {
        Entry::Folder { path, .. } => first_song(path, depth - 1),
        _ => None,
    })
}

/// slotPlus: the letter a step's name is filed under, for Jump To: its first letter or
/// digit, capital, every digit as '#'.
pub fn initial(name: &str) -> char {
    match name.chars().find(|c| c.is_alphanumeric()) {
        Some(c) if c.is_ascii_digit() => '#',
        Some(c) => c.to_uppercase().next().unwrap_or(c),
        None => '#',
    }
}

/// slotPlus: whether a folder has playlists in it.
fn has_playlists(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|r| {
        r.flatten()
            .any(|e| !hidden(&e.path()) && is_playlist(&e.path()))
    })
}

/// One folder: its folders with music in them first, then its playlists, then its songs, each
/// in natural order.
pub fn list(dir: &Path) -> Vec<Entry> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut folders = Vec::new();
    let mut lists = Vec::new();
    let mut songs = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        if hidden(&path) {
            continue;
        }
        let name = match path.is_dir() {
            true => path.file_name(),
            false => path.file_stem(),
        }
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
        if path.is_dir() {
            // slotPlus: a folder of playlists alone (Music/Playlists) is a door too.
            if holds_music(&path, 3) || has_playlists(&path) {
                folders.push(Entry::Folder { name, path });
            }
        } else if is_song(&path) {
            songs.push(Entry::Song { name, path });
        } else if is_playlist(&path) {
            lists.push(Entry::Playlist { name, path });
        }
    }
    for v in [&mut folders, &mut lists, &mut songs] {
        v.sort_by(|a, b| natural_cmp(a.name(), b.name()));
    }
    folders.extend(lists);
    folders.extend(songs);
    folders
}

/// The songs in one folder, in order: what plays on after the one picked.
pub fn songs_in(dir: &Path) -> Vec<PathBuf> {
    list(dir)
        .into_iter()
        .filter_map(|e| match e {
            Entry::Song { path, .. } => Some(path),
            Entry::Folder { .. } | Entry::Playlist { .. } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_sort_as_numbers() {
        let mut v = vec!["10 Ten", "2 Two", "1 One", "b", "A"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["1 One", "2 Two", "10 Ten", "A", "b"]);
    }

    #[test]
    fn folders_with_music_come_first_then_songs() {
        let d = tempfile::tempdir().unwrap();
        let m = d.path().join("Music");
        std::fs::create_dir_all(m.join("Album/Disc 1")).unwrap();
        std::fs::create_dir_all(m.join("Empty")).unwrap();
        std::fs::write(m.join("Album/Disc 1/01 Song.mp3"), b"").unwrap();
        std::fs::write(m.join("10 Later.flac"), b"").unwrap();
        std::fs::write(m.join("9 Sooner.OGG"), b"").unwrap();
        std::fs::write(m.join("cover.jpg"), b"").unwrap();
        std::fs::write(m.join(".hidden.mp3"), b"").unwrap();
        let names: Vec<_> = list(&m).iter().map(|e| e.name().to_string()).collect();
        assert_eq!(names, ["Album", "9 Sooner", "10 Later"]);
        assert!(has_music(d.path()));
        assert_eq!(songs_in(&m).len(), 2);
        assert!(!has_music(&d.path().join("Elsewhere")));
    }

    #[test]
    fn a_playlist_lists_the_songs_it_names_that_are_on_the_card() {
        let d = tempfile::tempdir().unwrap();
        let m = d.path().join("Music");
        std::fs::create_dir_all(m.join("Album")).unwrap();
        std::fs::write(m.join("Album/01 One.mp3"), b"").unwrap();
        std::fs::write(m.join("Album/02 Two.flac"), b"").unwrap();
        let list = m.join("Mix.M3U");
        std::fs::write(
            &list,
            "\u{feff}#EXTM3U\n#EXTINF:1,Two\nAlbum\\02 Two.flac\n\nAlbum/01 One.mp3\nGone.mp3\ncover.jpg\n",
        )
        .unwrap();
        assert_eq!(
            playlist_songs(&list),
            [m.join("Album/02 Two.flac"), m.join("Album/01 One.mp3")]
        );
        let names: Vec<_> = list_entries(&m);
        assert_eq!(names, ["folder Album", "playlist Mix"]);
    }

    fn list_entries(dir: &Path) -> Vec<String> {
        list(dir)
            .iter()
            .map(|e| match e {
                Entry::Folder { name, .. } => format!("folder {name}"),
                Entry::Playlist { name, .. } => format!("playlist {name}"),
                Entry::Song { name, .. } => format!("song {name}"),
            })
            .collect()
    }
}
