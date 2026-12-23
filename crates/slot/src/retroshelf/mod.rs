//! slotPlus 3.4: RetroShelf, a game-tracking site. A linked handheld sends the sessions
//! it played: which game, when and for how long. See the "RetroShelf integration
//! feasibility" doc.

pub mod api;
pub mod conf;
pub mod jobs;
pub mod queue;

pub use conf::{ShelfConf, RETROSHELF_CONF};
pub use jobs::{
    fingerprint, no_shelf_jobs, shelf_jobs, wired_shelf_jobs, ShelfEvent, ShelfJob, ShelfJobs,
};
pub use queue::Session;

/// Where the network interfaces are listed; the Wi-Fi chip's address names the handheld.
pub const NETS: &str = "/sys/class/net";

/// The device's own name for its model, sent unchanged (`rgsp` on the RG SP).
pub fn device_hint() -> String {
    crate::baseos::var("BASEOS_TARGET")
        .or_else(|| crate::baseos::var("BASEOS_MODEL"))
        .unwrap_or_else(|| "unknown".to_string())
}
