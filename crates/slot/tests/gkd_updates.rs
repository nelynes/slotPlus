//! Check for Updates on the GKD, which has no release of its own yet. `BASEOS_TARGET` is read
//! once per process, so this file keeps a single test that sets it before anything asks.
mod common;

use std::sync::{Arc, Mutex};

use common::{app_booting_at, connect, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::App;
use slot::update::{UpdateEvent, UpdateJob, UpdateJobs};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::QuickRow;

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<UpdateJob>>>);

impl UpdateJobs for Asked {
    fn ask(&mut self, job: UpdateJob) {
        self.0.lock().unwrap().push(job);
    }

    fn take(&mut self) -> Option<UpdateEvent> {
        None
    }

    fn cancel(&mut self) -> bool {
        true
    }
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn advance(a: &mut App, ms: u64) {
    for _ in 0..ms / 25 {
        a.tick_ms(a.now() + 25);
    }
}

/// The releases are the RG SP family's: neither the row, X on its page, nor the shelf's own
/// daily look asks for one.
#[test]
fn the_gkd_never_asks_for_the_rg_sps_releases() {
    std::env::set_var("BASEOS_TARGET", "gkd350hultra");
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    std::fs::write(d.path().join("Config/wifi.conf"), b"network={}\n").unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    let jobs = Asked::default();
    a.set_update_jobs(Box::new(jobs.clone()));
    connect(&mut a);
    // Past the minute the shelf waits before it looks.
    advance(&mut a, 61_000);
    assert!(jobs.0.lock().unwrap().is_empty(), "the shelf looked");
    a.apply(Action::QuickMenu);
    for want in [QuickRow::Online, QuickRow::CheckUpdates] {
        for _ in 0..12 {
            if a.quick_menu() == Some(want) {
                break;
            }
            press(&mut a, Btn::Down);
        }
        assert_eq!(a.quick_menu(), Some(want));
        press(&mut a, Btn::A);
    }
    assert!(a.update_shown(), "the row says nothing");
    press(&mut a, Btn::X);
    press(&mut a, Btn::A);
    assert!(jobs.0.lock().unwrap().is_empty(), "it asked for a release");
    press(&mut a, Btn::B);
    assert!(!a.update_shown(), "B did not close it");
}
