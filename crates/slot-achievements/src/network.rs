use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::storage::{self, Auth, Config, Game, Store, Unlock};
use crate::{Notice, Status, SyncStatus};

const API: &str = "https://retroachievements.org/dorequest.php";

pub(crate) struct Load {
    pub generation: u64,
    pub path: PathBuf,
}

pub(crate) struct Prepared {
    pub generation: u64,
    pub hash: String,
    pub game: Game,
    pub unlocked: BTreeSet<u32>,
    pub cached: bool,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Failure {
    /// Nothing that answers, or nothing it could say for now: worth trying again.
    Network,
    Rejected,
    /// The login token or password isn't taken (any more).
    Authentication,
    Invalid,
}

pub(crate) trait Transport {
    fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure>;
    fn badge(&mut self, _name: &str) -> Result<Vec<u8>, Failure> {
        Err(Failure::Invalid)
    }
}

pub(crate) struct Http(ureq::Agent, String);

impl Http {
    pub(crate) fn new() -> Self {
        Self::at(API)
    }

    fn at(api: &str) -> Self {
        Self(
            ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(5)))
                .max_redirects(0)
                .user_agent(concat!(
                    "slot/",
                    env!("CARGO_PKG_VERSION"),
                    " rcheevos/12.2.1"
                ))
                .build()
                .into(),
            api.into(),
        )
    }
}

impl Transport for Http {
    fn badge(&mut self, name: &str) -> Result<Vec<u8>, Failure> {
        crate::badges::path(std::path::Path::new(""), name).ok_or(Failure::Invalid)?;
        self.0
            .get(format!(
                "https://media.retroachievements.org/Badge/{name}.png"
            ))
            .call()
            .map_err(|_| Failure::Network)?
            .body_mut()
            .with_config()
            .limit(crate::badges::MAX_BYTES)
            .read_to_vec()
            .map_err(|_| Failure::Invalid)
    }
    fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure> {
        let form: Vec<_> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let mut response = self
            .0
            .post(&self.1)
            .config()
            .http_status_as_error(false)
            .build()
            .send_form(form)
            .map_err(|_| Failure::Network)?;
        // RetroAchievements turns a request down with an HTTP status as well as
        // in its JSON. A login it won't take (401) used to pass for no network, so a token
        // made void by a new password was sent again and again.
        let status = response.status();
        if status == 401 {
            return Err(Failure::Authentication);
        }
        if status == 429 || status.is_server_error() {
            return Err(Failure::Network);
        }
        response
            .body_mut()
            .with_config()
            .limit(8 * 1024 * 1024)
            .read_json()
            .map_err(|_| match status.is_success() {
                true => Failure::Invalid,
                // Not RetroAchievements' own words: something in between.
                false => Failure::Network,
            })
    }
}

fn success(value: Value) -> Result<Value, Failure> {
    if value.get("Success") == Some(&Value::Bool(true)) {
        Ok(value)
    } else {
        Err(Failure::Rejected)
    }
}

fn call(
    http: &mut impl Transport,
    auth: &Auth,
    request: &str,
    extra: &[(&str, String)],
) -> Result<Value, Failure> {
    let mut fields = vec![
        ("r", request.into()),
        ("u", auth.username.clone()),
        ("t", auth.token.clone()),
    ];
    fields.extend_from_slice(extra);
    success(http.call(&fields)?)
}

/// Rcheevos, as `startsession` names the client's achievement runtime.
const RCHEEVOS: &str = "12.2.1";

/// Tell RetroAchievements a game was played, from the shelf afterwards. Casual
/// (`h=0`), as slot always is.
pub(crate) fn report_played(
    http: &mut impl Transport,
    auth: &Auth,
    played: &crate::played::Played,
) -> Result<(), Failure> {
    call(
        http,
        auth,
        "startsession",
        &[
            ("g", played.game.to_string()),
            ("h", "0".into()),
            ("m", played.hash.clone()),
            ("l", RCHEEVOS.into()),
        ],
    )
    .map(|_| ())
}

pub(crate) fn login(
    http: &mut impl Transport,
    config: &Config,
    remembered: Option<&Auth>,
) -> Result<Auth, Failure> {
    let mut fields = vec![("r", "login2".into()), ("u", config.username.clone())];
    let by_password = config.token.is_empty() && remembered.is_none();
    if !config.token.is_empty() {
        fields.push(("t", config.token.clone()));
    } else if let Some(auth) = remembered {
        fields.push(("t", auth.token.clone()));
    } else {
        fields.push(("p", config.password.clone()));
    }
    let response = match http.call(&fields).and_then(success) {
        Err(Failure::Rejected | Failure::Authentication)
            if !by_password && config.token.is_empty() && !config.password.is_empty() =>
        {
            // A remembered token can expire, or go with the old password. An explicitly supplied password can renew it.
            success(http.call(&[
                ("r", "login2".into()),
                ("u", config.username.clone()),
                ("p", config.password.clone()),
            ])?)?
        }
        result => result?,
    };
    let username = response["User"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Failure::Invalid)?;
    let token = response["Token"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Failure::Invalid)?;
    Ok(Auth {
        username: username.into(),
        token: token.into(),
    })
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Matches rc_api_init_award_achievement_request, including the original unlock age.
pub(crate) fn award(
    http: &mut impl Transport,
    auth: &Auth,
    unlock: &Unlock,
    now: u64,
) -> Result<(), Failure> {
    let age = now
        .saturating_sub(unlock.earned_at)
        .min(u64::from(u32::MAX));
    let mut signature = format!("{}{}0", unlock.id, auth.username);
    if age > 0 {
        signature.push_str(&format!("{}{age}", unlock.id));
    }
    let mut extra = vec![
        ("a", unlock.id.to_string()),
        ("h", "0".into()),
        ("m", unlock.hash.clone()),
        ("v", format!("{:x}", md5::compute(signature))),
    ];
    if age > 0 {
        extra.push(("o", age.to_string()));
    }
    let mut fields = vec![
        ("r", "awardachievement".into()),
        ("u", auth.username.clone()),
        ("t", auth.token.clone()),
    ];
    fields.extend(extra);
    let response = http.call(&fields)?;
    // A retry after a lost response may say the server already has this unlock.
    if response["Success"] == true
        || response["Error"]
            .as_str()
            .is_some_and(|s| s.starts_with("User already has"))
    {
        Ok(())
    } else {
        Err(Failure::Rejected)
    }
}

pub(crate) fn prefetch(
    http: &mut impl Transport,
    auth: &Auth,
    dir: &std::path::Path,
    hash: &str,
) -> Result<Game, Failure> {
    let resolved = call(http, auth, "gameid", &[("m", hash.into())])?;
    let id = resolved["GameID"].as_u64().ok_or(Failure::Invalid)?;
    let (game, ids) = if id == 0 {
        (
            Game {
                presence: String::new(),
                id: 0,
                console: 5,
                title: "No achievements for this ROM".into(),
                achievements: vec![],
                typed: true,
            },
            BTreeSet::new(),
        )
    } else {
        let patch = call(http, auth, "patch", &[("g", id.to_string())])?;
        let mut game: Game =
            serde_json::from_value(patch["PatchData"].clone()).map_err(|_| Failure::Invalid)?;
        game.typed = true;
        if !game.supported_console() || u64::from(game.id) != id {
            return Err(Failure::Invalid);
        }
        let unlocks = call(
            http,
            auth,
            "unlocks",
            &[("g", id.to_string()), ("h", "0".into())],
        )?;
        let ids: BTreeSet<u32> =
            serde_json::from_value(unlocks["UserUnlocks"].clone()).map_err(|_| Failure::Invalid)?;
        (game, ids)
    };
    storage::write(&dir.join(format!("{hash}.json")), &(&game, ids))
        .map_err(|_| Failure::Invalid)?;
    Ok(game)
}

/// Tries, 5 s apart, for a playing game's badge before Wi-Fi is let go.
const BADGE_TRIES: u32 = 12;

/// The network worker. Earned unlocks queue on the card first and are sent from there, so a
/// lost connection only delays them. Where the network stays up in a game (Android,
/// `Service::send_while_playing`) they go out as they are earned; otherwise nothing is sent
/// until slot is back on the shelf. A game earns from its downloaded set either way, and sets
/// only come on the shelf, from Download Achievement Sets (`crate::scan`).
pub(crate) fn run(
    root: PathBuf,
    config: Config,
    store: Arc<Mutex<Store>>,
    playing: mpsc::Receiver<bool>,
    notices: mpsc::Sender<Notice>,
    status: Arc<Status>,
    mut http: impl Transport,
) {
    let dir = store.lock().unwrap().dir.clone();
    let mut auth: Option<Auth> = storage::read(&dir.join("auth.json")).ok();
    let mut verified = false;
    let mut in_game = false;
    let mut next_attempt = Instant::now();
    let mut delay = 30;
    let mut warned = false;
    let mut last_award = 0;
    // The game in play's missing badges, and when to try the next.
    let mut badges: Option<crate::badges::Queue> = None;
    let mut next_badge = Instant::now();
    let mut badge_misses = 0;
    // The shelf's trophies: read from the library index once, then kept by scans.
    status.publish_sets(crate::library::with_sets(&dir));
    status.publish_awards(crate::library::awards(&dir));
    // Arrived games still waiting for their sets from last time.
    {
        let kept = crate::scan::read_arrivals(&dir);
        let mut list = status.arrivals.lock().unwrap_or_else(|e| e.into_inner());
        for rom in kept {
            if !list.contains(&rom) {
                list.push(rom);
            }
        }
    }
    loop {
        match playing.recv_timeout(Duration::from_millis(200)) {
            Ok(mut now_playing) => {
                while let Ok(newer) = playing.try_recv() {
                    now_playing = newer;
                }
                // Back on the shelf: a game just played may be beaten or
                // mastered now (only its award is worked out again).
                if in_game && !now_playing {
                    status.publish_awards(crate::library::awards(&dir));
                }
                in_game = now_playing;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        let unsynced = || store.lock().unwrap().unlocks.values().any(|u| !u.synced);
        status
            .pending
            .store(unsynced(), std::sync::atomic::Ordering::Release);
        // The arrived games' list, kept on the card as it changes.
        if status
            .arrivals_changed
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            let list = status
                .arrivals
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            crate::scan::write_arrivals(&dir, &list);
        }
        // While a game plays, its missing badges, one a pass. A badge that
        // won't come is left (the trophy shows instead); no network waits a while.
        let wanted = status
            .badges_missing
            .load(std::sync::atomic::Ordering::Acquire);
        if !wanted {
            badges = None;
            badge_misses = 0;
        } else if Instant::now() >= next_badge {
            if badges.is_none() {
                let game = status.badges_for.lock().unwrap().clone();
                badges = game.map(|game| {
                    let mut queue = crate::badges::Queue::empty(&dir);
                    queue.enqueue(&game);
                    queue
                });
            }
            match badges
                .as_mut()
                .and_then(|queue| queue.fetch_next(&mut http))
            {
                None => {
                    eprintln!("slot: achievements: the game's badges are all on the card");
                    status
                        .badges_missing
                        .store(false, std::sync::atomic::Ordering::Release);
                    badges = None;
                }
                // No network for a minute: let Wi-Fi go for this play; they come next time.
                Some(Err(Failure::Network)) if badge_misses >= BADGE_TRIES => {
                    eprintln!("slot: achievements: no network for the game's badges this time");
                    status
                        .badges_missing
                        .store(false, std::sync::atomic::Ordering::Release);
                    badges = None;
                }
                Some(Err(Failure::Network)) => {
                    badge_misses += 1;
                    next_badge = Instant::now() + Duration::from_secs(5);
                }
                Some(_) => badge_misses = 0,
            }
            continue;
        }
        let sending = status
            .send_while_playing
            .load(std::sync::atomic::Ordering::Acquire);
        if in_game && !sending {
            continue;
        }
        // A scan asked for just before a game started waits for the shelf.
        if !in_game
            && status
                .scan_request
                .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            crate::scan::run(
                &root,
                &dir,
                &config,
                &mut auth,
                &mut verified,
                &status,
                &mut http,
            );
            // Signed in or not, the scan has just tried: unlocks go next, straight away.
            next_attempt = Instant::now();
            continue;
        }
        if status
            .reconnect
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            next_attempt = Instant::now();
        }
        if Instant::now() < next_attempt {
            continue;
        }
        crate::library::flush_due();
        let played = crate::played::queued(&dir);
        if !verified || unsynced() || !played.is_empty() {
            status.set(SyncStatus::Syncing);
        }
        let result = (|| -> Result<(), Failure> {
            if !verified {
                let logged_in = login(&mut http, &config, auth.as_ref()).map_err(|e| {
                    if e == Failure::Rejected {
                        Failure::Authentication
                    } else {
                        e
                    }
                })?;
                storage::write(&dir.join("auth.json"), &logged_in).map_err(|_| Failure::Invalid)?;
                auth = Some(logged_in);
                verified = true;
            }
            let auth = auth.as_ref().ok_or(Failure::Invalid)?;
            // Games played since the last sync, one per pass, so they show as played.
            if let Some(game) = played.first() {
                match report_played(&mut http, auth, game) {
                    Ok(()) => eprintln!("slot: achievements: reported playing game {}", game.game),
                    // Turned down for good (a game RetroAchievements no longer has): drop it.
                    Err(Failure::Rejected) => {
                        eprintln!("slot: achievements: game {} not taken", game.game)
                    }
                    Err(e) => return Err(e),
                }
                crate::played::done(&dir, game);
                return Ok(());
            }
            // Rotate through pending awards so one rejected/deleted achievement does not
            // prevent other games from syncing.
            let pending = {
                let store = store.lock().unwrap();
                store
                    .unlocks
                    .range((
                        std::ops::Bound::Excluded(last_award),
                        std::ops::Bound::Unbounded,
                    ))
                    .map(|(_, u)| u)
                    .find(|u| !u.synced)
                    .or_else(|| store.unlocks.values().find(|u| !u.synced))
                    .cloned()
            };
            if let Some(unlock) = pending {
                last_award = unlock.id;
                award(&mut http, auth, &unlock, now())?;
                eprintln!("slot: achievements: sent achievement {}", unlock.id);
                let mut store = store.lock().unwrap();
                store.ack(unlock.id).map_err(|_| Failure::Invalid)?;
                if store.unlocks.values().all(|u| u.synced) {
                    let _ = notices.send(Notice::status(0, "Achievements synced"));
                }
                return Ok(());
            }
            // Then one newly arrived game's set per pass, quietly; a game
            // started meanwhile has it wait. A network failure leaves it first in line.
            let next = status
                .arrivals
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .first()
                .cloned();
            if let Some(rom) = next {
                if status.in_game.load(std::sync::atomic::Ordering::Acquire) {
                    return Ok(());
                }
                crate::scan::fetch_arrival(&root, &dir, auth, &status, &mut http, &rom)?;
                eprintln!("slot: achievements: fetched the set for {}", rom.display());
                status
                    .arrivals
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .retain(|r| r != &rom);
                status
                    .arrivals_changed
                    .store(true, std::sync::atomic::Ordering::Release);
            }
            Ok(())
        })();
        status
            .pending
            .store(unsynced(), std::sync::atomic::Ordering::Release);
        match result {
            Ok(()) => {
                status.set(if unsynced() {
                    SyncStatus::Syncing
                } else {
                    SyncStatus::Ready
                });
                delay = 30;
                warned = false;
                next_attempt = Instant::now() + Duration::from_secs(1);
            }
            Err(error) => {
                // A token that ran out since signing in: the next try signs in again, with
                // the password if need be, and says so if that isn't taken either.
                let expired = error == Failure::Authentication && verified && !warned;
                status.set(if error == Failure::Network {
                    SyncStatus::Offline
                } else if expired {
                    SyncStatus::Syncing
                } else {
                    SyncStatus::Attention
                });
                // Reauthenticate after errors. No rejected or malformed response consumes an award.
                verified = false;
                let quiet_offline = error == Failure::Network && auth.is_some();
                if !(warned || quiet_offline || expired && delay == 30) {
                    let title = match error {
                        Failure::Network => "Achievements need internet once",
                        Failure::Rejected => "Achievement sync needs attention",
                        Failure::Authentication => "Achievements: check account config",
                        Failure::Invalid => "Achievements: data or storage error",
                    };
                    let _ = notices.send(Notice::status(0, title));
                    warned = true;
                }
                next_attempt = Instant::now() + Duration::from_secs(delay);
                delay = (delay * 2).min(300);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Fake {
        reply: Value,
        fields: Vec<(String, String)>,
    }
    impl Transport for Fake {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure> {
            self.fields = fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect();
            Ok(self.reply.clone())
        }
    }
    #[test]
    fn delayed_awards_use_original_time_and_softcore_signature() {
        let mut http = Fake {
            reply: json!({"Success":true}),
            fields: vec![],
        };
        let auth = Auth {
            username: "Player".into(),
            token: "secret".into(),
        };
        let unlock = Unlock {
            id: 123,
            hash: "abcdef".into(),
            earned_at: 1000,
            synced: false,
        };
        award(&mut http, &auth, &unlock, 1060).unwrap();
        let fields: std::collections::BTreeMap<_, _> = http.fields.into_iter().collect();
        assert_eq!(fields["o"], "60");
        assert_eq!(fields["h"], "0");
        assert_eq!(
            fields["v"],
            format!("{:x}", md5::compute("123Player012360"))
        );
    }
    #[test]
    fn an_http_success_is_not_an_award_acknowledgment() {
        let auth = Auth {
            username: "Player".into(),
            token: "secret".into(),
        };
        let unlock = Unlock {
            id: 1,
            hash: "a".into(),
            earned_at: 100,
            synced: false,
        };
        for reply in [json!({"Success":false,"Error":"Expired token"}), json!({})] {
            let mut http = Fake {
                reply,
                fields: vec![],
            };
            assert_eq!(award(&mut http, &auth, &unlock, 50), Err(Failure::Rejected));
            assert!(!http.fields.iter().any(|(k, _)| k == "o"));
        }
    }

    /// A server on this machine that answers each request in turn with a status and a body,
    /// and passes on the form it was sent.
    fn server(answers: Vec<(u16, &'static str)>) -> (Http, mpsc::Receiver<String>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let http = Http::at(&format!("http://{}/", listener.local_addr().unwrap()));
        let (forms, sent) = mpsc::channel();
        std::thread::spawn(move || {
            for (status, body) in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let line = line.trim().to_lowercase();
                    if let Some(n) = line.strip_prefix("content-length:") {
                        length = n.trim().parse().unwrap();
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                let mut form = vec![0; length];
                reader.read_exact(&mut form).unwrap();
                let _ = forms.send(String::from_utf8(form).unwrap());
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n\
                     WWW-Authenticate: Bearer\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        (http, sent)
    }

    const NOT_TAKEN: &str = r#"{"Success":false,"Status":401,"Code":"invalid_credentials"}"#;
    const TAKEN: &str = r#"{"Success":true,"User":"Player","Token":"new-token"}"#;

    fn account(password: &str) -> (Config, Auth) {
        let config = Config {
            enabled: true,
            username: "Player".into(),
            password: password.into(),
            ..Config::default()
        };
        let old = Auth {
            username: "Player".into(),
            token: "old-token".into(),
        };
        (config, old)
    }

    /// A user's report, 2026-12: after a new password on the website, sign-in never got past
    /// the old token.
    #[test]
    fn a_new_password_signs_in_when_the_old_token_is_void() {
        let (mut http, sent) = server(vec![(401, NOT_TAKEN), (200, TAKEN)]);
        let (config, old) = account("new-pass");
        let auth = login(&mut http, &config, Some(&old)).ok().unwrap();
        assert_eq!(auth.token, "new-token");
        assert!(sent.recv().unwrap().contains("t=old-token"));
        assert!(sent.recv().unwrap().contains("p=new-pass"));
    }

    #[test]
    fn a_wrong_password_is_not_taken_for_no_network() {
        let (mut http, sent) = server(vec![(401, NOT_TAKEN), (401, NOT_TAKEN)]);
        let (config, old) = account("old-pass");
        let failed = login(&mut http, &config, Some(&old)).err();
        assert_eq!(failed, Some(Failure::Authentication));
        assert_eq!(sent.iter().count(), 2);
        // With no token to try first, the password goes once.
        let (mut http, sent) = server(vec![(401, NOT_TAKEN)]);
        let failed = login(&mut http, &config, None).err();
        assert_eq!(failed, Some(Failure::Authentication));
        assert_eq!(sent.iter().count(), 1);
    }

    #[test]
    fn a_server_in_trouble_is_tried_again_and_a_refusal_is_read() {
        let refused = r#"{"Success":false,"Status":404,"Error":"Unknown game."}"#;
        for (status, body, want) in [
            (500, "{}", Failure::Network),
            (503, "<html>", Failure::Network),
            (429, "{}", Failure::Network),
            (403, "<html>", Failure::Network),
            (404, refused, Failure::Rejected),
            (200, "<html>", Failure::Invalid),
        ] {
            let (mut http, _sent) = server(vec![(status, body)]);
            let got = http.call(&[("r", "patch".into())]).and_then(success);
            assert_eq!(got.err(), Some(want), "{status} {body}");
        }
    }
}
