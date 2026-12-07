//! slotPlus 3.3: stepping aside for the player's own PICO-8, for Splore.
//!
//! On the H700 handhelds the Mali driver takes one program drawing at a time, and BaseOS starts
//! slot and starts it again when it stops, so slot doesn't run PICO-8 beside itself: it saves
//! everything, as it does before starting again for a TV, and then becomes
//! `System/pico8/run.sh` (the same process, so BaseOS sees nothing stop). The script runs PICO-8
//! with what it needs (the SDL2 slotPlus ships, its button layout, a `wget` that speaks HTTPS),
//! and this program again as `--pico8-guard`, which ends PICO-8 when Menu is held. Then the
//! script becomes slot again, which brings the carts played in Splore onto the shelf.

use std::path::Path;
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

use crate::app::HandOff;

/// The script slot becomes, on the card.
pub const RUN: &str = "System/pico8/run.sh";
/// How long Menu is held to leave PICO-8.
#[cfg(unix)]
const HOLD: Duration = Duration::from_millis(800);

/// Become the run script. Returns only if that fails, with why.
#[cfg(unix)]
pub fn hand_off(root: &Path, to: HandOff) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    let exe = match std::fs::read_link("/proc/self/exe") {
        Ok(exe) => exe,
        Err(e) => return e,
    };
    let what = match to {
        HandOff::Splore => "splore",
    };
    close_on_exec();
    eprintln!("slot: becoming {RUN} for {what}");
    std::process::Command::new("/bin/sh")
        .arg(root.join(RUN))
        .arg(exe)
        .arg(root)
        .arg(what)
        .arg("--")
        .args(std::env::args_os().skip(1))
        .exec()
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

/// Back from PICO-8: bring the carts played in Splore onto the shelf.
pub fn came_back(root: &Path) {
    for name in slot_store::pico8::keep_splore_carts(root) {
        eprintln!("slot: splore: {name} onto the PICO-8 shelf");
    }
}

/// `slot --pico8-guard PID`: end PICO-8 when Menu is held, and stop when it does.
#[cfg(unix)]
pub fn guard(pid: i32) {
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
    eprintln!("slot: pico8 guard: watching {} for Menu", files.len());
    let alive = || Path::new(&format!("/proc/{pid}")).exists();
    let mut held_since: Option<Instant> = None;
    let mut buf = [0u8; 24 * 32];
    while alive() {
        let mut polls: Vec<libc::pollfd> = files
            .iter()
            .map(|f| libc::pollfd {
                fd: f.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        unsafe { libc::poll(polls.as_mut_ptr(), polls.len() as libc::nfds_t, 100) };
        for file in files.iter_mut() {
            while let Ok(n) = file.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for packet in buf[..n].chunks_exact(24) {
                    let Some(ev) = crate::input::evdev::decode(packet) else {
                        continue;
                    };
                    if ev.kind != 1 || keymap.btn(ev.code) != Some(slot_input::Btn::Menu) {
                        continue;
                    }
                    held_since = match ev.value {
                        0 => None,
                        _ => held_since.or(Some(Instant::now())),
                    };
                }
            }
        }
        if held_since.is_some_and(|at| at.elapsed() >= HOLD) {
            eprintln!("slot: pico8 guard: Menu held, ending PICO-8");
            end(pid);
            return;
        }
    }
}

#[cfg(not(unix))]
pub fn guard(_pid: i32) {}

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
