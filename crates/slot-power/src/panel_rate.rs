//! slotPlus 3.4: the panel's refresh rate, through BaseOS 1.6's `h700_panel_refresh`
//! (`/sys/kernel/baseos_panel/`). Every rate there is in millihertz. Slot asks for the playing
//! game's own rate (59.727 Hz for the Game Boy family) and for the panel's own everywhere
//! else. Without the folder (BaseOS before 1.6) there is nothing to set.
//!
//! BaseOS puts the panel back to its own rate when the handheld sleeps and when the frontend
//! exits, so the rate is checked again now and then, and set again if it was put back.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const PANEL_RATE_DIR: &str = "/sys/kernel/baseos_panel";

/// How often the panel's rate is read back, to set it again after a sleep.
const CHECK_EVERY: Duration = Duration::from_secs(1);

/// How far the rate read back may be from the one set (the clock lands in steps).
const NEAR_MHZ: u32 = 20;

pub struct PanelRate {
    dir: PathBuf,
    /// What was last asked for: a rate in mHz, or None for the panel's own.
    asked: Option<Option<u32>>,
    /// What the panel read straight after that was set.
    settled: Option<u32>,
    checked: Option<Instant>,
    /// A write was refused (the picture is on a TV): not tried again until the rate asked
    /// for changes.
    refused: bool,
}

impl PanelRate {
    /// BaseOS's panel rate, if this BaseOS has it.
    pub fn open() -> Option<PanelRate> {
        Self::at(Path::new(PANEL_RATE_DIR))
    }

    pub fn at(dir: &Path) -> Option<PanelRate> {
        dir.join("refresh_mhz").is_file().then(|| PanelRate {
            dir: dir.to_path_buf(),
            asked: None,
            settled: None,
            checked: None,
            refused: false,
        })
    }

    fn read(&self, node: &str) -> Option<u32> {
        fs::read_to_string(self.dir.join(node))
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    /// The rates the panel takes without risk, in mHz.
    pub fn limits(&self) -> Option<(u32, u32)> {
        Some((self.read("safe_min_mhz")?, self.read("safe_max_mhz")?))
    }

    /// The rate the panel is running at now, in mHz.
    pub fn now_mhz(&self) -> Option<u32> {
        self.read("refresh_mhz")
    }

    /// The panel's own rate, in mHz.
    pub fn stock_mhz(&self) -> Option<u32> {
        self.read("stock_mhz")
    }

    /// The rate to ask for a game running at `fps`: None (the panel's own) when it falls
    /// outside what the panel takes safely.
    pub fn target(&self, fps: Option<f64>) -> Option<u32> {
        let mhz = (fps? * 1000.0).round();
        let (min, max) = self.limits()?;
        (mhz >= f64::from(min) && mhz <= f64::from(max)).then_some(mhz as u32)
    }

    /// Run the panel at `fps` (None: its own rate). Writes only when the rate asked for
    /// changes, or when the panel was put back since (a sleep).
    pub fn follow(&mut self, fps: Option<f64>, now: Instant) {
        let want = self.target(fps);
        if self.asked != Some(want) {
            self.refused = false;
            self.apply(want, now);
            return;
        }
        if self.refused || self.checked.is_some_and(|t| now - t < CHECK_EVERY) {
            return;
        }
        self.checked = Some(now);
        let expect = match want {
            Some(mhz) => self.settled.unwrap_or(mhz),
            None => return,
        };
        if self
            .now_mhz()
            .is_some_and(|n| n.abs_diff(expect) > NEAR_MHZ)
        {
            eprintln!("slot: panel rate: put back to the panel's own, setting it again");
            self.apply(want, now);
        }
    }

    fn apply(&mut self, want: Option<u32>, now: Instant) {
        self.asked = Some(want);
        self.checked = Some(now);
        let written = match want {
            Some(mhz) => fs::write(self.dir.join("refresh_mhz"), format!("{mhz}\n")),
            None => fs::write(self.dir.join("reset"), "1\n"),
        };
        if let Err(e) = written {
            eprintln!("slot: panel rate: could not set {want:?} mHz: {e}");
            self.refused = true;
            self.settled = None;
            return;
        }
        self.settled = self.now_mhz();
        match want {
            Some(mhz) => eprintln!(
                "slot: panel rate: {:.3} Hz for the game (reads {:.3})",
                f64::from(mhz) / 1000.0,
                f64::from(self.settled.unwrap_or(0)) / 1000.0
            ),
            None => eprintln!(
                "slot: panel rate: the panel's own, {:.3} Hz",
                f64::from(self.settled.unwrap_or(0)) / 1000.0
            ),
        }
    }
}
