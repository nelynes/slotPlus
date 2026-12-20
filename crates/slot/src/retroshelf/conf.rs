//! slotPlus 3.4: RetroShelf's settings on the card. The token and the handheld's sync
//! client id are kept here and nowhere else (never in the logs).

use std::fs;
use std::io;
use std::path::Path;

pub const RETROSHELF_CONF: &str = "Config/retroshelf.conf";
pub const DEFAULT_SERVER: &str = "https://www.retroshelf.org";

/// The id RetroShelf gave slotPlus, built in by the release workflow. A `client_id=` line
/// in the file takes its place, for a test build before the release has one.
const BUILT_CLIENT_ID: Option<&str> = option_env!("SLOTPLUS_RETROSHELF_CLIENT_ID");

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShelfConf {
    /// RetroShelf's address; empty means `DEFAULT_SERVER`.
    pub server: String,
    /// The client id when it isn't built in.
    pub client_id: String,
    pub token: Option<String>,
    pub sync_client_id: Option<String>,
    /// Linked, but sending stopped by the player.
    pub paused: bool,
    /// The handheld's name on RetroShelf, once the player has picked it there.
    pub device: Option<String>,
}

impl ShelfConf {
    pub fn load(root: &Path) -> ShelfConf {
        match fs::read_to_string(root.join(RETROSHELF_CONF)) {
            Ok(text) => parse(&text),
            Err(_) => ShelfConf::default(),
        }
    }

    pub fn save(&self, root: &Path) -> io::Result<()> {
        let path = root.join(RETROSHELF_CONF);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        slot_store::atomic_write(&path, render(self).as_bytes())
    }

    pub fn origin(&self) -> String {
        let server = self.server.trim().trim_end_matches('/');
        match server.is_empty() {
            true => DEFAULT_SERVER.to_string(),
            false => server.to_string(),
        }
    }

    /// The client id to sign in with, if this build or card has one.
    pub fn client_id(&self) -> Option<String> {
        let own = self.client_id.trim();
        match own.is_empty() {
            false => Some(own.to_string()),
            true => BUILT_CLIENT_ID
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_string),
        }
    }

    pub fn linked(&self) -> bool {
        self.token.is_some() && self.sync_client_id.is_some()
    }

    /// Signed out: the token goes. The sync client id stays, so linking again keeps the
    /// same handheld on RetroShelf.
    pub fn unlink(&mut self) {
        self.token = None;
        self.paused = false;
        self.device = None;
    }
}

fn some(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

fn parse(text: &str) -> ShelfConf {
    let mut conf = ShelfConf::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "server" => conf.server = value.to_string(),
            "client_id" => conf.client_id = value.to_string(),
            "token" => conf.token = some(value),
            "sync_client_id" => conf.sync_client_id = some(value),
            "paused" => conf.paused = value == "true",
            "device" => conf.device = some(value),
            _ => {}
        }
    }
    conf
}

fn render(conf: &ShelfConf) -> String {
    let mut out = String::new();
    let mut line = |key: &str, value: &str| {
        if !value.is_empty() {
            out.push_str(&format!("{key}={value}\n"));
        }
    };
    line("server", conf.server.trim());
    line("client_id", conf.client_id.trim());
    line("token", conf.token.as_deref().unwrap_or(""));
    line(
        "sync_client_id",
        conf.sync_client_id.as_deref().unwrap_or(""),
    );
    line("paused", if conf.paused { "true" } else { "" });
    line("device", conf.device.as_deref().unwrap_or(""));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_what_it_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let conf = ShelfConf {
            server: "http://127.0.0.1:9000".into(),
            client_id: "abc".into(),
            token: Some("t".into()),
            sync_client_id: Some("s".into()),
            paused: true,
            device: Some("Anbernic RG SP".into()),
        };
        conf.save(dir.path()).unwrap();
        assert_eq!(ShelfConf::load(dir.path()), conf);
        assert!(conf.linked());
        assert_eq!(conf.origin(), "http://127.0.0.1:9000");
        assert_eq!(conf.client_id().as_deref(), Some("abc"));
    }

    #[test]
    fn unlinking_keeps_the_handhelds_id() {
        let mut conf = ShelfConf {
            token: Some("t".into()),
            sync_client_id: Some("s".into()),
            ..ShelfConf::default()
        };
        conf.unlink();
        assert!(!conf.linked());
        assert_eq!(conf.sync_client_id.as_deref(), Some("s"));
        assert_eq!(conf.origin(), DEFAULT_SERVER);
    }
}
