//! slotPlus 3.4: RetroShelf's sync API (https://www.retroshelf.org/developers): device
//! sign-in (RFC 8628), linking the handheld, and sending play sessions.

use std::time::Duration;

use serde_json::{json, Value};

use super::queue::Session;
use crate::update::CONNECT_TIMEOUT;

const READ_TIMEOUT: Duration = Duration::from_secs(30);
const GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub device_code: String,
    pub user_code: String,
    /// The link with the code filled in, for the QR code.
    pub url: String,
    pub interval: u64,
    pub expires_in: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Poll {
    Waiting,
    SlowDown,
    Denied,
    Expired,
    Token(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Linked {
    pub sync_client_id: String,
    /// The handheld's name on RetroShelf, once the player has picked it there.
    pub device: Option<String>,
}

/// A session as sent: the queued one, with its file's MD5 when it could be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Outgoing {
    pub session: Session,
    pub hash: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    /// The link is no longer good: the token must go.
    Unauthorized,
    Client(u16),
    Server(u16),
    Offline,
}

pub trait Api: Send {
    fn device_code(&self, client_id: &str) -> Result<Pending, ApiError>;
    fn poll(&self, client_id: &str, device_code: &str) -> Result<Poll, ApiError>;
    fn complete_link(
        &self,
        token: &str,
        fingerprint: &str,
        hint: &str,
        existing: Option<&str>,
    ) -> Result<Linked, ApiError>;
    fn sync(
        &self,
        token: &str,
        sync_client_id: &str,
        sessions: &[Outgoing],
        more: bool,
        now: u64,
    ) -> Result<(), ApiError>;
    fn unlink(&self, token: &str, sync_client_id: &str) -> Result<(), ApiError>;
}

pub fn status_error(status: u16) -> ApiError {
    match status {
        401 => ApiError::Unauthorized,
        400..=499 => ApiError::Client(status),
        _ => ApiError::Server(status),
    }
}

fn parsed(body: &str) -> Result<Value, ApiError> {
    serde_json::from_str(body).map_err(|_| ApiError::Server(200))
}

pub fn parse_pending(body: &str) -> Result<Pending, ApiError> {
    let v = parsed(body)?;
    let text = |key: &str| v[key].as_str().map(str::to_string);
    let user_code = text("user_code").ok_or(ApiError::Server(200))?;
    let url = text("verification_uri_complete")
        .or_else(|| text("verification_uri"))
        .ok_or(ApiError::Server(200))?;
    Ok(Pending {
        device_code: text("device_code").ok_or(ApiError::Server(200))?,
        user_code,
        url,
        interval: v["interval"].as_u64().unwrap_or(5).max(1),
        expires_in: v["expires_in"].as_u64().unwrap_or(86_400),
    })
}

/// The token endpoint's answer. RFC 8628 gives its waits as an `error` with status 400;
/// any status is read, and `detail` too, in case RetroShelf words it so.
pub fn parse_poll(status: u16, body: &str) -> Result<Poll, ApiError> {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        let token = v["access_token"].as_str().ok_or(ApiError::Server(status))?;
        return Ok(Poll::Token(token.to_string()));
    }
    let error = v["error"].as_str().or_else(|| v["detail"].as_str());
    match error {
        Some("authorization_pending") => Ok(Poll::Waiting),
        Some("slow_down") => Ok(Poll::SlowDown),
        Some("access_denied") => Ok(Poll::Denied),
        Some("expired_token" | "invalid_grant") => Ok(Poll::Expired),
        _ => Err(status_error(status)),
    }
}

pub fn parse_linked(body: &str) -> Result<Linked, ApiError> {
    let v = parsed(body)?;
    Ok(Linked {
        sync_client_id: v["syncClientId"]
            .as_str()
            .ok_or(ApiError::Server(200))?
            .to_string(),
        device: v["device"]["name"].as_str().map(str::to_string),
    })
}

pub fn link_body(fingerprint: &str, hint: &str, existing: Option<&str>) -> String {
    let mut body = json!({"fingerprint": fingerprint, "deviceHint": hint});
    if let Some(id) = existing {
        body["existingClientId"] = json!(id);
    }
    body.to_string()
}

pub fn sync_body(sync_client_id: &str, sessions: &[Outgoing], more: bool, now: u64) -> String {
    let sessions: Vec<Value> = sessions
        .iter()
        .map(|out| {
            let s = &out.session;
            let mut one = json!({
                "romPath": s.rom_path,
                "romName": s.rom_name(),
                "duration": s.duration,
                "devicePlayedAt": s.played_at,
                "platformHint": s.hint,
            });
            if let Some(hash) = &out.hash {
                one["romHash"] = json!(hash);
            }
            one
        })
        .collect();
    json!({
        "syncClientId": sync_client_id,
        "deviceNow": now,
        "hasMore": more,
        "sessions": sessions,
    })
    .to_string()
}

pub fn client_version() -> String {
    format!("slotPlus/{}", crate::build_info::Build::current().version)
}

struct HttpApi {
    agent: ureq::Agent,
    origin: String,
}

pub fn http_api(origin: &str) -> Box<dyn Api> {
    let agent = ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_per_read(Some(READ_TIMEOUT))
        .http_status_as_error(false)
        .user_agent(client_version())
        .build()
        .into();
    Box::new(HttpApi {
        agent,
        origin: origin.to_string(),
    })
}

impl HttpApi {
    /// POST a JSON body; the status and the body that came back.
    fn post(&self, path: &str, token: Option<&str>, body: &str) -> Result<(u16, String), ApiError> {
        let mut request = self
            .agent
            .post(format!("{}{}", self.origin, path))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json");
        if let Some(token) = token {
            request = request
                .header("Authorization", format!("Bearer {token}"))
                .header("X-RetroShelf-Client-Version", client_version());
        }
        // slotPlus 3.4.1: what went wrong is logged (no address, no certificate, a timeout).
        let offline = |e: ureq::Error| {
            eprintln!("slot: retroshelf: {path}: {e}");
            ApiError::Offline
        };
        let mut reply = request.send(body).map_err(offline)?;
        let status = reply.status().as_u16();
        let text = reply.body_mut().read_to_string().map_err(offline)?;
        Ok((status, text))
    }

    fn post_ok(&self, path: &str, token: &str, body: &str) -> Result<String, ApiError> {
        match self.post(path, Some(token), body)? {
            (200..=299, text) => Ok(text),
            (400, text) => {
                eprintln!("slot: retroshelf: {path} refused: {}", short(&text));
                Err(ApiError::Client(400))
            }
            (status, _) => Err(status_error(status)),
        }
    }
}

/// Enough of an error reply for the log; RetroShelf names the fields at fault.
fn short(text: &str) -> String {
    text.chars().take(200).collect()
}

impl Api for HttpApi {
    fn device_code(&self, client_id: &str) -> Result<Pending, ApiError> {
        let body = json!({"client_id": client_id}).to_string();
        let (status, text) = self.post("/api/auth/device/code", None, &body)?;
        let pending = match status {
            200..=299 => parse_pending(&text),
            _ => Err(status_error(status)),
        };
        // slotPlus 3.4.1: a refusal, or a page that isn't RetroShelf's (a hotel or
        // school network's sign-in page), says what it was in the log.
        if pending.is_err() {
            eprintln!("slot: retroshelf: device code {status}: {}", short(&text));
        }
        pending
    }

    fn poll(&self, client_id: &str, device_code: &str) -> Result<Poll, ApiError> {
        let body = json!({
            "grant_type": GRANT,
            "device_code": device_code,
            "client_id": client_id,
        })
        .to_string();
        let (status, text) = self.post("/api/auth/device/token", None, &body)?;
        parse_poll(status, &text)
    }

    fn complete_link(
        &self,
        token: &str,
        fingerprint: &str,
        hint: &str,
        existing: Option<&str>,
    ) -> Result<Linked, ApiError> {
        let body = link_body(fingerprint, hint, existing);
        parse_linked(&self.post_ok("/api/syncClient/completeLink", token, &body)?)
    }

    fn sync(
        &self,
        token: &str,
        sync_client_id: &str,
        sessions: &[Outgoing],
        more: bool,
        now: u64,
    ) -> Result<(), ApiError> {
        let body = sync_body(sync_client_id, sessions, more, now);
        self.post_ok("/api/syncClient/syncSessions", token, &body)
            .map(|_| ())
    }

    fn unlink(&self, token: &str, sync_client_id: &str) -> Result<(), ApiError> {
        let body = json!({"syncClientId": sync_client_id}).to_string();
        self.post_ok("/api/syncClient/unlink", token, &body)
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_to_show_is_read() {
        let body = r#"{"device_code":"dc","user_code":"ABC123",
            "verification_uri":"https://retroshelf.org/link",
            "verification_uri_complete":"https://retroshelf.org/link?user_code=ABC123",
            "expires_in":86400,"interval":5}"#;
        let p = parse_pending(body).unwrap();
        assert_eq!(p.user_code, "ABC123");
        assert_eq!(p.url, "https://retroshelf.org/link?user_code=ABC123");
        assert_eq!((p.interval, p.expires_in), (5, 86400));
    }

    #[test]
    fn each_wait_is_read() {
        let err = |e: &str| format!(r#"{{"error":"{e}"}}"#);
        assert_eq!(
            parse_poll(400, &err("authorization_pending")),
            Ok(Poll::Waiting)
        );
        assert_eq!(parse_poll(400, &err("slow_down")), Ok(Poll::SlowDown));
        assert_eq!(parse_poll(400, &err("access_denied")), Ok(Poll::Denied));
        assert_eq!(parse_poll(400, &err("expired_token")), Ok(Poll::Expired));
        assert_eq!(parse_poll(400, &err("invalid_grant")), Ok(Poll::Expired));
        assert_eq!(
            parse_poll(200, r#"{"access_token":"tok","token_type":"Bearer"}"#),
            Ok(Poll::Token("tok".into()))
        );
        assert_eq!(parse_poll(500, ""), Err(ApiError::Server(500)));
    }

    #[test]
    fn a_session_is_sent_as_retroshelf_asks() {
        let out = Outgoing {
            session: Session {
                played_at: 1_765_000_000,
                duration: 1800,
                hint: "gba".into(),
                rom_path: "Games/GBA/The Minish Cap (USA).gba".into(),
            },
            hash: Some("d41d8cd98f00b204e9800998ecf8427e".into()),
        };
        let v: Value = serde_json::from_str(&sync_body("sc", &[out], true, 1_765_000_100)).unwrap();
        assert_eq!(v["syncClientId"], "sc");
        assert_eq!(v["hasMore"], true);
        assert_eq!(v["deviceNow"], 1_765_000_100u64);
        let s = &v["sessions"][0];
        assert_eq!(s["romPath"], "Games/GBA/The Minish Cap (USA).gba");
        assert_eq!(s["romName"], "The Minish Cap (USA)");
        assert_eq!(s["duration"], 1800);
        assert_eq!(s["devicePlayedAt"], 1_765_000_000u64);
        assert_eq!(s["platformHint"], "gba");
        assert_eq!(s["romHash"], "d41d8cd98f00b204e9800998ecf8427e");
    }

    #[test]
    fn linking_names_the_handheld_once_it_is_picked() {
        let l =
            parse_linked(r#"{"syncClientId":"sc","lastSyncCursor":null,"device":null}"#).unwrap();
        assert_eq!((l.sync_client_id.as_str(), l.device), ("sc", None));
        let picked = r#"{"syncClientId":"sc","device":{"slug":"rgsp","name":"RG SP",
            "manufacturer":"Anbernic","imageUrl":null}}"#;
        let l = parse_linked(picked).unwrap();
        assert_eq!(l.device.as_deref(), Some("RG SP"));
        let v: Value = serde_json::from_str(&link_body("fp", "rgsp", Some("old"))).unwrap();
        assert_eq!(v["existingClientId"], "old");
        assert_eq!(v["deviceHint"], "rgsp");
    }
}
