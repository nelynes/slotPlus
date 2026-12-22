//! slotPlus 3.4: RetroShelf's work, on a thread of its own so the shelf never waits on the
//! network: signing in, linking the handheld, sending sessions and signing out.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use super::api::{Api, ApiError, Outgoing, Poll};
use super::conf::ShelfConf;
use super::queue::Session;
use crate::romm::PairFail;

/// Files larger than this go without a hash: reading a big DS game whole takes too long,
/// and RetroShelf matches by name too.
const LARGEST_HASHED: u64 = 64 * 1024 * 1024;
const SLOW_DOWN_STEP: u64 = 5;

#[derive(Clone, Debug, PartialEq)]
pub enum ShelfJob {
    Pair(ShelfConf),
    CancelPair,
    /// Send these sessions, the first of the queue; `more` when others wait behind them.
    Send {
        conf: ShelfConf,
        root: PathBuf,
        sessions: Vec<Session>,
        more: bool,
        now: u64,
    },
    Unlink(ShelfConf),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShelfEvent {
    PairShow {
        url: String,
        code: String,
    },
    PairFailed(PairFail),
    Linked {
        token: String,
        sync_client_id: String,
        device: Option<String>,
    },
    /// RetroShelf took this many sessions from the front of the queue.
    Sent(usize),
    SendFailed,
    /// The link is no longer good; the token must go.
    Unauthorized,
    Unlinked,
}

pub struct ShelfJobs {
    jobs: Option<Sender<ShelfJob>>,
    events: Option<Receiver<ShelfEvent>>,
}

impl ShelfJobs {
    pub fn ask(&self, job: ShelfJob) {
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(job);
        }
    }

    pub fn take(&self) -> Option<ShelfEvent> {
        self.events.as_ref()?.try_recv().ok()
    }
}

/// A worker played by the caller: the jobs the app asks for come out of the receiver, and
/// what's sent on the sender reaches the app as the worker's events. For tests.
pub fn wired_shelf_jobs() -> (ShelfJobs, Receiver<ShelfJob>, Sender<ShelfEvent>) {
    let (job_tx, job_rx) = channel();
    let (event_tx, event_rx) = channel();
    let jobs = ShelfJobs {
        jobs: Some(job_tx),
        events: Some(event_rx),
    };
    (jobs, job_rx, event_tx)
}

/// No worker: for tests and builds without the network.
pub fn no_shelf_jobs() -> ShelfJobs {
    ShelfJobs {
        jobs: None,
        events: None,
    }
}

pub type MakeApi = Box<dyn Fn(&str) -> Box<dyn Api> + Send>;

/// The worker. `nets` is where the network interfaces are listed (`/sys/class/net`): the
/// Wi-Fi chip's address there names this handheld to RetroShelf. It's read when linking,
/// not at start, as the Wi-Fi driver may still be loading then. `hint` is the device's own
/// name for its model.
pub fn shelf_jobs(make: MakeApi, nets: PathBuf, hint: String) -> ShelfJobs {
    let (job_tx, job_rx) = channel();
    let (event_tx, event_rx) = channel();
    let _ = std::thread::Builder::new()
        .name("retroshelf".into())
        .spawn(move || {
            let mut worker = Worker {
                make,
                fingerprint: None,
                nets: Some(nets),
                hint,
                hashes: HashMap::new(),
            };
            while let Ok(job) = job_rx.recv() {
                worker.run(job, &job_rx, &mut |e| {
                    let _ = event_tx.send(e);
                });
            }
        });
    ShelfJobs {
        jobs: Some(job_tx),
        events: Some(event_rx),
    }
}

/// This handheld's fingerprint, as RetroShelf asks: the Wi-Fi chip's address, which a
/// reflash or a new card doesn't change, hashed.
pub fn fingerprint(address: &Path) -> Option<String> {
    let mac = std::fs::read_to_string(address).ok()?;
    let mac = mac.trim().to_ascii_lowercase();
    if mac.is_empty() || mac == "00:00:00:00:00:00" {
        return None;
    }
    Some(format!("{:x}", Sha256::digest(mac.as_bytes())))
}

/// slotPlus 3.4.1: the Wi-Fi chip's address under `nets`: `wlan0`'s, else the first
/// interface with a `wireless` folder (another model may name it otherwise).
pub fn wifi_address(nets: &Path) -> Option<String> {
    let wlan0 = nets.join("wlan0/address");
    if let Some(print) = fingerprint(&wlan0) {
        return Some(print);
    }
    let mut names: Vec<_> = std::fs::read_dir(nets)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("wireless").is_dir())
        .collect();
    names.sort();
    names.iter().find_map(|p| fingerprint(&p.join("address")))
}

/// What a RetroShelf error means for linking.
fn pair_fail(e: &ApiError) -> PairFail {
    match e {
        ApiError::Offline => PairFail::Offline,
        ApiError::Server(_) | ApiError::Client(429) => PairFail::Busy,
        ApiError::Unauthorized | ApiError::Client(_) => PairFail::Refused,
    }
}

pub struct Worker {
    pub make: MakeApi,
    /// The handheld's fingerprint, once read.
    pub fingerprint: Option<String>,
    /// slotPlus 3.4.1: where to read it from, when linking.
    pub nets: Option<PathBuf>,
    pub hint: String,
    hashes: HashMap<PathBuf, (u64, Option<String>)>,
}

impl Worker {
    pub fn new(make: MakeApi, fingerprint: Option<String>, hint: String) -> Worker {
        Worker {
            make,
            fingerprint,
            nets: None,
            hint,
            hashes: HashMap::new(),
        }
    }

    pub fn run(
        &mut self,
        job: ShelfJob,
        jobs: &Receiver<ShelfJob>,
        emit: &mut dyn FnMut(ShelfEvent),
    ) {
        match job {
            ShelfJob::Pair(conf) => self.pair(&conf, jobs, emit),
            ShelfJob::CancelPair => {}
            ShelfJob::Send {
                conf,
                root,
                sessions,
                more,
                now,
            } => self.send(&conf, &root, &sessions, more, now, emit),
            ShelfJob::Unlink(conf) => {
                if let (Some(token), Some(id)) = (&conf.token, &conf.sync_client_id) {
                    let _ = (self.make)(&conf.origin()).unlink(token, id);
                }
                emit(ShelfEvent::Unlinked);
            }
        }
    }

    fn pair(
        &mut self,
        conf: &ShelfConf,
        jobs: &Receiver<ShelfJob>,
        emit: &mut dyn FnMut(ShelfEvent),
    ) {
        // slotPlus 3.4.1: each failure is logged, and says what it was on the screen.
        let fail = |why: &str, fail: PairFail, emit: &mut dyn FnMut(ShelfEvent)| {
            eprintln!("slot: retroshelf: link failed: {why}");
            emit(ShelfEvent::PairFailed(fail));
        };
        let Some(client_id) = conf.client_id() else {
            return fail("this build has no client id", PairFail::Refused, emit);
        };
        if self.fingerprint.is_none() {
            self.fingerprint = self.nets.as_deref().and_then(wifi_address);
        }
        let Some(fingerprint) = self.fingerprint.clone() else {
            return fail(
                "no Wi-Fi address to name the handheld",
                PairFail::NoAddress,
                emit,
            );
        };
        let api = (self.make)(&conf.origin());
        let pending = match api.device_code(&client_id) {
            Ok(pending) => pending,
            Err(e) => return fail(&format!("device code: {e:?}"), pair_fail(&e), emit),
        };
        emit(ShelfEvent::PairShow {
            url: pending.url.clone(),
            code: pending.user_code.clone(),
        });
        let until = Instant::now() + Duration::from_secs(pending.expires_in);
        let mut interval = pending.interval;
        let mut failures = 0;
        let token = loop {
            // Wait the interval, unless the player leaves the page.
            match jobs.recv_timeout(Duration::from_secs(interval)) {
                Ok(ShelfJob::CancelPair) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            }
            if Instant::now() >= until {
                return fail("the code expired", PairFail::Expired, emit);
            }
            match api.poll(&client_id, &pending.device_code) {
                Ok(Poll::Waiting) => failures = 0,
                Ok(Poll::SlowDown) => interval += SLOW_DOWN_STEP,
                Ok(Poll::Denied) => return fail("denied", PairFail::Denied, emit),
                Ok(Poll::Expired) => return fail("the code expired", PairFail::Expired, emit),
                Ok(Poll::Token(token)) => break token,
                Err(e) => {
                    failures += 1;
                    if failures >= 3 {
                        return fail(&format!("polling: {e:?}"), pair_fail(&e), emit);
                    }
                }
            }
        };
        match api.complete_link(
            &token,
            &fingerprint,
            &self.hint,
            conf.sync_client_id.as_deref(),
        ) {
            Ok(linked) => emit(ShelfEvent::Linked {
                token,
                sync_client_id: linked.sync_client_id,
                device: linked.device,
            }),
            Err(e) => fail(&format!("linking: {e:?}"), pair_fail(&e), emit),
        }
    }

    fn send(
        &mut self,
        conf: &ShelfConf,
        root: &Path,
        sessions: &[Session],
        more: bool,
        now: u64,
        emit: &mut dyn FnMut(ShelfEvent),
    ) {
        let (Some(token), Some(id)) = (&conf.token, &conf.sync_client_id) else {
            return;
        };
        let outgoing: Vec<Outgoing> = sessions
            .iter()
            .map(|s| Outgoing {
                session: s.clone(),
                hash: self.hash(&root.join(&s.rom_path)),
            })
            .collect();
        let api = (self.make)(&conf.origin());
        emit(match api.sync(token, id, &outgoing, more, now) {
            Ok(()) => {
                eprintln!("slot: retroshelf: sent {} sessions", sessions.len());
                ShelfEvent::Sent(sessions.len())
            }
            Err(ApiError::Unauthorized) => {
                eprintln!("slot: retroshelf: the link is no longer good");
                ShelfEvent::Unauthorized
            }
            Err(e) => {
                eprintln!("slot: retroshelf: not sent ({e:?}); trying later");
                ShelfEvent::SendFailed
            }
        });
    }

    /// A file's MD5, worked out once and remembered while its size stays the same.
    fn hash(&mut self, path: &Path) -> Option<String> {
        let size = path.metadata().ok()?.len();
        if let Some((known, hash)) = self.hashes.get(path) {
            if *known == size {
                return hash.clone();
            }
        }
        let hash = (size <= LARGEST_HASHED)
            .then(|| slot_achievements::file_md5(path).ok())
            .flatten();
        self.hashes.insert(path.to_path_buf(), (size, hash.clone()));
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::super::api::{Linked, Pending};
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Seen {
        polls: Vec<Poll>,
        sent: Vec<(String, String, usize, bool)>,
        linked_with: Vec<(String, String, Option<String>)>,
        sync_reply: Option<ApiError>,
        unlinked: bool,
    }

    struct Fake(Arc<Mutex<Seen>>);

    impl Api for Fake {
        fn device_code(&self, client_id: &str) -> Result<Pending, ApiError> {
            assert_eq!(client_id, "slotplus");
            Ok(Pending {
                device_code: "dc".into(),
                user_code: "ABC123".into(),
                url: "https://retroshelf.org/link?user_code=ABC123".into(),
                interval: 0,
                expires_in: 60,
            })
        }
        fn poll(&self, _: &str, device_code: &str) -> Result<Poll, ApiError> {
            assert_eq!(device_code, "dc");
            let mut seen = self.0.lock().unwrap();
            Ok(match seen.polls.is_empty() {
                true => Poll::Waiting,
                false => seen.polls.remove(0),
            })
        }
        fn complete_link(
            &self,
            token: &str,
            fingerprint: &str,
            hint: &str,
            existing: Option<&str>,
        ) -> Result<Linked, ApiError> {
            assert_eq!(token, "tok");
            self.0.lock().unwrap().linked_with.push((
                fingerprint.into(),
                hint.into(),
                existing.map(str::to_string),
            ));
            Ok(Linked {
                sync_client_id: "sc".into(),
                device: None,
            })
        }
        fn sync(
            &self,
            token: &str,
            id: &str,
            sessions: &[Outgoing],
            more: bool,
            _: u64,
        ) -> Result<(), ApiError> {
            let mut seen = self.0.lock().unwrap();
            seen.sent.push((
                token.into(),
                id.into(),
                sessions.len(),
                sessions.iter().all(|s| s.hash.is_some()) && more,
            ));
            match seen.sync_reply.clone() {
                Some(e) => Err(e),
                None => Ok(()),
            }
        }
        fn unlink(&self, _: &str, _: &str) -> Result<(), ApiError> {
            self.0.lock().unwrap().unlinked = true;
            Ok(())
        }
    }

    fn worker(seen: &Arc<Mutex<Seen>>) -> Worker {
        let seen = seen.clone();
        Worker::new(
            Box::new(move |_| Box::new(Fake(seen.clone()))),
            Some("fp".into()),
            "rgsp".into(),
        )
    }

    fn conf() -> ShelfConf {
        ShelfConf {
            client_id: "slotplus".into(),
            ..ShelfConf::default()
        }
    }

    fn run(w: &mut Worker, job: ShelfJob) -> Vec<ShelfEvent> {
        let (_tx, rx) = channel();
        let mut out = Vec::new();
        w.run(job, &rx, &mut |e| out.push(e));
        out
    }

    #[test]
    fn linking_shows_a_code_then_links_the_handheld() {
        let seen = Arc::new(Mutex::new(Seen::default()));
        seen.lock().unwrap().polls = vec![Poll::Waiting, Poll::SlowDown, Poll::Token("tok".into())];
        let mut conf = conf();
        conf.sync_client_id = Some("before".into());
        let events = run(&mut worker(&seen), ShelfJob::Pair(conf));
        assert_eq!(
            events,
            [
                ShelfEvent::PairShow {
                    url: "https://retroshelf.org/link?user_code=ABC123".into(),
                    code: "ABC123".into()
                },
                ShelfEvent::Linked {
                    token: "tok".into(),
                    sync_client_id: "sc".into(),
                    device: None
                },
            ]
        );
        assert_eq!(
            seen.lock().unwrap().linked_with,
            [("fp".into(), "rgsp".into(), Some("before".into()))],
            "the same handheld as before"
        );
    }

    #[test]
    fn a_refusal_or_no_client_id_ends_linking() {
        let seen = Arc::new(Mutex::new(Seen::default()));
        seen.lock().unwrap().polls = vec![Poll::Denied];
        let events = run(&mut worker(&seen), ShelfJob::Pair(conf()));
        assert_eq!(
            events.last(),
            Some(&ShelfEvent::PairFailed(PairFail::Denied))
        );
        let mut none = conf();
        none.client_id.clear();
        if none.client_id().is_none() {
            let events = run(&mut worker(&seen), ShelfJob::Pair(none));
            assert_eq!(events, [ShelfEvent::PairFailed(PairFail::Refused)]);
        }
    }

    /// slotPlus 3.4.1: the address is read when linking, not at start: a Wi-Fi driver that
    /// was still loading then has its address by now. With none at all, the screen says so.
    #[test]
    fn the_wifi_address_is_read_when_linking() {
        let nets = tempfile::tempdir().unwrap();
        let seen = Arc::new(Mutex::new(Seen::default()));
        seen.lock().unwrap().polls = vec![Poll::Token("tok".into())];
        let mut w = worker(&seen);
        w.fingerprint = None;
        w.nets = Some(nets.path().to_path_buf());
        let events = run(&mut w, ShelfJob::Pair(conf()));
        assert_eq!(events, [ShelfEvent::PairFailed(PairFail::NoAddress)]);
        // The driver comes up, under another name than wlan0.
        std::fs::create_dir_all(nets.path().join("wlan1/wireless")).unwrap();
        std::fs::write(nets.path().join("wlan1/address"), "AA:BB:CC:DD:EE:FF\n").unwrap();
        std::fs::create_dir_all(nets.path().join("eth0")).unwrap();
        std::fs::write(nets.path().join("eth0/address"), "11:22:33:44:55:66\n").unwrap();
        let events = run(&mut w, ShelfJob::Pair(conf()));
        assert!(
            matches!(events.last(), Some(ShelfEvent::Linked { .. })),
            "{events:?}"
        );
        let print = fingerprint(&nets.path().join("wlan1/address")).unwrap();
        assert_eq!(seen.lock().unwrap().linked_with[0].0, print);
    }

    /// slotPlus 3.4.1: the server's answers aren't "Can't reach the server".
    #[test]
    fn server_errors_say_what_they_were() {
        assert_eq!(pair_fail(&ApiError::Offline), PairFail::Offline);
        assert_eq!(pair_fail(&ApiError::Server(503)), PairFail::Busy);
        assert_eq!(pair_fail(&ApiError::Client(429)), PairFail::Busy);
        assert_eq!(pair_fail(&ApiError::Client(400)), PairFail::Refused);
        assert_eq!(pair_fail(&ApiError::Client(409)), PairFail::Refused);
        assert_eq!(pair_fail(&ApiError::Unauthorized), PairFail::Refused);
    }

    #[test]
    fn sessions_go_with_their_hashes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("Games/GBA")).unwrap();
        std::fs::write(dir.path().join("Games/GBA/Game.gba"), b"rom").unwrap();
        let session = Session {
            played_at: 1,
            duration: 600,
            hint: "gba".into(),
            rom_path: "Games/GBA/Game.gba".into(),
        };
        let seen = Arc::new(Mutex::new(Seen::default()));
        let mut linked = conf();
        linked.token = Some("tok".into());
        linked.sync_client_id = Some("sc".into());
        let send = |c: &ShelfConf| ShelfJob::Send {
            conf: c.clone(),
            root: dir.path().to_path_buf(),
            sessions: vec![session.clone(); 2],
            more: true,
            now: 2,
        };
        let mut w = worker(&seen);
        assert_eq!(run(&mut w, send(&linked)), [ShelfEvent::Sent(2)]);
        assert_eq!(
            seen.lock().unwrap().sent,
            [("tok".into(), "sc".into(), 2, true)]
        );
        seen.lock().unwrap().sync_reply = Some(ApiError::Unauthorized);
        assert_eq!(run(&mut w, send(&linked)), [ShelfEvent::Unauthorized]);
        seen.lock().unwrap().sync_reply = Some(ApiError::Offline);
        assert_eq!(run(&mut w, send(&linked)), [ShelfEvent::SendFailed]);
        assert_eq!(
            run(&mut w, ShelfJob::Unlink(linked)),
            [ShelfEvent::Unlinked]
        );
        assert!(seen.lock().unwrap().unlinked);
    }

    #[test]
    fn the_fingerprint_is_the_wifi_address_hashed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("address");
        std::fs::write(&path, "AA:BB:CC:DD:EE:FF\n").unwrap();
        let fp = fingerprint(&path).unwrap();
        assert_eq!(fp.len(), 64);
        std::fs::write(&path, "aa:bb:cc:dd:ee:ff").unwrap();
        assert_eq!(fingerprint(&path).unwrap(), fp);
        std::fs::write(&path, "00:00:00:00:00:00").unwrap();
        assert_eq!(fingerprint(&path), None);
    }
}
