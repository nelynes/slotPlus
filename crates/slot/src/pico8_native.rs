//! slotPlus 3.3: stepping aside for the player's own PICO-8, for Splore.
//!
//! On the H700 handhelds the Mali driver takes one program drawing at a time, and BaseOS starts
//! slot and starts it again when it stops, so slot doesn't run PICO-8 beside itself: it saves
//! everything, as it does before starting again for a TV, and then becomes
//! `System/pico8/run.sh` (the same process, so BaseOS sees nothing stop). The script runs PICO-8
//! with what it needs (the SDL2 slotPlus ships, its button layout, a `wget` that speaks HTTPS),
//! and this program again as `--pico8-guard`, which ends PICO-8 at Menu or power. Then the
//! script becomes slot again, which brings the carts played in Splore onto the shelf.

use std::path::Path;
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

use crate::app::HandOff;

/// The script slot becomes, on the card.
pub const RUN: &str = "System/pico8/run.sh";

/// Become the run script. Returns only if that fails, with why.
#[cfg(unix)]
pub fn hand_off(root: &Path, to: HandOff) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    let exe = match std::fs::read_link("/proc/self/exe") {
        Ok(exe) => exe,
        Err(e) => return e,
    };
    let (loader, slot) = how_started(&exe, std::env::args_os().next().map(Into::into));
    let (what, cart) = match &to {
        HandOff::Splore { fill: false } => ("splore", None),
        HandOff::Splore { fill: true } => ("splore-fill", None),
        HandOff::Cart { rom, fill: false } => ("cart", Some(rom)),
        HandOff::Cart { rom, fill: true } => ("cart-fill", Some(rom)),
    };
    close_on_exec();
    eprintln!("slot: becoming {RUN} for {what}");
    std::process::Command::new("/bin/sh")
        .arg(root.join(RUN))
        .arg(loader.unwrap_or_default())
        .arg(slot)
        .arg(root)
        .arg(what)
        .args(cart)
        .arg("--")
        .args(std::env::args_os().skip(1))
        .exec()
}

/// How this program was started: BaseOS runs slot through the dynamic loader
/// (`ld-linux-aarch64.so.1 /mnt/sdcard/System/slot`), so its `/proc/self/exe` is the loader and
/// slot itself is its first argument. The loader, if any, and slot's own path, to start slot
/// again the same way.
pub fn how_started(
    exe: &Path,
    argv0: Option<std::path::PathBuf>,
) -> (Option<std::path::PathBuf>, std::path::PathBuf) {
    let through_loader = exe
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with("ld-linux"));
    match (through_loader, argv0) {
        (true, Some(slot)) => {
            let slot = match slot.is_absolute() {
                true => slot,
                false => std::env::current_dir().unwrap_or_default().join(slot),
            };
            (Some(exe.to_path_buf()), slot)
        }
        _ => (None, exe.to_path_buf()),
    }
}

#[cfg(not(unix))]
pub fn hand_off(_root: &Path, _to: HandOff) -> std::io::Error {
    std::io::Error::other("only on the handheld")
}

/// Nothing slot has open goes on into the script and PICO-8: not the display, the GPU or the
/// sound card, which PICO-8 opens for itself.
#[cfg(unix)]
fn close_on_exec() {
    let Ok(fds) = std::fs::read_dir("/proc/self/fd") else {
        return;
    };
    let fds: Vec<i32> = fds
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .filter(|&fd| fd > 2)
        .collect();
    for fd in fds {
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags >= 0 {
                libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
            }
        }
    }
}

/// Back from PICO-8: count the time spent there as the play time of the cart it was for
/// (Splore, or one from the shelf), and bring the carts played in Splore onto the shelf. True
/// when the guard left word to power off.
pub fn came_back(root: &Path) -> bool {
    use slot_store::{pico8, Platform};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Some((seconds, stem)) = pico8::take_played(root, now) {
        let month = slot_store::play_log::month_key(now as i64);
        let _ = slot_store::play_log::update_play_log(root, |log| {
            log.add_play(Platform::Pico8, &stem, seconds, now);
            log.add_month(Platform::Pico8, &stem, &month, seconds);
        });
        eprintln!("slot: pico8: {stem}: {seconds} s played");
    }
    for name in slot_store::pico8::keep_splore_carts(root) {
        eprintln!("slot: splore: {name} onto the PICO-8 shelf");
    }
    std::fs::remove_file(THEN_OFF).is_ok()
}

/// What the guard does about a button, worked out apart from the handheld so it can be tested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardDo {
    /// Menu: end PICO-8, back to the shelf.
    End,
    /// Power tapped or the lid shut: PICO-8 stops where it is, the screen goes off and the
    /// handheld sleeps, as when slot dozes.
    Sleep,
    /// Power pressed or the lid opened while asleep: the screen on and PICO-8 going again.
    Wake,
    /// Power held, or asleep longer than slot lets a doze last: end PICO-8, and slot, once
    /// back, powers off.
    PowerOff,
    /// The volume moved (or was muted): the level to play at now, 0 when muted.
    Volume(u8),
}

/// The guard's state: asleep or not, and the volume as slot keeps it.
pub struct GuardWatch {
    pub asleep_at: Option<slot_input::Millis>,
    woke_on_press: bool,
    /// The lid does nothing while the picture is on a TV.
    pub on_tv: bool,
    pub level: u8,
    pub muted: bool,
    /// slotPlus 3.4: Kid Mode's volume limit, the most `level` goes to.
    pub cap: u8,
    /// How long a doze may last, as `doze_expired` reads it.
    pub doze_ms: slot_input::Millis,
}

impl GuardWatch {
    pub fn new(level: u8, muted: bool, doze_ms: slot_input::Millis) -> Self {
        GuardWatch {
            asleep_at: None,
            woke_on_press: false,
            on_tv: false,
            level,
            muted,
            cap: slot_store::VOLUME_MAX,
            doze_ms,
        }
    }

    /// The level PICO-8 plays at.
    pub fn output(&self) -> u8 {
        if self.muted {
            0
        } else {
            self.level.min(self.cap)
        }
    }

    /// slot's own gestures (Power, the lid and the volume keys, fed alone), as slot answers
    /// them, and Menu pressed.
    pub fn on(&mut self, action: slot_input::Action, now: slot_input::Millis) -> Option<GuardDo> {
        use slot_input::Action as A;
        const STEP: u8 = 5;
        let asleep = self.asleep_at.is_some();
        match action {
            A::PowerPress if asleep => {
                self.woke_on_press = true;
                self.wake()
            }
            A::PowerTap if std::mem::take(&mut self.woke_on_press) => None,
            A::PowerTap => self.sleep(now),
            A::PowerHold => Some(GuardDo::PowerOff),
            A::LidClose if !self.on_tv && !asleep => self.sleep(now),
            A::LidOpen if !self.on_tv && asleep => self.wake(),
            A::VolumeUp | A::VolumeDown | A::MuteToggle if asleep => None,
            A::MuteToggle => {
                self.muted = !self.muted;
                Some(GuardDo::Volume(self.output()))
            }
            A::VolumeUp => {
                self.muted = false;
                self.level = self.level.saturating_add(STEP).min(self.cap);
                Some(GuardDo::Volume(self.output()))
            }
            A::VolumeDown => {
                self.muted = false;
                self.level = self.level.saturating_sub(STEP);
                Some(GuardDo::Volume(self.output()))
            }
            _ => None,
        }
    }

    /// Menu pressed: back to the shelf, unless asleep.
    pub fn menu(&mut self) -> Option<GuardDo> {
        self.asleep_at.is_none().then_some(GuardDo::End)
    }

    /// Asleep longer than slot lets a doze last.
    pub fn expired(&self, now: slot_input::Millis) -> bool {
        self.asleep_at
            .is_some_and(|at| now.saturating_sub(at) >= self.doze_ms)
    }

    fn sleep(&mut self, now: slot_input::Millis) -> Option<GuardDo> {
        if self.asleep_at.is_some() {
            return None;
        }
        self.asleep_at = Some(now);
        Some(GuardDo::Sleep)
    }

    fn wake(&mut self) -> Option<GuardDo> {
        self.asleep_at.take().map(|_| GuardDo::Wake)
    }
}

/// Left by the guard for slot, once back, when the handheld is to power off: Power held while
/// PICO-8 ran, or a doze that lasted too long.
pub const THEN_OFF: &str = "/tmp/slot-pico8-power-off";

/// `slot --pico8-guard PID ROOT`: watch the buttons PICO-8 leaves alone while it runs, and
/// answer them as slot would: Menu ends PICO-8; Power or the lid sleeps and wakes the
/// handheld, holding Power turns it off; the volume keys set PICO-8's volume (through
/// `System/pico8/run.sh`'s softvol, `sound`), kept as slot's own.
#[cfg(unix)]
pub fn guard(pid: i32, root: &Path) {
    use slot_input::{Btn, Gestures, RawEvent};
    use slot_power::Platform;
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;

    let keymap = crate::input::evdev::Keymap::of_system();
    let nodes = keymap.pick_devices(Path::new("/dev/input"), Path::new("/sys/class/input"));
    let mut files: Vec<std::fs::File> = nodes
        .iter()
        .filter_map(|n| {
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(n)
                .ok()
        })
        .collect();
    eprintln!("slot: pico8 guard: watching {nodes:?}");
    let mut platform = slot_power::DevicePlatform::new(root.to_path_buf());
    let state = slot_store::read_slot_state(root);
    let headphones = platform.headphones();
    let (level, muted) = match headphones {
        true => (state.volume_hp, state.muted_hp),
        false => (state.volume, state.muted),
    };
    let doze_ms = match state.lid_off_min {
        Some(min) => min as slot_input::Millis * 60_000,
        None => crate::frontend::DOZE_TIMEOUT.as_millis() as slot_input::Millis,
    };
    let mut watch = GuardWatch::new(level, muted, doze_ms);
    watch.on_tv = std::env::var_os(crate::audio::HDMI_ENV).is_some();
    watch.cap = slot_store::volume_cap(&state);
    let mut gestures = Gestures::new();
    let started = Instant::now();
    let now = || started.elapsed().as_millis() as slot_input::Millis;
    let alive = || Path::new(&format!("/proc/{pid}")).exists();
    let mut buf = [0u8; 24 * 32];
    let mut then_off = false;
    let mut lid_shut: Option<bool> = None;
    'watch: while alive() {
        let mut polls: Vec<libc::pollfd> = files
            .iter()
            .map(|f| libc::pollfd {
                fd: f.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        unsafe { libc::poll(polls.as_mut_ptr(), polls.len() as libc::nfds_t, 100) };
        let mut todo: Vec<GuardDo> = Vec::new();
        for file in files.iter_mut() {
            while let Ok(n) = file.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for packet in buf[..n].chunks_exact(24) {
                    let Some(raw) =
                        crate::input::evdev::decode(packet).and_then(|ev| keymap.to_raw(ev))
                    else {
                        continue;
                    };
                    let btn = match raw {
                        RawEvent::Down(b) | RawEvent::Up(b) => b,
                    };
                    if raw == RawEvent::Down(Btn::Menu) {
                        todo.extend(watch.menu());
                    }
                    if !matches!(btn, Btn::Power | Btn::Lid | Btn::VolUp | Btn::VolDown) {
                        continue;
                    }
                    for action in gestures.feed(raw, now()) {
                        todo.extend(watch.on(action, now()));
                    }
                }
            }
        }
        // The RG SP's lid isn't an input event but a hall sensor read from the battery's
        // driver, as slot reads it.
        if let Some(shut) = crate::input::device::read_hall() {
            if lid_shut != Some(shut) {
                let first = lid_shut.is_none();
                lid_shut = Some(shut);
                // Started with the lid open, as it must be to play; nothing to answer yet.
                if !first {
                    let raw = match shut {
                        true => RawEvent::Down(Btn::Lid),
                        false => RawEvent::Up(Btn::Lid),
                    };
                    for action in gestures.feed(raw, now()) {
                        todo.extend(watch.on(action, now()));
                    }
                }
            }
        }
        for action in gestures.tick(now()) {
            todo.extend(watch.on(action, now()));
        }
        if watch.expired(now()) {
            eprintln!("slot: pico8 guard: asleep too long");
            todo.push(GuardDo::PowerOff);
        }
        for what in todo {
            eprintln!("slot: pico8 guard: {what:?}");
            match what {
                GuardDo::End => break 'watch,
                GuardDo::PowerOff => {
                    then_off = true;
                    break 'watch;
                }
                GuardDo::Sleep => {
                    unsafe { libc::kill(pid, libc::SIGSTOP) };
                    platform.set_backlight(0);
                    platform.sleep();
                }
                GuardDo::Wake => {
                    platform.set_backlight(slot_store::read_slot_state(root).brightness + 1);
                    unsafe { libc::kill(pid, libc::SIGCONT) };
                }
                GuardDo::Volume(to) => {
                    crate::pico8_sound::set(to);
                    let headphones = platform.headphones();
                    let mut state = slot_store::read_slot_state(root);
                    let (level, muted) = match headphones {
                        true => (&mut state.volume_hp, &mut state.muted_hp),
                        false => (&mut state.volume, &mut state.muted),
                    };
                    (*level, *muted) = (watch.level, watch.muted);
                    if let Err(e) = slot_store::write_slot_state(root, &state) {
                        eprintln!("slot: pico8 guard: slot.state: {e}");
                    }
                }
            }
        }
    }
    if !alive() {
        eprintln!("slot: pico8 guard: PICO-8 ended");
        return;
    }
    if then_off {
        let _ = std::fs::write(THEN_OFF, b"");
    }
    if watch.asleep_at.is_some() {
        platform.set_backlight(slot_store::read_slot_state(root).brightness + 1);
    }
    unsafe { libc::kill(pid, libc::SIGCONT) };
    end(pid);
}

#[cfg(not(unix))]
pub fn guard(_pid: i32, _root: &Path) {}

/// `slot --fetch URL -O FILE [--post-file BODY]`, which `System/pico8/wget` hands Splore's
/// downloads to: PICO-8 fetches the BBS's lists and carts with `wget`, and BaseOS's has no
/// HTTPS. Options PICO-8 never passes are ignored. 0 when the file is written.
pub fn fetch(args: impl Iterator<Item = String>) -> i32 {
    use std::io::Read;
    let (mut url, mut out, mut post) = (None, None, None);
    let mut args = args.peekable();
    while let Some(a) = args.next() {
        match a.as_str() {
            "-O" => out = args.next(),
            _ if a.starts_with("--post-file=") => {
                post = Some(a["--post-file=".len()..].to_string())
            }
            _ if a.starts_with('-') => {}
            _ => url = Some(a),
        }
    }
    let (Some(url), Some(out)) = (url, out) else {
        eprintln!("slot: fetch: needs a URL and -O FILE");
        return 1;
    };
    let agent = crate::update::agent(Duration::from_secs(60));
    let sent = match post {
        Some(body) => {
            let body = std::fs::read(&body).unwrap_or_default();
            agent
                .post(&url)
                .header("Content-Type", "application/x-www-form-urlencoded")
                .send(&body[..])
        }
        None => agent.get(&url).call(),
    };
    let mut body = Vec::new();
    let read = sent.map_err(|e| e.to_string()).and_then(|r| {
        r.into_body()
            .into_with_config()
            .limit(crate::update::DOWNLOAD_LIMIT)
            .reader()
            .read_to_end(&mut body)
            .map_err(|e| e.to_string())
    });
    if let Err(e) = read {
        eprintln!("slot: fetch: {url}: {e}");
        return 1;
    }
    let part = format!("{out}.part");
    match std::fs::write(&part, &body).and_then(|_| std::fs::rename(&part, &out)) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("slot: fetch: {out}: {e}");
            1
        }
    }
}

/// Ask PICO-8 to stop, so it writes what it keeps, then make it.
#[cfg(unix)]
fn end(pid: i32) {
    unsafe { libc::kill(pid, libc::SIGTERM) };
    let deadline = Instant::now() + Duration::from_secs(3);
    while Path::new(&format!("/proc/{pid}")).exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    unsafe { libc::kill(pid, libc::SIGKILL) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn slot_started_through_the_loader_is_started_again_through_it() {
        let loader = Path::new("/usr/lib/aarch64-linux-gnu/ld-linux-aarch64.so.1");
        let slot = PathBuf::from("/mnt/sdcard/System/slot");
        assert_eq!(
            how_started(loader, Some(slot.clone())),
            (Some(loader.to_path_buf()), slot.clone())
        );
        assert_eq!(how_started(&slot, Some(slot.clone())), (None, slot));
    }

    #[test]
    fn the_guard_sleeps_wakes_and_powers_off_as_slot_does() {
        use slot_input::Action as A;
        let mut w = GuardWatch::new(50, false, 180_000);
        assert_eq!(w.menu(), Some(GuardDo::End));
        assert_eq!(w.on(A::PowerPress, 0), None);
        assert_eq!(w.on(A::PowerTap, 100), Some(GuardDo::Sleep));
        // Menu and the volume keys do nothing while asleep.
        assert_eq!(w.menu(), None);
        assert_eq!(w.on(A::VolumeUp, 200), None);
        // The press that wakes it isn't also a tap that sleeps it again.
        assert_eq!(w.on(A::PowerPress, 5_000), Some(GuardDo::Wake));
        assert_eq!(w.on(A::PowerTap, 5_100), None);
        assert_eq!(w.on(A::PowerTap, 9_000), Some(GuardDo::Sleep));
        assert!(!w.expired(9_000 + 179_999));
        assert!(w.expired(9_000 + 180_000));
        assert_eq!(w.on(A::PowerHold, 10_000), Some(GuardDo::PowerOff));
    }

    #[test]
    fn the_guard_follows_the_lid_but_not_on_a_tv() {
        use slot_input::Action as A;
        let mut w = GuardWatch::new(50, false, 180_000);
        assert_eq!(w.on(A::LidClose, 0), Some(GuardDo::Sleep));
        assert_eq!(w.on(A::LidOpen, 10), Some(GuardDo::Wake));
        w.on_tv = true;
        assert_eq!(w.on(A::LidClose, 20), None);
    }

    #[test]
    fn the_guard_moves_the_volume_in_slots_steps() {
        use slot_input::Action as A;
        let mut w = GuardWatch::new(98, true, 180_000);
        assert_eq!(w.on(A::MuteToggle, 0), Some(GuardDo::Volume(98)));
        assert_eq!(w.on(A::MuteToggle, 0), Some(GuardDo::Volume(0)));
        // A volume key unmutes, as in slot.
        assert_eq!(w.on(A::VolumeUp, 0), Some(GuardDo::Volume(100)));
        assert_eq!(w.on(A::VolumeDown, 0), Some(GuardDo::Volume(95)));
        let mut w = GuardWatch::new(3, false, 180_000);
        assert_eq!(w.on(A::VolumeDown, 0), Some(GuardDo::Volume(0)));
    }
}
