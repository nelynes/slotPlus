//! slotPlus 3.4: play sessions waiting to go to RetroShelf, kept on the card until it has
//! taken them. One line each, tab-separated: when it started (Unix seconds), how long it
//! was played (seconds), RetroShelf's name for the system, and the game's path on the card.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use slot_store::Platform;

pub const QUEUE: &str = "Saves/retroshelf_queue.txt";
/// The session under way, written as it grows, so one cut short by power going off is
/// still sent: it's moved to the queue on the next start.
pub const OPEN: &str = "Saves/retroshelf_open.txt";
/// Shorter sessions are left out: a cart put in and taken straight out isn't play.
pub const SHORTEST_SECS: u64 = 60;
/// What one request may carry.
pub const BATCH: usize = 100;
/// A queue left unsent this long (with Wi-Fi never on, say) keeps only its newest.
pub const MOST_KEPT: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub played_at: u64,
    pub duration: u64,
    pub hint: String,
    /// From the card's root: `Games/GBA/Minish Cap.gba`.
    pub rom_path: String,
}

impl Session {
    pub fn rom_name(&self) -> &str {
        let file = self.rom_path.rsplit('/').next().unwrap_or(&self.rom_path);
        match file.rsplit_once('.') {
            Some((stem, _)) if !stem.is_empty() => stem,
            _ => file,
        }
    }

    fn line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\n",
            self.played_at, self.duration, self.hint, self.rom_path
        )
    }

    fn parse(line: &str) -> Option<Session> {
        let mut parts = line.splitn(4, '\t');
        let played_at = parts.next()?.parse().ok()?;
        let duration = parts.next()?.parse().ok()?;
        let hint = parts.next()?.to_string();
        let rom_path = parts.next()?.trim_end_matches(['\r', '\n']).to_string();
        (!rom_path.is_empty()).then_some(Session {
            played_at,
            duration,
            hint,
            rom_path,
        })
    }
}

fn read(path: &Path) -> Vec<Session> {
    fs::read_to_string(path)
        .map(|text| text.lines().filter_map(Session::parse).collect())
        .unwrap_or_default()
}

fn write(path: &Path, sessions: &[Session]) -> io::Result<()> {
    if sessions.is_empty() {
        return match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text: String = sessions.iter().map(Session::line).collect();
    slot_store::atomic_write(path, text.as_bytes())
}

pub fn pending(root: &Path) -> Vec<Session> {
    read(&root.join(QUEUE))
}

/// Add a finished session to the queue, if it's long enough to count.
pub fn push(root: &Path, session: Session) -> io::Result<()> {
    if session.duration < SHORTEST_SECS {
        return Ok(());
    }
    let mut all = pending(root);
    all.push(session);
    if all.len() > MOST_KEPT {
        all.drain(..all.len() - MOST_KEPT);
    }
    write(&root.join(QUEUE), &all)
}

/// RetroShelf took the first `taken` sessions.
pub fn taken(root: &Path, taken: usize) -> io::Result<()> {
    let mut all = pending(root);
    all.drain(..taken.min(all.len()));
    write(&root.join(QUEUE), &all)
}

/// The session under way, as it stands.
pub fn keep_open(root: &Path, session: Option<&Session>) -> io::Result<()> {
    write(
        &root.join(OPEN),
        session.map(std::slice::from_ref).unwrap_or(&[]),
    )
}

/// On start: a session the power cut short goes to the queue.
pub fn close_left_open(root: &Path) -> io::Result<()> {
    let open = read(&root.join(OPEN));
    for session in open {
        push(root, session)?;
    }
    write(&root.join(OPEN), &[])
}

/// RetroShelf's name for a game's system. `None` for what isn't a game to it.
pub fn hint(platform: Platform, rom: &Path) -> Option<&'static str> {
    let ext = rom
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let colour = |own: &str| ext.as_deref() == Some(own);
    Some(match platform {
        Platform::Gba | Platform::PdGba => "gba",
        Platform::Gb | Platform::PdGb => "gb",
        Platform::Gbc | Platform::PdGbc => "gbc",
        Platform::Ws if colour("wsc") => "wsc",
        Platform::Ws => "ws",
        Platform::Lynx => "lynx",
        Platform::Gg => "gamegear",
        Platform::Ngp if colour("ngc") => "ngpc",
        Platform::Ngp => "ngp",
        Platform::Tg16 => "pce",
        // slotPlus 3.4: PokeDaisy's DS games too (they went unsent).
        Platform::Nds | Platform::PdNds => "nds",
        Platform::Pm => "pokemini",
        Platform::Pico8 => "pico8",
        _ => return None,
    })
}

/// A game's path from the card's root, with `/` between folders.
pub fn card_path(root: &Path, rom: &Path) -> Option<String> {
    let rel: PathBuf = rom.strip_prefix(root).ok()?.to_path_buf();
    let parts: Vec<_> = rel
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(at: u64, secs: u64) -> Session {
        Session {
            played_at: at,
            duration: secs,
            hint: "gba".into(),
            rom_path: "Games/GBA/The Minish Cap (USA).gba".into(),
        }
    }

    #[test]
    fn sessions_wait_on_the_card_until_taken() {
        let dir = tempfile::tempdir().unwrap();
        push(dir.path(), session(100, 600)).unwrap();
        push(dir.path(), session(200, 30)).unwrap();
        push(dir.path(), session(300, 900)).unwrap();
        assert_eq!(
            pending(dir.path()),
            [session(100, 600), session(300, 900)],
            "half a minute isn't play"
        );
        taken(dir.path(), 1).unwrap();
        assert_eq!(pending(dir.path()), [session(300, 900)]);
        taken(dir.path(), 5).unwrap();
        assert!(pending(dir.path()).is_empty());
        assert!(!dir.path().join(QUEUE).exists());
    }

    #[test]
    fn a_session_cut_short_by_the_power_is_sent_next_time() {
        let dir = tempfile::tempdir().unwrap();
        keep_open(dir.path(), Some(&session(100, 1200))).unwrap();
        close_left_open(dir.path()).unwrap();
        assert_eq!(pending(dir.path()), [session(100, 1200)]);
        assert!(!dir.path().join(OPEN).exists());
    }

    #[test]
    fn a_game_is_named_by_its_file() {
        assert_eq!(session(0, 0).rom_name(), "The Minish Cap (USA)");
        let root = Path::new("/mnt/sdcard");
        let rom = root.join("Games/WS/Klonoa.wsc");
        assert_eq!(
            card_path(root, &rom).as_deref(),
            Some("Games/WS/Klonoa.wsc")
        );
        assert_eq!(hint(Platform::Ws, &rom), Some("wsc"));
        assert_eq!(hint(Platform::Gbav, &rom), None);
    }

    #[test]
    fn every_pokedaisy_game_is_sent_as_its_own_system() {
        let rom = Path::new("/mnt/sdcard/Games/PokeDaisy/Platinum.nds");
        assert_eq!(hint(Platform::PdNds, rom), Some("nds"));
        assert_eq!(hint(Platform::PdGba, rom), Some("gba"));
        assert_eq!(hint(Platform::PdGb, rom), Some("gb"));
        assert_eq!(hint(Platform::PdGbc, rom), Some("gbc"));
    }
}
