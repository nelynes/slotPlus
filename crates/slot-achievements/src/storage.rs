use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    pub enabled: bool,
    pub username: String,
    pub token: String,
    pub password: String,
    /// slotPlus: Encore. Achievements already unlocked go off again, banner and chime, but
    /// are never sent to RetroAchievements a second time.
    pub encore: bool,
}

impl Config {
    pub fn read(path: &Path) -> Result<Self, &'static str> {
        let text = std::fs::read_to_string(path).map_err(|_| "Cannot read achievement config")?;
        // TOML diagnostics include source lines, which may contain credentials.
        toml::from_str(&text).map_err(|_| "Invalid achievement config")
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Auth {
    pub username: String,
    pub token: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Achievement {
    #[serde(rename = "BadgeName", default)]
    pub badge: String,
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "Title")]
    pub title: String,
    #[serde(rename = "Description")]
    pub description: String,
    #[serde(rename = "Points")]
    pub points: u32,
    #[serde(rename = "Flags")]
    pub flags: u32,
    #[serde(rename = "MemAddr")]
    pub definition: String,
    /// slotPlus: RetroAchievements' type: "progression", "win_condition", "missable", or
    /// empty. Progression and win conditions decide when a game is beaten.
    #[serde(rename = "Type", default, deserialize_with = "nullable_string")]
    pub kind: String,
}

fn nullable_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Game {
    #[serde(
        rename = "RichPresencePatch",
        default,
        deserialize_with = "nullable_string"
    )]
    pub presence: String,
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "ConsoleID")]
    pub console: u32,
    #[serde(rename = "Title")]
    pub title: String,
    #[serde(rename = "Achievements")]
    pub achievements: Vec<Achievement>,
    /// slotPlus: saved by a slotPlus that keeps each achievement's type (3.2 on). A set
    /// saved before has no types, so Download Achievement Sets fetches it again.
    #[serde(rename = "SlotPlusTyped", default)]
    pub typed: bool,
}

/// slotPlus: RetroAchievements puts its own notices in a set as achievements ("Warning:
/// Unknown Emulator", "Unsupported Game Version"), and answers an unsupported dump with a
/// stand-in game. Both have IDs far above any real one; neither can be earned.
pub(crate) const NOTICE_IDS: u32 = 100_000_000;

impl Game {
    pub fn supported_console(&self) -> bool {
        // Game Boy, Game Boy Advance, Game Boy Color; slotPlus: Atari Lynx, WonderSwan,
        // and Ultra's PC Engine, NeoGeo Pocket, Game Gear and (3.4) DS (18); on the GKD the NES
        // and the Famicom Disk System, the SNES (3) and the N64 (2); the Genesis (1), 32X (10)
        // and Master System (11).
        // slotPlus (GKD): the N64 only while its achievements are on.
        match self.console {
            2 => crate::N64_ACHIEVEMENTS,
            c => matches!(c, 1 | 3..=8 | 10 | 11 | 13 | 14 | 15 | 18 | 53 | 81),
        }
    }

    /// slotPlus: RetroAchievements doesn't know this dump and sent a stand-in game.
    pub fn stand_in(&self) -> bool {
        self.id >= NOTICE_IDS || self.title.starts_with("Unsupported Game Version")
    }

    /// slotPlus: the achievements this ROM can really earn: official ones of a real game,
    /// without RetroAchievements' notices.
    pub fn earnable(&self) -> impl Iterator<Item = &Achievement> {
        let real = self.id != 0 && !self.stand_in();
        self.achievements
            .iter()
            .filter(move |a| real && a.flags == 3 && a.id < NOTICE_IDS)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Unlock {
    pub id: u32,
    pub hash: String,
    pub earned_at: u64,
    pub synced: bool,
}

/// Confirmed records are retained to suppress repeated unlocks after an offline restart.
/// One account owns a ledger. A token is never copied into an unlock or game cache.
pub(crate) struct Store {
    pub dir: PathBuf,
    pub unlocks: BTreeMap<u32, Unlock>,
}

impl Store {
    pub fn open(root: &Path, username: &str) -> Result<Self, String> {
        let account = format!("{:x}", md5::compute(username.to_lowercase()));
        let dir = root.join("Saves/RetroAchievements").join(account);
        std::fs::create_dir_all(&dir).map_err(|_| "Cannot create achievement cache")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        let path = dir.join("unlocks.json");
        // A broken ledger is an error, never an empty ledger that overwrites unsynced awards.
        let unlocks = if path.exists() {
            read(&path)?
        } else {
            BTreeMap::new()
        };
        Ok(Self { dir, unlocks })
    }

    pub fn record(&mut self, unlock: Unlock) -> Result<bool, String> {
        if self.unlocks.contains_key(&unlock.id) {
            return Ok(false);
        }
        let id = unlock.id;
        let hash = unlock.hash.clone();
        self.unlocks.insert(id, unlock);
        if let Err(e) = self.save() {
            self.unlocks.remove(&id);
            return Err(e);
        }
        // slotPlus: the game may be beaten or mastered now.
        crate::library::forget_award(&self.dir, &hash);
        Ok(true)
    }

    pub fn ack(&mut self, id: u32) -> Result<(), String> {
        let was_synced = self.unlocks.get(&id).is_some_and(|u| u.synced);
        if let Some(unlock) = self.unlocks.get_mut(&id) {
            unlock.synced = true;
        }
        if let Err(e) = self.save() {
            if let Some(unlock) = self.unlocks.get_mut(&id) {
                unlock.synced = was_synced;
            }
            return Err(e);
        }
        Ok(())
    }

    fn save(&self) -> Result<(), String> {
        write(&self.dir.join("unlocks.json"), &self.unlocks)
    }
}

pub(crate) fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file = std::fs::File::open(path).map_err(|_| "Cannot read achievement data")?;
    serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|_| "Invalid achievement data".into())
}

pub(crate) fn write(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|_| "Cannot encode achievement data")?;
    slot_store::atomic_write(path, &bytes).map_err(|_| "Cannot save achievement data")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // FAT cards may not support Unix permissions. No credentials are ever logged.
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}
