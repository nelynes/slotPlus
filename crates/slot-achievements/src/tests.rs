use super::*;
use serde_json::{json, Value};
use slot_retro::{AvInfo, ButtonMask, CoreError};
use std::path::Path;
use storage::{Achievement, Auth, Game};

fn achievement(definition: &str) -> Achievement {
    Achievement {
        badge: "12345".into(),
        id: 7,
        title: "Test unlocked".into(),
        description: "A real runtime trigger".into(),
        points: 5,
        flags: 3,
        definition: definition.into(),
        kind: String::new(),
    }
}

fn game() -> Game {
    Game {
        presence: String::new(),
        id: 1,
        console: 5,
        title: "Test game".into(),
        achievements: vec![achievement("0xH000000=1")],
        typed: true,
    }
}

fn configured() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("Config")).unwrap();
    std::fs::create_dir_all(root.path().join("Games/GBA")).unwrap();
    std::fs::write(
        root.path().join("Config/retroachievements.toml"),
        "enabled = true\nusername = 'Player'\ntoken = 'fixture-token'\n",
    )
    .unwrap();
    root
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(Instant::now() < deadline, "worker did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn toml_config_accepts_comments_and_literal_credentials_without_leaking_errors() {
    let root = configured();
    let path = root.path().join("Config/retroachievements.toml");
    std::fs::write(
        &path,
        "# Account\nenabled = true\nusername = 'Player'\npassword = 'secret\\with#characters'\n",
    )
    .unwrap();
    let config = Config::read(&path).unwrap();
    assert!(config.enabled);
    assert_eq!(config.password, "secret\\with#characters");
    assert!(config.token.is_empty());
    std::fs::write(&path, "password = 'secret'\nenabeld = true\n").unwrap();
    assert!(matches!(
        Config::read(&path),
        Err("Invalid achievement config")
    ));
    let service = Service::start_with(root.path().into(), Offline);
    wait_for(|| service.sync_status() == SyncStatus::Attention);
    assert!(!service.enabled.load(Ordering::Acquire));
}

struct Offline;
impl network::Transport for Offline {
    fn call(&mut self, _: &[(&str, String)]) -> Result<Value, network::Failure> {
        Err(network::Failure::Network)
    }
}

struct Server {
    calls: mpsc::Sender<String>,
}

#[test]
fn wifi_reconnect_wakes_offline_sync_without_restarting_or_opening_a_game() {
    struct Reconnect {
        online: Arc<AtomicBool>,
        server: Server,
    }
    impl network::Transport for Reconnect {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            if self.online.load(Ordering::Acquire) {
                self.server.call(fields)
            } else {
                Err(network::Failure::Network)
            }
        }
    }
    let root = configured();
    let mut store = Store::open(root.path(), "Player").unwrap();
    store
        .record(Unlock {
            id: 7,
            hash: "abcdef".into(),
            earned_at: network::now(),
            synced: false,
        })
        .unwrap();
    let online = Arc::new(AtomicBool::new(false));
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(
        root.path().into(),
        Reconnect {
            online: online.clone(),
            server: Server { calls },
        },
    );
    wait_for(|| service.sync_status() == SyncStatus::Offline);
    online.store(true, Ordering::Release);
    service.network_available();
    // wait_for's five-second deadline is much shorter than the thirty-second backoff.
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    assert!(Store::open(root.path(), "Player").unwrap().unlocks[&7].synced);
}
impl network::Transport for Server {
    fn badge(&mut self, name: &str) -> Result<Vec<u8>, network::Failure> {
        let _ = self.calls.send(format!("badge:{name}"));
        Ok(badge_png())
    }
    fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
        let request = fields.iter().find(|(k, _)| *k == "r").unwrap().1.as_str();
        let _ = self.calls.send(request.into());
        Ok(match request {
            "login2" => json!({"Success":true,"User":"Player","Token":"fixture-token"}),
            "gameid" => json!({"Success":true,"GameID":1}),
            "patch" => json!({"Success":true,"PatchData":game()}),
            "unlocks" => json!({"Success":true,"UserUnlocks":[]}),
            "startsession" => json!({"Success":true,"Unlocks":[],"HardcoreUnlocks":[]}),
            "ping" => {
                assert!(fields
                    .iter()
                    .any(|(k, v)| *k == "m" && v == "Playing Test game"));
                assert!(fields.iter().any(|(k, v)| *k == "x" && v.len() == 32));
                json!({"Success":true})
            }
            "awardachievement" => json!({"Success":true}),
            _ => panic!("unexpected API {request}"),
        })
    }
}

fn badge_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 2, 2);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[40, 120, 200, 255].repeat(4))
            .unwrap();
    }
    bytes
}

#[test]
fn badge_cache_survives_restart_and_repairs_corrupt_images() {
    let root = configured();
    let store = Store::open(root.path(), "Player").unwrap();
    let path = badges::path(&store.dir, "12345").unwrap();
    let (calls, requests) = mpsc::channel();
    let mut http = Server { calls };
    let mut queue = badges::Queue::empty(&store.dir);
    queue.enqueue(&game());
    queue.enqueue(&game());
    assert_eq!(queue.fetch_next(&mut http), Some(Ok(())));
    assert_eq!(queue.fetch_next(&mut http), None);
    assert_eq!(requests.try_iter().count(), 1);
    let mut restarted = badges::Queue::empty(&store.dir);
    restarted.enqueue(&game());
    assert!(!restarted.pending());
    // Notifications carry a local path even offline, with no network dependency.
    assert_eq!(load_badge(&path).unwrap().width, 2);
    std::fs::write(&path, b"corrupted PNG").unwrap();
    restarted.enqueue(&game());
    assert_eq!(restarted.fetch_next(&mut http), Some(Ok(())));
    assert!(load_badge(&path).is_some());
    assert!(badges::path(&store.dir, "../../auth").is_none());
    assert!(badges::path(&store.dir, "https://example.org/badge").is_none());
}

#[test]
fn a_badge_failure_does_not_hold_up_awards_or_cached_game_data() {
    struct NoBadges(Server);
    impl network::Transport for NoBadges {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            self.0.call(fields)
        }
    }
    let root = configured();
    std::fs::write(root.path().join("Games/GBA/Test.gba"), b"fixture").unwrap();
    let mut store = Store::open(root.path(), "Player").unwrap();
    store
        .record(Unlock {
            id: 7,
            hash: "abcdef".into(),
            earned_at: network::now(),
            synced: false,
        })
        .unwrap();
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(root.path().into(), NoBadges(Server { calls }));
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert_eq!((report.new, report.badges), (1, 0));
    wait_for(|| Store::open(root.path(), "Player").unwrap().unlocks[&7].synced);
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = format!("{:x}", md5::compute(b"fixture"));
    assert!(store.dir.join(format!("{hash}.json")).exists());
    assert!(load_badge(&badges::path(&store.dir, "12345").unwrap()).is_none());
}

#[derive(Default)]
struct TestCore {
    value: u8,
    console: u32,
}
impl RetroCore for TestCore {
    fn load(&mut self, _: &Path) -> Result<(), CoreError> {
        Ok(())
    }
    fn run_frame(&mut self, input: ButtonMask) {
        self.value = u8::from(input.0 != 0);
    }
    fn video_xrgb8888(&self) -> &[u8] {
        &[]
    }
    fn take_audio(&mut self) -> Vec<i16> {
        vec![]
    }
    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        Ok(vec![self.value])
    }
    fn unserialize(&mut self, _: &[u8]) -> Result<(), CoreError> {
        Ok(())
    }
    fn save_ram(&self) -> Option<Vec<u8>> {
        None
    }
    fn load_save_ram(&mut self, _: &[u8]) -> Result<(), CoreError> {
        Ok(())
    }
    fn av_info(&self) -> AvInfo {
        AvInfo {
            fps: 60.0,
            sample_rate: 48000.0,
        }
    }
    fn achievement_memory(&self, _console: u32, ram: &mut [u8]) -> AchievementMemory {
        if matches!(self.console, 4 | 6) {
            ram[0xc000] = self.value;
            AchievementMemory::new([0xc000..0xe000, 0xff80..0xffff])
        } else {
            ram[0] = self.value;
            AchievementMemory::new([0..0x8000, 0x8000..0x48000])
        }
    }
}

#[test]
fn runtime_evaluates_real_definitions_and_never_awards_missing_memory() {
    let mut runtime = runtime::Runtime::new().unwrap();
    assert!(runtime.activate(7, "0xH000000=1"));
    assert!(runtime.activate(8, "0xH048000=1"));
    assert!(!runtime.activate(9, "not a definition"));
    let mut ram = vec![0; RAM_SIZE];
    assert!(runtime
        .frame(&ram, &AchievementMemory::new([0..0x8000, 0x8000..0x48000]))
        .is_empty());
    ram[0] = 1;
    ram[0x48000] = 1;
    assert_eq!(
        runtime.frame(&ram, &AchievementMemory::new([0..0x8000, 0x8000..0x48000])),
        &[7]
    );
    assert!(runtime
        .frame(&ram, &AchievementMemory::new([0..0x8000, 0x8000..0x48000]))
        .is_empty());
}

#[test]
fn offline_unlock_is_durable_then_syncs_without_reopening_the_game() {
    for (console, shelf, ext) in [(5, "GBA", "gba"), (4, "GB", "gb"), (6, "GBC", "gbc")] {
        offline_unlock_for(console, shelf, ext);
    }
}

fn offline_unlock_for(console: u32, shelf: &str, ext: &str) {
    let root = configured();
    let dir = root.path().join("Games").join(shelf);
    std::fs::create_dir_all(&dir).unwrap();
    let rom = dir.join(format!("Test.{ext}"));
    std::fs::write(&rom, b"fixture ROM").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    storage::write(
        &store.dir.join("auth.json"),
        &Auth {
            username: "Player".into(),
            token: "fixture-token".into(),
        },
    )
    .unwrap();
    let mut data = game();
    data.console = console;
    if console != 5 {
        data.achievements[0].definition = "0xH00c000=1".into();
    }
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(data, std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    let service = Service::start_with(root.path().into(), Offline);
    let mut core = service.wrap(Box::new(TestCore {
        console,
        ..Default::default()
    }));
    core.load(&rom).unwrap();
    wait_for(|| {
        service
            .take_notice()
            .is_some_and(|n| n.title.starts_with("Achievements ready"))
    });
    core.run_frame(ButtonMask(0));
    core.run_frame(ButtonMask(1));
    // Eject immediately: queued final frames must be evaluated before Unload retires them.
    drop(core);
    wait_for(|| {
        service
            .take_notice()
            .is_some_and(|n| n.kind == NoticeKind::Earned)
    });
    let saved = Store::open(root.path(), "Player").unwrap();
    assert!(!saved.unlocks[&7].synced);
    assert_eq!(saved.unlocks[&7].hash, hash);
    wait_for(|| service.sync_status() == SyncStatus::Offline);
    drop(service);

    let restarted = Service::start_with(root.path().into(), Offline);
    let mut core = restarted.wrap(Box::new(TestCore {
        console,
        ..Default::default()
    }));
    core.load(&rom).unwrap();
    wait_for(|| {
        restarted
            .take_notice()
            .is_some_and(|n| n.title.starts_with("Achievements ready"))
    });
    core.run_frame(ButtonMask(0));
    core.run_frame(ButtonMask(1));
    drop(core);
    // A reconnect uses the same persistent account ledger without needing a running core.
    drop(restarted);
    let (calls, requests) = mpsc::channel();
    let online = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| {
        online
            .take_notice()
            .is_some_and(|n| n.title == "Achievements synced")
    });
    assert!(Store::open(root.path(), "Player").unwrap().unlocks[&7].synced);
    assert_eq!(
        requests
            .try_iter()
            .filter(|r| r == "awardachievement")
            .count(),
        1
    );
    assert!(Store::open(root.path(), "OtherPlayer")
        .unwrap()
        .unlocks
        .is_empty());
}

#[test]
fn a_scan_rides_out_requests_that_do_not_get_through() {
    // The first tries of the set and of the badge don't get through (a slow answer, a
    // Wi-Fi blip, HTTP 429): the scan asks again rather than ending as "Wi-Fi Lost".
    struct Flaky {
        server: Server,
        calls: usize,
        badges: usize,
    }
    impl network::Transport for Flaky {
        fn badge(&mut self, name: &str) -> Result<Vec<u8>, network::Failure> {
            self.badges += 1;
            match self.badges <= 2 {
                true => Err(network::Failure::Network),
                false => self.server.badge(name),
            }
        }
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            let scanning = fields.iter().any(|(k, v)| *k == "r" && v == "gameid");
            self.calls += scanning as usize;
            match scanning && self.calls <= 3 {
                true => Err(network::Failure::Network),
                false => self.server.call(fields),
            }
        }
    }
    let root = configured();
    std::fs::write(root.path().join("Games/GBA/Unopened.gba"), b"unopened ROM").unwrap();
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(
        root.path().into(),
        Flaky {
            server: Server { calls },
            calls: 0,
            badges: 0,
        },
    );
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    service.start_scan();
    wait_for(|| {
        let state = service.scan_report().state;
        !state.running() && state != ScanState::Idle
    });
    let report = service.scan_report();
    assert_eq!(report.state, ScanState::Done);
    // slotPlus 3.4: sets only; badges come while a game is played.
    assert_eq!((report.new, report.badges), (1, 0));
}

#[test]
fn download_achievement_sets_prepares_the_library_without_starting_sessions() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Unopened.gba");
    std::fs::write(&rom, b"unopened ROM").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = format!("{:x}", md5::compute(b"unopened ROM"));
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    // Nothing is fetched until the player asks.
    std::thread::sleep(Duration::from_millis(300));
    assert!(!store.dir.join(format!("{hash}.json")).exists());
    assert!(service.achievement_sets().1.is_empty());
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert_eq!(
        (report.systems, report.system, report.new, report.already, report.none, report.badges),
        (1, 1, 1, 0, 0, 0)
    );
    assert!(service.achievement_sets().1.contains(&rom));
    // slotPlus 3.4: no badges yet; they come the first time the game is played.
    let badge = badges::path(&store.dir, "12345").unwrap();
    assert!(load_badge(&badge).is_none());
    let (cached, _): (Game, std::collections::BTreeSet<u32>) =
        storage::read(&store.dir.join(format!("{hash}.json"))).unwrap();
    assert_eq!(cached.achievements[0].id, 7);
    let calls: Vec<_> = requests.try_iter().collect();
    assert!(calls.iter().any(|c| c == "unlocks"));
    assert!(!calls.iter().any(|c| c == "startsession"));
    // A second run counts it from the card and asks the server nothing about it.
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert_eq!((report.new, report.already, report.badges), (0, 1, 0));
    assert!(!requests.try_iter().any(|c| c == "gameid" || c.starts_with("badge")));
    // Refresh All Sets asks again for the set on the card, and its earned list, but leaves
    // the badges already there.
    service.start_refresh();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert!(report.refresh);
    assert_eq!((report.new, report.refreshed, report.already, report.badges), (0, 1, 0, 0));
    let calls: Vec<_> = requests.try_iter().collect();
    assert!(calls.iter().any(|c| c == "patch") && calls.iter().any(|c| c == "unlocks"));
    assert!(!calls.iter().any(|c| c.starts_with("badge")));
    // And a plain run afterwards is a plain run again.
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    assert_eq!(service.scan_report().already, 1);
    // A changed ROM is a different dump: no trophy until it's scanned again.
    std::fs::write(&rom, b"changed content, different size").unwrap();
    assert!(library::with_sets(&store.dir).is_empty());
    assert_ne!(library::hash(&store.dir, &rom).unwrap(), hash);
}

#[test]
fn a_scan_counts_roms_without_achievements_and_stops_when_asked() {
    struct Mixed(Server);
    impl network::Transport for Mixed {
        fn badge(&mut self, name: &str) -> Result<Vec<u8>, network::Failure> {
            self.0.badge(name)
        }
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            let none = fields.iter().any(|(k, v)| *k == "m" && v == &format!("{:x}", md5::compute(b"homebrew")));
            match none {
                true => Ok(json!({"Success":true,"GameID":0})),
                false => self.0.call(fields),
            }
        }
    }
    let root = configured();
    std::fs::create_dir_all(root.path().join("Games/GB")).unwrap();
    std::fs::write(root.path().join("Games/GB/Homebrew.gb"), b"homebrew").unwrap();
    std::fs::write(root.path().join("Games/GBA/Game.gba"), b"a game").unwrap();
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Mixed(Server { calls }));
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert_eq!((report.systems, report.new, report.none), (2, 1, 1));
    // Asked to stop before the worker picks it up: it never starts.
    service.start_scan();
    service.stop_scan();
    assert_eq!(service.scan_report().state, ScanState::Stopped);
}

#[test]
fn a_scan_without_an_account_says_so() {
    let root = tempfile::tempdir().unwrap();
    let service = Service::start_with(root.path().into(), Offline);
    service.start_scan();
    assert_eq!(service.scan_report().state, ScanState::NoAccount);
    let root = configured();
    std::fs::write(root.path().join("Games/GBA/Game.gba"), b"a game").unwrap();
    let service = Service::start_with(root.path().into(), Offline);
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Offline);
}

#[test]
fn library_preparation_includes_game_boy_and_color_shelves() {
    let root = configured();
    for (shelf, name) in [
        ("GBA", "Advance.GBA"),
        ("GB", "Original.GB"),
        ("GB", "Color.gbc"),
        ("GBC", "Color.GBC"),
        ("GBC", "Original.gb"),
    ] {
        let dir = root.path().join("Games").join(shelf);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), name).unwrap();
    }
    std::fs::write(root.path().join("Games/GB/.hidden.gb"), b"hidden").unwrap();
    std::fs::write(root.path().join("Games/GB/Notes.txt"), b"notes").unwrap();
    let roms = library::roms(root.path());
    assert_eq!(roms.len(), 3);
    assert_eq!(roms.iter().map(|(_, paths)| paths.len()).sum::<usize>(), 5);
}

#[test]
fn game_boy_consoles_prepare_offline_caches_and_play_without_the_network() {
    struct ConsoleServer {
        server: Server,
        console: u32,
    }
    impl network::Transport for ConsoleServer {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            let mut response = self.server.call(fields)?;
            if response.get("PatchData").is_some() {
                response["PatchData"]["ConsoleID"] = json!(self.console);
            }
            Ok(response)
        }
        fn badge(&mut self, name: &str) -> Result<Vec<u8>, network::Failure> {
            self.server.badge(name)
        }
    }
    for (console, shelf, ext) in [(4, "GB", "gb"), (6, "GBC", "gbc")] {
        let root = configured();
        let dir = root.path().join("Games").join(shelf);
        std::fs::create_dir_all(&dir).unwrap();
        let rom = dir.join(format!("Test.{ext}"));
        std::fs::write(&rom, b"fixture ROM").unwrap();
        let (calls, requests) = mpsc::channel();
        let service = Service::start_with(
            root.path().into(),
            ConsoleServer {
                server: Server { calls },
                console,
            },
        );
        wait_for(|| service.enabled.load(Ordering::Acquire));
        service.start_scan();
        wait_for(|| service.scan_report().state == ScanState::Done);
        let store = Store::open(root.path(), "Player").unwrap();
        let hash = library::content_hash(&rom).unwrap();
        let cache = store.dir.join(format!("{hash}.json"));
        let (data, _): (Game, std::collections::BTreeSet<u32>) = storage::read(&cache).unwrap();
        assert_eq!(data.console, console);
        assert_eq!(
            artwork_title(root.path(), &rom).as_deref(),
            Some("Test game")
        );
        assert!(!requests.try_iter().any(|r| r == "startsession"));
        let mut core = service.wrap(Box::<TestCore>::default());
        core.load(&rom).unwrap();
        wait_for(|| tracked(&service));
        wait_for(|| service.take_set_ready());
        std::thread::sleep(Duration::from_millis(500));
        // slotPlus 3.4: only for its own badges, which the scan no longer fetched.
        let asked: Vec<String> = requests.try_iter().collect();
        assert!(
            asked.iter().all(|r| r.starts_with("badge:")),
            "a game in play calls out only for its badges: {asked:?}"
        );
        assert!(!service.badges_wanted(), "and lets Wi-Fi go once they're in");
    }
}

#[test]
fn game_boy_runtime_reads_banked_ram_and_rejects_memory_holes() {
    let mut runtime = runtime::Runtime::new().unwrap();
    for (id, definition) in [
        (1, "0xH00c000=1"),
        (2, "0xH00ff80=1"),
        (3, "0xH010000=1"),
        (4, "0xH015fff=1"),
        (5, "0xH016000=1"),
        (6, "0xH033fff=1"),
        (7, "0xH00fea0=0_0xH00c000=1"),
    ] {
        assert!(runtime.activate(id, definition));
    }
    let memory = AchievementMemory::new([0xc000..0xfea0, 0xff80..0xffff, 0x10000..0x34000]);
    let mut ram = vec![0; RAM_SIZE];
    assert!(runtime.frame(&ram, &memory).is_empty());
    for address in [0xc000, 0xff80, 0x10000, 0x15fff, 0x16000, 0x33fff] {
        ram[address] = 1;
    }
    let mut earned = runtime.frame(&ram, &memory).to_vec();
    earned.sort_unstable();
    assert_eq!(earned, [1, 2, 3, 4, 5, 6]);

    // Indirect reads into a hole must not treat the missing byte as zero.
    let mut indirect = runtime::Runtime::new().unwrap();
    assert!(indirect.activate(8, "I:0xX00c010_0xH000000=0_0xH00c000=1"));
    ram[0xc010..0xc013].copy_from_slice(&[0xa0, 0xfe, 0x00]);
    ram[0xc000] = 0;
    assert!(indirect.frame(&ram, &memory).is_empty());
    ram[0xc000] = 1;
    assert!(indirect.frame(&ram, &memory).is_empty());
}

#[test]
fn a_full_worker_queue_cannot_block_the_emulator() {
    let (controls, _controls_rx) = mpsc::channel();
    let (frames, _frames_rx) = mpsc::sync_channel(QUEUE_SIZE);
    let (_, notices) = mpsc::channel();
    let service = Service {
        controls,
        frames,
        notices,
        enabled: Arc::new(AtomicBool::new(true)),
        current: Arc::new(AtomicU64::new(1)),
        tracking: Arc::new(AtomicU64::new(0)),
        flushing: AtomicBool::new(false),
        flushed: Arc::new(AtomicBool::new(false)),
        status: Arc::new(Status::default()),
    };
    let mut core = service.wrap(Box::<TestCore>::default());
    let (done, completed) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        for _ in 0..1000 {
            core.run_frame(ButtonMask(1));
        }
        done.send(()).unwrap();
    });
    let result = completed.recv_timeout(Duration::from_secs(2));
    // Release the receiver even on failure, so a regressed blocking send can unwind.
    drop(_frames_rx);
    worker.join().unwrap();
    result.expect("emulation waited for the achievement worker");
}

#[test]
fn damaged_ledger_is_preserved_and_failed_writes_are_not_acknowledged() {
    let root = tempfile::tempdir().unwrap();
    let mut store = Store::open(root.path(), "Player").unwrap();
    let unlock = Unlock {
        id: 7,
        hash: "hash".into(),
        earned_at: 1000,
        synced: false,
    };
    store.record(unlock.clone()).unwrap();
    assert!(!store.record(unlock).unwrap());
    let path = store.dir.join("unlocks.json");
    std::fs::write(&path, b"broken").unwrap();
    assert!(Store::open(root.path(), "Player").is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"broken");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(store.ack(7).is_err());
    assert!(!store.unlocks[&7].synced);
}

fn frame(sequence: u64, timeline: u64, value: u8) -> Frame {
    let mut ram = vec![0; RAM_SIZE];
    ram[0] = value;
    let (recycle, _) = mpsc::sync_channel(1);
    Frame {
        generation: 1,
        sequence,
        timeline,
        earned_at: 1000,
        ram,
        valid: AchievementMemory::new([0..0x8000, 0x8000..0x48000]),
        present: None,
        blocks: None,
        recycle,
        earned: None,
    }
}

#[test]
fn dropped_frames_and_rewinds_reset_partial_hit_counts() {
    for timeline in [0, 1] {
        let root = tempfile::tempdir().unwrap();
        let store = Arc::new(Mutex::new(Store::open(root.path(), "Player").unwrap()));
        let mut runtime = runtime::Runtime::new().unwrap();
        let a = achievement("0xH000000=1.2.");
        assert!(runtime.activate(a.id, &a.definition));
        let mut playing = Some(Playing {
            generation: 1,
            hash: "hash".into(),
            runtime: Arc::new(Mutex::new(runtime)),
            achievements: [(7, a)].into(),
            encore: Default::default(),
            previous: None,
            warned_gap: false,
        });
        let (notices, _) = mpsc::channel();
        let mut unsaved = BTreeMap::new();
        evaluate(frame(1, 0, 0), &mut playing, &store, &notices, &mut unsaved);
        evaluate(frame(2, 0, 1), &mut playing, &store, &notices, &mut unsaved);
        evaluate(
            frame(if timeline == 0 { 4 } else { 3 }, timeline, 1),
            &mut playing,
            &store,
            &notices,
            &mut unsaved,
        );
        assert!(store.lock().unwrap().unlocks.is_empty());
        evaluate(
            frame(5, timeline, 0),
            &mut playing,
            &store,
            &notices,
            &mut unsaved,
        );
        evaluate(
            frame(6, timeline, 1),
            &mut playing,
            &store,
            &notices,
            &mut unsaved,
        );
        evaluate(
            frame(7, timeline, 1),
            &mut playing,
            &store,
            &notices,
            &mut unsaved,
        );
        assert!(store.lock().unwrap().unlocks.contains_key(&7));
    }
}

/// slotPlus 3.4: a DS game is checked on the emulator's thread, which sends only what it
/// found earned: such frames come far apart and carry no RAM, and that is no gap.
#[test]
fn an_achievement_earned_on_the_emulators_thread_is_unlocked() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(Mutex::new(Store::open(root.path(), "Player").unwrap()));
    let mut runtime = runtime::Runtime::new().unwrap();
    let a = achievement("0xH000000=1");
    assert!(runtime.activate(a.id, &a.definition));
    let mut playing = Some(Playing {
        generation: 1,
        hash: "hash".into(),
        runtime: Arc::new(Mutex::new(runtime)),
        achievements: [(7, a)].into(),
        encore: Default::default(),
        previous: Some((1, 0)),
        warned_gap: false,
    });
    let (notices, received) = mpsc::channel();
    let mut unsaved = BTreeMap::new();
    let (recycle, _) = mpsc::sync_channel(1);
    let live = Frame {
        generation: 1,
        sequence: 900,
        timeline: 0,
        earned_at: 1000,
        ram: Vec::new(),
        valid: AchievementMemory::default(),
        recycle,
        earned: Some(vec![7]),
        blocks: None,
        present: None,
    };
    evaluate(live, &mut playing, &store, &notices, &mut unsaved);
    assert!(store.lock().unwrap().unlocks.contains_key(&7));
    assert!(!playing.unwrap().warned_gap);
    drop(notices);
    assert!(received.iter().all(|notice| !format!("{notice:?}").contains("interrupted")));
}

#[test]
fn a_cached_game_can_earn_and_flush_while_https_is_stalled() {
    struct Stalled {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl network::Transport for Stalled {
        fn call(&mut self, _: &[(&str, String)]) -> Result<Value, network::Failure> {
            let _ = self.entered.send(());
            let _ = self.release.recv();
            Err(network::Failure::Network)
        }
    }
    let root = configured();
    let rom = root.path().join("Games/GBA/Test.gba");
    std::fs::write(&rom, b"fixture ROM").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    storage::write(
        &store.dir.join("auth.json"),
        &Auth {
            username: "Player".into(),
            token: "fixture-token".into(),
        },
    )
    .unwrap();
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(game(), std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    let (entered, blocked) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let service = Service::start_with(
        root.path().into(),
        Stalled {
            entered,
            release: wait,
        },
    );
    blocked.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(service.sync_status(), SyncStatus::Syncing);
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    wait_for(|| {
        service
            .take_notice()
            .is_some_and(|n| n.title.starts_with("Achievements ready"))
    });
    core.run_frame(ButtonMask(0));
    core.run_frame(ButtonMask(1));
    wait_for(|| service.flush_ready());
    assert!(Store::open(root.path(), "Player")
        .unwrap()
        .unlocks
        .contains_key(&7));
    // No HTTPS response was needed for preparation, evaluation, notification, or flushing.
    drop(release);
}

#[test]
fn disabling_achievements_cannot_hold_up_poweroff() {
    let root = tempfile::tempdir().unwrap();
    let service = Service::start_with(root.path().into(), Offline);
    wait_for(|| service.flush_ready());
    assert_eq!(service.sync_status(), SyncStatus::Disabled);
}

#[test]
fn unsaved_unlocks_retry_with_the_original_time_after_storage_recovers() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(Mutex::new(Store::open(root.path(), "Player").unwrap()));
    let path = store.lock().unwrap().dir.join("unlocks.json");
    std::fs::create_dir(&path).unwrap();
    let mut runtime = runtime::Runtime::new().unwrap();
    let a = achievement("0xH000000=1");
    runtime.activate(a.id, &a.definition);
    let mut playing = Some(Playing {
        generation: 1,
        hash: "hash".into(),
        runtime: Arc::new(Mutex::new(runtime)),
        achievements: [(7, a)].into(),
        encore: Default::default(),
        previous: None,
        warned_gap: false,
    });
    let (notices, received) = mpsc::channel();
    let mut unsaved = BTreeMap::new();
    evaluate(frame(1, 0, 0), &mut playing, &store, &notices, &mut unsaved);
    evaluate(frame(2, 0, 1), &mut playing, &store, &notices, &mut unsaved);
    assert_eq!(unsaved.len(), 1);
    assert!(store.lock().unwrap().unlocks.is_empty());
    assert!(!received.try_iter().any(|n| n.kind == NoticeKind::Earned));
    std::fs::remove_dir(path).unwrap();
    retry_unsaved(&mut unsaved, &store, &notices);
    assert!(unsaved.is_empty());
    assert_eq!(
        Store::open(root.path(), "Player").unwrap().unlocks[&7].earned_at,
        1000
    );
    assert!(received.try_iter().any(|n| n.kind == NoticeKind::Earned));
}


#[test]
fn rich_presence_tracks_memory_and_clears_invalid_replacements() {
    let mut runtime = runtime::Runtime::new().unwrap();
    assert!(runtime.activate_presence("Display:\n?0xH000000=1?In the castle\nOn the map"));
    let mut ram = vec![0; RAM_SIZE];
    runtime.frame(
        &ram,
        &AchievementMemory::new([0..0x8000, 0x8000..0x48000, 0x48000..RAM_SIZE]),
    );
    assert_eq!(runtime.presence(), "On the map");
    ram[0] = 1;
    runtime.frame(
        &ram,
        &AchievementMemory::new([0..0x8000, 0x8000..0x48000, 0x48000..RAM_SIZE]),
    );
    assert_eq!(runtime.presence(), "In the castle");
    assert!(!runtime.activate_presence("not a valid script"));
    runtime.frame(
        &ram,
        &AchievementMemory::new([0..0x8000, 0x8000..0x48000, 0x48000..RAM_SIZE]),
    );
    assert!(runtime.presence().is_empty());
}

#[test]
fn rich_presence_cache_accepts_old_data_and_retains_new_scripts() {
    let mut value = serde_json::to_value(game()).unwrap();
    value.as_object_mut().unwrap().remove("RichPresencePatch");
    assert!(serde_json::from_value::<Game>(value)
        .unwrap()
        .presence
        .is_empty());
    let mut data = game();
    data.presence = "Display:\nOn the map".into();
    let root = configured();
    let path = root.path().join("game.json");
    storage::write(&path, &data).unwrap();
    assert_eq!(
        storage::read::<Game>(&path).unwrap().presence,
        data.presence
    );
}

#[test]
fn null_rich_presence_from_the_service_is_an_empty_script() {
    let mut value = serde_json::to_value(game()).unwrap();
    value["RichPresencePatch"] = Value::Null;
    let parsed = serde_json::from_value::<Game>(value.clone()).unwrap();
    assert!(parsed.presence.is_empty());
    assert_eq!(parsed.achievements.len(), 1);
    value["RichPresencePatch"] = json!(42);
    assert!(serde_json::from_value::<Game>(value).is_err());
}

#[test]
fn artwork_identity_follows_rom_bytes_instead_of_its_filename() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Completely renamed.gba");
    std::fs::write(&rom, b"same rom bytes").unwrap();
    let hash = library::content_hash(&rom).unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let mut data = game();
    data.title = "Tomb Raider: Legend".into();
    let ids = std::collections::BTreeSet::<u32>::new();
    storage::write(&store.dir.join(format!("{hash}.json")), &(&data, ids)).unwrap();
    assert_eq!(
        artwork_title(root.path(), &rom).as_deref(),
        Some("Tomb Raider: Legend")
    );
    let moved = rom.with_file_name("Yet another name.gba");
    std::fs::rename(&rom, &moved).unwrap();
    assert_eq!(
        artwork_title(root.path(), &moved).as_deref(),
        Some("Tomb Raider: Legend")
    );
    std::fs::write(&moved, b"different rom bytes").unwrap();
    assert!(artwork_title(root.path(), &moved).is_none());
}

#[test]
fn a_rom_is_ready_offline_once_a_scan_caches_it() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Prepared.gba");
    std::fs::write(&rom, b"prepared ROM").unwrap();
    let mut readiness = Readiness::default();
    assert!(readiness.scan(root.path()).is_empty());
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.start_scan();
    wait_for(|| readiness.scan(root.path()).contains(&rom));
}

#[test]
fn readiness_needs_a_matching_dump_with_core_achievements() {
    let root = configured();
    let store = Store::open(root.path(), "Player").unwrap();
    let cache = |rom: &Path, game: Game| {
        let hash = library::hash(&store.dir, rom).unwrap();
        storage::write(
            &store.dir.join(format!("{hash}.json")),
            &(game, std::collections::BTreeSet::<u32>::new()),
        )
        .unwrap();
    };
    let rom = |name: &str| {
        let path = root.path().join("Games/GBA").join(name);
        std::fs::write(&path, name).unwrap();
        path
    };
    let known = rom("Known.gba");
    cache(&known, game());
    let unknown = rom("Unknown.gba");
    cache(
        &unknown,
        Game {
            id: 0,
            achievements: vec![],
            ..game()
        },
    );
    let unofficial = rom("Unofficial.gba");
    let mut draft = game();
    draft.achievements[0].flags = 5;
    cache(&unofficial, draft);
    rom("Unchecked.gba");
    let mut readiness = Readiness::default();
    assert_eq!(
        readiness.scan(root.path()),
        std::collections::HashSet::from([known.clone()])
    );
    // Another dump under the same name has a different hash, and nothing cached for it yet.
    std::fs::write(&known, b"a different dump of the same game").unwrap();
    assert!(readiness.scan(root.path()).is_empty());
    std::fs::write(
        root.path().join("Config/retroachievements.toml"),
        "enabled = false\nusername = 'Player'\n",
    )
    .unwrap();
    cache(&known, game());
    assert!(readiness.scan(root.path()).is_empty());
}

#[test]
fn a_renamed_rom_is_ready_again_once_it_is_loaded_offline() {
    let root = configured();
    let old = root.path().join("Games/GBA/Old name.gba");
    std::fs::write(&old, b"renamed ROM").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &old).unwrap();
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(game(), std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    let new = root.path().join("Games/GBA/New name.gba");
    std::fs::rename(&old, &new).unwrap();
    let mut readiness = Readiness::default();
    assert!(readiness.scan(root.path()).is_empty());
    let service = Service::start_with(root.path().into(), Offline);
    let before = service.cache_generation();
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&new).unwrap();
    wait_for(|| service.cache_generation() != before);
    assert!(readiness.scan(root.path()).contains(&new));
}

#[test]
fn a_verdict_is_not_carried_over_to_another_account() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Shared.gba");
    std::fs::write(&rom, b"shared ROM").unwrap();
    let cache = |user: &str, game: Game| {
        let store = Store::open(root.path(), user).unwrap();
        let hash = library::hash(&store.dir, &rom).unwrap();
        let path = store.dir.join(format!("{hash}.json"));
        storage::write(&path, &(game, std::collections::BTreeSet::<u32>::new())).unwrap();
        path
    };
    let first = cache("Player", game());
    let second = cache(
        "Other",
        Game {
            id: 0,
            achievements: vec![],
            ..game()
        },
    );
    // Same timestamp on both caches, as a restored backup might have.
    let when = std::fs::metadata(&first).unwrap().modified().unwrap();
    std::fs::File::options()
        .write(true)
        .open(&second)
        .unwrap()
        .set_modified(when)
        .unwrap();
    let mut readiness = Readiness::default();
    assert!(readiness.scan(root.path()).contains(&rom));
    std::fs::write(
        root.path().join("Config/retroachievements.toml"),
        "enabled = true\nusername = 'Other'\ntoken = 'fixture-token'\n",
    )
    .unwrap();
    assert!(readiness.scan(root.path()).is_empty());
}

#[test]
fn indexing_a_renamed_rom_is_announced_while_https_is_stalled() {
    struct Stalled {
        entered: mpsc::Sender<()>,
        release: Mutex<mpsc::Receiver<()>>,
    }
    impl network::Transport for Stalled {
        fn call(&mut self, _: &[(&str, String)]) -> Result<Value, network::Failure> {
            let _ = self.entered.send(());
            let _ = self.release.lock().unwrap().recv();
            Err(network::Failure::Network)
        }
    }
    let root = configured();
    let old = root.path().join("Games/GBA/Old name.gba");
    std::fs::write(&old, b"renamed while stalled").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &old).unwrap();
    storage::write(
        &store.dir.join("auth.json"),
        &Auth {
            username: "Player".into(),
            token: "fixture-token".into(),
        },
    )
    .unwrap();
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(game(), std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    let new = root.path().join("Games/GBA/New name.gba");
    std::fs::rename(&old, &new).unwrap();
    let (release, stalled) = mpsc::channel();
    let (entered, stuck) = mpsc::channel();
    let service = Service::start_with(
        root.path().into(),
        Stalled {
            entered,
            release: Mutex::new(stalled),
        },
    );
    // HTTPS is now stuck logging in, so it cannot see the load below.
    stuck.recv_timeout(Duration::from_secs(5)).unwrap();
    let before = service.cache_generation();
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&new).unwrap();
    // Ejected before HTTPS wakes up: only the evaluator ever sees this load.
    drop(core);
    wait_for(|| service.cache_generation() != before);
    assert!(Readiness::default().scan(root.path()).contains(&new));
    drop(release);
}

// slotPlus: the costs kept off boot and game loading.


#[test]
fn no_ram_is_copied_until_the_game_is_being_tracked() {
    let (controls, _controls_rx) = mpsc::channel();
    let (frames, frames_rx) = mpsc::sync_channel(QUEUE_SIZE);
    let (_, notices) = mpsc::channel();
    let tracking = Arc::new(AtomicU64::new(u64::MAX));
    let service = Service {
        controls,
        frames,
        notices,
        enabled: Arc::new(AtomicBool::new(true)),
        current: Arc::new(AtomicU64::new(0)),
        tracking: tracking.clone(),
        flushing: AtomicBool::new(false),
        flushed: Arc::new(AtomicBool::new(false)),
        status: Arc::new(Status::default()),
    };
    let mut core = service.wrap(Box::<TestCore>::default());
    core.run_frame(ButtonMask(0));
    assert!(
        frames_rx.try_recv().is_err(),
        "copied RAM for an untracked game"
    );
    tracking.store(0, Ordering::Release);
    core.run_frame(ButtonMask(0));
    assert!(
        frames_rx.try_recv().is_ok(),
        "did not copy RAM for the tracked game"
    );
}

#[test]
fn the_library_index_reaches_the_card_on_flush() {
    let root = tempfile::tempdir().unwrap();
    let rom = root.path().join("game.gb");
    std::fs::write(&rom, [1u8; 4096]).unwrap();
    let hash = library::hash(root.path(), &rom).unwrap();
    assert_eq!(hash, library::content_hash(&rom).unwrap());
    library::flush();
    let written = std::fs::read_to_string(root.path().join("library.json")).unwrap();
    assert!(written.contains(&hash));
}


#[test]
fn an_encore_unlock_is_shown_but_never_recorded_again() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(Mutex::new(Store::open(root.path(), "Player").unwrap()));
    let mut runtime = runtime::Runtime::new().unwrap();
    let a = achievement("0xH000000=1");
    runtime.activate(a.id, &a.definition);
    let mut playing = Some(Playing {
        generation: 1,
        hash: "hash".into(),
        runtime: Arc::new(Mutex::new(runtime)),
        achievements: [(7, a)].into(),
        encore: [7].into(),
        previous: None,
        warned_gap: false,
    });
    let (notices, received) = mpsc::channel();
    let mut unsaved = BTreeMap::new();
    evaluate(frame(1, 0, 0), &mut playing, &store, &notices, &mut unsaved);
    evaluate(frame(2, 0, 1), &mut playing, &store, &notices, &mut unsaved);
    assert!(received.try_iter().any(|n| n.kind == NoticeKind::Earned));
    assert!(unsaved.is_empty());
    assert!(
        store.lock().unwrap().unlocks.is_empty(),
        "an encore unlock was recorded"
    );
}


fn tracked(service: &Service) -> bool {
    service.tracking.load(Ordering::Acquire) != 0
}

#[test]
fn a_game_says_ready_once_its_cached_set_is_active() {
    // Nothing cached: nothing to say, and nothing fetched while it plays.
    let root = configured();
    let rom = root.path().join("Games/GBA/Test.gba");
    std::fs::write(&rom, b"fixture ROM").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    let _ = requests.try_iter().count();
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert!(!tracked(&service));
    assert!(!service.take_set_ready());
    assert_eq!(requests.try_iter().count(), 0, "a game in play never calls out");
    drop(core);

    // Cached by a scan: ready, said once.
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    wait_for(|| tracked(&service));
    wait_for(|| service.take_set_ready());
    assert!(!service.take_set_ready());
    drop(core);
}

fn notice(id: u32, title: &str) -> Achievement {
    Achievement {
        id,
        title: title.into(),
        badge: "00000".into(),
        description: "A notice from RetroAchievements".into(),
        points: 0,
        flags: 3,
        definition: "0=1".into(),
        kind: String::new(),
    }
}

#[test]
fn retroachievements_notices_and_stand_in_games_are_not_sets() {
    // A real set with the "Unknown Emulator" notice still counts...
    let mut real = game();
    real.achievements.push(notice(101000001, "Warning: Unknown Emulator"));
    assert!(scan::has_set(&real));
    assert_eq!(real.earnable().map(|a| a.id).collect::<Vec<_>>(), [7]);
    // ...one with only unofficial achievements beside the notice doesn't (Tetris today)...
    let mut unofficial = real.clone();
    unofficial.achievements[0].flags = 5;
    assert!(!scan::has_set(&unofficial));
    // ...nor does the stand-in RetroAchievements sends for a dump it doesn't support.
    let stand_in = Game {
        id: 1100002506,
        title: "Unsupported Game Version (TwinBee Da!!)".into(),
        achievements: vec![notice(101000001, "Unsupported Game Version")],
        ..game()
    };
    assert!(stand_in.stand_in() && !scan::has_set(&stand_in));
}

#[test]
fn a_trophy_judged_by_older_rules_is_judged_again_from_the_cached_set() {
    let root = configured();
    let rom = root.path().join("Games/GBA/TwinBee.gba");
    std::fs::write(&rom, b"twinbee").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    let stand_in = Game {
        id: 1100002506,
        title: "Unsupported Game Version (TwinBee Da!!)".into(),
        achievements: vec![notice(101000001, "Unsupported Game Version")],
        ..game()
    };
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(&stand_in, std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    // As the 2026-11-07 scan left it: a trophy, under the old rules (2).
    library::set_verdict(&store.dir, &rom, true, 2);
    assert!(library::with_sets(&store.dir).is_empty());
    assert_eq!(library::verdict(&store.dir, &rom), Some((false, 3)));
}

#[test]
fn a_played_game_is_reported_from_the_shelf_afterwards() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Test.gba");
    std::fs::write(&rom, b"fixture ROM").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    let _ = requests.try_iter().count();
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    wait_for(|| tracked(&service));
    let dir = Store::open(root.path(), "Player").unwrap().dir;
    assert_eq!(played::queued(&dir).len(), 1);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!requests.try_iter().any(|r| r == "startsession"), "not while it plays");
    drop(core);
    wait_for(|| played::queued(&dir).is_empty());
    assert!(requests.try_iter().any(|r| r == "startsession"));
}

#[test]
fn a_lynx_game_is_hashed_without_its_header_as_retroachievements_does() {
    let d = tempfile::tempdir().unwrap();
    let body = b"the game itself".repeat(100);
    let mut lnx = b"LYNX\0".to_vec();
    lnx.resize(64, 7);
    lnx.extend_from_slice(&body);
    std::fs::write(d.path().join("Game.lnx"), &lnx).unwrap();
    std::fs::write(d.path().join("Game.lyx"), &body).unwrap();
    let want = format!("{:x}", md5::compute(&body));
    assert_eq!(library::content_hash(&d.path().join("Game.lnx")).unwrap(), want);
    assert_eq!(library::content_hash(&d.path().join("Game.lyx")).unwrap(), want);
    // Anything else is hashed whole, a 64-byte one included.
    std::fs::write(d.path().join("Tiny.ws"), [9u8; 64]).unwrap();
    assert_eq!(
        library::content_hash(&d.path().join("Tiny.ws")).unwrap(),
        format!("{:x}", md5::compute([9u8; 64]))
    );
}

/// slotPlus (GKD): an NES cart's 16-byte iNES header and a Disk System disk's fwNES header are
/// left out, as rcheevos rc_hash_nes does; a disk with no header is hashed whole.
#[test]
fn nes_and_disk_system_games_are_hashed_without_their_headers() {
    let d = tempfile::tempdir().unwrap();
    let body = b"program and pictures".repeat(200);
    for (name, magic) in [("Cart.nes", b"NES\x1a"), ("Disk.fds", b"FDS\x1a")] {
        let mut file = magic.to_vec();
        file.resize(16, 1);
        file.extend_from_slice(&body);
        std::fs::write(d.path().join(name), &file).unwrap();
    }
    std::fs::write(d.path().join("Bare.fds"), &body).unwrap();
    let want = format!("{:x}", md5::compute(&body));
    for name in ["Cart.nes", "Disk.fds", "Bare.fds"] {
        assert_eq!(library::content_hash(&d.path().join(name)).unwrap(), want, "{name}");
    }
    assert!(Game { console: 7, ..game() }.supported_console());
    assert!(Game { console: 81, ..game() }.supported_console());
}

/// slotPlus (GKD): a SNES dump with a copier's 512-byte header is hashed without it, as
/// rcheevos rc_hash_snes does; SNES games are tracked as console 3.
#[test]
fn a_headered_snes_dump_is_hashed_without_its_header() {
    let d = tempfile::tempdir().unwrap();
    let body = vec![7u8; 0x8000];
    let mut headered = vec![0u8; 512];
    headered.extend_from_slice(&body);
    std::fs::write(d.path().join("Copied.smc"), &headered).unwrap();
    std::fs::write(d.path().join("Clean.sfc"), &body).unwrap();
    let want = format!("{:x}", md5::compute(&body));
    for name in ["Copied.smc", "Clean.sfc"] {
        assert_eq!(library::content_hash(&d.path().join(name)).unwrap(), want, "{name}");
    }
    assert_eq!(library::console_of(slot_store::Platform::Snes), 3);
    assert!(Game { console: 3, ..game() }.supported_console());
}

/// slotPlus (GKD): an N64 dump is hashed in the console's own byte order (.z64), whatever the
/// file's, as rcheevos rc_hash_n64 does; N64 games are tracked as console 2, with 8 MB snapshots.
#[test]
fn an_n64_dump_is_hashed_in_z64_order_whatever_its_own() {
    let d = tempfile::tempdir().unwrap();
    let mut z64 = vec![0x80u8, 0x37, 0x12, 0x40];
    z64.extend((0..(150 * 1024) as u32).map(|i| (i * 13 + i / 97) as u8));
    let v64: Vec<u8> = z64.chunks(2).flat_map(|p| [p[1], p[0]]).collect();
    let n64: Vec<u8> = z64.chunks(4).flat_map(|w| [w[3], w[2], w[1], w[0]]).collect();
    let want = format!("{:x}", md5::compute(&z64));
    for (name, bytes) in [("A.z64", &z64), ("A.v64", &v64), ("A.n64", &n64), ("Misnamed.z64", &v64)] {
        std::fs::write(d.path().join(name), bytes).unwrap();
        assert_eq!(library::content_hash(&d.path().join(name)).unwrap(), want, "{name}");
    }
    assert_eq!(library::console_of(slot_store::Platform::N64), 2);
    let n64 = Game {
        console: 2,
        ..game()
    };
    assert_eq!(n64.supported_console(), crate::N64_ACHIEVEMENTS);
    assert_eq!(slot_retro::achievement_ram_size(2), 0x800000);
    assert_eq!(slot_retro::achievement_ram_size(3), RAM_SIZE);
}

/// slotPlus (GKD): an N64 achievement reads RDRAM high in its 8 MB, past the other consoles'
/// snapshots.
#[test]
fn an_n64_achievement_reads_high_in_its_eight_megabytes() {
    let mut runtime = runtime::Runtime::new().unwrap();
    assert!(runtime.activate(1, "0xH7ffff0=5"));
    let mut ram = vec![0u8; 0x800000];
    let valid = AchievementMemory::new([0..0x800000]);
    assert!(runtime.frame(&ram, &valid).is_empty());
    ram[0x7ffff0] = 5;
    assert_eq!(runtime.frame(&ram, &valid), [1]);
}

#[test]
fn a_headered_hucard_is_hashed_without_its_header_as_retroachievements_does() {
    let d = tempfile::tempdir().unwrap();
    let body = vec![5u8; 0x2000 * 4];
    let mut headered = vec![1u8; 512];
    headered.extend_from_slice(&body);
    std::fs::write(d.path().join("Card.pce"), &headered).unwrap();
    std::fs::write(d.path().join("Plain.pce"), &body).unwrap();
    let want = format!("{:x}", md5::compute(&body));
    assert_eq!(library::content_hash(&d.path().join("Card.pce")).unwrap(), want);
    assert_eq!(library::content_hash(&d.path().join("Plain.pce")).unwrap(), want);
    // The size rule is only the PC Engine's: a Game Gear game that size is hashed whole.
    std::fs::write(d.path().join("Same.gg"), &headered).unwrap();
    assert_eq!(
        library::content_hash(&d.path().join("Same.gg")).unwrap(),
        format!("{:x}", md5::compute(&headered))
    );
}

#[test]
fn ultras_systems_are_scanned_after_the_lynx_and_known_by_their_consoles() {
    let root = configured();
    for (shelf, name) in [("TG16", "Hu.pce"), ("NGP", "Pocket.ngc"), ("GG", "Gear.gg"), ("Lynx", "Cat.lyx")] {
        let dir = root.path().join("Games").join(shelf);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), name).unwrap();
    }
    use slot_store::Platform;
    let systems: Vec<_> = library::roms(root.path()).into_iter().map(|(p, _)| p).collect();
    assert_eq!(systems, [Platform::Lynx, Platform::Gg, Platform::Ngp, Platform::Tg16]);
    let consoles: Vec<_> = systems.into_iter().map(library::console_of).collect();
    assert_eq!(consoles, [13, 15, 14, 8]);
    for console in [8, 14, 15] {
        assert!(Game { console, ..game() }.supported_console(), "{console}");
    }
    // slotPlus 3.4: every system that is scanned keeps its sets, the DS's too (its sets were
    // thrown away as "no set" when it was first tracked).
    for platform in library::SYSTEMS {
        // slotPlus (GKD): but the N64's, while its achievements are off.
        if platform == Platform::N64 && !crate::N64_ACHIEVEMENTS {
            continue;
        }
        let console = library::console_of(platform);
        assert!(Game { console, ..game() }.supported_console(), "{platform:?}");
    }
    assert!(!Game { console: 24, ..game() }.supported_console());
}

#[test]
fn wonderswan_and_lynx_shelves_are_scanned_after_the_game_boys() {
    let root = configured();
    for (shelf, name) in [("WS", "Swan.wsc"), ("Lynx", "Cat.lnx"), ("GB", "Boy.gb")] {
        let dir = root.path().join("Games").join(shelf);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), name).unwrap();
    }
    let systems: Vec<_> = library::roms(root.path()).into_iter().map(|(p, _)| p).collect();
    use slot_store::Platform;
    assert_eq!(systems, [Platform::Gb, Platform::Ws, Platform::Lynx]);
    let lynx = Game { console: 13, ..game() };
    let swan = Game { console: 53, ..game() };
    assert!(scan::has_set(&lynx) && scan::has_set(&swan));
}

#[test]
fn progress_counts_earned_achievements_from_the_card_alone() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Test.gba");
    std::fs::write(&rom, b"progress ROM").unwrap();
    // Not hashed yet: no progress, and the ROM isn't read to find out.
    assert_eq!(progress(root.path(), &rom), None);
    let mut store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    let mut g = game();
    g.achievements = (1..=4)
        .map(|id| Achievement {
            id,
            ..achievement("0xH000000=1")
        })
        .collect();
    // A notice and an unofficial one never count.
    g.achievements.push(Achievement {
        id: storage::NOTICE_IDS + 1,
        ..achievement("0xH000000=1")
    });
    g.achievements.push(Achievement {
        id: 9,
        flags: 5,
        ..achievement("0xH000000=1")
    });
    let earned_online: std::collections::BTreeSet<u32> = [1].into();
    storage::write(&store.dir.join(format!("{hash}.json")), &(g, earned_online)).unwrap();
    assert_eq!(
        progress(root.path(), &rom),
        Some(Progress { earned: 1, total: 4 })
    );
    store
        .record(storage::Unlock {
            id: 3,
            hash: hash.clone(),
            earned_at: 1,
            synced: false,
        })
        .unwrap();
    let p = progress(root.path(), &rom).unwrap();
    assert_eq!((p.earned, p.total, p.text()), (2, 4, "2 / 4".to_string()));
    assert!(!p.mastered());
    std::fs::write(
        root.path().join("Config/retroachievements.toml"),
        "enabled = false\nusername = 'Player'\n",
    )
    .unwrap();
    assert_eq!(progress(root.path(), &rom), None);
}

#[test]
fn the_set_list_has_each_achievement_with_what_the_card_knows() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Test.gba");
    std::fs::write(&rom, b"set list ROM").unwrap();
    let mut store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    let mut g = game();
    g.title = "Test Game".into();
    g.achievements = (1..=3)
        .map(|id| Achievement {
            id,
            title: format!("Number {id}"),
            points: id * 5,
            ..achievement("0xH000000=1")
        })
        .collect();
    let earned_online: std::collections::BTreeSet<u32> = [1].into();
    storage::write(&store.dir.join(format!("{hash}.json")), &(g, earned_online)).unwrap();
    store
        .record(storage::Unlock {
            id: 3,
            hash: hash.clone(),
            earned_at: 1_790_000_000,
            synced: false,
        })
        .unwrap();
    let list = set_list(root.path(), &rom).unwrap();
    assert_eq!(list.game, "Test Game");
    let seen: Vec<_> = list
        .entries
        .iter()
        .map(|e| (e.title.as_str(), e.points, e.earned, e.earned_at))
        .collect();
    assert_eq!(
        seen,
        [
            ("Number 1", 5, true, None),
            ("Number 2", 10, false, None),
            ("Number 3", 15, true, Some(1_790_000_000)),
        ]
    );
    assert!(list.entries[0].badge.as_ref().unwrap().ends_with("badges/12345.png"));
    assert_eq!(list.points(), (20, 30));
    assert_eq!(list.progress(), Progress { earned: 2, total: 3 });
}

#[test]
fn a_paused_game_sends_no_frames_until_the_pause_lifts() {
    let (controls, _controls_rx) = mpsc::channel();
    let (frames, frames_rx) = mpsc::sync_channel(QUEUE_SIZE);
    let (_, notices) = mpsc::channel();
    let service = Service {
        controls,
        frames,
        notices,
        enabled: Arc::new(AtomicBool::new(true)),
        current: Arc::new(AtomicU64::new(1)),
        tracking: Arc::new(AtomicU64::new(0)),
        flushing: AtomicBool::new(false),
        flushed: Arc::new(AtomicBool::new(false)),
        status: Arc::new(Status::default()),
    };
    let paused = Arc::new(AtomicBool::new(true));
    let asked = paused.clone();
    let mut core = service.wrap_pausing(
        Box::<TestCore>::default(),
        slot_store::Platform::PdGba,
        Box::new(move || asked.load(Ordering::Acquire)),
    );
    let mut sent = 0;
    for _ in 0..120 {
        core.run_frame(ButtonMask(1));
        sent += frames_rx.try_iter().count();
    }
    assert_eq!(sent, 0, "nothing is checked while paused");
    paused.store(false, Ordering::Release);
    for _ in 0..120 {
        core.run_frame(ButtonMask(1));
        sent += frames_rx.try_iter().count();
    }
    // Within a second of the pause lifting, frames flow again (as many as the test's
    // unrecycled buffers allow).
    assert!(sent > 0, "frames flow once the pause lifts");
}

#[test]
fn the_pokedaisy_shelf_is_scanned_as_one_system_of_all_three_kinds() {
    let root = configured();
    for (shelf, name) in [
        ("PokeDaisy", "Emerald.gba"),
        ("PokeDaisy", "Red.gb"),
        ("PokeDaisy", "Crystal.gbc"),
        ("PokeDaisy", "notes.txt"),
        ("GBA", "Emerald.gba"),
    ] {
        let dir = root.path().join("Games").join(shelf);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), name).unwrap();
    }
    use slot_store::Platform;
    let roms = library::roms(root.path());
    let systems: Vec<_> = roms.iter().map(|(p, _)| *p).collect();
    assert_eq!(systems, [Platform::Gba, Platform::PdGba]);
    let names: Vec<_> = roms[1]
        .1
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["Crystal.gbc", "Emerald.gba", "Red.gb"]);
}

#[test]
fn the_pause_is_told_once_the_set_is_active_and_forgotten_with_the_game() {
    let (controls, _controls_rx) = mpsc::channel();
    let (frames, _frames_rx) = mpsc::sync_channel(QUEUE_SIZE);
    let (_, notices) = mpsc::channel();
    let service = Service {
        controls,
        frames,
        notices,
        enabled: Arc::new(AtomicBool::new(true)),
        current: Arc::new(AtomicU64::new(1)),
        tracking: Arc::new(AtomicU64::new(1)),
        flushing: AtomicBool::new(false),
        flushed: Arc::new(AtomicBool::new(false)),
        status: Arc::new(Status::default()),
    };
    assert_eq!(service.paused(), None, "nothing asked yet");
    let paused = Arc::new(AtomicBool::new(true));
    let asked = paused.clone();
    let mut core = service.wrap_pausing(
        Box::<TestCore>::default(),
        slot_store::Platform::PdGba,
        Box::new(move || asked.load(Ordering::Acquire)),
    );
    core.run_frame(ButtonMask(0));
    assert_eq!(service.paused(), Some(true));
    paused.store(false, Ordering::Release);
    for _ in 0..PAUSE_FRAMES {
        core.run_frame(ButtonMask(0));
    }
    assert_eq!(service.paused(), Some(false));
    service.tracking.store(0, Ordering::Release);
    assert_eq!(service.paused(), None, "no set active");
    service.tracking.store(1, Ordering::Release);
    drop(core);
    assert_eq!(service.paused(), None, "the game is gone");
}

/// How many frames apart a pause is asked about.
const PAUSE_FRAMES: u32 = 60;

/// A core that records what reaches it through the tracker.
#[derive(Default)]
struct Witness {
    resets: Arc<AtomicU64>,
    touch: Arc<Mutex<Option<(u8, u8)>>>,
    lid: Arc<AtomicBool>,
    throttle: Arc<Mutex<slot_retro::Throttle>>,
    stick: Arc<Mutex<(i16, i16)>>,
}
impl RetroCore for Witness {
    fn set_analog(&mut self, x: i16, y: i16) {
        *self.stick.lock().unwrap() = (x, y);
    }
    fn load(&mut self, _: &Path) -> Result<(), CoreError> {
        Ok(())
    }
    fn run_frame(&mut self, _: ButtonMask) {}
    fn reset(&mut self) {
        self.resets.fetch_add(1, Ordering::Relaxed);
    }
    fn set_touch(&mut self, at: Option<(u8, u8)>) {
        *self.touch.lock().unwrap() = at;
    }
    fn set_lid(&mut self, shut: bool) {
        self.lid.store(shut, Ordering::Relaxed);
    }
    fn set_throttle(&mut self, throttle: slot_retro::Throttle) {
        *self.throttle.lock().unwrap() = throttle;
    }
    fn takes_xy(&self) -> bool {
        true
    }
    fn video_xrgb8888(&self) -> &[u8] {
        &[]
    }
    fn take_audio(&mut self) -> Vec<i16> {
        vec![]
    }
    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        Ok(vec![])
    }
    fn unserialize(&mut self, _: &[u8]) -> Result<(), CoreError> {
        Ok(())
    }
    fn save_ram(&self) -> Option<Vec<u8>> {
        None
    }
    fn load_save_ram(&mut self, _: &[u8]) -> Result<(), CoreError> {
        Ok(())
    }
    fn av_info(&self) -> AvInfo {
        AvInfo {
            fps: 60.0,
            sample_rate: 48000.0,
        }
    }
}

#[test]
fn the_tracker_passes_reset_touch_the_lid_and_x_and_y_through_to_the_core() {
    let (controls, _controls_rx) = mpsc::channel();
    let (frames, _frames_rx) = mpsc::sync_channel(QUEUE_SIZE);
    let (_, notices) = mpsc::channel();
    let service = Service {
        controls,
        frames,
        notices,
        enabled: Arc::new(AtomicBool::new(true)),
        current: Arc::new(AtomicU64::new(0)),
        tracking: Arc::new(AtomicU64::new(0)),
        flushing: AtomicBool::new(false),
        flushed: Arc::new(AtomicBool::new(false)),
        status: Arc::new(Status::default()),
    };
    let witness = Witness::default();
    let (resets, touch, lid, throttle, stick) = (
        witness.resets.clone(),
        witness.touch.clone(),
        witness.lid.clone(),
        witness.throttle.clone(),
        witness.stick.clone(),
    );
    let mut core = service.wrap(Box::new(witness));
    // A reset the tracker swallowed made the Reset shortcut do nothing with achievements on,
    // and X and Y left as turbo buttons took PokeDaisy's companion and quick menu away.
    core.reset();
    assert_eq!(resets.load(Ordering::Relaxed), 1);
    assert!(core.takes_xy());
    core.set_touch(Some((3, 4)));
    assert_eq!(*touch.lock().unwrap(), Some((3, 4)));
    core.set_lid(true);
    assert!(lid.load(Ordering::Relaxed));
    // PokeDaisy asks whether it's being fast forwarded or rewound.
    core.set_throttle(slot_retro::Throttle::Rewinding);
    assert_eq!(*throttle.lock().unwrap(), slot_retro::Throttle::Rewinding);
    // An N64 game with a set had no stick: the tracker swallowed it.
    core.set_analog(-12000, 30000);
    assert_eq!(*stick.lock().unwrap(), (-12000, 30000));
}

#[test]
fn a_game_is_beaten_by_its_progression_and_a_win_and_mastered_by_everything() {
    let typed = |id, kind: &str| Achievement {
        id,
        kind: kind.into(),
        ..achievement("0xH000000=1")
    };
    let mut g = game();
    g.achievements = vec![
        typed(1, "progression"),
        typed(2, "progression"),
        typed(3, "win_condition"),
        typed(4, "win_condition"),
        typed(5, "missable"),
        typed(6, ""),
    ];
    let with = |ids: &[u32]| {
        let ids = ids.to_vec();
        Award::of(&g, move |id| ids.contains(&id))
    };
    assert_eq!(with(&[]), None);
    // Every progression achievement but no win yet.
    assert_eq!(with(&[1, 2, 5, 6]), None);
    // A win without all the progression doesn't beat it.
    assert_eq!(with(&[1, 3]), None);
    // All the progression and any one win.
    assert_eq!(with(&[1, 2, 4]), Some(Award::Beaten));
    assert_eq!(with(&[1, 2, 3, 4, 5, 6]), Some(Award::Mastered));
    // Progression only, as in a game played in any order: all of it beats the game.
    g.achievements.retain(|a| a.kind != "win_condition");
    assert_eq!(Award::of(&g, |id| id <= 2), Some(Award::Beaten));
    // An untyped set (most from before 2023) can be mastered but never beaten.
    g.achievements.iter_mut().for_each(|a| a.kind.clear());
    assert_eq!(Award::of(&g, |id| id <= 2), None);
    assert_eq!(Award::of(&g, |_| true), Some(Award::Mastered));
    // Notices and unofficial achievements never count.
    g.achievements
        .push(notice(101000001, "Warning: Unknown Emulator"));
    g.achievements.push(Achievement {
        id: 9,
        flags: 5,
        ..achievement("0")
    });
    assert_eq!(Award::of(&g, |id| id < 9), Some(Award::Mastered));
}

#[test]
fn awards_follow_the_cached_set_and_the_unlocks_on_the_card() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Typed.gba");
    std::fs::write(&rom, b"typed ROM").unwrap();
    let mut store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    let mut g = game();
    g.achievements = vec![
        Achievement {
            id: 1,
            kind: "progression".into(),
            ..achievement("0")
        },
        Achievement {
            id: 2,
            kind: "win_condition".into(),
            ..achievement("0")
        },
        Achievement {
            id: 3,
            ..achievement("0")
        },
    ];
    let online: std::collections::BTreeSet<u32> = [1].into();
    storage::write(&store.dir.join(format!("{hash}.json")), &(&g, online)).unwrap();
    library::checked(&store.dir, &rom, 1, true);
    assert!(library::awards(&store.dir).is_empty());
    // Earned on the handheld: the award is worked out again.
    store
        .record(storage::Unlock {
            id: 2,
            hash: hash.clone(),
            earned_at: 1,
            synced: false,
        })
        .unwrap();
    assert_eq!(library::awards(&store.dir).get(&rom), Some(&Award::Beaten));
    store
        .record(storage::Unlock {
            id: 3,
            hash: hash.clone(),
            earned_at: 2,
            synced: false,
        })
        .unwrap();
    assert_eq!(
        library::awards(&store.dir).get(&rom),
        Some(&Award::Mastered)
    );
}

#[test]
fn a_set_saved_without_types_is_fetched_again_once() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Old.gba");
    std::fs::write(&rom, b"unopened ROM").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    let store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    // As a slotPlus before 3.2 saved it: no types.
    let old = Game {
        typed: false,
        ..game()
    };
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(&old, std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let report = service.scan_report();
    assert_eq!((report.new, report.already), (0, 1));
    assert!(requests.try_iter().any(|c| c == "gameid"));
    let (saved, _): (Game, std::collections::BTreeSet<u32>) =
        storage::read(&store.dir.join(format!("{hash}.json"))).unwrap();
    assert!(saved.typed);
    // Now typed: the next scan counts it from the card.
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    assert!(!requests.try_iter().any(|c| c == "gameid"));
}

#[test]
fn earned_between_lists_the_months_achievements_with_their_games() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Month.gba");
    std::fs::write(&rom, b"month ROM").unwrap();
    let mut store = Store::open(root.path(), "Player").unwrap();
    let hash = library::hash(&store.dir, &rom).unwrap();
    let mut g = game();
    g.title = "Month Quest".into();
    g.achievements = vec![
        Achievement {
            id: 1,
            title: "First".into(),
            points: 5,
            ..achievement("0")
        },
        Achievement {
            id: 2,
            title: "Second".into(),
            points: 10,
            ..achievement("0")
        },
    ];
    storage::write(
        &store.dir.join(format!("{hash}.json")),
        &(&g, std::collections::BTreeSet::<u32>::new()),
    )
    .unwrap();
    for (id, at) in [(2, 2_000), (1, 1_000)] {
        store
            .record(storage::Unlock {
                id,
                hash: hash.clone(),
                earned_at: at,
                synced: false,
            })
            .unwrap();
    }
    let all = crate::earned_between(root.path(), 0, 3_000);
    let titles: Vec<_> = all
        .iter()
        .map(|e| (e.game.as_str(), e.title.as_str(), e.points))
        .collect();
    assert_eq!(
        titles,
        [("Month Quest", "First", 5), ("Month Quest", "Second", 10)]
    );
    assert_eq!(crate::earned_between(root.path(), 1_500, 3_000).len(), 1);
    assert!(crate::earned_between(root.path(), 3_000, 4_000).is_empty());
}

/// slotPlus 3.3: a game that has just arrived gets its set and badges quietly, with no
/// Download Achievement Sets run; something that isn't a tracked ROM asks nothing.
#[test]
fn an_arrived_game_gets_its_set_quietly_and_a_stray_file_asks_nothing() {
    let root = configured();
    let rom = root.path().join("Games/GBA/New.gba");
    let stray = root.path().join("Games/GBA/notes.txt");
    std::fs::write(&rom, b"arrived").unwrap();
    std::fs::write(&stray, b"not a game").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.fetch_arrivals([stray.clone(), rom.clone(), rom.clone()]);
    assert_eq!(service.arrivals_waiting(), 2, "each game once");
    wait_for(|| service.achievement_sets().1.contains(&rom));
    wait_for(|| service.arrivals_waiting() == 0);
    let asked: Vec<String> = requests.try_iter().collect();
    assert_eq!(
        asked.iter().filter(|r| *r == "gameid").count(),
        1,
        "only the game was looked up: {asked:?}"
    );
    // slotPlus 3.4: the set only; its badges come while it's played.
    assert!(!asked.iter().any(|r| r.starts_with("badge:")), "{asked:?}");
    assert_eq!(service.scan_report().state, ScanState::Idle, "no scan shown");
    let store = Store::open(root.path(), "Player").unwrap();
    wait_for(|| !store.dir.join(crate::scan::ARRIVALS_FILE).exists());
}

/// slotPlus 3.3: games still waiting when the handheld went off are fetched next time.
#[test]
fn arrivals_left_waiting_are_fetched_after_a_restart() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Later.gba");
    std::fs::write(&rom, b"later").unwrap();
    let store = Store::open(root.path(), "Player").unwrap();
    crate::scan::write_arrivals(&store.dir, std::slice::from_ref(&rom));
    assert_eq!(crate::scan::read_arrivals(&store.dir), [rom.clone()]);
    let (calls, _) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    wait_for(|| service.achievement_sets().1.contains(&rom));
    wait_for(|| !store.dir.join(crate::scan::ARRIVALS_FILE).exists());
}

/// slotPlus 3.3: with no network, an arrived game stays queued, on the card too.
#[test]
fn an_arrival_waits_for_the_network() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Offline.gba");
    std::fs::write(&rom, b"offline").unwrap();
    let service = Service::start_with(root.path().into(), Offline);
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.fetch_arrivals([rom.clone()]);
    let store = Store::open(root.path(), "Player").unwrap();
    wait_for(|| store.dir.join(crate::scan::ARRIVALS_FILE).exists());
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(service.arrivals_waiting(), 1);
    assert_eq!(crate::scan::read_arrivals(&store.dir), [rom]);
}

/// slotPlus (GKD): N64 games get their sets, both when they arrive and from Download
/// Achievement Sets: the shelf is scanned where it is offered, the set is looked up by the
/// ROM's hash in .z64 order (here a byte-swapped .v64 dump), and console 2's set is kept.
#[test]
#[ignore = "N64 achievements are off for now (N64_ACHIEVEMENTS)"]
fn n64_games_get_their_sets_on_arrival_and_from_a_scan() {
    struct N64Server {
        calls: mpsc::Sender<String>,
    }
    impl network::Transport for N64Server {
        fn badge(&mut self, _name: &str) -> Result<Vec<u8>, network::Failure> {
            Ok(badge_png())
        }
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            let field = |k: &str| fields.iter().find(|(f, _)| *f == k).map(|(_, v)| v.clone());
            let request = field("r").unwrap();
            let _ = self.calls.send(match request.as_str() {
                "gameid" => format!("gameid:{}", field("m").unwrap()),
                other => other.into(),
            });
            Ok(match request.as_str() {
                "login2" => json!({"Success":true,"User":"Player","Token":"fixture-token"}),
                "gameid" => json!({"Success":true,"GameID":1}),
                "patch" => json!({"Success":true,"PatchData":Game { console: 2, ..game() }}),
                "unlocks" => json!({"Success":true,"UserUnlocks":[]}),
                other => panic!("unexpected API {other}"),
            })
        }
    }
    slot_store::set_home_consoles(true);
    let root = configured();
    let n64 = root.path().join("Games/N64");
    std::fs::create_dir_all(&n64).unwrap();
    let mut z64 = vec![0x80u8, 0x37, 0x12, 0x40];
    z64.extend((0..4096u32).map(|i| (i * 31) as u8));
    let v64: Vec<u8> = z64.chunks(2).flat_map(|p| [p[1], p[0]]).collect();
    let rom = n64.join("Kart.v64");
    std::fs::write(&rom, &v64).unwrap();
    let want = format!("{:x}", md5::compute(&z64));

    // Download Achievement Sets walks the N64 shelf.
    let systems: Vec<_> = library::roms(root.path()).into_iter().map(|(p, _)| p).collect();
    assert_eq!(systems, [slot_store::Platform::N64]);
    assert!(scan::tracked(root.path(), &rom));

    // And a game that has just arrived is fetched quietly, by its .z64 hash.
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), N64Server { calls });
    wait_for(|| service.enabled.load(Ordering::Acquire));
    service.fetch_arrivals([rom.clone()]);
    wait_for(|| service.achievement_sets().1.contains(&rom));
    let asked: Vec<String> = requests.try_iter().collect();
    assert!(asked.contains(&format!("gameid:{want}")), "{asked:?}");
    let store = Store::open(root.path(), "Player").unwrap();
    let (kept, _) =
        storage::read::<(Game, std::collections::BTreeSet<u32>)>(&store.dir.join(format!("{want}.json")))
            .unwrap();
    assert_eq!(kept.console, 2);
    assert!(kept.supported_console());
}

/// slotPlus (GKD): an N64 snapshot holds only the blocks its set reads. A frame that reads a
/// block not copied yet counts for nothing (its bytes would be an older frame's) and marks
/// the block, which is copied from then on.
#[test]
fn an_n64_frame_reading_a_block_not_copied_yet_counts_for_nothing_and_marks_it() {
    let mut runtime = runtime::Runtime::new().unwrap();
    // 0x50010 is in block 5 (64 KB blocks).
    assert!(runtime.activate(4, "0xH050010=1"));
    let valid = AchievementMemory::new([0..slot_retro::N64_ACHIEVEMENT_RAM_SIZE]);
    let mut ram = vec![0; slot_retro::N64_ACHIEVEMENT_RAM_SIZE];
    ram[0x50010] = 1;
    let mut read = [0u64; 2];
    assert!(runtime.frame_in(&ram, &valid, Some(&[0, 0]), &mut read).is_empty());
    assert_eq!(read, [1 << 5, 0]);
    // Copied from now on: a trigger arms on seeing its condition false, then fires.
    let mut read = [0u64; 2];
    ram[0x50010] = 0;
    assert!(runtime.frame_in(&ram, &valid, Some(&[1 << 5, 0]), &mut read).is_empty());
    ram[0x50010] = 1;
    assert_eq!(runtime.frame_in(&ram, &valid, Some(&[1 << 5, 0]), &mut read), &[4]);
}

/// slotPlus (GKD): with N64 achievements off, an N64 game is not one sets are looked for,
/// and an N64 set on the card doesn't count.
#[test]
fn n64_achievements_stay_off_until_switched_on() {
    assert!(!crate::N64_ACHIEVEMENTS);
    assert!(!crate::library::tracking(slot_store::Platform::N64));
    assert!(crate::library::tracking(slot_store::Platform::Snes));
}

/// slotPlus (GKD): an N64 game whose set was found before N64 achievements went off shows
/// no trophy on the shelf; a SNES game beside it still does.
#[test]
fn an_n64_set_found_earlier_shows_no_trophy_while_n64_achievements_are_off() {
    slot_store::set_home_consoles(true);
    let root = configured();
    let store = Store::open(root.path(), "Player").unwrap();
    let mut roms = Vec::new();
    for (dir, name) in [("N64", "Race.z64"), ("SNES", "Kart.sfc")] {
        let folder = root.path().join("Games").join(dir);
        std::fs::create_dir_all(&folder).unwrap();
        let rom = folder.join(name);
        std::fs::write(&rom, name.as_bytes()).unwrap();
        let hash = library::hash(&store.dir, &rom).unwrap();
        let online: std::collections::BTreeSet<u32> = [1].into();
        storage::write(&store.dir.join(format!("{hash}.json")), &(&game(), online)).unwrap();
        library::checked(&store.dir, &rom, 1, true);
        roms.push(rom);
    }
    let sets = library::with_sets(&store.dir);
    assert!(!sets.contains(&roms[0]), "the N64 game has no trophy");
    assert!(sets.contains(&roms[1]), "the SNES game keeps its trophy");
}

/// slotPlus (GKD): the Master System, Genesis and 32X are tracked, each from its own folder
/// (32X games sit on the Genesis shelf but are scanned from Games/32X), hashed whole, under
/// RetroAchievements' console numbers.
#[test]
fn the_sega_systems_are_scanned_from_their_own_folders() {
    slot_store::set_home_consoles(true);
    let root = configured();
    for (dir, name) in [("SMS", "Forest.sms"), ("Genesis", "Dash.md"), ("32X", "Rally.32x")] {
        let folder = root.path().join("Games").join(dir);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name), [dir.len() as u8; 512]).unwrap();
    }
    // A 32X game left in the Genesis folder isn't one the Genesis folder holds.
    std::fs::write(root.path().join("Games/Genesis/Stray.32x"), [1u8; 512]).unwrap();
    let found = library::roms(root.path());
    let systems: Vec<_> = found.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        systems,
        [slot_store::Platform::Sms, slot_store::Platform::Md, slot_store::Platform::Sega32x]
    );
    let names: Vec<Vec<String>> = found
        .iter()
        .map(|(_, paths)| {
            paths
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        })
        .collect();
    assert_eq!(names, [["Forest.sms"], ["Dash.md"], ["Rally.32x"]]);
    assert!(crate::scan::tracked(root.path(), &root.path().join("Games/32X/Rally.32x")));
    assert!(!crate::scan::tracked(root.path(), &root.path().join("Games/Genesis/Stray.32x")));
    let rom = root.path().join("Games/Genesis/Dash.md");
    let want = format!("{:x}", md5::compute(std::fs::read(&rom).unwrap()));
    assert_eq!(library::content_hash(&rom).unwrap(), want);
    assert_eq!(library::console_of(slot_store::Platform::Md), 1);
    assert_eq!(library::console_of(slot_store::Platform::Sega32x), 10);
    assert_eq!(library::console_of(slot_store::Platform::Sms), 11);
    for console in [1, 10, 11] {
        assert!(Game { console, ..game() }.supported_console(), "{console}");
    }
}

/// slotPlus 3.4: a game's badges are fetched while it's played, the first time, and Wi-Fi is
/// wanted only until they're on the card.
#[test]
fn a_games_badges_come_while_it_is_played() {
    let root = configured();
    let rom = root.path().join("Games/GBA/Unopened.gba");
    std::fs::write(&rom, b"unopened ROM").unwrap();
    let (calls, requests) = mpsc::channel();
    let service = Service::start_with(root.path().into(), Server { calls });
    let store = Store::open(root.path(), "Player").unwrap();
    wait_for(|| service.sync_status() == SyncStatus::Ready);
    service.start_scan();
    wait_for(|| service.scan_report().state == ScanState::Done);
    let badge = badges::path(&store.dir, "12345").unwrap();
    assert!(load_badge(&badge).is_none(), "not with the set");
    let _ = requests.try_iter().count();
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    wait_for(|| load_badge(&badge).is_some());
    wait_for(|| !service.badges_wanted());
    assert_eq!(load_badge(&badge).unwrap().rgba, [40, 120, 200, 255].repeat(4));
    let asked: Vec<String> = requests.try_iter().collect();
    assert!(asked.iter().any(|r| r == "badge:12345"), "{asked:?}");

    // Played again with them all on the card: nothing to fetch, Wi-Fi not wanted.
    drop(core);
    let mut core = service.wrap(Box::<TestCore>::default());
    core.load(&rom).unwrap();
    wait_for(|| service.take_set_ready());
    assert!(!service.badges_wanted());
    std::thread::sleep(Duration::from_millis(400));
    assert!(!requests.try_iter().any(|r| r.starts_with("badge")));
}

/// slotPlus 3.4.3: a password that isn't right is said so on Download Achievement Sets, and one
/// that is gets past a saved token that no longer works.
#[test]
fn a_scan_signs_in_with_the_password_once_the_saved_token_is_void() {
    struct Changed(Server, &'static str);
    impl network::Transport for Changed {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, network::Failure> {
            let field = |key: &str| fields.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str());
            if field("t") == Some("void-token") || field("p").is_some_and(|p| p != self.1) {
                return Err(network::Failure::Authentication);
            }
            self.0.call(fields)
        }
    }
    for (right, ends) in [("new-pass", ScanState::Done), ("other", ScanState::SignInFailed)] {
        let root = configured();
        std::fs::write(
            root.path().join("Config/retroachievements.toml"),
            "enabled = true\nusername = 'Player'\npassword = 'new-pass'\n",
        )
        .unwrap();
        let dir = Store::open(root.path(), "Player").unwrap().dir;
        storage::write(
            &dir.join("auth.json"),
            &Auth {
                username: "Player".into(),
                token: "void-token".into(),
            },
        )
        .unwrap();
        std::fs::write(root.path().join("Games/GBA/Game.gba"), b"a game").unwrap();
        let (calls, _) = mpsc::channel();
        let service = Service::start_with(root.path().into(), Changed(Server { calls }, right));
        wait_for(|| service.enabled.load(Ordering::Acquire));
        service.start_scan();
        wait_for(|| service.scan_report().state == ends);
    }
}
