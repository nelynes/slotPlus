//! slotPlus 3.4: an `.m4b` (or `.m4a`) audiobook's chapters, read from the file's own index.
//!
//! MP4 files carry chapters one of two ways, often both: a QuickTime chapter track (a text
//! track the audio track points at with a `chap` reference, one sample per chapter, its
//! title as the sample's text), or Nero's `chpl` list in `moov/udta`. The QuickTime track is
//! read first, as Apple's tools and most converters write it; Nero's list is the fallback.
//! Only the file's index (`moov`) is read, never its sound, and a chapter title comes from
//! the few bytes of its text sample.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// One chapter: where it starts in the file, and its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapter {
    pub start_ms: u64,
    pub title: String,
}

/// The index is read whole; one bigger than this is passed over.
const MAX_MOOV: u64 = 64 << 20;

/// The chapters of the MP4 file at `path`, in order; empty when it has none (or isn't one).
pub fn read(path: &Path) -> Vec<Chapter> {
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    let Some(moov) = find_moov(&mut file) else {
        return Vec::new();
    };
    let mut chapters = quicktime(&moov, &mut file).unwrap_or_default();
    if chapters.len() < 2 {
        chapters = nero(&moov).unwrap_or_default();
    }
    chapters.sort_by_key(|c| c.start_ms);
    chapters.dedup_by_key(|c| c.start_ms);
    chapters
}

/// The `moov` box's contents, found among the file's top-level boxes.
fn find_moov(file: &mut File) -> Option<Vec<u8>> {
    let len = file.metadata().ok()?.len();
    let mut at = 0u64;
    while at + 8 <= len {
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut head = [0u8; 16];
        file.read_exact(&mut head[..8]).ok()?;
        let mut size = u32::from_be_bytes(head[..4].try_into().ok()?) as u64;
        let kind: [u8; 4] = head[4..8].try_into().ok()?;
        let mut header = 8;
        if size == 1 {
            file.read_exact(&mut head[8..16]).ok()?;
            size = u64::from_be_bytes(head[8..16].try_into().ok()?);
            header = 16;
        } else if size == 0 {
            size = len - at;
        }
        if size < header {
            return None;
        }
        if &kind == b"moov" {
            let body = size - header;
            if body > MAX_MOOV {
                return None;
            }
            let mut out = vec![0u8; body as usize];
            file.read_exact(&mut out).ok()?;
            return Some(out);
        }
        at += size;
    }
    None
}

/// The boxes in `data`, each as (kind, contents).
fn boxes(data: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + 8 <= data.len() {
        let mut size = u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
        let kind: [u8; 4] = data[at + 4..at + 8].try_into().unwrap();
        let mut header = 8;
        if size == 1 {
            if at + 16 > data.len() {
                break;
            }
            size = u64::from_be_bytes(data[at + 8..at + 16].try_into().unwrap()) as usize;
            header = 16;
        } else if size == 0 {
            size = data.len() - at;
        }
        if size < header || at + size > data.len() {
            break;
        }
        out.push((kind, &data[at + header..at + size]));
        at += size;
    }
    out
}

fn child<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data)
        .into_iter()
        .find(|(k, _)| k == kind)
        .map(|(_, b)| b)
}

fn path<'a>(data: &'a [u8], kinds: &[&[u8; 4]]) -> Option<&'a [u8]> {
    kinds.iter().try_fold(data, |d, k| child(d, k))
}

fn be32(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

fn be64(d: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(d.get(at..at + 8)?.try_into().ok()?))
}

/// Nero's chapter list: a version, then a count and each chapter's start (in units of
/// 100 ns) and title.
fn nero(moov: &[u8]) -> Option<Vec<Chapter>> {
    let chpl = path(moov, &[b"udta", b"chpl"])?;
    let version = *chpl.first()?;
    let mut at = 4 + if version >= 1 { 4 } else { 0 };
    let count = *chpl.get(at)? as usize;
    at += 1;
    let mut out = Vec::new();
    for _ in 0..count {
        let start = be64(chpl, at)?;
        let len = *chpl.get(at + 8)? as usize;
        let title = chpl.get(at + 9..at + 9 + len)?;
        out.push(Chapter {
            start_ms: start / 10_000,
            title: String::from_utf8_lossy(title).trim().to_string(),
        });
        at += 9 + len;
    }
    Some(out)
}

/// A track's id, and its contents.
fn tracks(moov: &[u8]) -> Vec<(u32, &[u8])> {
    boxes(moov)
        .into_iter()
        .filter(|(k, _)| k == b"trak")
        .filter_map(|(_, trak)| {
            let tkhd = child(trak, b"tkhd")?;
            let id = match tkhd.first()? {
                1 => be32(tkhd, 4 + 16)?,
                _ => be32(tkhd, 4 + 8)?,
            };
            Some((id, trak))
        })
        .collect()
}

/// The QuickTime chapter track: the track another names with a `chap` reference, its samples'
/// times from `stts` and their text from where `stsc`, `stco` and `stsz` put them.
fn quicktime(moov: &[u8], file: &mut File) -> Option<Vec<Chapter>> {
    let all = tracks(moov);
    let chap_id = all.iter().find_map(|(_, trak)| {
        let chap = path(trak, &[b"tref", b"chap"])?;
        be32(chap, 0)
    })?;
    let trak = all.iter().find(|(id, _)| *id == chap_id)?.1;
    let mdia = child(trak, b"mdia")?;
    let mdhd = child(mdia, b"mdhd")?;
    let scale = match mdhd.first()? {
        1 => be32(mdhd, 4 + 16)?,
        _ => be32(mdhd, 4 + 8)?,
    }
    .max(1) as u64;
    let stbl = path(mdia, &[b"minf", b"stbl"])?;

    // Each sample's start, in the track's time scale.
    let stts = child(stbl, b"stts")?;
    let mut starts = Vec::new();
    let mut t = 0u64;
    for e in 0..be32(stts, 4)? as usize {
        let (n, delta) = (be32(stts, 8 + e * 8)?, be32(stts, 12 + e * 8)?);
        for _ in 0..n.min(10_000) {
            starts.push(t);
            t += delta as u64;
        }
    }

    // Each sample's size.
    let stsz = child(stbl, b"stsz")?;
    let fixed = be32(stsz, 4)?;
    let count = be32(stsz, 8)? as usize;
    let sizes: Vec<u32> = (0..count.min(starts.len()))
        .map(|i| match fixed {
            0 => be32(stsz, 12 + i * 4).unwrap_or(0),
            f => f,
        })
        .collect();

    // Each chunk's offset in the file.
    let offsets: Vec<u64> = match (child(stbl, b"stco"), child(stbl, b"co64")) {
        (Some(stco), _) => (0..be32(stco, 4)? as usize)
            .filter_map(|i| be32(stco, 8 + i * 4).map(u64::from))
            .collect(),
        (None, Some(co64)) => (0..be32(co64, 4)? as usize)
            .filter_map(|i| be64(co64, 8 + i * 8))
            .collect(),
        _ => return None,
    };

    // Which chunk each sample is in, from the runs `stsc` lists.
    let stsc = child(stbl, b"stsc")?;
    let runs: Vec<(u32, u32)> = (0..be32(stsc, 4)? as usize)
        .filter_map(|i| Some((be32(stsc, 8 + i * 12)?, be32(stsc, 12 + i * 12)?)))
        .collect();
    let mut places = Vec::new();
    for (chunk, offset) in offsets.iter().enumerate() {
        let first = chunk as u32 + 1;
        let per = runs
            .iter()
            .rev()
            .find(|(from, _)| *from <= first)
            .map_or(1, |(_, n)| *n);
        let mut at = *offset;
        for _ in 0..per {
            let i = places.len();
            let Some(size) = sizes.get(i) else {
                break;
            };
            places.push((at, *size));
            at += *size as u64;
        }
    }

    let mut out = Vec::new();
    for (i, (offset, size)) in places.into_iter().enumerate() {
        let start = *starts.get(i)?;
        let mut text = vec![0u8; size.min(1024) as usize];
        file.seek(SeekFrom::Start(offset)).ok()?;
        file.read_exact(&mut text).ok()?;
        out.push(Chapter {
            start_ms: start * 1000 / scale,
            title: sample_text(&text),
        });
    }
    Some(out)
}

/// A text sample's words: a 16-bit length, then UTF-8 (or UTF-16 with a byte-order mark).
fn sample_text(sample: &[u8]) -> String {
    let len = sample
        .get(..2)
        .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize);
    let body = sample.get(2..2 + len).unwrap_or(&[]);
    let text = match body {
        [0xfe, 0xff, rest @ ..] => String::from_utf16_lossy(
            &rest
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect::<Vec<_>>(),
        ),
        [0xff, 0xfe, rest @ ..] => String::from_utf16_lossy(
            &rest
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect::<Vec<_>>(),
        ),
        _ => String::from_utf8_lossy(body).into_owned(),
    };
    text.trim().to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        b.extend_from_slice(kind);
        b.extend_from_slice(body);
        b
    }

    fn full(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut b = vec![0, 0, 0, 0];
        b.extend_from_slice(body);
        bx(kind, &b)
    }

    fn words(ws: &[u32]) -> Vec<u8> {
        ws.iter().flat_map(|w| w.to_be_bytes()).collect()
    }

    /// An MP4 file's skeleton with chapters: a QuickTime chapter track when `titles` are
    /// given (its text in an `mdat` before `moov`, as most files have it), and Nero's list.
    pub(crate) fn m4b(path: &Path, starts_ms: &[u64], titles: &[&str], nero: bool) {
        let ftyp = bx(b"ftyp", b"M4B \0\0\0\0M4B mp42isom");
        let mut mdat_body = Vec::new();
        let mut offsets = Vec::new();
        let mut sizes = Vec::new();
        let head = ftyp.len() as u32 + 8;
        for t in titles {
            offsets.push(head + mdat_body.len() as u32);
            let mut s = (t.len() as u16).to_be_bytes().to_vec();
            s.extend_from_slice(t.as_bytes());
            sizes.push(s.len() as u32);
            mdat_body.extend_from_slice(&s);
        }
        let mdat = bx(b"mdat", &mdat_body);

        let tkhd = |id: u32| full(b"tkhd", &words(&[0, 0, id, 0, 0]));
        let mut moov_body = Vec::new();
        let mut audio = tkhd(1);
        if !titles.is_empty() {
            audio.extend(bx(b"tref", &bx(b"chap", &words(&[2]))));
        }
        moov_body.extend(bx(b"trak", &audio));
        if !titles.is_empty() {
            let n = titles.len();
            let mut stts = vec![n as u32];
            for (i, s) in starts_ms.iter().enumerate() {
                let next = starts_ms.get(i + 1).copied().unwrap_or(s + 1000);
                stts.extend([1, (next - s) as u32]);
            }
            let mut stsz = vec![0, n as u32];
            stsz.extend(&sizes);
            let mut stco = vec![n as u32];
            stco.extend(&offsets);
            let stbl = [
                full(b"stts", &words(&stts)),
                full(b"stsz", &words(&stsz)),
                full(b"stsc", &words(&[1, 1, 1, 1])),
                full(b"stco", &words(&stco)),
            ]
            .concat();
            let mdia = [
                full(b"mdhd", &words(&[0, 0, 1000, 0, 0])),
                bx(b"minf", &bx(b"stbl", &stbl)),
            ]
            .concat();
            let trak = [tkhd(2), bx(b"mdia", &mdia)].concat();
            moov_body.extend(bx(b"trak", &trak));
        }
        if nero {
            let mut chpl = vec![1, 0, 0, 0, 0, 0, 0, 0, starts_ms.len() as u8];
            for (i, s) in starts_ms.iter().enumerate() {
                chpl.extend((s * 10_000).to_be_bytes());
                let t = format!("Nero {}", i + 1);
                chpl.push(t.len() as u8);
                chpl.extend(t.as_bytes());
            }
            moov_body.extend(bx(b"udta", &bx(b"chpl", &chpl)));
        }
        let moov = bx(b"moov", &moov_body);
        std::fs::write(path, [ftyp, mdat, moov].concat()).unwrap();
    }

    #[test]
    fn a_quicktime_chapter_track_gives_each_chapter_its_start_and_title() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("book.m4b");
        m4b(
            &p,
            &[0, 61_500, 3_600_000],
            &["Opening", "The Road", "Home"],
            true,
        );
        let got = read(&p);
        assert_eq!(
            got,
            vec![
                Chapter {
                    start_ms: 0,
                    title: "Opening".into()
                },
                Chapter {
                    start_ms: 61_500,
                    title: "The Road".into()
                },
                Chapter {
                    start_ms: 3_600_000,
                    title: "Home".into()
                },
            ]
        );
    }

    #[test]
    fn nero_s_list_is_the_fallback() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("book.m4b");
        m4b(&p, &[0, 90_000], &[], true);
        let got = read(&p);
        assert_eq!(got.len(), 2);
        assert_eq!(
            got[1],
            Chapter {
                start_ms: 90_000,
                title: "Nero 2".into()
            }
        );
    }

    #[test]
    fn a_file_with_no_chapters_or_no_index_has_none() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("book.m4b");
        m4b(&p, &[], &[], false);
        assert!(read(&p).is_empty());
        let junk = d.path().join("junk.m4b");
        std::fs::write(&junk, b"not an mp4 at all").unwrap();
        assert!(read(&junk).is_empty());
    }
}
