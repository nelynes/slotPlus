//! slotPlus music cart: playlists made on the handheld, kept as plorpOS's Muse keeps them.
//!
//! They are `.m3u` files in `Music/Playlists/`, plain files any player or a computer can
//! read and change. A song is written relative to the playlist, `../Artist/Album/01
//! Song.mp3`, which is what an `.m3u` beside the music means and what Muse writes, so a card
//! moved between a plorpOS handheld and slotPlus keeps its playlists in both.

use std::path::{Path, PathBuf};

/// Where the playlists are, under the music folder.
pub const FOLDER: &str = "Playlists";

pub fn dir(top: &Path) -> PathBuf {
    top.join(FOLDER)
}

/// The playlists' names (their file names without `.m3u`), by name, case not counting.
pub fn names(top: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(dir(top)) else {
        return Vec::new();
    };
    let mut out: Vec<String> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && crate::music::library::is_playlist(p))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .filter(|n| !n.starts_with('.'))
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    out
}

pub fn path_of(top: &Path, name: &str) -> PathBuf {
    dir(top).join(format!("{name}.m3u"))
}

/// The first of "Playlist 1", "Playlist 2", ... not taken: a new playlist's name, since the
/// cart has no keyboard to type one.
pub fn new_name(top: &Path) -> String {
    let taken = names(top);
    (1..)
        .map(|n| format!("Playlist {n}"))
        .find(|n| !taken.iter().any(|t| t.eq_ignore_ascii_case(n)))
        .unwrap_or_default()
}

/// How a song is written in a playlist in `Music/Playlists/`.
pub fn line_for(top: &Path, song: &Path) -> String {
    match song.strip_prefix(top) {
        Ok(rel) => format!("../{}", rel.to_string_lossy().replace('\\', "/")),
        Err(_) => song.to_string_lossy().into_owned(),
    }
}

/// Add `song` to the end of the playlist `name`, making the folder and the file as needed.
/// Through a temporary file and a rename, so a power cut leaves the old playlist or the
/// new one, never half of either.
pub fn add(top: &Path, name: &str, song: &Path) -> std::io::Result<()> {
    let path = path_of(top, name);
    std::fs::create_dir_all(dir(top))?;
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    if text.trim().is_empty() {
        text = "#EXTM3U\n".to_string();
    } else if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&line_for(top, song));
    text.push('\n');
    let tmp = path.with_extension("m3u.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &path)
}

/// Delete a playlist. Only the list goes: the songs it names stay.
pub fn delete(path: &Path) -> std::io::Result<()> {
    std::fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_added_is_written_as_muse_writes_it_and_reads_back() {
        let d = tempfile::tempdir().unwrap();
        let top = d.path().join("Music");
        let song = top.join("Road Trip/01 Highway.mp3");
        std::fs::create_dir_all(song.parent().unwrap()).unwrap();
        std::fs::write(&song, b"").unwrap();
        assert_eq!(new_name(&top), "Playlist 1");
        add(&top, "Playlist 1", &song).unwrap();
        add(&top, "Playlist 1", &song).unwrap();
        let text = std::fs::read_to_string(path_of(&top, "Playlist 1")).unwrap();
        assert_eq!(
            text,
            "#EXTM3U\n../Road Trip/01 Highway.mp3\n../Road Trip/01 Highway.mp3\n"
        );
        let songs = crate::music::library::playlist_songs(&path_of(&top, "Playlist 1"));
        assert_eq!(songs.len(), 2);
        assert!(songs
            .iter()
            .all(|s| s.ends_with("Road Trip/01 Highway.mp3") && s.is_file()));
        assert_eq!(names(&top), ["Playlist 1"]);
        assert_eq!(new_name(&top), "Playlist 2");
        delete(&path_of(&top, "Playlist 1")).unwrap();
        assert!(names(&top).is_empty());
        assert!(song.is_file());
    }
}
