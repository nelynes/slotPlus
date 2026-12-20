//! slotPlus music cart: album covers, kept on the card the way plorpOS's Muse keeps them.
//!
//! An album is a folder of songs. Its cover is kept beside the folder, in a `.media` folder
//! named after it, the way box art sits in a games folder's `.media`:
//! `Music/Radiohead/The Bends` keeps its cover at `Music/Radiohead/.media/The Bends.jpg`
//! (or `.png`). Songs straight in `Music/` are an album called Singles, whose cover is
//! `Music/.media/Singles.jpg` or `.png`, put there by hand.
//!
//! Looked for in Muse's order: a cover already kept there; else the picture the album's
//! first song carries (ID3, MP4, FLAC or Vorbis tags), written there so it's read once;
//! else a picture in the album's own folder, `cover` or `folder` (`.jpg`, `.jpeg` or
//! `.png`, any case), or failing those the folder's only picture. A card that has been in
//! a plorpOS handheld already has Muse's covers where this looks, and the other way round.

use std::fs::File;
use std::path::{Path, PathBuf};

use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, MetadataRevision, StandardVisualKey};
use symphonia::core::probe::Hint;

/// How big the cover is drawn, square, in screen pixels.
pub const SIDE: usize = 52;

/// Muse's name for the album of songs straight in `Music/`.
pub const SINGLES: &str = "Singles";

/// Where the cover of the album `song` is in is kept, less its extension.
pub fn cover_base(top: &Path, song: &Path) -> Option<PathBuf> {
    let album = song.parent()?;
    if album == top {
        return Some(top.join(".media").join(SINGLES));
    }
    Some(album.parent()?.join(".media").join(album.file_name()?))
}

fn non_empty(p: &Path) -> bool {
    p.metadata().is_ok_and(|m| m.is_file() && m.len() > 0)
}

/// The cover for the album `song` is in, finding it as Muse does (see the module notes),
/// and keeping a picture the song carries beside the album for next time.
pub fn find(top: &Path, song: &Path) -> Option<PathBuf> {
    let base = cover_base(top, song)?;
    for ext in ["jpg", "png"] {
        let kept = base.with_extension(ext);
        if non_empty(&kept) {
            return Some(kept);
        }
    }
    // Singles' songs have nothing to do with one another: its cover is only ever its own.
    if song.parent() == Some(top) {
        return None;
    }
    let first = crate::music::library::songs_in(song.parent()?)
        .into_iter()
        .next()
        .unwrap_or_else(|| song.to_path_buf());
    if let Some((bytes, ext)) = carried(&first).or_else(|| carried(song)) {
        let out = base.with_extension(ext);
        if keep(&out, &bytes) {
            return Some(out);
        }
    }
    folder_image(song.parent()?)
}

/// Write `bytes` to `out` through a temporary name, so nothing ever reads half of one.
fn keep(out: &Path, bytes: &[u8]) -> bool {
    let Some(dir) = out.parent() else {
        return false;
    };
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let tmp = out.with_extension("tmp");
    std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, out).is_ok()
}

/// The picture a song's tags carry: the front cover when it says which, else the first.
/// With the extension its format has, "jpg" or "png".
pub fn carried(song: &Path) -> Option<(Vec<u8>, &'static str)> {
    let file = File::open(song).ok()?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = song.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;
    let mut pictures: Vec<(bool, Vec<u8>)> = Vec::new();
    let mut take = |rev: &MetadataRevision| {
        for v in rev.visuals() {
            let front = v.usage == Some(StandardVisualKey::FrontCover);
            pictures.push((front, v.data.to_vec()));
        }
    };
    if let Some(rev) = probed.metadata.get().as_ref().and_then(|m| m.current()) {
        take(rev);
    }
    if let Some(rev) = probed.format.metadata().current() {
        take(rev);
    }
    let pick = pictures
        .iter()
        .find(|(front, _)| *front)
        .or(pictures.first())?
        .1
        .clone();
    let ext = match () {
        _ if pick.starts_with(&[0xFF, 0xD8]) => "jpg",
        _ if pick.starts_with(b"\x89PNG") => "png",
        _ => return None,
    };
    Some((pick, ext))
}

fn is_picture(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        ["jpg", "jpeg", "png"]
            .iter()
            .any(|x| e.eq_ignore_ascii_case(x))
    })
}

/// A picture in the album's own folder: cover or folder by name, else its only picture.
pub fn folder_image(dir: &Path) -> Option<PathBuf> {
    let mut pictures: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && is_picture(p)
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    pictures.sort();
    let named = pictures.iter().find(|p| {
        p.file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("cover") || s.eq_ignore_ascii_case("folder"))
    });
    match (named, pictures.len()) {
        (Some(p), _) => Some(p.clone()),
        (None, 1) => pictures.pop(),
        _ => None,
    }
}

/// A cover as the player draws it: `SIDE` by `SIDE`, the middle square of the picture,
/// each pixel the average of the ones it covers.
pub fn load(path: &Path) -> Option<Vec<[u8; 3]>> {
    pixels(&std::fs::read(path).ok()?, SIDE)
}

/// slotPlus 3.4: a picture's bytes as a cover `side` by `side` (Book-On's are larger).
pub fn pixels(bytes: &[u8], side_out: usize) -> Option<Vec<[u8; 3]>> {
    let png = crate::art::make::as_png(bytes)?;
    let (rgba, w, h) = slot_ui::decode_png_bytes(&png)?;
    let (w, h) = (w as usize, h as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let side = w.min(h);
    let (ox, oy) = ((w - side) / 2, (h - side) / 2);
    let mut out = vec![[0u8; 3]; side_out * side_out];
    for (i, px) in out.iter_mut().enumerate() {
        let (cx, cy) = (i % side_out, i / side_out);
        let (x0, x1) = (
            ox + cx * side / side_out,
            ox + ((cx + 1) * side / side_out).max(cx * side / side_out + 1),
        );
        let (y0, y1) = (
            oy + cy * side / side_out,
            oy + ((cy + 1) * side / side_out).max(cy * side / side_out + 1),
        );
        let mut sum = [0u32; 4];
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                let at = (y * w + x) * 4;
                let a = rgba[at + 3] as u32;
                for k in 0..3 {
                    sum[k] += rgba[at + k] as u32 * a / 255;
                }
                sum[3] += 1;
            }
        }
        let n = sum[3].max(1);
        *px = [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8];
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_are_kept_beside_the_album_as_muse_keeps_them() {
        let top = Path::new("/card/Music");
        assert_eq!(
            cover_base(top, &top.join("Radiohead/The Bends/01 Planet Telex.mp3")),
            Some(top.join("Radiohead/.media/The Bends"))
        );
        assert_eq!(
            cover_base(top, &top.join("Road Trip/01 Highway.mp3")),
            Some(top.join(".media/Road Trip"))
        );
        assert_eq!(
            cover_base(top, &top.join("Loose.mp3")),
            Some(top.join(".media/Singles"))
        );
    }

    #[test]
    fn a_folder_picture_named_cover_or_folder_wins_else_its_only_one() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(a.join("back.jpg"), b"x").unwrap();
        assert_eq!(folder_image(&a), Some(a.join("back.jpg")));
        std::fs::write(a.join("inlay.png"), b"x").unwrap();
        assert_eq!(folder_image(&a), None);
        std::fs::write(a.join("Folder.JPG"), b"x").unwrap();
        assert_eq!(folder_image(&a), Some(a.join("Folder.JPG")));
    }
}
