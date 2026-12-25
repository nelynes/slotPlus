use std::io::Read;
use std::path::{Path, PathBuf};

use slot_store::{atomic_write, write_slot_state, Core, Platform, SlotState, StateRing};

pub trait Snapshot {
    fn state(&self) -> Option<Vec<u8>>;
    fn save_ram(&self) -> Option<Vec<u8>>;
    fn thumb(&self) -> Option<Vec<u8>>;
    fn load(&self, state: Vec<u8>);

    fn reset(&self) {}

    fn resume_trusted(&self) -> bool {
        true
    }

    fn save_ram_trusted(&self) -> bool {
        true
    }
}

pub fn flush(
    root: &Path,
    platform: Platform,
    core: Core,
    stem: &str,
    state: Option<&[u8]>,
    sav: Option<&[u8]>,
) -> std::io::Result<()> {
    if let Some(state) = state {
        let ring = StateRing::new(root, platform, core, stem);
        if !matches!(ring.read_resume(), Ok(Some(old)) if old == state) {
            ring.write_resume(state)?;
        }
    }
    if let Some(sav) = sav {
        write_sav(root, platform, stem, sav)?;
    }
    Ok(())
}

pub fn eject(
    root: &Path,
    platform: Platform,
    core: Core,
    stem: &str,
    state: Option<&[u8]>,
    sav: Option<&[u8]>,
    slot: &SlotState,
) -> std::io::Result<()> {
    flush(root, platform, core, stem, state, sav)?;
    let mut slot = slot.clone();
    slot.cart = None;
    slot.cart_platform = None;
    write_slot_state(root, &slot)
}

pub fn write_sav(root: &Path, platform: Platform, stem: &str, sav: &[u8]) -> std::io::Result<bool> {
    let path = sav_path(root, platform, stem);
    if let Ok(Some(old)) = read_sav(root, platform, stem) {
        if old == sav {
            return Ok(false);
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    atomic_write(&path, sav)?;
    Ok(true)
}

pub fn read_sav(root: &Path, platform: Platform, stem: &str) -> std::io::Result<Option<Vec<u8>>> {
    let srm = crate::root::saves_dir(root)
        .join(platform.dir_name())
        .join(format!("{stem}.srm"));
    for path in [sav_path(root, platform, stem), srm] {
        match std::fs::read(&path) {
            Ok(bytes) if bytes.starts_with(RZIP_MAGIC) => return unrzip(&bytes).map(Some),
            Ok(bytes) => return Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}

const RZIP_MAGIC: &[u8] = b"#RZIPv\x01#";

fn unrzip(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "bad rzip save");
    let total = bytes.get(12..20).ok_or_else(bad)?;
    let total = u64::from_le_bytes(total.try_into().map_err(|_| bad())?);
    let mut rest = &bytes[20..];
    let mut out = Vec::new();
    while let Some((len, body)) = rest.split_first_chunk::<4>() {
        let len = u32::from_le_bytes(*len) as usize;
        let chunk = body.get(..len).ok_or_else(bad)?;
        flate2::read::ZlibDecoder::new(chunk).read_to_end(&mut out)?;
        rest = &body[len..];
    }
    if out.len() as u64 == total {
        Ok(out)
    } else {
        Err(bad())
    }
}

pub fn read_resume(
    root: &Path,
    platform: Platform,
    core: Core,
    stem: &str,
) -> std::io::Result<Option<Vec<u8>>> {
    StateRing::new(root, platform, core, stem).read_resume()
}

/// How much newer another core's resume state must be to count: more than a card's file times can
/// be off by between two writes of one session.
const RESUME_NEWER_BY: std::time::Duration = std::time::Duration::from_secs(2);

/// The resume state a game opens from on this core, unless another core's is newer. Each core keeps
/// its own but they share the game's save, so an older one would take the game, and its clock, back
/// to before the last session. It is moved aside, as a refused one is, and the game starts from its
/// save.
pub fn read_current_resume(
    root: &Path,
    platform: Platform,
    core: Core,
    stem: &str,
) -> std::io::Result<Option<Vec<u8>>> {
    let ring = StateRing::new(root, platform, core, stem);
    if let Some(mine) = ring.resume_written() {
        let newer = Core::ALL
            .into_iter()
            .filter(|c| *c != core && c.runs(platform))
            .find(|c| {
                StateRing::new(root, platform, *c, stem)
                    .resume_written()
                    .and_then(|t| t.duration_since(mine).ok())
                    .is_some_and(|by| by > RESUME_NEWER_BY)
            });
        if let Some(other) = newer {
            let to = ring.retire_resume(&slot_store::stamp_now())?;
            eprintln!(
                "slot: resume: {stem}'s {} state is newer than its {} state, moved that to {}",
                other.as_str(),
                core.as_str(),
                to.map_or_else(String::new, |t| t.display().to_string())
            );
            return Ok(None);
        }
    }
    ring.read_resume()
}

/// The picture of the resume state a game would open from on this core, as
/// `read_current_resume` decides it (without moving anything aside): none when another
/// core's is newer, or when the state has no picture.
pub fn current_resume_thumb(
    root: &Path,
    platform: Platform,
    core: Core,
    stem: &str,
) -> Option<PathBuf> {
    let ring = StateRing::new(root, platform, core, stem);
    let mine = ring.resume_written()?;
    let newer = Core::ALL
        .into_iter()
        .filter(|c| *c != core && c.runs(platform))
        .any(|c| {
            StateRing::new(root, platform, c, stem)
                .resume_written()
                .and_then(|t| t.duration_since(mine).ok())
                .is_some_and(|by| by > RESUME_NEWER_BY)
        });
    (!newer).then(|| ring.resume_thumb()).flatten()
}

/// Whether the card shows the game has been played: a save, or a state on any of its cores. A
/// Pokémon mini's save is the core's own `.eep`, beside the systems' folders.
pub fn has_save(root: &Path, platform: Platform, stem: &str) -> bool {
    let saves = crate::root::saves_dir(root);
    let dir = saves.join(platform.dir_name());
    ["sav", "srm"]
        .iter()
        .any(|ext| dir.join(format!("{stem}.{ext}")).exists())
        || (platform == Platform::Pm && saves.join(format!("{stem}.eep")).exists())
        || Core::board(platform).iter().any(|core| {
            let ring = StateRing::new(root, platform, *core, stem);
            ring.has_resume() || ring.list().is_ok_and(|l| !l.is_empty())
        })
}

fn sav_path(root: &Path, platform: Platform, stem: &str) -> PathBuf {
    crate::root::saves_dir(root)
        .join(platform.dir_name())
        .join(format!("{stem}.sav"))
}
