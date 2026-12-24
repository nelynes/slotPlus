use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

pub const STAGING: &str = "System.new";
pub const MANIFEST: &str = ".manifest";
/// slotPlus 3.4: the version an update replaced, kept by the launcher until the next one.
pub const PREVIOUS: &str = "System.previous";
/// Starts of a new version that hasn't drawn its first frame yet (the launcher counts them).
pub const UNPROVEN: &str = "Cache/update.unproven";
/// Left by the launcher when a new version never started and it put the one before back.
pub const ROLLED_BACK: &str = "Cache/update.rolledback";

/// slotPlus 3.4: this version drew its first frame, so the launcher keeps it.
pub fn proven(root: &Path) {
    match std::fs::remove_file(root.join(UNPROVEN)) {
        Ok(()) => eprintln!("slot: update: the new version started"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => eprintln!("slot: update: {e}"),
    }
}

/// slotPlus 3.4: whether the launcher put this version back after an update that never
/// started; said once.
pub fn take_rolled_back(root: &Path) -> bool {
    std::fs::remove_file(root.join(ROLLED_BACK)).is_ok()
}
const REQUIRED: [&str; 5] = [
    "slot",
    "launch_frontend.sh",
    "mgba_libretro.so",
    "gpsp_libretro.so",
    "gambatte_libretro.so",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Slot,
    BaseOs,
    /// slotPlus (GKD): theycallmeboxy's BasedOS, the GKD's system, from its own releases.
    BasedOs,
}

impl Kind {
    pub fn index(self) -> usize {
        match self {
            Kind::Slot => 0,
            Kind::BaseOs => 1,
            Kind::BasedOs => 2,
        }
    }

    /// Whether it's the system slot runs on, which a restart puts in, and not slot.
    pub fn is_system(self) -> bool {
        self != Kind::Slot
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub kind: Kind,
    pub running: String,
    pub version: String,
    pub url: String,
    pub sha256: [u8; 32],
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateFail {
    NoWifi,
    Offline,
    Clock,
    Download,
    Checksum,
    Bad,
    Space,
    Rejected(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    H700,
    RgDsPlus,
}

impl Device {
    pub fn of_target(target: &str) -> Device {
        match target {
            "rgdsplus" => Device::RgDsPlus,
            _ => Device::H700,
        }
    }

    #[allow(dead_code)] // slotPlus picks its zip by edition
    fn zip_suffix(self) -> &'static str {
        match self {
            Device::H700 => "h700",
            Device::RgDsPlus => "rgdsplus",
        }
    }
}

/// slotPlus: the release is slotPlus's, with one zip for each edition, and this build takes
/// its own edition's (`crate::edition`). `device` is Slot's; slotPlus ships only the H700.
pub fn parse_release(json: &str, _device: Device) -> Result<Release, UpdateFail> {
    parse_edition(json, crate::edition::KEY, crate::edition::ZIPS)
}

/// slotPlus: the other edition's zip on the same release, to switch to.
pub fn parse_other_edition(json: &str) -> Option<Release> {
    if !crate::edition::OFFERS_OTHER {
        return None;
    }
    parse_edition(json, crate::edition::OTHER_KEY, crate::edition::OTHER_ZIPS).ok()
}

fn parse_edition(json: &str, key: &str, zips: [&str; 2]) -> Result<Release, UpdateFail> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| UpdateFail::Bad)?;
    let stable = &v["stable"];
    let version = stable["version"]
        .as_str()
        .ok_or(UpdateFail::Bad)?
        .to_string();
    let tag = stable["tag"].as_str().ok_or(UpdateFail::Bad)?;
    if tag != format!("v{version}") {
        return Err(UpdateFail::Bad);
    }
    let ours = &stable[key];
    let zip = ours["zip"].as_str().ok_or(UpdateFail::Bad)?;
    if !zips.contains(&zip) {
        return Err(UpdateFail::Bad);
    }
    let size = ours["size"].as_u64().ok_or(UpdateFail::Bad)?;
    let sha256 = ours["sha256"]
        .as_str()
        .and_then(hex32)
        .ok_or(UpdateFail::Bad)?;
    Ok(Release {
        kind: Kind::Slot,
        running: String::new(),
        url: format!("{RELEASES}/{tag}/{zip}"),
        version,
        sha256,
        size,
    })
}

pub fn parse_baseos(json: &str, target: &str, running: &str) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let baseos = &v["baseos"];
    let version = baseos["version"].as_str()?;
    let tag = baseos["tag"].as_str()?;
    let file = &baseos["files"][target];
    let name = file["name"].as_str()?;
    if !plain(version) || name != format!("baseos-{target}-{version}.bosupd") {
        return None;
    }
    Some(Release {
        kind: Kind::BaseOs,
        running: running.to_string(),
        version: version.to_string(),
        url: format!("{BASEOS_RELEASES}/{tag}/{name}"),
        sha256: file["sha256"].as_str().and_then(hex32)?,
        size: file["size"].as_u64()?,
    })
}

/// slotPlus (GKD): the newest full release of BasedOS with an update for `target`, from GitHub's
/// list of releases. Previews (GitHub's pre-releases) and drafts are left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasedOsRelease {
    pub version: String,
    pub name: String,
    pub url: String,
    pub size: u64,
    /// The release's own list of SHA-256 sums, which goes before GitHub's digest.
    pub sums: Option<String>,
    pub digest: Option<[u8; 32]>,
}

pub fn parse_basedos(json: &str, target: &str) -> Result<Option<BasedOsRelease>, UpdateFail> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| UpdateFail::Bad)?;
    let mut newest: Option<BasedOsRelease> = None;
    for release in v.as_array().ok_or(UpdateFail::Bad)? {
        let Some(found) = basedos_release(release, target) else {
            continue;
        };
        if newest
            .as_ref()
            .is_none_or(|n| basedos_newer(&found.version, &n.version))
        {
            newest = Some(found);
        }
    }
    Ok(newest)
}

fn basedos_release(v: &serde_json::Value, target: &str) -> Option<BasedOsRelease> {
    if v["draft"].as_bool()? || v["prerelease"].as_bool()? {
        return None;
    }
    let tag = v["tag_name"].as_str()?;
    let version = tag.strip_prefix('v')?;
    basedos_version(version)?;
    let assets = v["assets"].as_array()?;
    let prefix = format!("basedos-{target}-");
    let asset = assets.iter().find(|a| {
        a["name"]
            .as_str()
            .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".based") && file_safe(n))
    })?;
    let name = asset["name"].as_str()?;
    Some(BasedOsRelease {
        version: version.to_string(),
        name: name.to_string(),
        url: format!("{BASEDOS_RELEASES}/{tag}/{name}"),
        size: asset["size"].as_u64().filter(|&n| n > 0)?,
        sums: assets
            .iter()
            .any(|a| a["name"].as_str() == Some(BASEDOS_SUMS))
            .then(|| format!("{BASEDOS_RELEASES}/{tag}/{BASEDOS_SUMS}")),
        digest: asset["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .and_then(hex32),
    })
}

/// What came from the network names a file on the card, so nothing in it may lead elsewhere.
fn file_safe(name: &str) -> bool {
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// `name`'s line in a `SHA256SUMS`.
pub fn sum_of(sums: &str, name: &str) -> Option<[u8; 32]> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(' ')?;
        (file.trim_start_matches([' ', '*']).trim_end() == name).then(|| hex32(sum))?
    })
}

/// A BasedOS version: its numbers, and the parts of its preview suffix (`pre.8`), if any.
fn basedos_version(v: &str) -> Option<(Vec<u64>, Option<Vec<&str>>)> {
    let (numbers, suffix) = match v.split_once('-') {
        Some((n, s)) => (n, Some(s)),
        None => (v, None),
    };
    let numbers = numbers
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<Vec<u64>>>()?;
    let suffix = match suffix {
        Some(s) if s.is_empty() || !file_safe(s) => return None,
        s => s.map(|s| s.split('.').collect()),
    };
    Some((numbers, suffix))
}

/// BasedOS's own order (`version_newer` in its basedos-update): a preview is older than the
/// release it leads to, and pre.10 is newer than pre.9.
pub fn basedos_newer(release: &str, running: &str) -> bool {
    use std::cmp::Ordering;
    let (Some((mut a, a_pre)), Some((mut b, b_pre))) =
        (basedos_version(release), basedos_version(running))
    else {
        return false;
    };
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    let part = |x: &&str, y: &&str| match (x.parse::<u64>(), y.parse::<u64>()) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        _ => x.cmp(y),
    };
    let pre = || match (&a_pre, &b_pre) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => a
            .iter()
            .zip(b)
            .map(|(x, y)| part(x, y))
            .find(|o| o.is_ne())
            .unwrap_or(a.len().cmp(&b.len())),
    };
    a.cmp(&b).then_with(pre).is_gt()
}

/// The release a BasedOS build comes from: `v0.0.1-pre.9-9-g62e8ebf-dirty` is 0.0.1-pre.9. The
/// version alone won't do, as every 0.0.1 preview calls itself 0.0.1.
pub fn basedos_running(build: Option<&str>, version: Option<&str>) -> Option<String> {
    let from_build = build.and_then(|b| {
        let b = b.strip_prefix('v')?;
        let b = b.split("-dirty").next()?;
        let parts: Vec<&str> = b.split('-').collect();
        let commit = parts.iter().rposition(|p| {
            p.strip_prefix('g')
                .is_some_and(|h| h.len() >= 7 && h.bytes().all(|c| c.is_ascii_hexdigit()))
        });
        let base = match commit {
            Some(i) if i >= 2 => parts[..i - 1].join("-"),
            _ => b.to_string(),
        };
        basedos_version(&base).is_some().then_some(base)
    });
    from_build.or_else(|| version.map(str::to_string))
}

pub fn plain(v: &str) -> bool {
    parts(v).is_some_and(|p| p.len() == 3)
}

fn hex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

/// A version's numbers in order. From 3.4.2 slotPlus's are its own alone. Until then they
/// carried Slot's first: `1.16.0-plus3.4.1` is 1, 16, 0, 3, 4, 1, so 3.4.2 is newer. Every
/// card out there reads versions this way, so one must stay numbers and dots.
fn parts(v: &str) -> Option<Vec<u64>> {
    v.replacen("-plus", ".", 1)
        .split('.')
        .map(|p| p.parse().ok())
        .collect()
}

pub fn newer(release: &str, running: &str) -> bool {
    match (parts(release), parts(running)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

pub fn verify(bytes: &[u8], release: &Release) -> Result<(), UpdateFail> {
    let got: [u8; 32] = Sha256::digest(bytes).into();
    match got == release.sha256 {
        true => Ok(()),
        false => Err(UpdateFail::Checksum),
    }
}

pub fn stage(root: &Path, zip: &[u8]) -> Result<(), UpdateFail> {
    let dir = root.join(STAGING);
    let _ = std::fs::remove_dir_all(&dir);
    let result = unpack(&dir, zip);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&dir);
    }
    result
}

fn unpack(dir: &Path, zip: &[u8]) -> Result<(), UpdateFail> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).map_err(|_| UpdateFail::Bad)?;
    let mut listed = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|_| UpdateFail::Bad)?;
        let rel = match system_path(entry.name())? {
            Some(rel) if !entry.is_dir() => rel,
            _ => continue,
        };
        let out = dir.join(&rel);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|_| UpdateFail::Bad)?;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|_| UpdateFail::Bad)?;
        std::fs::write(&out, bytes).map_err(|_| UpdateFail::Bad)?;
        listed.push(rel.to_string_lossy().replace('\\', "/"));
    }
    if REQUIRED.iter().any(|r| !listed.iter().any(|l| l == r)) {
        return Err(UpdateFail::Bad);
    }
    let mut manifest = listed.join("\n");
    manifest.push('\n');
    slot_store::atomic_write(&dir.join(MANIFEST), manifest.as_bytes()).map_err(|_| UpdateFail::Bad)
}

fn system_path(name: &str) -> Result<Option<PathBuf>, UpdateFail> {
    let path = Path::new(name);
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(UpdateFail::Bad);
    }
    let mut parts = path.components();
    let _top = parts.next();
    if parts.next().map(|c| c.as_os_str()) != Some("System".as_ref()) {
        return Ok(None);
    }
    let rel: PathBuf = parts.collect();
    Ok((!rel.as_os_str().is_empty()).then_some(rel))
}

pub fn clock_is_wrong(now_unix: u64) -> bool {
    build_day().is_some_and(|day| now_unix < day * 86_400)
}

fn build_day() -> Option<u64> {
    let mut it = env!("SLOT_BUILD_DATE")
        .split('-')
        .map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    u64::try_from(era * 146_097 + doe - 719_468).ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateJob {
    Check,
    Install(Release),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateEvent {
    Available(Vec<Release>),
    /// slotPlus: the other edition can be switched to. Sent before the check's answer.
    OtherEdition(Release),
    UpToDate,
    Progress(u64),
    Staged,
    Cancelled,
    Failed(UpdateFail),
}

const RUNNING: u8 = 0;
const CANCELLED: u8 = 1;
const COMMITTED: u8 = 2;

#[derive(Debug, Clone, Default)]
pub struct Ticket(Arc<AtomicU8>);

impl Ticket {
    pub fn cancel(&self) -> bool {
        self.swap(CANCELLED)
    }

    pub fn commit(&self) -> bool {
        self.swap(COMMITTED)
    }

    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst) == CANCELLED
    }

    pub fn settle(&self, event: UpdateEvent) -> UpdateEvent {
        match self.cancelled() {
            true => UpdateEvent::Cancelled,
            false => event,
        }
    }

    fn swap(&self, to: u8) -> bool {
        self.0
            .compare_exchange(RUNNING, to, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }
}

pub struct Stoppable<R> {
    inner: R,
    ticket: Ticket,
}

impl<R> Stoppable<R> {
    pub fn new(inner: R, ticket: Ticket) -> Self {
        Self { inner, ticket }
    }
}

impl<R: Read> Read for Stoppable<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.ticket.cancelled() {
            return Err(std::io::Error::other("cancelled"));
        }
        self.inner.read(buf)
    }
}

pub const WIFI_CONF: &str = "Config/wifi.conf";
// slotPlus updates from its own releases, never Slot's, which would replace it with Slot.
pub const LATEST: &str = "https://nelynes.github.io/slotPlus/versions.json";
/// slotPlus 3.4.3: where it is looked for next, in this order, for 4.0. GitHub Pages minds
/// capitals in an address.
pub const LATEST_NEXT: [&str; 2] = [
    "https://nelynes.github.io/shelfMade/versions.json",
    "https://nelynes.github.io/shelfmade/versions.json",
];
const RELEASES: &str = "https://github.com/nelynes/slotPlus/releases/download";
const BASEOS_RELEASES: &str = "https://github.com/pvaibhav/BaseOS/releases/download";
/// slotPlus (GKD): BasedOS's releases. The page holds previews too, and the newest full one has
/// to be on it.
pub const BASEDOS_LATEST: &str =
    "https://api.github.com/repos/theycallmeboxy/BasedOS/releases?per_page=50";
const BASEDOS_RELEASES: &str = "https://github.com/theycallmeboxy/BasedOS/releases/download";
const BASEDOS_SUMS: &str = "SHA256SUMS";

#[derive(Debug, Clone, Copy)]
pub struct Running<'a> {
    pub slot: &'a str,
    pub baseos: Option<(&'a str, &'a str)>,
}

pub fn parse_rssi(text: &str) -> Option<i32> {
    text.lines()
        .find_map(|line| line.strip_prefix("rssi:"))
        .and_then(|value| value.trim().parse().ok())
}

pub fn signal_bars(rssi: i32) -> u8 {
    match rssi {
        r if r >= -60 => 3,
        r if r >= -72 => 2,
        _ => 1,
    }
}

#[cfg(feature = "device")]
pub fn wifi_rssi() -> Option<i32> {
    parse_rssi(&std::fs::read_to_string("/proc/net/rtl8821cs/wlan0/rx_signal").ok()?)
}

#[cfg(not(feature = "device"))]
pub fn wifi_rssi() -> Option<i32> {
    None
}

pub fn wifi_conf(root: &Path) -> bool {
    root.join(WIFI_CONF).is_file() || host_wifi()
}

#[cfg(feature = "device")]
fn host_wifi() -> bool {
    false
}

#[cfg(not(feature = "device"))]
fn host_wifi() -> bool {
    std::env::var_os("SLOT_WIFI").is_some()
}

pub fn check_with(
    now_unix: u64,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
    running: Running,
) -> UpdateEvent {
    check_editions_with(now_unix, fetch, running).0
}

/// The check, and the other edition's build on the same release when there is one.
pub fn check_editions_with(
    now_unix: u64,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
    running: Running,
) -> (UpdateEvent, Option<Release>) {
    if clock_is_wrong(now_unix) {
        return (UpdateEvent::Failed(UpdateFail::Clock), None);
    }
    let body = match latest(fetch) {
        Ok(body) => body,
        Err(e) => return (UpdateEvent::Failed(e), None),
    };
    let other = parse_other_edition(&body).map(|r| Release {
        running: running.slot.to_string(),
        ..r
    });
    (check_body(&body, running), other)
}

/// The first of the addresses with a release to read. When none has one, what went wrong at the
/// first.
fn latest(
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
) -> Result<String, UpdateFail> {
    let mut read = |url: &str| {
        let body = String::from_utf8(fetch(url)?).map_err(|_| UpdateFail::Bad)?;
        // The device makes no difference to whether it can be read.
        parse_release(&body, Device::H700).map(|_| body)
    };
    let first = match read(LATEST) {
        // The clock is as wrong for the others.
        Err(e) if e != UpdateFail::Clock => e,
        done => return done,
    };
    LATEST_NEXT
        .iter()
        .find_map(|url| read(url).ok())
        .ok_or(first)
}

fn check_body(body: &str, running: Running) -> UpdateEvent {
    let device = Device::of_target(running.baseos.map_or("", |(target, _)| target));
    let slot = match parse_release(body, device) {
        Ok(r) => Release {
            running: running.slot.to_string(),
            ..r
        },
        Err(e) => return UpdateEvent::Failed(e),
    };
    let baseos = running
        .baseos
        .and_then(|(target, version)| parse_baseos(body, target, version));
    let offers: Vec<Release> = std::iter::once(slot)
        .chain(baseos)
        .filter(|r| newer(&r.version, &r.running))
        .collect();
    match offers.is_empty() {
        true => UpdateEvent::UpToDate,
        false => UpdateEvent::Available(offers),
    }
}

/// slotPlus (GKD): the check on the GKD, for BasedOS alone. slotPlus has no release for the GKD,
/// and the ones there are would put the RG SP family's build on it.
pub fn check_basedos_with(
    now_unix: u64,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
    target: &str,
    running: &str,
) -> UpdateEvent {
    if clock_is_wrong(now_unix) {
        return UpdateEvent::Failed(UpdateFail::Clock);
    }
    let mut text =
        |url: &str| fetch(url).and_then(|b| String::from_utf8(b).map_err(|_| UpdateFail::Bad));
    let found = match text(BASEDOS_LATEST).and_then(|body| parse_basedos(&body, target)) {
        Ok(Some(r)) if basedos_newer(&r.version, running) => r,
        Ok(_) => return UpdateEvent::UpToDate,
        Err(e) => return UpdateEvent::Failed(e),
    };
    let listed = found
        .sums
        .as_deref()
        .and_then(|url| text(url).ok())
        .and_then(|sums| sum_of(&sums, &found.name));
    match listed.or(found.digest) {
        Some(sha256) => UpdateEvent::Available(vec![Release {
            kind: Kind::BasedOs,
            running: running.to_string(),
            version: found.version,
            url: found.url,
            sha256,
            size: found.size,
        }]),
        None => UpdateEvent::Failed(UpdateFail::Bad),
    }
}

pub fn install_with(
    root: &Path,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
    release: &Release,
) -> UpdateEvent {
    let staged = fetch(&release.url)
        .and_then(|bytes| match bytes.len() as u64 == release.size {
            true => Ok(bytes),
            false => Err(UpdateFail::Download),
        })
        .and_then(|bytes| verify(&bytes, release).map(|()| bytes))
        .and_then(|bytes| stage(root, &bytes));
    match staged {
        Ok(()) => UpdateEvent::Staged,
        Err(e) => UpdateEvent::Failed(e),
    }
}

pub fn read_counted(
    reader: &mut dyn Read,
    limit: u64,
    report: &mut dyn FnMut(u64),
) -> Result<Vec<u8>, UpdateFail> {
    let mut body = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut chunk).map_err(|_| UpdateFail::Download)?;
        if n == 0 {
            return Ok(body);
        }
        body.extend_from_slice(&chunk[..n]);
        if body.len() as u64 > limit {
            return Err(UpdateFail::Download);
        }
        report(body.len() as u64);
    }
}

pub fn copy_counted(
    reader: &mut dyn Read,
    out: &mut dyn Write,
    limit: u64,
    report: &mut dyn FnMut(u64),
) -> Result<[u8; 32], UpdateFail> {
    let mut hash = Sha256::new();
    copy_into(reader, out, &mut hash, &mut 0, limit, report)?;
    Ok(hash.finalize().into())
}

pub fn fetch_ranged(
    open: &mut dyn FnMut(u64, u64) -> Result<Box<dyn Read>, UpdateFail>,
    size: u64,
    chunk: u64,
    out: &mut dyn Write,
    report: &mut dyn FnMut(u64),
) -> Result<[u8; 32], UpdateFail> {
    let mut hash = Sha256::new();
    let mut got = 0u64;
    while got < size {
        let to = (got + chunk).min(size) - 1;
        let mut body = open(got, to)?;
        copy_into(&mut body, out, &mut hash, &mut got, to + 1, report)?;
        if got != to + 1 {
            return Err(UpdateFail::Download);
        }
    }
    Ok(hash.finalize().into())
}

fn copy_into(
    reader: &mut dyn Read,
    out: &mut dyn Write,
    hash: &mut Sha256,
    got: &mut u64,
    limit: u64,
    report: &mut dyn FnMut(u64),
) -> Result<(), UpdateFail> {
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut chunk).map_err(|_| UpdateFail::Download)?;
        if n == 0 {
            return Ok(());
        }
        *got += n as u64;
        if *got > limit {
            return Err(UpdateFail::Download);
        }
        out.write_all(&chunk[..n])
            .map_err(|e| match e.raw_os_error() {
                Some(libc::ENOSPC) => UpdateFail::Space,
                _ => UpdateFail::Download,
            })?;
        hash.update(&chunk[..n]);
        report(*got);
    }
}

pub fn bosupd_name(release: &Release) -> String {
    release
        .url
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_string()
}

pub fn will_apply(status: &str, name: &str) -> Result<(), String> {
    let ours = format!("/{name}");
    let mut lines = status.lines().map(str::trim);
    lines.find(|l| {
        l.strip_prefix("payload:")
            .is_some_and(|p| p.trim().ends_with(&ours))
    });
    for line in lines.take_while(|l| !l.starts_with("payload:")) {
        if line.starts_with("WILL APPLY") {
            return Ok(());
        }
        for verdict in ["skipped:", "rejected:", "cannot apply:"] {
            if let Some(why) = line.strip_prefix(verdict) {
                return Err(why.trim().to_string());
            }
        }
    }
    Err("BaseOS did not see the update".to_string())
}

pub type FetchInto<'a> = dyn FnMut(&str, &mut dyn Write) -> Result<[u8; 32], UpdateFail> + 'a;

pub fn install_baseos_with(
    root: &Path,
    free: u64,
    fetch_into: &mut FetchInto<'_>,
    status: &mut dyn FnMut() -> Option<String>,
    release: &Release,
) -> UpdateEvent {
    if free < release.size {
        return UpdateEvent::Failed(UpdateFail::Space);
    }
    let name = bosupd_name(release);
    let done = root.join(&name);
    let part = root.join(format!("{name}.part"));
    let result = download_part(&part, fetch_into, release)
        .and_then(|()| std::fs::rename(&part, &done).map_err(|_| UpdateFail::Download))
        .and_then(|()| match status() {
            Some(text) => will_apply(&text, &name).map_err(UpdateFail::Rejected),
            None => Err(UpdateFail::Rejected("BaseOS did not see the update".into())),
        });
    match result {
        Ok(()) => UpdateEvent::Staged,
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            let _ = std::fs::remove_file(&done);
            UpdateEvent::Failed(e)
        }
    }
}

/// BasedOS's word on an update, from `basedos-update check`: `<path>|<build>|<new, old or no>|<why
/// not>`.
pub fn basedos_takes(line: &str) -> Result<(), String> {
    let mut fields = line.trim().splitn(4, '|').skip(2);
    match (fields.next(), fields.next()) {
        (Some("new"), _) => Ok(()),
        (Some("old"), _) => Err("It is not newer, or was installed before.".to_string()),
        (Some("no"), Some(why)) if !why.is_empty() => Err(format!("Reason: {why}.")),
        _ => Err("BasedOS could not read it.".to_string()),
    }
}

/// slotPlus (GKD): puts BasedOS's update at the root of the card and asks for it. BasedOS installs
/// it at the next start, once, and only when asked. `check` is what BasedOS says of the file;
/// `request` asks for it.
pub fn install_basedos_with(
    root: &Path,
    free: u64,
    fetch_into: &mut FetchInto<'_>,
    check: &mut dyn FnMut(&Path) -> Option<String>,
    request: &mut dyn FnMut() -> bool,
    release: &Release,
) -> UpdateEvent {
    if free < release.size {
        return UpdateEvent::Failed(UpdateFail::Space);
    }
    let name = bosupd_name(release);
    let done = root.join(&name);
    let part = root.join(format!("{name}.part"));
    let downloaded = download_part(&part, fetch_into, release)
        .and_then(|()| std::fs::rename(&part, &done).map_err(|_| UpdateFail::Download));
    if let Err(e) = downloaded {
        let _ = std::fs::remove_file(&part);
        return UpdateEvent::Failed(e);
    }
    let asked = basedos_takes(&check(&done).unwrap_or_default()).and_then(|()| match request() {
        true => Ok(()),
        false => Err("It could not be asked to install it.".to_string()),
    });
    match asked {
        Ok(()) => UpdateEvent::Staged,
        Err(why) => {
            eprintln!("slot: update: BasedOS refused {name}: {why}");
            let _ = std::fs::remove_file(&done);
            UpdateEvent::Failed(UpdateFail::Rejected(why))
        }
    }
}

/// slotPlus (GKD): downloads the power cut short. Whole updates stay: one can be on the card to
/// install by hand from BasedOS's own menu, older ones too.
pub fn clean_basedos(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("basedos-") && name.ends_with(".based.part") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn download_part(
    part: &Path,
    fetch_into: &mut FetchInto<'_>,
    release: &Release,
) -> Result<(), UpdateFail> {
    let mut file = std::fs::File::create(part).map_err(|_| UpdateFail::Download)?;
    let digest = fetch_into(&release.url, &mut file)?;
    file.sync_all().map_err(|_| UpdateFail::Download)?;
    let size = file.metadata().map_err(|_| UpdateFail::Download)?.len();
    if size != release.size {
        return Err(UpdateFail::Download);
    }
    match digest == release.sha256 {
        true => Ok(()),
        false => Err(UpdateFail::Checksum),
    }
}

pub fn clean_baseos(root: &Path, target: &str, running: &str) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let prefix = format!("baseos-{target}-");
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        let stale = match (
            rest.strip_suffix(".bosupd.part"),
            rest.strip_suffix(".bosupd"),
        ) {
            (Some(_), _) => true,
            (None, Some(version)) => plain(version) && !newer(version, running),
            _ => false,
        };
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

pub trait UpdateJobs: Send {
    fn ask(&mut self, job: UpdateJob);

    fn take(&mut self) -> Option<UpdateEvent>;

    fn cancel(&mut self) -> bool {
        false
    }
}

struct NoUpdates;

impl UpdateJobs for NoUpdates {
    fn ask(&mut self, _job: UpdateJob) {}

    fn take(&mut self) -> Option<UpdateEvent> {
        None
    }
}

pub fn no_update_jobs() -> Box<dyn UpdateJobs> {
    Box::new(NoUpdates)
}

struct UpdateQueue {
    jobs: Sender<(UpdateJob, Ticket)>,
    events: Receiver<UpdateEvent>,
    ticket: Ticket,
}

impl UpdateJobs for UpdateQueue {
    fn ask(&mut self, job: UpdateJob) {
        self.ticket = Ticket::default();
        let _ = self.jobs.send((job, self.ticket.clone()));
    }

    fn take(&mut self) -> Option<UpdateEvent> {
        self.events.try_recv().ok()
    }

    fn cancel(&mut self) -> bool {
        self.ticket.cancel()
    }
}

pub fn update_jobs(root: PathBuf) -> Box<dyn UpdateJobs> {
    let (jobs, rx) = channel::<(UpdateJob, Ticket)>();
    let (tx, events) = channel::<UpdateEvent>();
    std::thread::spawn(move || {
        for (job, ticket) in rx {
            if tx
                .send(ticket.settle(run(&root, &job, &ticket, &tx)))
                .is_err()
            {
                return;
            }
        }
    });
    Box::new(UpdateQueue {
        jobs,
        events,
        ticket: Ticket::default(),
    })
}

pub(crate) fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn run(root: &Path, job: &UpdateJob, ticket: &Ticket, tx: &Sender<UpdateEvent>) -> UpdateEvent {
    if clock_is_wrong(now_unix()) {
        return UpdateEvent::Failed(UpdateFail::Clock);
    }
    if let Err(e) = wait_online() {
        return UpdateEvent::Failed(e);
    }
    let event = match job {
        UpdateJob::Check if crate::baseos::is_gkd() => check_basedos_with(
            now_unix(),
            &mut |url| fetch(url, API_TIMEOUT, &mut |_| {}),
            crate::baseos::GKD_TARGET,
            &crate::baseos::basedos_running().unwrap_or_default(),
        ),
        UpdateJob::Check => {
            let target = crate::baseos::var("BASEOS_TARGET");
            let version = crate::baseos::var("BASEOS_VERSION");
            let (event, other) = check_editions_with(
                now_unix(),
                &mut |url| fetch(url, API_TIMEOUT, &mut |_| {}),
                Running {
                    slot: crate::build_info::Build::current().version,
                    baseos: target.as_deref().zip(version.as_deref()),
                },
            );
            if let Some(other) = other {
                let _ = tx.send(UpdateEvent::OtherEdition(other));
            }
            event
        }
        UpdateJob::Install(release) => {
            let mut report = |got| {
                let _ = tx.send(UpdateEvent::Progress(got));
            };
            match release.kind {
                Kind::Slot => install_with(
                    root,
                    &mut |url| {
                        fetch_until(url, UPDATE_TIMEOUT, ticket, &mut report)
                            .and_then(|bytes| committed(ticket, bytes))
                    },
                    release,
                ),
                Kind::BaseOs | Kind::BasedOs => {
                    let mut fetch_into = |url: &str, out: &mut dyn Write| {
                        fetch_ranged(
                            &mut |from, to| {
                                open_range(url, from, to).map(|r| {
                                    Box::new(Stoppable::new(r, ticket.clone())) as Box<dyn Read>
                                })
                            },
                            release.size,
                            RANGE_BYTES,
                            out,
                            &mut report,
                        )
                        .and_then(|digest| committed(ticket, digest))
                    };
                    let free = free_space(root);
                    match release.kind {
                        Kind::BasedOs => install_basedos_with(
                            root,
                            free,
                            &mut fetch_into,
                            &mut basedos_check,
                            &mut basedos_request,
                            release,
                        ),
                        _ => install_baseos_with(
                            root,
                            free,
                            &mut fetch_into,
                            &mut baseos_status,
                            release,
                        ),
                    }
                }
            }
        }
    };
    event
}

#[cfg(feature = "device")]
pub(crate) fn wait_online() -> Result<(), UpdateFail> {
    crate::wifi::wait_online(ONLINE_TIMEOUT)
}

#[cfg(feature = "device")]
fn baseos_status() -> Option<String> {
    let out = std::process::Command::new("baseos-update")
        .arg("status")
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(not(feature = "device"))]
fn baseos_status() -> Option<String> {
    None
}

fn basedos_check(payload: &Path) -> Option<String> {
    let out = std::process::Command::new("basedos-update")
        .arg("check")
        .arg(payload)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn basedos_request() -> bool {
    std::process::Command::new("basedos-update")
        .arg("request")
        .status()
        .is_ok_and(|s| s.success())
}

fn free_space(root: &Path) -> u64 {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(root.as_os_str().as_bytes()) else {
        return 0;
    };
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    match unsafe { libc::statvfs(path.as_ptr(), &mut st) } {
        0 => (st.f_bavail as u64).saturating_mul(st.f_frsize as u64),
        _ => 0,
    }
}

#[cfg(not(feature = "device"))]
pub(crate) fn wait_online() -> Result<(), UpdateFail> {
    Ok(())
}

pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(feature = "device")]
const ONLINE_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const API_TIMEOUT: Duration = Duration::from_secs(15);
pub(crate) const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);
// slotPlus 3.3.1: room for bigger zips, and for slower Wi-Fi. Until 3.3 an update had
// DOWNLOAD_TIMEOUT and 64 MiB, which cards on 3.3 and older keep: the release workflow
// keeps every zip under 64 MiB so those cards can still update.
pub(crate) const UPDATE_TIMEOUT: Duration = Duration::from_secs(600);
pub(crate) const DOWNLOAD_LIMIT: u64 = 256 * 1024 * 1024;
const RANGE_TIMEOUT: Duration = Duration::from_secs(90);
const RANGE_BYTES: u64 = 4 * 1024 * 1024;

fn committed<T>(ticket: &Ticket, value: T) -> Result<T, UpdateFail> {
    match ticket.commit() {
        true => Ok(value),
        false => Err(UpdateFail::Download),
    }
}

fn fetch_until(
    url: &str,
    timeout: Duration,
    ticket: &Ticket,
    report: &mut dyn FnMut(u64),
) -> Result<Vec<u8>, UpdateFail> {
    let body = open(url, timeout, DOWNLOAD_LIMIT)?;
    read_counted(
        &mut Stoppable::new(body, ticket.clone()),
        DOWNLOAD_LIMIT,
        report,
    )
}

pub(crate) fn fetch(
    url: &str,
    timeout: Duration,
    report: &mut dyn FnMut(u64),
) -> Result<Vec<u8>, UpdateFail> {
    let mut body = open(url, timeout, DOWNLOAD_LIMIT)?;
    read_counted(&mut body, DOWNLOAD_LIMIT, report)
}

fn open_range(url: &str, from: u64, to: u64) -> Result<impl Read, UpdateFail> {
    let response = agent(RANGE_TIMEOUT)
        .get(url)
        .header("Range", format!("bytes={from}-{to}"))
        .call()
        .map_err(|e| request_fail(&e))?;
    if response.status() != 206 {
        return Err(UpdateFail::Download);
    }
    Ok(response
        .into_body()
        .into_with_config()
        .limit(to - from + 2)
        .reader())
}

fn open(url: &str, timeout: Duration, limit: u64) -> Result<impl Read, UpdateFail> {
    let response = agent(timeout)
        .get(url)
        .call()
        .map_err(|e| request_fail(&e))?;
    Ok(response
        .into_body()
        .into_with_config()
        .limit(limit)
        .reader())
}

pub(crate) fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(timeout))
        .user_agent(format!(
            "slot/{}",
            crate::build_info::Build::current().version
        ))
        .build()
        .into()
}

pub(crate) fn request_fail(e: &ureq::Error) -> UpdateFail {
    let text = format!("{e:?}");
    match text.contains("Expired") || text.contains("NotValidYet") {
        true => UpdateFail::Clock,
        false => UpdateFail::Offline,
    }
}

/// slotPlus 3.4: what the shelf's own look for a newer version has found, kept on the card. While
/// Wi-Fi is up for something else, the shelf looks once a day; a newer version puts the blue dot on
/// Online and Check for Updates (till Check for Updates is opened) and is told in a toast, at most
/// once a day and three times for that version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notice {
    /// When it last looked, in seconds.
    pub checked: u64,
    /// The newest version found, or empty when up to date.
    pub version: String,
    /// How many times its toast has shown, and when it last did.
    pub toasts: u32,
    pub toasted: u64,
    /// Check for Updates was opened with this version out: its dot is cleared.
    pub seen: String,
}

pub const NOTICE: &str = "Cache/update_notice.txt";
/// How often it looks, and its toast shows.
pub const NOTICE_EVERY: u64 = 24 * 60 * 60;
pub const NOTICE_TOASTS: u32 = 3;

impl Notice {
    pub fn read(root: &Path) -> Notice {
        let text = std::fs::read_to_string(root.join(NOTICE)).unwrap_or_default();
        let mut n = Notice::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "checked" => n.checked = v.parse().unwrap_or(0),
                "version" => n.version = v.to_string(),
                "toasts" => n.toasts = v.parse().unwrap_or(0),
                "toasted" => n.toasted = v.parse().unwrap_or(0),
                "seen" => n.seen = v.to_string(),
                _ => {}
            }
        }
        n
    }

    pub fn write(&self, root: &Path) {
        let text = format!(
            "checked={}\nversion={}\ntoasts={}\ntoasted={}\nseen={}\n",
            self.checked, self.version, self.toasts, self.toasted, self.seen
        );
        let path = root.join(NOTICE);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, text);
    }

    /// Whether it's time to look again.
    pub fn due(&self, now: u64) -> bool {
        now.saturating_sub(self.checked) >= NOTICE_EVERY
    }

    /// A look found `version` out (newer than the running one): whether to show the toast now.
    pub fn found(&mut self, version: &str, now: u64) -> bool {
        if self.version != version {
            self.version = version.to_string();
            self.toasts = 0;
            self.toasted = 0;
        }
        let toast = self.toasts < NOTICE_TOASTS && now.saturating_sub(self.toasted) >= NOTICE_EVERY;
        if toast {
            self.toasts += 1;
            self.toasted = now;
        }
        toast
    }

    /// Up to date: nothing waits.
    pub fn up_to_date(&mut self) {
        self.version.clear();
        self.toasts = 0;
        self.toasted = 0;
    }

    /// Whether the dot shows: a newer version found, not the one running, and Check for Updates
    /// not yet opened for it.
    pub fn dot(&self, running: &str) -> bool {
        !self.version.is_empty() && self.version != running && self.seen != self.version
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    const DAY: u64 = NOTICE_EVERY;

    #[test]
    fn the_toast_shows_at_most_once_a_day_and_three_times_a_version() {
        let mut n = Notice::default();
        let t0 = 10 * DAY;
        assert!(n.found("v2", t0));
        assert!(!n.found("v2", t0 + DAY / 2), "not twice in a day");
        assert!(n.found("v2", t0 + DAY));
        assert!(n.found("v2", t0 + 2 * DAY));
        assert!(!n.found("v2", t0 + 3 * DAY), "three times at most");
        assert!(!n.found("v2", t0 + 9 * DAY));
        assert!(n.found("v3", t0 + 9 * DAY), "a newer version starts again");
    }

    #[test]
    fn the_dot_shows_till_check_for_updates_is_opened_or_the_update_is_in() {
        let mut n = Notice::default();
        assert!(!n.dot("v1"));
        n.found("v2", DAY);
        assert!(n.dot("v1"));
        assert!(!n.dot("v2"), "updated");
        n.seen = "v2".into();
        assert!(!n.dot("v1"), "opened");
        n.found("v3", 3 * DAY);
        assert!(n.dot("v1"), "back for a newer one");
        n.up_to_date();
        assert!(!n.dot("v1"));
    }

    #[test]
    fn it_is_kept_on_the_card() {
        let d = tempfile::tempdir().unwrap();
        let mut n = Notice::default();
        assert!(n.due(DAY));
        n.checked = 5;
        n.found("v2.1", DAY);
        n.seen = "v2.0".into();
        n.write(d.path());
        assert_eq!(Notice::read(d.path()), n);
        assert!(!n.due(5 + DAY - 1));
        assert!(n.due(5 + DAY));
    }
}
