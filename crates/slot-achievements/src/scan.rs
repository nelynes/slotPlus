//! slotPlus: Download Achievement Sets. Run from Settings → RetroAchievements while the
//! player watches, not in the background: every GB, GBC and GBA ROM on the card is hashed,
//! looked up and its set and badges saved, so games can earn with Wi-Fi off. A ROM already
//! looked up is counted from the card without asking the server again.
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::network::{self, Failure, Transport};
use crate::storage::{self, Auth, Config, Game};
use crate::{badges, library, ScanReport, ScanState, Status};

/// A set slot can use: a real game on a tracked system with at least one official
/// achievement that isn't one of RetroAchievements' notices.
pub(crate) fn has_set(game: &Game) -> bool {
    game.supported_console() && game.earnable().next().is_some()
}

/// How long to wait before each retry when a request doesn't get through. A scan asks for
/// hundreds of sets and badges in a row, and one slow answer, a moment of Wi-Fi power
/// saving or RetroAchievements asking it to slow down (HTTP 429) used to end the whole
/// scan as "Wi-Fi Lost". It now waits and asks again, for about half a minute in all.
#[cfg(not(test))]
const RETRY_WAITS: [Duration; 4] = [
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
];
#[cfg(test)]
const RETRY_WAITS: [Duration; 4] = [Duration::from_millis(1); 4];

/// What a retried request came to.
enum Tried<T> {
    Done(Result<T, Failure>),
    Stopped,
}

/// `f`, asked again after each of `RETRY_WAITS` while it fails to get through. Waits in
/// short steps so B still stops the scan at once.
fn patiently<T>(stopped: &dyn Fn() -> bool, mut f: impl FnMut() -> Result<T, Failure>) -> Tried<T> {
    for wait in RETRY_WAITS {
        match f() {
            Err(Failure::Network) => {}
            done => return Tried::Done(done),
        }
        let step = Duration::from_millis(100).min(wait);
        let mut waited = Duration::ZERO;
        while waited < wait {
            if stopped() {
                return Tried::Stopped;
            }
            std::thread::sleep(step);
            waited += step;
        }
    }
    Tried::Done(f())
}

fn update(status: &Status, f: impl FnOnce(&mut ScanReport)) {
    f(&mut status.scan.lock().unwrap_or_else(|e| e.into_inner()));
}

fn finish(status: &Status, dir: &Path, state: ScanState) {
    library::flush();
    status.publish_sets(library::with_sets(dir));
    status.publish_awards(library::awards(dir));
    update(status, |r| {
        r.state = state;
        r.game.clear();
    });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    root: &Path,
    dir: &Path,
    config: &Config,
    auth: &mut Option<Auth>,
    verified: &mut bool,
    status: &Status,
    http: &mut impl Transport,
) {
    let stopped = || status.scan_stop.load(Ordering::Acquire);
    let refresh = status.scan_refresh.load(Ordering::Acquire);
    let systems = library::roms(root);
    update(status, |r| {
        *r = ScanReport {
            state: ScanState::SigningIn,
            systems: systems.len(),
            refresh,
            ..ScanReport::default()
        }
    });
    if !*verified {
        let tried = patiently(&stopped, || network::login(http, config, auth.as_ref()));
        let Tried::Done(signed_in) = tried else {
            return finish(status, dir, ScanState::Stopped);
        };
        match signed_in {
            Ok(signed_in) => {
                if storage::write(&dir.join("auth.json"), &signed_in).is_err() {
                    return finish(status, dir, ScanState::CardError);
                }
                *auth = Some(signed_in);
                *verified = true;
            }
            Err(Failure::Network) => return finish(status, dir, ScanState::Offline),
            Err(_) => return finish(status, dir, ScanState::SignInFailed),
        }
    }
    let Some(auth) = auth.clone() else {
        return finish(status, dir, ScanState::SignInFailed);
    };
    update(status, |r| r.state = ScanState::Running);
    let mut badges = badges::Queue::empty(dir);
    for (number, (_, paths)) in systems.iter().enumerate() {
        update(status, |r| r.system = number + 1);
        for path in paths {
            if stopped() {
                return finish(status, dir, ScanState::Stopped);
            }
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            update(status, |r| r.game = name);
            let Ok(hash) = library::hash(dir, path) else {
                update(status, |r| r.failed += 1);
                continue;
            };
            let saved = storage::read::<(Game, BTreeSet<u32>)>(&dir.join(format!("{hash}.json")))
                .ok()
                .map(|(game, _)| game)
                .filter(|game| game.id == 0 || game.supported_console());
            // A set saved before slotPlus kept achievement types is fetched again, once, so
            // the cart can tell when the game is beaten.
            let cached = saved.clone().filter(|game| game.typed || game.id == 0);
            // A refresh asks again even for a set on the card, for changes to the set and
            // for what has been earned elsewhere since.
            let had = saved.is_some();
            let cached = cached.filter(|_| !refresh);
            let (game, fresh) = match cached {
                Some(game) => (game, false),
                None => match patiently(&stopped, || network::prefetch(http, &auth, dir, &hash)) {
                    Tried::Stopped => return finish(status, dir, ScanState::Stopped),
                    Tried::Done(Ok(game)) => (game, true),
                    Tried::Done(Err(Failure::Network)) => {
                        return finish(status, dir, ScanState::Offline)
                    }
                    Tried::Done(Err(_)) => {
                        update(status, |r| r.failed += 1);
                        continue;
                    }
                },
            };
            let found = has_set(&game);
            library::checked(dir, path, network::now(), found);
            if !found {
                update(status, |r| r.none += 1);
                continue;
            }
            update(status, |r| match (fresh, had) {
                (true, true) if refresh => r.refreshed += 1,
                (true, false) => r.new += 1,
                // A set fetched again only for its types was on the card already.
                (true, true) | (false, _) => r.already += 1,
            });
            status.add_set(path);
            // The game's badges come with it, so a stop part way leaves whole games.
            badges.enqueue(&game);
            // A badge that doesn't get through stays first in the queue, so asking again
            // fetches the same one.
            loop {
                let next = patiently(&stopped, || match badges.fetch_next(http) {
                    Some(result) => result.map(|()| true),
                    None => Ok(false),
                });
                if stopped() {
                    return finish(status, dir, ScanState::Stopped);
                }
                match next {
                    Tried::Stopped => return finish(status, dir, ScanState::Stopped),
                    Tried::Done(Ok(true)) => update(status, |r| r.badges += 1),
                    Tried::Done(Ok(false)) => break,
                    Tried::Done(Err(Failure::Network)) => {
                        return finish(status, dir, ScanState::Offline)
                    }
                    // A badge that won't come shows the trophy instead; not worth stopping.
                    Tried::Done(Err(_)) => {}
                }
            }
            library::flush_due();
        }
    }
    finish(status, dir, ScanState::Done);
}

/// slotPlus 3.3: whether a ROM on the card is one sets are looked for: in a tracked
/// system's folder, of a kind its shelf takes.
pub(crate) fn tracked(root: &Path, path: &Path) -> bool {
    library::SYSTEMS
        .into_iter()
        .filter(|p| p.offered())
        .filter(|&p| library::tracking(p))
        .any(|platform| {
            path.parent() == Some(root.join("Games").join(platform.dir_name()).as_path())
                && slot_store::Platform::ALL
                    .into_iter()
                    .any(|p| p.shelf() == platform && p.accepts(path))
        })
}

/// slotPlus 3.3: fetch one newly arrived game's set and badges, quietly, from the network
/// worker on the shelf. Ok when the game is dealt with (its set saved, or it has none, or
/// it is gone or isn't a tracked ROM); a network failure is passed on, so the game stays
/// queued and is tried again. A game whose set is already on the card asks nothing.
pub(crate) fn fetch_arrival(
    root: &Path,
    dir: &Path,
    auth: &Auth,
    status: &Status,
    http: &mut impl Transport,
    path: &Path,
) -> Result<(), Failure> {
    if !path.is_file() || !tracked(root, path) {
        return Ok(());
    }
    let Ok(hash) = library::hash(dir, path) else {
        return Ok(());
    };
    let cached = storage::read::<(Game, BTreeSet<u32>)>(&dir.join(format!("{hash}.json")))
        .ok()
        .map(|(game, _)| game)
        .filter(|game| game.id == 0 || game.supported_console())
        .filter(|game| game.typed || game.id == 0);
    let game = match cached {
        Some(game) => game,
        None => match network::prefetch(http, auth, dir, &hash) {
            Ok(game) => game,
            Err(Failure::Network) => return Err(Failure::Network),
            // Turned down or not understood: no set to be had for it.
            Err(_) => return Ok(()),
        },
    };
    let found = has_set(&game);
    library::checked(dir, path, network::now(), found);
    if found {
        status.add_set(path);
        let mut badges = badges::Queue::empty(dir);
        badges.enqueue(&game);
        while let Some(fetched) = badges.fetch_next(http) {
            match fetched {
                Err(Failure::Network) => return Err(Failure::Network),
                // A badge that won't come shows the trophy instead.
                Ok(()) | Err(_) => {}
            }
        }
    }
    library::flush();
    status.publish_awards(library::awards(dir));
    Ok(())
}

/// slotPlus 3.3: the arrived games still to fetch, as the card keeps them.
pub(crate) const ARRIVALS_FILE: &str = "arrivals.txt";

pub(crate) fn read_arrivals(dir: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_to_string(dir.join(ARRIVALS_FILE))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(std::path::PathBuf::from)
        .collect()
}

pub(crate) fn write_arrivals(dir: &Path, list: &[std::path::PathBuf]) {
    let path = dir.join(ARRIVALS_FILE);
    if list.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    let text: String = list
        .iter()
        .map(|p| format!("{}\n", p.to_string_lossy()))
        .collect();
    let _ = slot_store::atomic_write(&path, text.as_bytes());
}
