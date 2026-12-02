//! slotPlus: Play-On keeps the lid watcher at bay.
//!
//! `System/lid.sh` powers the handheld off once the lid has been shut for the lid setting
//! and a minute's grace, as a backstop for a Slot that has stopped answering. With the lid
//! shut on Play-On the music plays on, so Slot leaves a heartbeat for it: a file in the run
//! folder holding the uptime (in whole seconds) when it was last written. The watcher
//! starts its count again while the heartbeat is fresh, and ignores one gone stale, so a
//! hung Slot is still powered off.

use std::path::{Path, PathBuf};

/// The heartbeat's name in the run folder; `lid.sh` reads it as `$AGS_LID_AWAKE`.
pub const FILE: &str = "slot-lid.awake";

/// How often the heartbeat is written. `lid.sh` takes one no older than 30 seconds.
pub const EVERY_MS: u64 = 5_000;

/// Where the heartbeat goes: the run folder the launcher exports as `SLOT_RUN`. Off the
/// handheld (no `SLOT_RUN`) there is no watcher and nothing is written.
pub fn path() -> Option<PathBuf> {
    std::env::var_os("SLOT_RUN")
        .filter(|d| !d.is_empty())
        .map(|d| PathBuf::from(d).join(FILE))
}

/// The uptime in whole seconds, the clock `lid.sh` keeps.
pub fn uptime(proc_uptime: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(proc_uptime).ok()?;
    let secs = text.split_whitespace().next()?;
    secs.split('.').next()?.parse().ok()
}

/// Write the heartbeat: the uptime now, swapped in whole so the watcher never reads half.
pub fn beat(at: &Path, proc_uptime: &Path) {
    let Some(now) = uptime(proc_uptime) else {
        return;
    };
    let tmp = at.with_extension("tmp");
    if std::fs::write(&tmp, format!("{now}\n")).is_ok() {
        let _ = std::fs::rename(&tmp, at);
    }
}

/// The music stopped or the lid opened: the watcher counts as ever.
pub fn clear(at: &Path) {
    let _ = std::fs::remove_file(at);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heartbeat_holds_the_whole_seconds_of_uptime() {
        let d = tempfile::tempdir().unwrap();
        let up = d.path().join("uptime");
        std::fs::write(&up, "1834.57 7001.20\n").unwrap();
        let at = d.path().join(FILE);
        beat(&at, &up);
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "1834\n");
        assert!(!at.with_extension("tmp").exists());
        clear(&at);
        assert!(!at.exists());
    }

    #[test]
    fn no_uptime_writes_nothing() {
        let d = tempfile::tempdir().unwrap();
        let at = d.path().join(FILE);
        beat(&at, &d.path().join("missing"));
        assert!(!at.exists());
    }
}
