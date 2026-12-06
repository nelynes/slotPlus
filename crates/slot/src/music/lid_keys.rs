//! slotPlus 3.3: what Play-On's shoulder buttons do while the lid is shut.
//!
//! With the lid shut the face buttons and the d-pad are covered, but L1, R1, L2 and R2 are
//! still in reach on the clamshell's back edge. The player chooses what each does in Play-On's
//! More box (Lid Buttons), kept in its save. The player publishes the choice here; slot's
//! session reads it when a shoulder button is pressed with the lid shut, changes the volume
//! itself, and hands anything else back to the player, which runs on the emulator's thread.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

/// One shoulder button's job with the lid shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LidKey {
    Nothing,
    PlayPause,
    Previous,
    Next,
    WindBack,
    WindOn,
    VolumeDown,
    VolumeUp,
    PlayOrder,
}

impl LidKey {
    pub const ALL: [LidKey; 9] = [
        LidKey::Nothing,
        LidKey::PlayPause,
        LidKey::Previous,
        LidKey::Next,
        LidKey::WindBack,
        LidKey::WindOn,
        LidKey::VolumeDown,
        LidKey::VolumeUp,
        LidKey::PlayOrder,
    ];

    /// What the More box shows for it.
    pub fn text(self) -> &'static str {
        match self {
            LidKey::Nothing => "Nothing",
            LidKey::PlayPause => "Play / Pause",
            LidKey::Previous => "Previous Song",
            LidKey::Next => "Next Song",
            LidKey::WindBack => "Back 10 s",
            LidKey::WindOn => "On 10 s",
            LidKey::VolumeDown => "Volume Down",
            LidKey::VolumeUp => "Volume Up",
            LidKey::PlayOrder => "Play Order",
        }
    }

    /// How the save writes it.
    pub fn word(self) -> &'static str {
        match self {
            LidKey::Nothing => "none",
            LidKey::PlayPause => "pause",
            LidKey::Previous => "prev",
            LidKey::Next => "next",
            LidKey::WindBack => "back",
            LidKey::WindOn => "on",
            LidKey::VolumeDown => "voldown",
            LidKey::VolumeUp => "volup",
            LidKey::PlayOrder => "order",
        }
    }

    pub fn parse(word: &str) -> Option<LidKey> {
        LidKey::ALL.into_iter().find(|k| k.word() == word)
    }

    /// The next (or, `by` -1, previous) job in the list.
    pub fn step(self, by: i32) -> LidKey {
        let at = LidKey::ALL.iter().position(|k| *k == self).unwrap_or(0) as i32;
        let n = LidKey::ALL.len() as i32;
        LidKey::ALL[(at + by).rem_euclid(n) as usize]
    }

    fn index(self) -> u32 {
        LidKey::ALL.iter().position(|k| *k == self).unwrap_or(0) as u32
    }
}

/// The four buttons, in the order the More box lists them.
pub const BUTTONS: [&str; 4] = ["L1", "R1", "L2", "R2"];

/// Out of the box: L1 and R1 go back and on a song, L2 plays and pauses, R2 the play order.
pub const DEFAULT: [LidKey; 4] = [
    LidKey::Previous,
    LidKey::Next,
    LidKey::PlayPause,
    LidKey::PlayOrder,
];

/// The four jobs, packed four bits apiece.
fn pack(keys: [LidKey; 4]) -> u32 {
    keys.iter()
        .enumerate()
        .fold(0, |acc, (i, k)| acc | k.index() << (4 * i))
}

fn unpack(bits: u32) -> [LidKey; 4] {
    std::array::from_fn(|i| {
        LidKey::ALL
            .get(((bits >> (4 * i)) & 0xf) as usize)
            .copied()
            .unwrap_or(LidKey::Nothing)
    })
}

static KEYS: AtomicU32 = AtomicU32::new(
    // pack(DEFAULT), spelled out for a const.
    2 | 3 << 4 | 1 << 8 | 8 << 12,
);
static ASKED: Mutex<Vec<LidKey>> = Mutex::new(Vec::new());
static HOLD: AtomicBool = AtomicBool::new(false);

/// slotPlus 3.3: with Accidental Hit Prevention on, a shoulder button with the lid shut
/// does its job only once it has been held this long, so a knock in a pocket or a bag
/// does nothing.
pub const HOLD_MS: u64 = 500;

/// The player says whether Accidental Hit Prevention is on.
pub fn publish_hold(on: bool) {
    HOLD.store(on, Ordering::Release);
}

/// Whether the shoulder buttons must be held a moment with the lid shut.
pub fn hold() -> bool {
    HOLD.load(Ordering::Acquire)
}

static DARK: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);

/// Slot says whether the lid is shut on Play-On, so nobody can see the screen.
pub fn publish_dark(dark: bool) {
    DARK.store(dark, Ordering::Release);
}

/// Whether the lid is shut on Play-On: a song that won't play is passed over, not shown.
pub fn dark() -> bool {
    DARK.load(Ordering::Acquire)
}

/// The player says whether a shoulder button paused the song, with the lid shut.
pub fn publish_paused(paused: bool) {
    PAUSED.store(paused, Ordering::Release);
}

/// Whether the song is paused from the lid, so slot keeps awake for the press that plays
/// it again, rather than sleeping as it does when the music stops.
pub fn paused() -> bool {
    PAUSED.load(Ordering::Acquire)
}

/// The player says what the buttons do.
pub fn publish(keys: [LidKey; 4]) {
    KEYS.store(pack(keys), Ordering::Release);
}

/// What button `i` (0 to 3, as `BUTTONS`) does now.
pub fn key(i: usize) -> LidKey {
    unpack(KEYS.load(Ordering::Acquire))
        .get(i)
        .copied()
        .unwrap_or(LidKey::Nothing)
}

/// Slot hands a job to the player.
pub fn ask(key: LidKey) {
    ASKED.lock().unwrap_or_else(|e| e.into_inner()).push(key);
}

/// The player takes the jobs asked of it since the last frame.
pub fn take() -> Vec<LidKey> {
    std::mem::take(&mut *ASKED.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_pack_as_the_const_says_and_every_job_survives_the_save() {
        assert_eq!(pack(DEFAULT), 2 | 3 << 4 | 1 << 8 | 8 << 12);
        assert_eq!(unpack(pack(DEFAULT)), DEFAULT);
        for k in LidKey::ALL {
            assert_eq!(LidKey::parse(k.word()), Some(k));
        }
        assert_eq!(LidKey::Nothing.step(-1), LidKey::PlayOrder);
        assert_eq!(LidKey::PlayOrder.step(1), LidKey::Nothing);
    }
}
