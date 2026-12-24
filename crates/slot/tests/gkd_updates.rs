//! Check for Updates on the GKD: BasedOS alone, as slotPlus has no release for it.
//! `BASEOS_TARGET` is read once per process, so this file keeps a single test that sets it
//! before anything asks.
mod common;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use common::{app_booting_at, connect, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::App;
use slot::update::{Kind, Release, UpdateEvent, UpdateFail, UpdateJob, UpdateJobs};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::QuickRow;

#[derive(Clone, Default)]
struct Asked(Arc<Mutex<Vec<UpdateJob>>>, Arc<Mutex<VecDeque<UpdateEvent>>>);

impl UpdateJobs for Asked {
    fn ask(&mut self, job: UpdateJob) {
        self.0.lock().unwrap().push(job);
    }

    fn take(&mut self) -> Option<UpdateEvent> {
        self.1.lock().unwrap().pop_front()
    }

    fn cancel(&mut self) -> bool {
        true
    }
}

impl Asked {
    fn asked(&self) -> Vec<UpdateJob> {
        self.0.lock().unwrap().clone()
    }

    fn send(&self, a: &mut App, event: UpdateEvent) {
        self.1.lock().unwrap().push_back(event);
        a.tick_ms(a.now() + 1);
    }
}

fn basedos() -> Release {
    Release {
        kind: Kind::BasedOs,
        running: "0.0.3".into(),
        version: "0.0.4".into(),
        url: "https://example.invalid/basedos-gkd350hultra-0.0.4.based".into(),
        sha256: [0; 32],
        size: 8_000,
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

#[test]
fn the_gkd_checks_for_basedos_and_restarts_into_it() {
    std::env::set_var("BASEOS_TARGET", "gkd350hultra");
    std::env::set_var("BASEOS_VERSION", "0.0.3");
    std::env::set_var("BASEOS_BUILD", "v0.0.3");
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
    // Past the minute the shelf waits before its own look, which is for slotPlus's releases.
    advance(&mut a, 61_000);
    assert!(jobs.asked().is_empty(), "the shelf looked");
    common::open_settings(&mut a);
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
    assert_eq!(jobs.asked(), [UpdateJob::Check]);

    // Up to date is about BasedOS, and X has no other edition to switch to.
    jobs.send(&mut a, UpdateEvent::UpToDate);
    let up_to_date = Some((
        "BasedOS is up to date".to_string(),
        "0.0.3 is the latest version.".to_string(),
    ));
    assert_eq!(a.update_text(), up_to_date);
    press(&mut a, Btn::X);
    assert_eq!(a.update_text(), up_to_date);
    press(&mut a, Btn::B);
    assert!(!a.update_shown(), "B did not close it");

    // A low battery is asked about first.
    press(&mut a, Btn::A);
    jobs.send(&mut a, UpdateEvent::Available(vec![basedos()]));
    assert_eq!(a.update_text().unwrap().1, "BasedOS 0.0.4, 1 MB");
    assert_eq!(
        a.update_versions(),
        Some(("v0.0.3".to_string(), "v0.0.4".to_string()))
    );
    let (power, _) =
        common::panel_with_battery(d.path(), std::time::Duration::from_secs(300), 1, 10);
    a.set_power(power);
    advance(&mut a, 6_000);
    press(&mut a, Btn::A);
    assert_eq!(
        a.update_text().unwrap().1,
        "Plug in before updating BasedOS. A installs anyway."
    );
    assert_eq!(jobs.asked().len(), 2, "installed without asking");
    press(&mut a, Btn::A);
    assert_eq!(jobs.asked().last(), Some(&UpdateJob::Install(basedos())));

    // Refused, with BasedOS's reason.
    jobs.send(
        &mut a,
        UpdateEvent::Failed(UpdateFail::Rejected("why".into())),
    );
    assert_eq!(
        a.update_text(),
        Some(("BasedOS refused the update".to_string(), "why".to_string()))
    );
    press(&mut a, Btn::B);

    // Taken: the handheld restarts, as BasedOS installs it at the start.
    press(&mut a, Btn::A);
    jobs.send(&mut a, UpdateEvent::Available(vec![basedos()]));
    press(&mut a, Btn::A);
    press(&mut a, Btn::A);
    jobs.send(&mut a, UpdateEvent::Staged);
    for _ in 0..160 {
        a.tick_ms(a.now() + 50);
        a.update(0.05);
    }
    assert!(a.restarting(), "a BasedOS update must reboot");
    assert!(!a.relaunching());
}
