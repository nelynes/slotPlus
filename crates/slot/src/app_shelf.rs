//! slotPlus 3.4: RetroShelf in the app: the session being played, the queue going out,
//! and Online → RetroShelf's page. The network work is the `retroshelf` worker's.

use slot_ui::lang::{t, tf};
use std::path::Path;

use slot_input::{Action, Btn};
use slot_store::Platform;
use slot_ui::QuickRow;

use super::{App, Millis, PairScreen, Phase};
use crate::retroshelf::{queue, ShelfConf, ShelfEvent, ShelfJob, ShelfJobs};

/// After a send that failed, wait this long before trying again.
const RETRY_MS: Millis = 5 * 60 * 1000;

/// Which service the pairing screen is linking.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PairFor {
    #[default]
    Romm,
    RetroShelf,
}

/// The session under way: the cart, and what's to be sent for it.
pub(super) struct OpenSession {
    platform: Platform,
    stem: String,
    session: queue::Session,
}

#[derive(Default)]
pub(super) struct Shelf {
    pub conf: ShelfConf,
    pub open: Option<OpenSession>,
    /// Sessions waiting on the card.
    pub queued: usize,
    /// How many are on their way now.
    pub sending: Option<usize>,
    pub next_try: Millis,
}

impl App {
    pub fn set_shelf_jobs(&mut self, jobs: ShelfJobs) {
        self.shelf_jobs = jobs;
    }

    /// On start: the settings, and a session the power cut short goes to the queue.
    pub(super) fn shelf_boot(&mut self, root: &Path) {
        self.shelf.conf = ShelfConf::load(root);
        if let Err(e) = queue::close_left_open(root) {
            eprintln!("slot: retroshelf: {e}");
        }
        self.shelf.queued = queue::pending(root).len();
    }

    /// Whether this build or card can link to RetroShelf at all.
    pub(super) fn shelf_offered(&self) -> bool {
        !crate::edition::is_core() && self.shelf.conf.client_id().is_some()
    }

    fn shelf_recording(&self) -> bool {
        self.shelf.conf.linked() && !self.shelf.conf.paused && self.state.clock_set
    }

    /// Seconds of play counted toward the session under way (from `add_play_time`).
    pub(super) fn shelf_played(&mut self, platform: Platform, stem: &str, seconds: u64) {
        let Some(root) = self.root.clone() else {
            return;
        };
        if !self.shelf_recording() {
            return;
        }
        let same = self
            .shelf
            .open
            .as_ref()
            .is_some_and(|o| o.platform == platform && o.stem == stem);
        if !same {
            self.shelf_close();
            let Some(cart) = self
                .carts()
                .find(|c| c.platform == platform && c.stem == stem)
                .cloned()
            else {
                return;
            };
            let (Some(hint), Some(rom_path)) = (
                queue::hint(platform, &cart.rom),
                queue::card_path(&root, &cart.rom),
            ) else {
                return;
            };
            let started = self.unix_now().saturating_sub(seconds);
            self.shelf.open = Some(OpenSession {
                platform,
                stem: stem.to_string(),
                session: queue::Session {
                    played_at: started,
                    duration: 0,
                    hint: hint.to_string(),
                    rom_path,
                },
            });
        }
        if let Some(open) = &mut self.shelf.open {
            open.session.duration += seconds;
            if let Err(e) = queue::keep_open(&root, Some(&open.session)) {
                eprintln!("slot: retroshelf: {e}");
            }
        }
    }

    /// The cart came out: its session joins the queue.
    fn shelf_close(&mut self) {
        let (Some(open), Some(root)) = (self.shelf.open.take(), self.root.clone()) else {
            return;
        };
        let counted = open.session.duration >= queue::SHORTEST_SECS;
        let kept = queue::push(&root, open.session).and_then(|_| queue::keep_open(&root, None));
        match kept {
            Ok(()) if counted => self.shelf.queued += 1,
            Ok(()) => {}
            Err(e) => eprintln!("slot: retroshelf: {e}"),
        }
    }

    /// Each frame: close a session whose cart is out, and send the queue from the shelf.
    pub(super) fn shelf_tick(&mut self, now: Millis) {
        self.take_shelf_events();
        let seated = self.seated_cart().map(|c| (c.platform, c.stem.clone()));
        let open = self
            .shelf
            .open
            .as_ref()
            .map(|o| (o.platform, o.stem.clone()));
        if open.is_some() && seated != open {
            self.shelf_close();
        }
        let ready = self.shelf.sending.is_none()
            && self.shelf.queued > 0
            && now >= self.shelf.next_try
            && self.shelf.conf.linked()
            && !self.shelf.conf.paused
            && self.romm_quiet()
            && self.wifi_up();
        let Some(root) = self.root.clone().filter(|_| ready) else {
            return;
        };
        let all = queue::pending(&root);
        self.shelf.queued = all.len();
        if all.is_empty() {
            return;
        }
        let batch: Vec<_> = all.iter().take(queue::BATCH).cloned().collect();
        self.shelf.sending = Some(batch.len());
        self.shelf_jobs.ask(ShelfJob::Send {
            conf: self.shelf.conf.clone(),
            root,
            more: all.len() > batch.len(),
            sessions: batch,
            now: self.unix_now(),
        });
    }

    fn save_shelf(&mut self) {
        if let Some(root) = &self.root {
            if let Err(e) = self.shelf.conf.save(root) {
                eprintln!("slot: retroshelf: settings not saved: {e}");
            }
        }
    }

    fn take_shelf_events(&mut self) {
        while let Some(event) = self.shelf_jobs.take() {
            let pairing =
                matches!(self.phase, Phase::RommPair) && self.pair_for == PairFor::RetroShelf;
            match event {
                ShelfEvent::PairShow { url, code } if pairing => {
                    self.pair_screen = PairScreen::Show { url, code };
                }
                ShelfEvent::PairFailed(fail) if pairing => {
                    self.pair_screen = PairScreen::Failed(fail);
                }
                ShelfEvent::PairShow { .. } | ShelfEvent::PairFailed(_) => {}
                ShelfEvent::Linked {
                    token,
                    sync_client_id,
                    device,
                } => {
                    eprintln!("slot: retroshelf: linked");
                    self.shelf.conf.token = Some(token);
                    self.shelf.conf.sync_client_id = Some(sync_client_id);
                    self.shelf.conf.device = device;
                    self.shelf.conf.paused = false;
                    self.save_shelf();
                    if pairing {
                        self.phase = Phase::QuickMenu {
                            row: QuickRow::ShelfSend,
                        };
                    }
                }
                ShelfEvent::Sent(n) => {
                    self.shelf.sending = None;
                    if let Some(root) = &self.root {
                        if let Err(e) = queue::taken(root, n) {
                            eprintln!("slot: retroshelf: {e}");
                        }
                        self.shelf.queued = queue::pending(root).len();
                    }
                }
                ShelfEvent::SendFailed => {
                    self.shelf.sending = None;
                    self.shelf.next_try = self.now() + RETRY_MS;
                }
                ShelfEvent::Unauthorized | ShelfEvent::Unlinked => {
                    self.shelf.sending = None;
                    self.shelf.conf.unlink();
                    self.save_shelf();
                    if let Phase::QuickMenu { row } = self.phase {
                        if row.page() == QuickRow::RETROSHELF {
                            self.phase = Phase::QuickMenu {
                                row: QuickRow::ShelfLink,
                            };
                        }
                    }
                }
            }
        }
    }

    pub(super) fn start_shelf_pairing(&mut self) {
        self.pair_for = PairFor::RetroShelf;
        self.pair_screen = PairScreen::Starting;
        self.phase = Phase::RommPair;
        self.shelf_jobs.ask(ShelfJob::Pair(self.shelf.conf.clone()));
    }

    /// The RetroShelf page's rows, chosen or changed.
    pub(super) fn shelf_row(&mut self, row: QuickRow) {
        match row {
            QuickRow::ShelfLink => self.start_shelf_pairing(),
            QuickRow::ShelfSend => {
                self.shelf.conf.paused = !self.shelf.conf.paused;
                self.save_shelf();
            }
            QuickRow::ShelfUnlink => {
                // Whatever's queued stays: it goes if the handheld is linked again.
                self.shelf_jobs
                    .ask(ShelfJob::Unlink(self.shelf.conf.clone()));
            }
            _ => {}
        }
    }

    /// Rows the RetroShelf page hides as it stands.
    pub(super) fn shelf_hidden(&self, hidden: &mut Vec<QuickRow>) {
        if !self.shelf_offered() {
            hidden.push(QuickRow::RetroShelf);
        }
        match self.shelf.conf.linked() {
            true => hidden.push(QuickRow::ShelfLink),
            false => hidden.extend([
                QuickRow::ShelfSend,
                QuickRow::ShelfStatus,
                QuickRow::ShelfUnlink,
            ]),
        }
    }

    /// RetroShelf's own row on Online, and the Status row on its page.
    pub(super) fn shelf_texts(&self) -> [String; 2] {
        let row = match (self.shelf.conf.linked(), self.shelf.conf.paused) {
            (false, _) => t("SETUP"),
            (true, true) => t("OFF"),
            (true, false) => t("ON"),
        };
        let status = match (self.shelf.sending, self.shelf.queued) {
            (Some(_), _) => t("Sending").to_string(),
            (None, 0) => t("All sent").to_string(),
            (None, 1) => t("1 play to send").to_string(),
            (None, n) => tf("{n} plays to send", &[("n", &n.to_string())]),
        };
        [row.to_string(), status]
    }

    /// The pairing screen's B and A, when it's RetroShelf's.
    pub(super) fn shelf_pair_input(&mut self, action: Action) -> bool {
        if self.pair_for != PairFor::RetroShelf {
            return false;
        }
        match action {
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.shelf_jobs.ask(ShelfJob::CancelPair);
                self.phase = Phase::QuickMenu {
                    row: QuickRow::ShelfLink,
                };
            }
            Action::GbaDown(Btn::A) if self.pair_retryable() => self.start_shelf_pairing(),
            _ => {}
        }
        true
    }
}
