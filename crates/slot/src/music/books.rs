//! slotPlus 3.4: Book-On, the audiobook cart, run as a core of slotPlus's own beside Play-On.
//!
//! Its "ROM" is the card's `Audiobooks/` folder. A book is a folder of its parts (in name
//! order, any discs inside it included), or one file loose in the folder, or one `.m4b` of
//! several beside each other in an author's folder. A folder with no sound of its own but
//! books inside it is an author's: its name goes under its books' titles.
//!
//! Two screens. The shelf lists the books, the ones being read first, most recent at the
//! top, then the new ones, then the finished ones, each with how far it's got. A opens one
//! and plays it from its place. Reading shows the book playing: its cover, its chapter (an
//! `.m4b`'s own chapters, or one per file), and how far through the chapter and the book it
//! is. START or A plays and pauses; Left goes back 15 seconds and Right on 30 (held, again
//! and again); L and R go to the chapter before (or the start of this one) and the next; Up
//! and Down change the speed, 0.8x to 2x with the voice's pitch kept, and Y puts it back to
//! 1x; X opens More (the sleep timer, which can stop at the end of the chapter, marking it
//! finished, starting over); B goes back to the shelf while it plays on. SELECT changes the
//! colours. Played again after a pause, a book winds back a few seconds first.
//!
//! Each book's place, speed and whether it's finished are kept in the cart's save, with
//! which book was playing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use slot_retro::{AvInfo, ButtonMask, CoreError, RetroCore};
use slot_store::music::is_book_file;

use super::book_scene::Scene;
use super::chapters;
use super::cover;
use super::decode::{Song, OUT_RATE};
use super::library::natural_cmp;
use super::lid_keys::{self, LidKey};
use super::player::set_playing;
use super::screen::{self, clock, Palette, Screen, Type, MONOCHROME};
use super::stretch::Stretch;

const FPS: f64 = 60.0;
const SAVE_MAGIC: &str = "slotplus-books 1";

/// Left and Right: how far back and on.
const BACK_MS: u64 = 15_000;
const ON_MS: u64 = 30_000;
/// Held, they go again after this many frames, then every so many.
const REPEAT_AFTER: u32 = 24;
const REPEAT_EVERY: u32 = 12;
/// Up and Down on the shelf: held, they move on after this, then every so many.
const LIST_AFTER: u32 = 18;
const LIST_EVERY: u32 = 5;
/// L goes to the start of the chapter unless it's just begun; then to the one before.
const CHAPTER_GRACE_MS: u64 = 3_000;
/// The speeds, in hundredths.
pub const SPEEDS: [u16; 11] = [80, 90, 100, 110, 120, 125, 130, 140, 150, 175, 200];
/// Played again after a pause this long, a book first winds back this far; and further
/// when it's opened or the cart goes back in.
const PAUSE_REWIND_AFTER: u64 = 5 * 60;
const PAUSE_REWIND_MS: u64 = 5_000;
const OPEN_REWIND_MS: u64 = 10_000;
/// The sleep timer's lengths in minutes; `CHAPTER_END` stops at the end of the chapter.
const CHAPTER_END: u32 = u32::MAX;
const SLEEP_STEPS: [u32; 9] = [0, 5, 10, 15, 30, 45, 60, 90, CHAPTER_END];
/// The place is kept this often while a book plays, so little is lost if the power goes.
const KEEP_EVERY: u64 = 60 * 60;
const NOTE_FRAMES: u64 = 150;
/// What the shoulder buttons do with the lid shut, out of the box: L1 and R1 the chapter
/// before and the next, L2 plays and pauses, R2 goes back 15 seconds.
const LID: [LidKey; 4] = [
    LidKey::Previous,
    LidKey::Next,
    LidKey::PlayPause,
    LidKey::WindBack,
];

/// The shelf's rows.
const ROW_H: i32 = 30;
const ROWS_TOP: i32 = 23;
const VISIBLE: usize = 4;
const LIST_RIGHT: i32 = 174;
const SMALL_COVER: usize = 52;
const BIG_COVER: usize = 72;

/// Book-On's own colours: amber on black, like a reading lamp. SELECT swaps in Play-On's
/// Monochrome-ish greys.
pub const AMBER: Palette = Palette {
    back: [0x0c, 0x0a, 0x08],
    line: [0xf0, 0xb0, 0x48],
    dim: [0x86, 0x60, 0x2a],
    text: [0xf0, 0xb0, 0x48],
    text_on: [0xfa, 0xf2, 0xe4],
    note: [0x7c, 0xd0, 0x8c],
    pick: [0x4a, 0x2e, 0x10],
    pick_hi: [0x7a, 0x4c, 0x1a],
    body: [0xfa, 0xf2, 0xe4],
    face: [0x86, 0x60, 0x2a],
    big: [0xf0, 0xb0, 0x48],
    pipe: [0x7c, 0xd0, 0x8c],
    door: [0xf0, 0xb0, 0x48],
};

/// One book: where it is, its name and author, and its parts in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    pub path: PathBuf,
    pub title: String,
    pub author: Option<String>,
    pub tracks: Vec<PathBuf>,
}

fn hidden(p: &Path) -> bool {
    p.file_name()
        .and_then(|n| n.to_str())
        .is_none_or(|n| n.starts_with('.'))
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn by_name(a: &Path, b: &Path) -> std::cmp::Ordering {
    natural_cmp(&a.to_string_lossy(), &b.to_string_lossy())
}

/// A folder's sound files and folders, hidden ones left out, each in name order.
fn listing(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if hidden(&p) {
            continue;
        }
        if p.is_dir() {
            dirs.push(p);
        } else if is_book_file(&p) {
            files.push(p);
        }
    }
    files.sort_by(|a, b| by_name(a, b));
    dirs.sort_by(|a, b| by_name(a, b));
    (files, dirs)
}

/// Every sound file under `dir`, folders' in name order ("Disc 2" after "Disc 1").
fn all_parts(dir: &Path, depth: usize) -> Vec<PathBuf> {
    let (mut files, dirs) = listing(dir);
    if depth > 0 {
        for d in dirs {
            files.extend(all_parts(&d, depth - 1));
        }
    }
    files
}

/// A folder named as one disc or part of a book: "Disc 1", "CD2", "Part 3".
fn is_disc(p: &Path) -> bool {
    let n = name(p).to_lowercase();
    ["disc", "disk", "cd", "part"].iter().any(|w| {
        n.strip_prefix(w).is_some_and(|rest| {
            let rest = rest.trim_start_matches([' ', '_', '-', '.']);
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
        })
    })
}

fn is_m4b(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("m4b"))
}

/// The books in the `Audiobooks/` folder at `top`, by title.
pub fn find(top: &Path) -> Vec<Book> {
    let mut out = Vec::new();
    walk(top, top, None, 3, &mut out);
    out.sort_by(|a, b| natural_cmp(&a.title, &b.title).then_with(|| by_name(&a.path, &b.path)));
    out
}

fn walk(top: &Path, dir: &Path, author: Option<String>, depth: usize, out: &mut Vec<Book>) {
    let (files, dirs) = listing(dir);
    let one_each = |files: &[PathBuf], author: Option<String>, out: &mut Vec<Book>| {
        for f in files {
            out.push(Book {
                path: f.clone(),
                title: stem(f),
                author: author.clone(),
                tracks: vec![f.clone()],
            });
        }
    };
    // Files loose in `Audiobooks/` are a book each, as are several `.m4b`s side by side (in
    // an author's folder, whose name goes under them).
    if dir == top {
        one_each(&files, author.clone(), out);
    } else if files.len() > 1 && files.iter().all(|f| is_m4b(f)) {
        one_each(&files, Some(name(dir)), out);
    } else if !files.is_empty() || (!dirs.is_empty() && dirs.iter().all(|d| is_disc(d))) {
        // A folder with sound in it is a book, and so is one of discs.
        out.push(Book {
            path: dir.to_path_buf(),
            title: name(dir),
            author,
            tracks: all_parts(dir, 2),
        });
        return;
    }
    if depth == 0 {
        return;
    }
    let group = (dir != top).then(|| name(dir));
    for d in dirs {
        walk(top, &d, group.clone().or(author.clone()), depth - 1, out);
    }
}

/// A chapter: which part it's in, where it starts there, and its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub track: usize,
    pub start_ms: u64,
    pub title: String,
}

/// A book's chapters: an `.m4b` or `.m4a` part's own, else one for each part.
pub fn marks_for(book: &Book) -> Vec<Mark> {
    let mut out = Vec::new();
    for (i, t) in book.tracks.iter().enumerate() {
        let mp4 = t.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            ["m4b", "m4a", "mp4"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        });
        let own = match mp4 {
            true => chapters::read(t),
            false => Vec::new(),
        };
        if own.len() >= 2 {
            for c in own {
                out.push(Mark {
                    track: i,
                    start_ms: c.start_ms,
                    title: c.title,
                });
            }
        } else {
            let title = match book.tracks.len() {
                1 => book.title.clone(),
                _ => stem(t),
            };
            out.push(Mark {
                track: i,
                start_ms: 0,
                title,
            });
        }
    }
    out
}

/// Where a book is: kept in the save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub track: usize,
    pub ms: u64,
    /// In hundredths; 0 for not set (1x).
    pub speed: u16,
    pub finished: bool,
    /// When it was last opened, as a count that goes up: the most recent is the highest.
    pub seen: u64,
    /// Each part's length, once worked out.
    pub lengths: Vec<u64>,
}

impl Place {
    fn speed(&self) -> u16 {
        match self.speed {
            0 => 100,
            s => s,
        }
    }

    fn started(&self) -> bool {
        self.seen > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Shelf,
    Reading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoreRow {
    Sleep,
    Finished,
    StartOver,
}

const MORE_ROWS: [MoreRow; 3] = [MoreRow::Sleep, MoreRow::Finished, MoreRow::StartOver];

/// A cover being read: its two sizes.
type Covers = Option<(Vec<[u8; 3]>, Vec<[u8; 3]>)>;

pub struct BookPlayer {
    top: PathBuf,
    books: Vec<Book>,
    /// The books in the shelf's order, as indexes into `books`.
    order: Vec<usize>,
    places: HashMap<String, Place>,
    seen: u64,
    view: View,
    cursor: usize,
    first: usize,
    current: Option<usize>,
    marks: Vec<Mark>,
    track: usize,
    song: Option<Song>,
    stretch: Stretch,
    /// Whether the sound is going through `stretch` (any speed but 1x).
    stretching: bool,
    paused: bool,
    paused_at: u64,
    /// How far to wind back when it next plays (after the cart went in, say).
    rewind_due: u64,
    more: Option<usize>,
    sleep_minutes: u32,
    sleep_left: u64,
    sleep_chapter: Option<usize>,
    note: Option<(String, u64)>,
    held: u16,
    held_for: u32,
    monochrome: bool,
    screen: Screen,
    audio: Vec<i16>,
    frame: u64,
    kept: Vec<u8>,
    kept_at: u64,
    covers: HashMap<PathBuf, Covers>,
    cover_job: Option<(PathBuf, Receiver<Covers>)>,
    lengths_job: Option<Receiver<(String, Vec<u64>)>>,
    lid_paused: bool,
    /// Yan-chan: peeking in on the shelf, and reading in his chair while a book plays.
    scene: Scene,
}

impl Default for BookPlayer {
    fn default() -> Self {
        BookPlayer::new()
    }
}

fn samples_at(frame: u64) -> u64 {
    (frame as f64 * OUT_RATE as f64 / FPS) as u64
}

impl BookPlayer {
    pub fn new() -> BookPlayer {
        BookPlayer {
            top: PathBuf::new(),
            books: Vec::new(),
            order: Vec::new(),
            places: HashMap::new(),
            seen: 0,
            view: View::Shelf,
            cursor: 0,
            first: 0,
            current: None,
            marks: Vec::new(),
            track: 0,
            song: None,
            stretch: Stretch::new(),
            stretching: false,
            paused: true,
            paused_at: 0,
            rewind_due: 0,
            more: None,
            sleep_minutes: 0,
            sleep_left: 0,
            sleep_chapter: None,
            note: None,
            held: 0,
            held_for: 0,
            monochrome: false,
            screen: Screen::default(),
            audio: Vec::new(),
            frame: 0,
            kept: Vec::new(),
            kept_at: 0,
            covers: HashMap::new(),
            cover_job: None,
            lengths_job: None,
            lid_paused: false,
            scene: Scene::new(),
        }
    }

    pub fn view(&self) -> View {
        self.view
    }

    pub fn books(&self) -> &[Book] {
        &self.books
    }

    /// The book under the cursor on the shelf.
    pub fn selected(&self) -> Option<&Book> {
        self.order.get(self.cursor).map(|i| &self.books[*i])
    }

    pub fn current(&self) -> Option<&Book> {
        self.current.map(|i| &self.books[i])
    }

    pub fn paused(&self) -> bool {
        self.paused || self.song.is_none()
    }

    pub fn track(&self) -> usize {
        self.track
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    pub fn place_of(&self, book: &Book) -> Option<&Place> {
        self.places.get(&self.rel(&book.path))
    }

    fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.top)
            .unwrap_or(p)
            .to_string_lossy()
            .into_owned()
    }

    fn speed(&self) -> u16 {
        self.current()
            .and_then(|b| self.place_of(b))
            .map_or(100, Place::speed)
    }

    pub fn speed_x(&self) -> f32 {
        self.speed() as f32 / 100.0
    }

    /// Where the part playing is, in milliseconds.
    pub fn position_ms(&self) -> u64 {
        match (&self.song, self.stretching) {
            (Some(_), true) => self.stretch.position_ms(),
            (Some(song), false) => song.position_ms(),
            (None, _) => self
                .current()
                .and_then(|b| self.place_of(b))
                .map_or(0, |p| p.ms),
        }
    }

    /// The chapter playing: the last one starting at or before where the book is.
    pub fn chapter(&self) -> usize {
        let at = (self.track, self.position_ms());
        self.marks
            .iter()
            .rposition(|m| (m.track, m.start_ms) <= at)
            .unwrap_or(0)
    }

    fn lengths(&self) -> Option<&Vec<u64>> {
        let book = self.current()?;
        let l = &self.place_of(book)?.lengths;
        (l.len() == book.tracks.len() && l.iter().all(|x| *x > 0)).then_some(l)
    }

    fn track_len(&self, track: usize) -> Option<u64> {
        if track == self.track {
            if let Some(l) = self.song.as_ref().and_then(|s| s.length_ms) {
                return Some(l);
            }
        }
        let book = self.current()?;
        self.place_of(book)?
            .lengths
            .get(track)
            .copied()
            .filter(|l| *l > 0)
    }

    /// Where the chapter playing ends: the next one's start, or its part's end.
    fn chapter_span(&self, c: usize) -> (u64, Option<u64>) {
        let Some(m) = self.marks.get(c) else {
            return (0, None);
        };
        let end = match self.marks.get(c + 1) {
            Some(n) if n.track == m.track => Some(n.start_ms),
            _ => self.track_len(m.track),
        };
        (m.start_ms, end)
    }

    /// How far through the whole book, and how long it is, when its parts' lengths are known.
    pub fn book_progress(&self) -> Option<(u64, u64)> {
        let l = self.lengths()?;
        let done: u64 = l[..self.track.min(l.len())].iter().sum::<u64>() + self.position_ms();
        Some((done, l.iter().sum()))
    }

    // ---- The shelf.

    fn sort_shelf(&mut self) {
        let keep = self.order.get(self.cursor).copied();
        let mut order: Vec<usize> = (0..self.books.len()).collect();
        let rank = |i: &usize| {
            let p = self.places.get(&self.rel(&self.books[*i].path));
            match p {
                Some(p) if p.finished => (2, 0),
                Some(p) if p.started() => (0, u64::MAX - p.seen),
                _ => (1, 0),
            }
        };
        order.sort_by_key(rank);
        self.order = order;
        if let Some(i) = keep {
            self.cursor = self.order.iter().position(|o| *o == i).unwrap_or(0);
        }
        self.cursor = self.cursor.min(self.order.len().saturating_sub(1));
        self.show_cursor();
    }

    fn show_cursor(&mut self) {
        if self.cursor < self.first {
            self.first = self.cursor;
        } else if self.cursor >= self.first + VISIBLE {
            self.first = self.cursor + 1 - VISIBLE;
        }
    }

    fn move_cursor(&mut self, by: i32) {
        let n = self.order.len() as i32;
        if n == 0 {
            return;
        }
        self.cursor = (self.cursor as i32 + by).clamp(0, n - 1) as usize;
        self.show_cursor();
        self.scene.nudge(self.frame);
    }

    /// A on the shelf: the book under the cursor, from its place.
    fn open_selected(&mut self) {
        let Some(&i) = self.order.get(self.cursor) else {
            return;
        };
        self.view = View::Reading;
        if self.current == Some(i) && self.song.is_some() {
            self.scene.settle(self.frame);
            return;
        }
        self.open_book(i, true);
        self.scene.enter(self.frame);
    }

    fn open_book(&mut self, i: usize, play: bool) {
        self.remember();
        self.stop();
        self.current = Some(i);
        let book = self.books[i].clone();
        self.marks = marks_for(&book);
        self.seen += 1;
        let key = self.rel(&book.path);
        let place = self.places.entry(key).or_default();
        place.seen = self.seen;
        if place.finished || place.track >= book.tracks.len() {
            // A finished book starts again from the beginning.
            place.finished = false;
            place.track = 0;
            place.ms = 0;
        }
        let (track, ms) = (place.track, place.ms);
        self.start_track(track, ms.saturating_sub(OPEN_REWIND_MS * play as u64));
        self.paused = !play;
        self.paused_at = self.frame;
        self.sort_shelf();
        self.keep();
    }

    // ---- Playing.

    fn stop(&mut self) {
        self.song = None;
        self.stretching = false;
        set_playing(&self.top, false);
    }

    /// Play part `track` of the current book from `ms` in (paused as it was).
    fn start_track(&mut self, track: usize, ms: u64) {
        let Some(path) = self.current().and_then(|b| b.tracks.get(track)).cloned() else {
            self.song = None;
            return;
        };
        self.track = track;
        match Song::open(&path) {
            Ok(mut song) => {
                if ms > 0 {
                    song.seek_ms(ms);
                }
                self.song = Some(song);
                self.reroute();
            }
            Err(_) => {
                self.song = None;
                self.say(format!("Can't play {}", name(&path)));
                self.paused = true;
            }
        }
    }

    /// Send the sound through the speed changer, or around it, for the book's speed.
    fn reroute(&mut self) {
        let want = self.speed() != 100;
        let Some(song) = &mut self.song else {
            return;
        };
        match (self.stretching, want) {
            (false, true) => self.stretch.restart(song),
            (true, false) => {
                let at = self.stretch.position_ms();
                song.seek_ms(at);
            }
            _ => {}
        }
        self.stretching = want;
    }

    /// Jump to `ms` in the part playing.
    fn seek(&mut self, ms: u64) {
        if let Some(song) = &mut self.song {
            song.seek_ms(ms);
            if self.stretching {
                self.stretch.restart(song);
            }
        }
    }

    /// Jump to part `track`, `ms` in, keeping it paused or playing as it was.
    fn go_to(&mut self, track: usize, ms: u64) {
        let paused = self.paused;
        match self.song.is_some() && track == self.track {
            true => self.seek(ms),
            false => self.start_track(track, ms),
        }
        self.paused = paused;
        self.keep();
    }

    fn toggle_pause(&mut self) {
        if self.current.is_none() {
            return self.open_selected();
        }
        if self.song.is_none() {
            let (t, ms) = (self.track, self.position_ms());
            self.start_track(t, ms);
            if self.song.is_none() {
                return;
            }
            self.paused = true;
        }
        if self.paused {
            // Played again after a while, it winds back a little first.
            let mut back = self.rewind_due;
            if self.frame.saturating_sub(self.paused_at) >= PAUSE_REWIND_AFTER {
                back = back.max(PAUSE_REWIND_MS);
            }
            if back > 0 {
                let at = self.position_ms().saturating_sub(back);
                self.seek(at);
            }
            self.rewind_due = 0;
            self.paused = false;
        } else {
            self.paused = true;
            self.paused_at = self.frame;
        }
        if self.sleep_minutes > 0 && self.sleep_minutes != CHAPTER_END {
            self.sleep_left = self.sleep_frames();
        }
        self.keep();
    }

    /// Back 15 seconds (into the part before, if need be).
    fn back(&mut self) {
        if self.current.is_none() {
            return;
        }
        let at = self.position_ms();
        if at >= BACK_MS || self.track == 0 {
            return self.go_to(self.track, at.saturating_sub(BACK_MS));
        }
        let before = self.track - 1;
        let into = self
            .track_len(before)
            .map_or(0, |l| l.saturating_sub(BACK_MS - at));
        self.go_to(before, into);
    }

    /// On 30 seconds (into the next part, if need be).
    fn on(&mut self) {
        if self.current.is_none() {
            return;
        }
        let at = self.position_ms() + ON_MS;
        match self.track_len(self.track) {
            Some(len) if at >= len => {
                let parts = self.current().map_or(0, |b| b.tracks.len());
                if self.track + 1 < parts {
                    self.go_to(self.track + 1, at - len);
                }
            }
            _ => self.go_to(self.track, at),
        }
    }

    fn chapter_back(&mut self) {
        if self.marks.is_empty() {
            return;
        }
        let c = self.chapter();
        let m = &self.marks[c];
        let into = match m.track == self.track {
            true => self.position_ms().saturating_sub(m.start_ms),
            false => 0,
        };
        let to = match into > CHAPTER_GRACE_MS || c == 0 {
            true => c,
            false => c - 1,
        };
        let m = self.marks[to].clone();
        self.go_to(m.track, m.start_ms);
    }

    fn chapter_on(&mut self) {
        let c = self.chapter();
        if let Some(m) = self.marks.get(c + 1).cloned() {
            self.go_to(m.track, m.start_ms);
        }
    }

    fn step_speed(&mut self, by: i32) {
        let now = self.speed();
        let at = SPEEDS.iter().position(|s| *s >= now).unwrap_or(2) as i32;
        let to = SPEEDS[(at + by).clamp(0, SPEEDS.len() as i32 - 1) as usize];
        self.set_speed(to);
    }

    fn set_speed(&mut self, to: u16) {
        let Some(key) = self.current().map(|b| self.rel(&b.path)) else {
            return;
        };
        if let Some(p) = self.places.get_mut(&key) {
            p.speed = to;
        }
        self.reroute();
        self.say(format!("Speed {}", speed_text(to)));
        self.keep();
    }

    /// The book has been read to its end.
    fn finish(&mut self) {
        self.stop();
        self.paused = true;
        if let Some(key) = self.current().map(|b| self.rel(&b.path)) {
            if let Some(p) = self.places.get_mut(&key) {
                p.finished = true;
                p.track = 0;
                p.ms = 0;
            }
        }
        self.track = 0;
        self.say("The End".to_string());
        self.sort_shelf();
        self.keep();
    }

    fn mark_finished(&mut self, book: usize, finished: bool) {
        let key = self.rel(&self.books[book].path);
        let p = self.places.entry(key).or_default();
        p.finished = finished;
        if finished {
            p.track = 0;
            p.ms = 0;
            if self.current == Some(book) {
                self.stop();
                self.paused = true;
                self.track = 0;
            }
        } else if p.seen == 0 {
            self.seen += 1;
            p.seen = self.seen;
        }
        self.sort_shelf();
        self.keep();
    }

    fn start_over(&mut self, book: usize) {
        let key = self.rel(&self.books[book].path);
        let p = self.places.entry(key).or_default();
        p.finished = false;
        p.track = 0;
        p.ms = 0;
        if self.current == Some(book) {
            self.go_to(0, 0);
        }
        self.say("From the start".to_string());
        self.keep();
    }

    fn play(&mut self, frames: usize) {
        self.audio.clear();
        self.audio.resize(frames * 2, 0);
        if self.paused {
            return;
        }
        let speed = self.speed_x();
        let mut done = 0;
        while done < frames {
            let Some(song) = &mut self.song else {
                return;
            };
            let out = &mut self.audio[done * 2..];
            let (made, ended) = match self.stretching {
                true => {
                    let m = self.stretch.fill(song, out, speed);
                    (m, self.stretch.ended())
                }
                false => {
                    let m = song.fill(out);
                    (m, song.ended())
                }
            };
            done += made;
            if !ended {
                break;
            }
            let parts = self.current().map_or(0, |b| b.tracks.len());
            if self.track + 1 >= parts {
                return self.finish();
            }
            self.start_track(self.track + 1, 0);
            if self.song.is_none() {
                return;
            }
        }
        self.tick_sleep();
    }

    fn sleep_frames(&self) -> u64 {
        (self.sleep_minutes as f64 * 60.0 * FPS) as u64
    }

    fn step_sleep(&mut self, by: i32) {
        let at = SLEEP_STEPS
            .iter()
            .position(|m| *m == self.sleep_minutes)
            .unwrap_or(0) as i32;
        let n = SLEEP_STEPS.len() as i32;
        self.sleep_minutes = SLEEP_STEPS[(at + by).rem_euclid(n) as usize];
        self.sleep_left = self.sleep_frames();
        self.sleep_chapter = (self.sleep_minutes == CHAPTER_END).then(|| self.chapter());
    }

    fn tick_sleep(&mut self) {
        let stop = match self.sleep_minutes {
            0 => false,
            CHAPTER_END => self.sleep_chapter.is_some_and(|c| c != self.chapter()),
            _ => {
                self.sleep_left = self.sleep_left.saturating_sub(1);
                self.sleep_left == 0
            }
        };
        if stop {
            self.paused = true;
            self.paused_at = self.frame;
            self.sleep_minutes = 0;
            self.sleep_chapter = None;
            self.say("Sleep timer: paused".to_string());
            self.keep();
        }
    }

    fn sleep_text(&self) -> Option<String> {
        match self.sleep_minutes {
            0 => None,
            CHAPTER_END => Some("SLEEP: END OF CH".to_string()),
            _ => {
                let left = (self.sleep_left as f64 / FPS / 60.0).ceil() as u64;
                Some(format!("SLEEP {left}M"))
            }
        }
    }

    fn say(&mut self, words: String) {
        self.note = Some((words, self.frame + NOTE_FRAMES));
    }

    // ---- Buttons.

    fn input(&mut self, mask: u16) {
        let fresh = mask & !self.held;
        self.held = mask;
        let pressed = |b: u16| fresh & b != 0;
        if self.more.is_some() {
            return self.more_input(fresh);
        }
        if pressed(ButtonMask::X) {
            if self.view == View::Reading || !self.order.is_empty() {
                self.more = Some(0);
            }
            return;
        }
        if pressed(ButtonMask::SELECT) {
            self.monochrome = !self.monochrome;
            self.keep();
        }
        if pressed(ButtonMask::START) {
            self.toggle_pause();
        }
        match self.view {
            View::Shelf => self.shelf_input(mask, fresh),
            View::Reading => self.reading_input(mask, fresh),
        }
    }

    /// How a held button repeats: true on the press, then after a moment, then often.
    fn repeats(&mut self, mask: u16, fresh: u16, buttons: u16, after: u32, every: u32) -> bool {
        if fresh & buttons != 0 {
            self.held_for = 0;
            return true;
        }
        if mask & buttons == 0 {
            return false;
        }
        self.held_for += 1;
        self.held_for >= after && (self.held_for - after).is_multiple_of(every)
    }

    fn shelf_input(&mut self, mask: u16, fresh: u16) {
        let pressed = |b: u16| fresh & b != 0;
        if pressed(ButtonMask::A) {
            return self.open_selected();
        }
        if pressed(ButtonMask::B) && self.current.is_some() {
            self.view = View::Reading;
            return;
        }
        let ud = ButtonMask::UP | ButtonMask::DOWN;
        if self.repeats(mask, fresh, ud, LIST_AFTER, LIST_EVERY) {
            match mask & ButtonMask::DOWN != 0 {
                true => self.move_cursor(1),
                false => self.move_cursor(-1),
            }
        }
        if pressed(ButtonMask::RIGHT) {
            self.move_cursor(VISIBLE as i32);
        }
        if pressed(ButtonMask::LEFT) {
            self.move_cursor(-(VISIBLE as i32));
        }
    }

    fn reading_input(&mut self, mask: u16, fresh: u16) {
        let pressed = |b: u16| fresh & b != 0;
        if pressed(ButtonMask::B) {
            self.view = View::Shelf;
            if let Some(i) = self.current {
                self.cursor = self.order.iter().position(|o| *o == i).unwrap_or(0);
                self.show_cursor();
            }
            return;
        }
        if pressed(ButtonMask::A) {
            self.toggle_pause();
        }
        if pressed(ButtonMask::L) {
            self.chapter_back();
        }
        if pressed(ButtonMask::R) {
            self.chapter_on();
        }
        if pressed(ButtonMask::UP) {
            self.step_speed(1);
        }
        if pressed(ButtonMask::DOWN) {
            self.step_speed(-1);
        }
        if pressed(ButtonMask::Y) && self.speed() != 100 {
            self.set_speed(100);
        }
        let lr = ButtonMask::LEFT | ButtonMask::RIGHT;
        if self.repeats(mask, fresh, lr, REPEAT_AFTER, REPEAT_EVERY) {
            match mask & ButtonMask::RIGHT != 0 {
                true => self.on(),
                false => self.back(),
            }
        }
    }

    /// The book More is about: the one playing on the Reading screen, the one under the
    /// cursor on the shelf.
    fn more_book(&self) -> Option<usize> {
        match self.view {
            View::Reading => self.current,
            View::Shelf => self.order.get(self.cursor).copied(),
        }
    }

    fn more_input(&mut self, fresh: u16) {
        let pressed = |b: u16| fresh & b != 0;
        let Some(row) = self.more else {
            return;
        };
        if pressed(ButtonMask::X) || pressed(ButtonMask::B) {
            self.more = None;
            return;
        }
        let n = MORE_ROWS.len();
        if pressed(ButtonMask::DOWN) {
            self.more = Some((row + 1) % n);
        }
        if pressed(ButtonMask::UP) {
            self.more = Some((row + n - 1) % n);
        }
        let row = MORE_ROWS[self.more.unwrap_or(0)];
        let book = self.more_book();
        match row {
            MoreRow::Sleep => {
                if pressed(ButtonMask::RIGHT) || pressed(ButtonMask::A) {
                    self.step_sleep(1);
                }
                if pressed(ButtonMask::LEFT) {
                    self.step_sleep(-1);
                }
            }
            MoreRow::Finished if pressed(ButtonMask::A) => {
                if let Some(b) = book {
                    let done = self.places.get(&self.rel(&self.books[b].path));
                    let done = done.is_some_and(|p| p.finished);
                    self.mark_finished(b, !done);
                    self.more = None;
                }
            }
            MoreRow::StartOver if pressed(ButtonMask::A) => {
                if let Some(b) = book {
                    self.start_over(b);
                    self.more = None;
                }
            }
            _ => {}
        }
    }

    fn lid_jobs(&mut self) {
        for job in lid_keys::take() {
            match job {
                LidKey::PlayPause => {
                    self.toggle_pause();
                    self.lid_paused = self.paused;
                }
                LidKey::Previous => self.chapter_back(),
                LidKey::Next => self.chapter_on(),
                LidKey::WindBack => self.back(),
                LidKey::WindOn => self.on(),
                LidKey::PlayOrder | LidKey::Nothing | LidKey::VolumeDown | LidKey::VolumeUp => {}
            }
        }
    }

    // ---- Keeping.

    /// The current book's place, from where it is now.
    fn remember(&mut self) {
        let Some(key) = self.current().map(|b| self.rel(&b.path)) else {
            return;
        };
        let (track, ms) = (self.track, self.position_ms());
        let finished = self.places.get(&key).is_some_and(|p| p.finished);
        if let Some(p) = self.places.get_mut(&key) {
            if !finished {
                p.track = track;
                p.ms = ms;
            }
        }
    }

    fn keep(&mut self) {
        self.remember();
        self.kept_at = self.frame;
        let current = self
            .current()
            .map(|b| self.rel(&b.path))
            .unwrap_or_default();
        let theme = match self.monochrome {
            true => "monochrome",
            false => "amber",
        };
        let mut text = format!("{SAVE_MAGIC}\ncurrent\t{current}\ntheme\t{theme}\n");
        let mut keys: Vec<&String> = self.places.keys().collect();
        keys.sort();
        for k in keys {
            let p = &self.places[k];
            let lengths: Vec<String> = p.lengths.iter().map(u64::to_string).collect();
            text.push_str(&format!(
                "book\t{k}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                p.track,
                p.ms,
                p.speed,
                p.finished as u8,
                p.seen,
                lengths.join(",")
            ));
        }
        self.kept = text.into_bytes();
    }

    fn resume(&mut self, data: &[u8]) -> bool {
        let text = String::from_utf8_lossy(data);
        let mut lines = text.lines();
        if lines.next() != Some(SAVE_MAGIC) {
            return false;
        }
        let mut current = None;
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["current", c] if !c.is_empty() => current = Some(c.to_string()),
                ["theme", t] => self.monochrome = *t == "monochrome",
                ["book", k, track, ms, speed, fin, seen, lengths] => {
                    let n = |s: &str| s.parse::<u64>().unwrap_or(0);
                    let p = Place {
                        track: n(track) as usize,
                        ms: n(ms),
                        speed: n(speed) as u16,
                        finished: *fin == "1",
                        seen: n(seen),
                        lengths: lengths
                            .split(',')
                            .filter(|s| !s.is_empty())
                            .map(n)
                            .collect(),
                    };
                    self.seen = self.seen.max(p.seen);
                    self.places.insert(k.to_string(), p);
                }
                _ => {}
            }
        }
        self.sort_shelf();
        self.want_lengths();
        let found = current.and_then(|c| self.books.iter().position(|b| self.rel(&b.path) == c));
        if let Some(i) = found {
            self.current = Some(i);
            self.marks = marks_for(&self.books[i]);
            let p = self.places.get(&self.rel(&self.books[i].path)).cloned();
            let p = p.unwrap_or_default();
            self.start_track(p.track, p.ms);
            self.paused = true;
            self.rewind_due = OPEN_REWIND_MS;
            self.view = View::Reading;
            self.scene.settle(self.frame);
            self.cursor = self.order.iter().position(|o| *o == i).unwrap_or(0);
            self.show_cursor();
        }
        self.keep();
        true
    }

    // ---- Off the player's thread: lengths and covers.

    fn want_lengths(&mut self) {
        let todo: Vec<(String, Vec<PathBuf>)> = self
            .books
            .iter()
            .filter(|b| {
                self.place_of(b)
                    .is_none_or(|p| p.lengths.len() != b.tracks.len())
            })
            .map(|b| (self.rel(&b.path), b.tracks.clone()))
            .collect();
        if todo.is_empty() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for (key, tracks) in todo {
                let lengths = tracks
                    .iter()
                    .map(|t| Song::open(t).ok().and_then(|s| s.length_ms).unwrap_or(0))
                    .collect();
                if tx.send((key, lengths)).is_err() {
                    return;
                }
            }
        });
        self.lengths_job = Some(rx);
    }

    fn take_lengths(&mut self) {
        let Some(rx) = &self.lengths_job else {
            return;
        };
        let got: Vec<(String, Vec<u64>)> = rx.try_iter().collect();
        for (key, lengths) in got {
            self.places.entry(key).or_default().lengths = lengths;
        }
    }

    /// The book whose cover should be shown now.
    fn cover_for(&self) -> Option<Book> {
        match self.view {
            View::Reading => self.current().cloned(),
            View::Shelf => self.selected().cloned(),
        }
    }

    fn want_cover(&mut self) {
        let Some(book) = self.cover_for() else {
            return;
        };
        if self.covers.contains_key(&book.path) || self.cover_job.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let b = book.clone();
        std::thread::spawn(move || {
            let bytes = match b.path.is_dir() {
                true => cover::folder_image(&b.path).and_then(|p| std::fs::read(p).ok()),
                false => None,
            }
            .or_else(|| {
                b.tracks
                    .first()
                    .and_then(|t| cover::carried(t))
                    .map(|c| c.0)
            });
            let both = bytes.and_then(|bytes| {
                Some((
                    cover::pixels(&bytes, SMALL_COVER)?,
                    cover::pixels(&bytes, BIG_COVER)?,
                ))
            });
            let _ = tx.send(both);
        });
        self.cover_job = Some((book.path, rx));
    }

    fn take_cover(&mut self) {
        let Some((path, rx)) = &self.cover_job else {
            return;
        };
        match rx.try_recv() {
            Ok(c) => {
                self.covers.insert(path.clone(), c);
                self.cover_job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.covers.insert(path.clone(), None);
                self.cover_job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    // ---- Drawing.

    fn draw(&mut self) {
        let pal = match self.monochrome {
            true => MONOCHROME,
            false => AMBER,
        };
        self.screen.pal = pal;
        self.screen.band_end = screen::W as i32;
        self.screen.fill(pal.back);
        match self.view {
            View::Shelf => self.draw_shelf(pal),
            View::Reading => self.draw_reading(pal),
        }
        if let Some(row) = self.more {
            self.draw_more(pal, row);
        }
    }

    /// How far a line too long for its room has scrolled: still a moment, then along, then
    /// still at its end, then back to the start.
    fn marquee(&self, width: i32, room: i32) -> i32 {
        let over = width - room;
        if over <= 0 {
            return 0;
        }
        let (rest, len) = (90, over as u64 * 2);
        let t = self.frame % (rest + len + rest);
        match t {
            t if t < rest => 0,
            t if t < rest + len => ((t - rest) / 2) as i32,
            _ => over,
        }
    }

    fn bottom_line(&mut self, pal: Palette, hint: &str) {
        let w = screen::W as i32;
        let note = self
            .note
            .as_ref()
            .filter(|(_, until)| self.frame < *until)
            .map(|(n, _)| n.clone());
        let (words, c) = match note {
            Some(n) => (n.to_uppercase(), pal.text_on),
            None => (hint.to_string(), pal.dim),
        };
        self.screen.hline(0, w - 1, 145, pal.dim);
        self.screen
            .text(&words, Type::Small, 4, 148, (0, w - 1), 0, c);
    }

    fn status_of(&self, book: &Book) -> (String, Option<f32>) {
        let Some(p) = self.place_of(book) else {
            return ("NEW".to_string(), None);
        };
        if p.finished {
            return ("FINISHED".to_string(), Some(1.0));
        }
        if !p.started() {
            return ("NEW".to_string(), None);
        }
        let n = book.tracks.len();
        if p.lengths.len() == n && p.lengths.iter().all(|l| *l > 0) {
            let total: u64 = p.lengths.iter().sum();
            let done = p.lengths[..p.track.min(n)].iter().sum::<u64>() + p.ms;
            let f = done as f32 / total.max(1) as f32;
            return (format!("{}%", (f * 100.0).floor() as u32), Some(f));
        }
        match n {
            1 => ("STARTED".to_string(), None),
            _ => (
                format!("PART {} OF {n}", p.track + 1),
                Some(p.track as f32 / n as f32),
            ),
        }
    }

    fn draw_shelf(&mut self, pal: Palette) {
        let w = screen::W as i32;
        let count = match self.books.len() {
            1 => "1 BOOK".to_string(),
            n => format!("{n} BOOKS"),
        };
        self.screen
            .text("BOOK-ON", Type::Title, 6, 3, (0, w), 0, pal.text_on);
        self.screen
            .text(&count, Type::Small, 82, 8, (0, w), 0, pal.dim);
        if let Some(s) = self.sleep_text() {
            let sw = self.screen.width(&s, Type::Small);
            self.screen
                .text(&s, Type::Small, w - sw - 4, 8, (0, w), 0, pal.text);
        }
        if self.books.is_empty() {
            self.screen.text(
                "No books in Audiobooks",
                Type::Title,
                20,
                66,
                (0, w),
                0,
                pal.text,
            );
        }
        let sounding = self.current.filter(|_| self.song.is_some() && !self.paused);
        let rows: Vec<(usize, usize)> = self
            .order
            .iter()
            .enumerate()
            .skip(self.first)
            .take(VISIBLE)
            .map(|(at, i)| (at, *i))
            .collect();
        for (row, (at, i)) in rows.into_iter().enumerate() {
            let y = ROWS_TOP + row as i32 * ROW_H;
            let book = self.books[i].clone();
            let picked = at == self.cursor;
            if picked {
                self.screen.rect(2, y, LIST_RIGHT - 2, ROW_H - 1, pal.pick);
            }
            if sounding == Some(i) {
                // A small play sign beside the book playing.
                for r in 0..7 {
                    let half = r.min(6 - r);
                    self.screen.hline(3, 3 + half, y + 5 + r, pal.note);
                }
            }
            let (status, frac) = self.status_of(&book);
            let finished = status == "FINISHED";
            let title_c = match (picked, finished) {
                (true, _) => pal.text_on,
                (false, true) => pal.dim,
                (false, false) => pal.text,
            };
            let tw = self.screen.width(&book.title, Type::Title);
            let room = LIST_RIGHT - 4 - 10;
            let skip = match picked {
                true => self.marquee(tw, room),
                false => 0,
            };
            self.screen.text(
                &book.title,
                Type::Title,
                10,
                y - 1,
                (10, LIST_RIGHT - 4),
                skip,
                title_c,
            );
            let under = match &book.author {
                Some(a) => format!("{}  {status}", a.to_uppercase()),
                None => status.clone(),
            };
            let sc = match (finished, picked) {
                (true, _) => pal.note,
                (false, true) => pal.text,
                (false, false) => pal.dim,
            };
            self.screen
                .text(&under, Type::Small, 10, y + 16, (10, LIST_RIGHT - 4), 0, sc);
            if let Some(f) = frac {
                let (x0, x1) = (10, LIST_RIGHT - 6);
                self.screen.hline(x0, x1, y + ROW_H - 2, pal.pick_hi);
                let fill = x0 + ((x1 - x0) as f32 * f.clamp(0.0, 1.0)) as i32;
                self.screen.hline(x0, fill, y + ROW_H - 2, pal.line);
            }
        }
        // The picked book's cover beside the list.
        let cover = self
            .selected()
            .and_then(|b| self.covers.get(&b.path).cloned().flatten());
        let x = w - SMALL_COVER as i32 - 6;
        match cover {
            Some((small, _)) => self
                .screen
                .cover(x, ROWS_TOP + 6, SMALL_COVER as i32, &small),
            None if !self.books.is_empty() => {
                self.plain_book(x, ROWS_TOP + 6, SMALL_COVER as i32, pal)
            }
            None => {}
        }
        // Where the list is, when it's longer than the screen.
        if self.order.len() > VISIBLE {
            let n = self.order.len() as i32;
            let (top, h) = (ROWS_TOP, VISIBLE as i32 * ROW_H - 2);
            let thumb = (h * VISIBLE as i32 / n).max(6);
            let at = top + (h - thumb) * self.first as i32 / (n - VISIBLE as i32).max(1);
            self.screen.vline(LIST_RIGHT + 1, top, top + h, pal.pick);
            self.screen.vline(LIST_RIGHT + 1, at, at + thumb, pal.dim);
        }
        self.scene.draw_peek(&mut self.screen, self.frame);
        let hint = match self.current.is_some() {
            true => "A LISTEN   B NOW PLAYING   X MORE",
            false => "A LISTEN   X MORE",
        };
        self.bottom_line(pal, hint);
    }

    /// A book with no picture: a closed book, drawn in lines.
    fn plain_book(&mut self, x: i32, y: i32, side: i32, pal: Palette) {
        let s = &mut self.screen;
        s.rect(x - 2, y - 2, side + 4, side + 4, pal.line);
        s.rect(x - 1, y - 1, side + 2, side + 2, pal.back);
        let (bx, by, bw, bh) = (x + side / 4, y + side / 6, side / 2, side * 2 / 3);
        s.rect(bx, by, bw, bh, pal.dim);
        s.rect(bx, by, 3, bh, pal.line);
        for k in 0..3 {
            s.hline(bx + 7, bx + bw - 5, by + 7 + k * 5, pal.back);
        }
    }

    fn draw_reading(&mut self, pal: Palette) {
        let w = screen::W as i32;
        let Some(book) = self.current().cloned() else {
            self.view = View::Shelf;
            return self.draw_shelf(pal);
        };
        let cover = self.covers.get(&book.path).cloned().flatten();
        let side = BIG_COVER as i32;
        match cover {
            Some((_, big)) => self.screen.cover(6, 6, side, &big),
            None => self.plain_book(6, 6, side, pal),
        }
        let (x0, right) = (side + 16, w - 4);
        let room = right - x0;
        let tw = self.screen.width(&book.title, Type::Title);
        let skip = self.marquee(tw, room);
        self.screen.text(
            &book.title,
            Type::Title,
            x0,
            4,
            (x0, right),
            skip,
            pal.text_on,
        );
        if let Some(a) = &book.author {
            self.screen.text(
                &a.to_uppercase(),
                Type::Small,
                x0,
                22,
                (x0, right),
                0,
                pal.dim,
            );
        }
        let c = self.chapter();
        let n = self.marks.len();
        if n > 1 {
            let label = format!("CHAPTER {} OF {n}", c + 1);
            self.screen
                .text(&label, Type::Small, x0, 40, (x0, right), 0, pal.dim);
        }
        let title = self
            .marks
            .get(c)
            .map(|m| m.title.clone())
            .unwrap_or_default();
        let cw = self.screen.width(&title, Type::Title);
        let skip = self.marquee(cw, room);
        self.screen
            .text(&title, Type::Title, x0, 52, (x0, right), skip, pal.text);

        // The chapter: a bar, how long in, how long left.
        let at = self.position_ms();
        let (start, end) = self.chapter_span(c);
        let into = at.saturating_sub(start);
        let (bx0, bx1, by) = (8, w - 9, 90);
        self.screen.rect(bx0, by, bx1 - bx0 + 1, 3, pal.pick_hi);
        if let Some(end) = end {
            let len = end.saturating_sub(start).max(1);
            let f = (into as f32 / len as f32).clamp(0.0, 1.0);
            let fill = ((bx1 - bx0) as f32 * f) as i32;
            self.screen.rect(bx0, by, fill + 1, 3, pal.line);
            let left = format!("-{}", clock(len.saturating_sub(into)));
            let lw = self.screen.width(&left, Type::Small);
            self.screen
                .text(&left, Type::Small, bx1 - lw + 1, by + 5, (0, w), 0, pal.dim);
        }
        self.screen
            .text(&clock(into), Type::Small, bx0, by + 5, (0, w), 0, pal.dim);

        // The book: how far, and how long left at this speed.
        let speed = self.speed_x();
        let line = match self.book_progress() {
            Some((done, total)) => {
                let pct = (done as f64 * 100.0 / total.max(1) as f64).floor();
                let left = (total.saturating_sub(done) as f64 / speed as f64) as u64;
                format!("BOOK {pct}%   {} LEFT", long_clock(left))
            }
            None if book.tracks.len() > 1 => {
                format!("PART {} OF {}", self.track + 1, book.tracks.len())
            }
            None => String::new(),
        };
        self.screen
            .text(&line, Type::Small, bx0, 110, (0, w), 0, pal.text);

        // Playing or paused, the speed and the sleep timer.
        let y = 124;
        match self.paused() {
            true => self.screen.big_play(8, y, 13),
            false => self.screen.big_pause(8, y, 13),
        }
        let sp = format!("{}X", speed_text(self.speed()));
        self.screen
            .text(&sp, Type::Title, 34, y - 2, (0, w), 0, pal.text_on);
        if let Some(s) = self.sleep_text() {
            // Beside the speed: the corner to the right is Yan-chan's.
            self.screen
                .text(&s, Type::Small, 84, y + 2, (0, w), 0, pal.text);
        }
        let playing = !self.paused();
        self.scene.draw(&mut self.screen, self.frame, playing);
        self.bottom_line(pal, "L R CHAPTER   LEFT RIGHT SKIP   UP DOWN SPEED");
    }

    fn draw_more(&mut self, pal: Palette, row: usize) {
        let (x, y, bw, bh) = (30, 34, 180, 86);
        self.screen.rect(x - 2, y - 2, bw + 4, bh + 4, pal.line);
        self.screen.rect(x, y, bw, bh, pal.back);
        let book = self.more_book();
        let title = book
            .map(|b| self.books[b].title.clone())
            .unwrap_or_default();
        self.screen.text(
            &title,
            Type::Small,
            x + 6,
            y + 4,
            (x + 4, x + bw - 4),
            0,
            pal.dim,
        );
        let finished = book
            .and_then(|b| self.places.get(&self.rel(&self.books[b].path)))
            .is_some_and(|p| p.finished);
        for (i, r) in MORE_ROWS.iter().enumerate() {
            let ry = y + 18 + i as i32 * 20;
            if i == row {
                self.screen.rect(x + 2, ry - 1, bw - 4, 18, pal.pick);
            }
            let c = match i == row {
                true => pal.text_on,
                false => pal.text,
            };
            let words = match r {
                MoreRow::Sleep => {
                    let v = match self.sleep_minutes {
                        0 => "Off".to_string(),
                        CHAPTER_END => "End of chapter".to_string(),
                        m => format!("{m} min"),
                    };
                    format!("Sleep Timer   < {v} >")
                }
                MoreRow::Finished if finished => "Mark as Not Finished".to_string(),
                MoreRow::Finished => "Mark as Finished".to_string(),
                MoreRow::StartOver => "Start Over".to_string(),
            };
            self.screen
                .text(&words, Type::Title, x + 8, ry, (x + 4, x + bw - 4), 0, c);
        }
    }
}

/// "1.25", "2", "0.8".
pub fn speed_text(hundredths: u16) -> String {
    let whole = hundredths / 100;
    match hundredths % 100 {
        0 => whole.to_string(),
        f if f % 10 == 0 => format!("{whole}.{}", f / 10),
        f => format!("{whole}.{f:02}"),
    }
}

/// "5H 12M", "38M", for what's left of a book.
fn long_clock(ms: u64) -> String {
    let m = ms / 60_000;
    match m >= 60 {
        true => format!("{}H {}M", m / 60, m % 60),
        false => format!("{m}M"),
    }
}

impl Drop for BookPlayer {
    fn drop(&mut self) {
        set_playing(&self.top, false);
    }
}

impl RetroCore for BookPlayer {
    fn takes_xy(&self) -> bool {
        true
    }

    fn load(&mut self, rom: &Path) -> Result<(), CoreError> {
        self.top = rom.to_path_buf();
        self.books = find(&self.top);
        self.sort_shelf();
        self.want_lengths();
        self.keep();
        self.draw();
        Ok(())
    }

    fn run_frame(&mut self, input: ButtonMask) {
        self.input(input.0);
        lid_keys::publish(LID);
        lid_keys::publish_hold(false);
        self.lid_jobs();
        let start = samples_at(self.frame);
        self.frame += 1;
        let frames = (samples_at(self.frame) - start) as usize;
        self.play(frames);
        self.take_lengths();
        self.want_cover();
        self.take_cover();
        let sounding = self.song.is_some() && !self.paused;
        set_playing(&self.top, sounding);
        self.scene
            .tick(self.frame, sounding, self.view == View::Reading);
        if sounding && self.frame >= self.kept_at + KEEP_EVERY {
            self.keep();
        }
        self.lid_paused &= self.paused && self.song.is_some();
        lid_keys::publish_paused(self.lid_paused);
        self.draw();
    }

    fn reset(&mut self) {
        self.remember();
        self.stop();
        self.paused = true;
        self.view = View::Shelf;
    }

    fn video_xrgb8888(&self) -> &[u8] {
        &self.screen.px
    }

    fn take_audio(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.audio)
    }

    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        self.keep();
        Ok(self.kept.clone())
    }

    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError> {
        if !self.resume(data) {
            return Err(CoreError::Load("not a Book-On state".into()));
        }
        Ok(())
    }

    fn save_ram(&self) -> Option<Vec<u8>> {
        Some(self.kept.clone())
    }

    fn load_save_ram(&mut self, data: &[u8]) -> Result<(), CoreError> {
        self.resume(data);
        Ok(())
    }

    fn av_info(&self) -> AvInfo {
        AvInfo {
            fps: FPS,
            sample_rate: OUT_RATE as f64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::decode::tests::wav;

    /// A card with two books: one of two parts in an author's folder, one loose file.
    fn card() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let top = d.path().join("Audiobooks");
        let book = top.join("Some Author/Long Story");
        std::fs::create_dir_all(&book).unwrap();
        wav(&book.join("01 Beginning.wav"), 44_100, 2, 40.0);
        wav(&book.join("02 End.wav"), 44_100, 2, 40.0);
        wav(&top.join("Short Tale.wav"), 22_050, 1, 3.0);
        (d, top)
    }

    fn tap(p: &mut BookPlayer, b: u16) {
        p.run_frame(ButtonMask(b));
        p.run_frame(ButtonMask(0));
    }

    fn run(p: &mut BookPlayer, frames: usize) {
        for _ in 0..frames {
            p.run_frame(ButtonMask(0));
            p.take_audio();
        }
    }

    fn loaded(top: &Path) -> BookPlayer {
        let mut p = BookPlayer::new();
        p.load(top).unwrap();
        // Wait for the parts' lengths.
        for _ in 0..200 {
            run(&mut p, 1);
            if p.books
                .iter()
                .all(|b| p.place_of(b).is_some_and(|x| !x.lengths.is_empty()))
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        p
    }

    #[test]
    fn books_are_folders_and_loose_files_with_their_authors() {
        let (_d, top) = card();
        std::fs::create_dir_all(top.join("Shelf/Two Volumes")).unwrap();
        std::fs::write(top.join("Shelf/Two Volumes/Vol 1.m4b"), b"").unwrap();
        std::fs::write(top.join("Shelf/Two Volumes/Vol 2.m4b"), b"").unwrap();
        std::fs::create_dir_all(top.join("Discs/Disc 1")).unwrap();
        std::fs::create_dir_all(top.join("Discs/Disc 2")).unwrap();
        std::fs::write(top.join("Discs/Disc 1/01.mp3"), b"").unwrap();
        std::fs::write(top.join("Discs/Disc 2/01.mp3"), b"").unwrap();
        let books = find(&top);
        let names: Vec<(&str, Option<&str>, usize)> = books
            .iter()
            .map(|b| (b.title.as_str(), b.author.as_deref(), b.tracks.len()))
            .collect();
        assert_eq!(
            names,
            vec![
                ("Discs", None, 2),
                ("Long Story", Some("Some Author"), 2),
                ("Short Tale", None, 1),
                ("Vol 1", Some("Two Volumes"), 1),
                ("Vol 2", Some("Two Volumes"), 1),
            ]
        );
    }

    #[test]
    fn an_m4b_s_chapters_come_from_its_index_and_a_folder_s_from_its_files() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("Book.m4b");
        crate::music::chapters::tests::m4b(&file, &[0, 5_000], &["One", "Two"], false);
        let book = Book {
            path: file.clone(),
            title: "Book".into(),
            author: None,
            tracks: vec![file],
        };
        let marks = marks_for(&book);
        assert_eq!(marks.len(), 2);
        assert_eq!(
            (marks[1].track, marks[1].start_ms, marks[1].title.as_str()),
            (0, 5_000, "Two")
        );
        let (_d2, top) = card();
        let story = find(&top)
            .into_iter()
            .find(|b| b.title == "Long Story")
            .unwrap();
        let titles: Vec<String> = marks_for(&story).into_iter().map(|m| m.title).collect();
        assert_eq!(titles, vec!["01 Beginning", "02 End"]);
    }

    #[test]
    fn a_plays_a_book_from_its_place_and_the_cart_keeps_it() {
        let (_d, top) = card();
        let mut p = loaded(&top);
        assert_eq!(p.view(), View::Shelf);
        // "Long Story" is first by title.
        assert_eq!(p.selected().unwrap().title, "Long Story");
        tap(&mut p, ButtonMask::A);
        assert_eq!(p.view(), View::Reading);
        assert!(!p.paused());
        run(&mut p, 60);
        tap(&mut p, ButtonMask::RIGHT);
        let at = p.position_ms();
        assert!((30_000..33_000).contains(&at), "on 30 seconds: {at}");
        tap(&mut p, ButtonMask::LEFT);
        let at = p.position_ms();
        assert!((15_000..18_500).contains(&at), "back 15: {at}");
        tap(&mut p, ButtonMask::START);
        assert!(p.paused());
        let save = p.save_ram().unwrap();

        let mut again = loaded(&top);
        again.load_save_ram(&save).unwrap();
        assert_eq!(
            again.view(),
            View::Reading,
            "the cart goes back in on the book"
        );
        assert_eq!(again.current().unwrap().title, "Long Story");
        assert!(again.paused());
        let kept = again.position_ms();
        assert!(kept.abs_diff(at) < 1_500, "where it was: {kept} for {at}");
        tap(&mut again, ButtonMask::START);
        let now = again.position_ms();
        assert!(
            kept.saturating_sub(now) >= 9_000,
            "it winds back first: {now} from {kept}"
        );
    }

    #[test]
    fn l_and_r_go_between_chapters_and_right_crosses_into_the_next_part() {
        let (_d, top) = card();
        let mut p = loaded(&top);
        tap(&mut p, ButtonMask::A);
        tap(&mut p, ButtonMask::R);
        assert_eq!((p.track(), p.chapter()), (1, 1));
        tap(&mut p, ButtonMask::L);
        assert_eq!(p.chapter(), 0, "just begun, L goes to the one before");
        // 30 seconds on from 20 s into a 40 s part is 10 s into the next.
        p.go_to(0, 20_000);
        tap(&mut p, ButtonMask::RIGHT);
        assert_eq!(p.track(), 1);
        assert!((9_000..12_000).contains(&p.position_ms()));
        // And 15 back from there is 35 s into the first.
        p.go_to(1, 5_000);
        tap(&mut p, ButtonMask::LEFT);
        assert_eq!(p.track(), 0);
        assert!(
            (29_000..31_500).contains(&p.position_ms()),
            "{}",
            p.position_ms()
        );
    }

    #[test]
    fn up_and_down_change_the_speed_and_the_book_keeps_it() {
        let (_d, top) = card();
        let mut p = loaded(&top);
        tap(&mut p, ButtonMask::A);
        tap(&mut p, ButtonMask::UP);
        tap(&mut p, ButtonMask::UP);
        assert_eq!(p.speed_x(), 1.2);
        let from = p.position_ms();
        run(&mut p, 120);
        let moved = p.position_ms() - from;
        assert!(
            (2_100..2_700).contains(&moved),
            "two seconds at 1.2x: {moved}"
        );
        tap(&mut p, ButtonMask::Y);
        assert_eq!(p.speed_x(), 1.0);
        for _ in 0..20 {
            tap(&mut p, ButtonMask::DOWN);
        }
        assert_eq!(p.speed_x(), 0.8, "no slower than 0.8x");
        let save = p.save_ram().unwrap();
        let mut again = loaded(&top);
        again.load_save_ram(&save).unwrap();
        assert_eq!(again.speed_x(), 0.8);
    }

    #[test]
    fn a_book_read_to_the_end_is_finished_and_goes_to_the_end_of_the_shelf() {
        let (_d, top) = card();
        let mut p = loaded(&top);
        tap(&mut p, ButtonMask::DOWN);
        assert_eq!(p.selected().unwrap().title, "Short Tale");
        tap(&mut p, ButtonMask::A);
        run(&mut p, 60 * 4);
        assert!(p.paused());
        let tale = p.books().iter().find(|b| b.title == "Short Tale").unwrap();
        assert!(p.place_of(tale).unwrap().finished);
        tap(&mut p, ButtonMask::B);
        assert_eq!(p.view(), View::Shelf);
        let last = *p.order.last().unwrap();
        assert_eq!(p.books()[last].title, "Short Tale");
        // More → Mark as Not Finished.
        p.cursor = p.order.len() - 1;
        tap(&mut p, ButtonMask::X);
        tap(&mut p, ButtonMask::DOWN);
        tap(&mut p, ButtonMask::A);
        let tale = p.books().iter().find(|b| b.title == "Short Tale").unwrap();
        assert!(!p.place_of(tale).unwrap().finished);
    }

    #[test]
    fn the_sleep_timer_can_stop_at_the_end_of_the_chapter() {
        let (_d, top) = card();
        let mut p = loaded(&top);
        tap(&mut p, ButtonMask::A);
        p.go_to(0, 38_500);
        tap(&mut p, ButtonMask::X);
        tap(&mut p, ButtonMask::LEFT);
        assert_eq!(p.sleep_text().as_deref(), Some("SLEEP: END OF CH"));
        tap(&mut p, ButtonMask::B);
        run(&mut p, 60 * 3);
        assert!(p.paused(), "it stopped once the next chapter began");
        assert_eq!(p.track(), 1);
        assert!(p.position_ms() < 2_000);
    }

    #[test]
    fn speeds_read_plainly() {
        assert_eq!(speed_text(100), "1");
        assert_eq!(speed_text(125), "1.25");
        assert_eq!(speed_text(80), "0.8");
        assert_eq!(long_clock(5 * 3_600_000 + 12 * 60_000), "5H 12M");
    }
}
