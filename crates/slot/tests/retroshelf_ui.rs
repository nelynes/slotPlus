//! slotPlus 3.4: RetroShelf. Online → RetroShelf links the handheld to the player's account
//! with a code; each game played, from going in to coming out, is kept on the card and
//! sent from the shelf over Wi-Fi.

mod common;

use std::sync::mpsc::{Receiver, Sender};

use common::tmp_root_with_carts;
use slot::app::{App, Phase};
use slot::retroshelf::{queue, wired_shelf_jobs, ShelfConf, ShelfEvent, ShelfJob};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::QuickRow;
use tempfile::TempDir;

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn conf(linked: bool) -> ShelfConf {
    ShelfConf {
        client_id: "slotplus-test".into(),
        token: linked.then(|| "tok".into()),
        sync_client_id: linked.then(|| "sc".into()),
        ..ShelfConf::default()
    }
}

fn card(shelf: Option<ShelfConf>) -> TempDir {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    if let Some(conf) = shelf {
        conf.save(d.path()).unwrap();
    }
    d
}

fn wired(a: &mut App) -> (Receiver<ShelfJob>, Sender<ShelfEvent>) {
    let (jobs, asked, events) = wired_shelf_jobs();
    a.set_shelf_jobs(jobs);
    (asked, events)
}

fn on_shelf(d: &TempDir) -> App {
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    a
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
        assert_eq!(a.quick_menu(), Some(*step), "never reached {step:?}");
    }
}

#[test]
fn the_page_shows_only_when_slotplus_can_link() {
    let d = card(None);
    let a = on_shelf(&d);
    if ShelfConf::default().client_id().is_none() {
        assert!(
            a.hidden_rows().contains(&QuickRow::RetroShelf),
            "no client id"
        );
    }
    let d = card(Some(conf(false)));
    let a = on_shelf(&d);
    let hidden = a.hidden_rows();
    assert!(!hidden.contains(&QuickRow::RetroShelf));
    assert!(!hidden.contains(&QuickRow::ShelfLink));
    for row in [
        QuickRow::ShelfSend,
        QuickRow::ShelfStatus,
        QuickRow::ShelfUnlink,
    ] {
        assert!(hidden.contains(&row), "{row:?} before linking");
    }
    let d = card(Some(conf(true)));
    let hidden = on_shelf(&d).hidden_rows();
    assert!(hidden.contains(&QuickRow::ShelfLink));
    assert!(!hidden.contains(&QuickRow::ShelfSend));
}

#[test]
fn linking_shows_a_code_and_comes_back_linked() {
    let d = card(Some(conf(false)));
    let mut a = on_shelf(&d);
    common::connect(&mut a);
    let (asked, events) = wired(&mut a);
    open_at(&mut a, QuickRow::ShelfLink);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::RommPair), "{:?}", a.phase());
    assert!(matches!(asked.try_recv(), Ok(ShelfJob::Pair(_))));
    events
        .send(ShelfEvent::PairShow {
            url: "https://retroshelf.org/link?user_code=ABC123".into(),
            code: "ABC123".into(),
        })
        .unwrap();
    a.update(1.0 / 60.0);
    let view = a.pair_view().expect("the pairing screen");
    assert_eq!(
        view.url.as_deref(),
        Some("https://retroshelf.org/link?user_code=ABC123")
    );
    assert!(view.lines.iter().any(|(_, t)| t == "ABC123"));
    events
        .send(ShelfEvent::Linked {
            token: "tok".into(),
            sync_client_id: "sc".into(),
            device: None,
        })
        .unwrap();
    a.update(1.0 / 60.0);
    assert_eq!(a.quick_menu(), Some(QuickRow::ShelfSend));
    let saved = ShelfConf::load(d.path());
    assert!(saved.linked());
    assert_eq!(saved.client_id, "slotplus-test", "the card's own id kept");
}

#[test]
fn leaving_the_code_stops_linking() {
    let d = card(Some(conf(false)));
    let mut a = on_shelf(&d);
    common::connect(&mut a);
    let (asked, _events) = wired(&mut a);
    open_at(&mut a, QuickRow::ShelfLink);
    press(&mut a, Btn::A);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::ShelfLink));
    let jobs: Vec<_> = asked.try_iter().collect();
    assert!(
        matches!(jobs.last(), Some(ShelfJob::CancelPair)),
        "{jobs:?}"
    );
}

#[test]
fn a_game_played_goes_out_from_the_shelf() {
    let d = card(Some(conf(true)));
    let mut a = common::app_playing_in(d.path(), "Emerald");
    let (asked, events) = wired(&mut a);
    a.add_play_time(slot_store::Platform::Gba, "Emerald", 300);
    a.add_play_time(slot_store::Platform::Gba, "Emerald", 300);
    assert!(d.path().join(queue::OPEN).exists(), "kept as it grows");
    a.update(1.0 / 60.0);
    assert!(asked.try_recv().is_err(), "nothing goes during play");
    a.apply(Action::Eject);
    for _ in 0..240 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    assert!(asked.try_recv().is_err(), "nothing goes without Wi-Fi");
    assert_eq!(queue::pending(d.path()).len(), 1, "kept on the card");
    common::connect(&mut a);
    a.update(1.0 / 60.0);
    let sent = asked.try_iter().find_map(|job| match job {
        ShelfJob::Send { sessions, more, .. } => Some((sessions, more)),
        _ => None,
    });
    let (sessions, more) = sent.expect("sent from the shelf");
    assert!(!more);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].duration, 600);
    assert_eq!(sessions[0].hint, "gba");
    assert!(
        sessions[0].rom_path.starts_with("Games/GBA/Emerald"),
        "{:?}",
        sessions[0]
    );
    assert!(!d.path().join(queue::OPEN).exists());
    events.send(ShelfEvent::Sent(1)).unwrap();
    a.update(1.0 / 60.0);
    assert!(queue::pending(d.path()).is_empty(), "taken");
}

#[test]
fn nothing_is_kept_until_linked_or_while_sending_is_off() {
    for conf in [
        conf(false),
        ShelfConf {
            paused: true,
            ..conf(true)
        },
    ] {
        let d = card(Some(conf));
        let mut a = common::app_playing_in(d.path(), "Emerald");
        a.add_play_time(slot_store::Platform::Gba, "Emerald", 600);
        a.apply(Action::Eject);
        for _ in 0..240 {
            a.update(1.0 / 60.0);
        }
        assert!(queue::pending(d.path()).is_empty());
    }
}

#[test]
fn a_link_retroshelf_no_longer_takes_is_dropped() {
    let d = card(Some(conf(true)));
    queue::push(
        d.path(),
        queue::Session {
            played_at: 1,
            duration: 600,
            hint: "gba".into(),
            rom_path: "Games/GBA/Emerald.gba".into(),
        },
    )
    .unwrap();
    let mut a = on_shelf(&d);
    let (_asked, events) = wired(&mut a);
    events.send(ShelfEvent::Unauthorized).unwrap();
    a.update(1.0 / 60.0);
    let saved = ShelfConf::load(d.path());
    assert!(!saved.linked());
    assert_eq!(
        saved.sync_client_id.as_deref(),
        Some("sc"),
        "kept for linking again"
    );
    assert_eq!(
        queue::pending(d.path()).len(),
        1,
        "what's played isn't lost"
    );
}
