//! slotPlus 3.3: how a DS game's threads share the H700's four cores, and the
//! knobs to try other ways on the handheld without a new build.
//!
//! DSperate's own frontend gives each of its threads a core (its "thread
//! layout", the DraStic shape) and runs them round-robin real-time; the
//! libretro wrapper turns that off, as RetroArch owns the threads there. Slot
//! owns every thread in its process, so while a DS game plays it lays them out
//! the same way:
//!
//! - CPU3: emulation (`slot-emu`: both CPUs, the recompiler, the scheduler)
//! - CPU1: 2D engine A and 3D band 0
//! - CPU2: 2D engine B and 3D band 1
//! - CPU0: everything else in slot (drawing, audio, the server...), and 3D band 2 in the time
//!   slot leaves (an ordinary task at low priority, not round-robin)
//!
//! `Config/ds_tune.txt`, read each time a DS game starts, changes that. One
//! `key = value` a line, `#` starts a comment:
//!
//! - `version = 3.4.1`: DSperate 3.4.1 (`System/dsperate_libretro.so`), kept beside 4.4.2
//!   (`System/dsperate_next_libretro.so`), which plays DS games from slotPlus 3.3 on (the user,
//!   2026-12-09: as fast as 3.4.1 in Mario Kart DS and Pokémon Black 2, faster in Golden Sun:
//!   Dark Dawn's cutscenes, with fewer sound hiccups); `version = next` is 4.4.2 too
//! - `timing = classic`: 4.4.2's CPU timing model (`classic`, its default, keeps 3.x's costs;
//!   `fast`, `exact`, `turbo`)
//! - `frameskip = disabled`: DSperate draws every frame, even when slot is behind (`auto`, the
//!   default, leaves out the 3D of frames slot flags as late; `slotplus` skips whole periods)
//! - `pin = off`: no layout, every thread free to move (as before 3.3)
//! - `ahead = off`: each frame run within the step timeout after the present asks for it,
//!   as other systems' are, rather than a frame ahead with the whole present to run in
//! - `realtime = off`: the emulation threads as ordinary tasks
//! - `rt_priority = 5`: their round-robin priority, 1 to 99
//! - `DS_...=value`: handed to DSperate as an environment variable, e.g.
//!   `DS_PIN=emu=3,band=1-2,enginea=1,line=2,aux=0` for another layout,
//!   `DS_GPU3D=1` to draw the 3D layer on the GPU, `DS_IDLE_SKIP=all`,
//!   `DS_TIMING=exact`.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const FILE: &str = "ds_tune.txt";

/// DSperate's own layout on a four-core handheld (host_cores.cpp
/// role_mask_default), spelled out, as the wrapper leaves its layout off.
pub const LAYOUT: &str = "emu=3,enginea=1,line=2,band0=1,band1=2,band2=0,aux=0";

/// DSperate's own frontend runs at SCHED_RR 5 (emu.realtime, emu.rt_priority).
const RT_PRIORITY: i32 = 5;

/// How often the threads slot starts while a DS game plays are moved off the
/// emulation cores.
const SWEEP: Duration = Duration::from_secs(2);

/// What DSperate names its threads (render3d.cpp, gpu.cpp), and slot's
/// emulation thread: the threads the layout itself places.
const PLACED: [&str; 4] = ["slot-emu", "r3d-band", "2d-engine", "line-worker"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tune {
    /// The newest DSperate in place of the pinned one.
    pub next: bool,
    /// The newest DSperate's `dsperate_timing`.
    pub timing: Option<String>,
    /// `dsperate_frameskip`.
    pub frameskip: Option<String>,
    pub pin: bool,
    /// A frame ahead of the screen (`Session::step_emulator`).
    pub ahead: bool,
    pub realtime: bool,
    pub rt_priority: i32,
    /// DSperate's environment, `DS_PIN` included when `pin` is on.
    pub env: Vec<(String, String)>,
}

impl Default for Tune {
    fn default() -> Tune {
        Tune {
            next: true,
            timing: None,
            frameskip: None,
            pin: true,
            ahead: true,
            realtime: true,
            rt_priority: RT_PRIORITY,
            env: Vec::new(),
        }
    }
}

fn on(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "on" | "1" | "true" | "yes" => Some(true),
        "off" | "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

impl Tune {
    pub fn parse(text: &str) -> Tune {
        let mut tune = Tune::default();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "version" => tune.next = !matches!(value, "3.4.1" | "3.4" | "3"),
                "timing" => {
                    let t = value.to_ascii_lowercase();
                    if ["classic", "fast", "exact", "turbo"].contains(&t.as_str()) {
                        tune.timing = Some(t);
                    }
                }
                "frameskip" => {
                    let f = value.to_ascii_lowercase();
                    let f = if f == "off" {
                        "disabled".to_string()
                    } else {
                        f
                    };
                    if ["auto", "slotplus", "disabled"].contains(&f.as_str()) {
                        tune.frameskip = Some(f);
                    }
                }
                "pin" => tune.pin = on(value).unwrap_or(tune.pin),
                "ahead" => tune.ahead = on(value).unwrap_or(tune.ahead),
                "realtime" => tune.realtime = on(value).unwrap_or(tune.realtime),
                "rt_priority" => {
                    if let Ok(p) = value.parse::<i32>() {
                        tune.rt_priority = p.clamp(1, 99);
                    }
                }
                k if k.starts_with("DS_") && k.len() > 3 => {
                    tune.env.retain(|(have, _)| have != k);
                    tune.env.push((k.to_string(), value.to_string()));
                }
                _ => {}
            }
        }
        if tune.pin && !tune.env.iter().any(|(k, _)| k == "DS_PIN") {
            tune.env.push(("DS_PIN".into(), LAYOUT.into()));
        }
        if !tune.pin {
            tune.env.retain(|(k, _)| k != "DS_PIN");
        }
        tune
    }

    pub fn load(root: &Path) -> Tune {
        let text = std::fs::read_to_string(root.join("Config").join(FILE)).unwrap_or_default();
        Tune::parse(&text)
    }

    fn layout(&self) -> Option<&str> {
        self.env
            .iter()
            .find(|(k, _)| k == "DS_PIN")
            .map(|(_, v)| v.as_str())
    }

    /// The CPUs `role` is pinned to by the layout, as DSperate reads DS_PIN.
    pub fn cpus(&self, role: &str) -> u64 {
        self.layout().map_or(0, |layout| role_mask(layout, role))
    }
}

/// DSperate's DS_PIN parse (host_cores.cpp role_mask_env): `role=3` or
/// `role=0-1`, roles separated by commas. 0 when the role is not named.
pub fn role_mask(layout: &str, role: &str) -> u64 {
    for part in layout.split(',') {
        let Some((key, cpus)) = part.split_once('=') else {
            break;
        };
        if key.trim() != role {
            continue;
        }
        let mut mask = 0u64;
        for range in cpus.split_whitespace() {
            let (a, b) = range.split_once('-').unwrap_or((range, range));
            if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                for c in a..=b.min(63) {
                    mask |= 1 << c;
                }
            }
        }
        return mask;
    }
    0
}

/// Whether a thread is one the layout places itself, by its name.
pub fn placed(comm: &str) -> bool {
    PLACED.iter().any(|p| comm.starts_with(p))
}

/// The tune for the next emulation thread, taken by it as it starts.
static PENDING: Mutex<Option<Tune>> = Mutex::new(None);
/// The tune of the DS game being opened, for the core's file and options.
static CURRENT: Mutex<Option<Tune>> = Mutex::new(None);
/// CPUs slot's own threads move to while a DS game plays; 0: no layout.
static AUX: AtomicU64 = AtomicU64::new(0);
/// The environment variables the last tune set, cleared before the next.
static SET: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HELD: AtomicBool = AtomicBool::new(false);
static SWEPT: Mutex<Option<Instant>> = Mutex::new(None);

fn on_device() -> bool {
    std::env::var_os("SLOT_ROOT").is_some()
}

/// Before a core opens: for a DS game, its tune is read and DSperate's
/// environment set (before the library loads: some of DSperate's knobs are
/// read as it loads); for any other core, the last DS game's is cleared.
pub fn prepare(root: &Path, ds: bool) {
    let mut set = SET.lock().unwrap_or_else(|e| e.into_inner());
    for key in set.drain(..) {
        std::env::remove_var(key);
    }
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    *pending = None;
    *current = None;
    AUX.store(0, Ordering::Relaxed);
    if !ds {
        return;
    }
    let tune = Tune::load(root);
    for (key, value) in &tune.env {
        std::env::set_var(key, value);
        set.push(key.clone());
    }
    let env: Vec<String> = tune.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
    eprintln!(
        "slot: ds tune: {}{}, frameskip {}, pin {}, ahead {}, realtime {}, env [{}]",
        if tune.next {
            "DSperate 4.4.2"
        } else {
            "DSperate 3.4.1"
        },
        tune.timing
            .as_deref()
            .map_or(String::new(), |t| format!(" (timing {t})")),
        tune.frameskip.as_deref().unwrap_or("auto"),
        if tune.pin { "on" } else { "off" },
        if tune.ahead { "on" } else { "off" },
        if tune.realtime {
            format!("rr {}", tune.rt_priority)
        } else {
            "off".into()
        },
        env.join(" ")
    );
    if tune.pin {
        AUX.store(tune.cpus("aux"), Ordering::Relaxed);
    }
    *current = Some(tune.clone());
    *pending = Some(tune);
}

/// Whether the DS game being opened asked for the newest DSperate.
pub fn wants_next() -> bool {
    CURRENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|t| t.next)
}

/// Whether the DS game playing runs a frame ahead of the screen (on unless the tune says off).
pub fn ahead() -> bool {
    CURRENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_none_or(|t| t.ahead)
}

/// The frame skip the DS game being opened asked for.
pub fn frameskip() -> Option<String> {
    CURRENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|t| t.frameskip.clone())
}

/// The newest DSperate's timing model the DS game being opened asked for.
pub fn timing() -> Option<String> {
    CURRENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|t| t.timing.clone())
}

/// At the start of the emulation thread, before the game loads: the thread
/// takes its core and policy, and DSperate's workers, started as it loads,
/// take the policy from it.
pub fn enter_emu_thread() {
    let Some(tune) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        big_cores_for_the_game();
        return;
    };
    if !on_device() {
        return;
    }
    let emu = tune.cpus("emu");
    if tune.pin && emu != 0 {
        match set_affinity(0, emu) {
            true => eprintln!("slot: ds tune: emulation on cpus {}", cpu_list(emu)),
            false => eprintln!("slot: ds tune: pinning refused"),
        }
    }
    if tune.realtime {
        let param = libc::sched_param {
            sched_priority: tune.rt_priority,
        };
        // SAFETY: plain syscall on the calling thread (0) with a valid param.
        let r = unsafe { libc::sched_setscheduler(0, libc::SCHED_RR, &param) };
        match r {
            0 => eprintln!("slot: ds tune: emulation at rr {}", tune.rt_priority),
            _ => eprintln!(
                "slot: ds tune: rr refused: {}",
                std::io::Error::last_os_error()
            ),
        }
    }
}

/// Called every frame with whether a DS game is playing (not paused): slot's
/// own threads move to the aux cores while it plays and back after.
pub fn hold(playing: bool) {
    let aux = AUX.load(Ordering::Relaxed);
    if aux == 0 || !on_device() {
        if HELD.swap(false, Ordering::Relaxed) {
            sweep(None);
        }
        return;
    }
    let was = HELD.swap(playing, Ordering::Relaxed);
    let mut swept = SWEPT.lock().unwrap_or_else(|e| e.into_inner());
    match (was, playing) {
        (false, true) => {
            let n = sweep(Some(aux));
            eprintln!("slot: ds tune: {n} slot threads to cpus {}", cpu_list(aux));
            *swept = Some(Instant::now());
        }
        (true, true) => {
            if swept.is_none_or(|at| at.elapsed() >= SWEEP) {
                sweep(Some(aux));
                *swept = Some(Instant::now());
            }
        }
        (true, false) => {
            sweep(None);
            *swept = None;
        }
        (false, false) => {}
    }
}

/// Every thread of slot's the layout does not place itself, onto `aux`, or
/// back onto every CPU (None). Threads that took the emulation thread's
/// round-robin policy from it go back to an ordinary one. How many moved.
fn sweep(aux: Option<u64>) -> usize {
    let mask = aux.unwrap_or_else(all_cpus);
    let Ok(tasks) = std::fs::read_dir("/proc/self/task") else {
        return 0;
    };
    let mut moved = 0;
    for task in tasks.flatten() {
        let Some(tid) = task
            .file_name()
            .to_str()
            .and_then(|t| t.parse::<i32>().ok())
        else {
            continue;
        };
        let comm = std::fs::read_to_string(task.path().join("comm")).unwrap_or_default();
        if placed(comm.trim()) {
            // A DSperate worker the layout puts on slot's own cores (3D band 2, by default)
            // takes their spare time only: at round-robin it would shut out slot's drawing and
            // sound there, and the game waits on those (Mario Kart DS's races fell to ~45 fps).
            if let Some(aux) = aux.filter(|_| comm.trim() != "slot-emu") {
                lower_onto_aux(tid, aux);
            }
            continue;
        }
        if set_affinity(tid, mask) {
            moved += 1;
        }
        // SAFETY: plain syscalls on a thread id of this process.
        unsafe {
            if libc::sched_getscheduler(tid) == libc::SCHED_RR {
                let param = libc::sched_param { sched_priority: 0 };
                libc::sched_setscheduler(tid, libc::SCHED_OTHER, &param);
            }
        }
    }
    moved
}

/// Nice level of a DSperate worker sharing slot's own cores.
const AUX_NICE: i32 = 10;

/// A worker pinned within `aux` that still runs round-robin goes to an ordinary, low-priority
/// policy. Whether it was moved.
fn lower_onto_aux(tid: i32, aux: u64) -> bool {
    let on = affinity(tid);
    if on == 0 || on & !aux != 0 {
        return false;
    }
    // SAFETY: plain syscalls on a thread id of this process.
    unsafe {
        if libc::sched_getscheduler(tid) != libc::SCHED_RR {
            return false;
        }
        let param = libc::sched_param { sched_priority: 0 };
        libc::sched_setscheduler(tid, libc::SCHED_OTHER, &param);
        libc::setpriority(libc::PRIO_PROCESS, tid as libc::id_t, AUX_NICE);
    }
    eprintln!(
        "slot: ds tune: worker {tid} on cpus {} below slot",
        cpu_list(on)
    );
    true
}

/// slotPlus (GKD): any game but a DS one (which has its own layout) runs its
/// emulation on the fastest cores. The RK3576 starts every thread on the A53s,
/// where PokeDaisy's zoomed screens fall behind (2026-12-11 device log).
fn big_cores_for_the_game() {
    if !on_device() || !crate::baseos::is_gkd() {
        return;
    }
    let big = fastest_cpus(&|cpu| {
        std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{cpu}/cpu_capacity")).ok()
    });
    if big == 0 {
        return;
    }
    match set_affinity(0, big) {
        true => eprintln!("slot: emu: emulation on cpus {}", cpu_list(big)),
        false => eprintln!("slot: emu: pinning refused"),
    }
}

/// slotPlus (GKD): the calling thread (slot's frame loop) kept off the fast cores while an
/// N64 game plays, and given back all of them after. arqN64's emulator, RSP and two renderer
/// threads fill the four A72s and wait on one another; with the frame loop drawing beside
/// them (N64 games run a frame ahead) and landing on an A72, frames took twice as long
/// (F-Zero X 17-20 ms, 2026-12-15).
pub fn frame_loop_beside_n64(n64: bool) {
    if !on_device() || !crate::baseos::is_gkd() {
        return;
    }
    let big = fastest_cpus(&|cpu| {
        std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{cpu}/cpu_capacity")).ok()
    });
    if big == 0 {
        return;
    }
    let mask = if n64 { all_cpus() & !big } else { all_cpus() };
    match set_affinity(0, mask) {
        true => eprintln!("slot: frame loop on cpus {}", cpu_list(mask)),
        false => eprintln!("slot: frame loop: pinning refused"),
    }
}

/// The CPUs with the highest `cpu_capacity`; 0 when they are all alike (or unread).
fn fastest_cpus(capacity: &dyn Fn(u32) -> Option<String>) -> u64 {
    let caps: Vec<(u32, u32)> = (0..64)
        .map_while(|c| Some((c, capacity(c)?.trim().parse().ok()?)))
        .collect();
    let top = caps.iter().map(|&(_, v)| v).max().unwrap_or(0);
    if caps.iter().all(|&(_, v)| v == top) {
        return 0;
    }
    caps.iter()
        .filter(|&&(_, v)| v == top)
        .fold(0, |m, &(c, _)| m | 1 << c)
}

fn affinity(tid: i32) -> u64 {
    // SAFETY: cpu_set_t is plain data, filled by the kernel.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(tid, std::mem::size_of::<libc::cpu_set_t>(), &mut set) != 0 {
            return 0;
        }
        (0..64)
            .filter(|&c| libc::CPU_ISSET(c, &set))
            .fold(0, |m, c| m | 1 << c)
    }
}

fn all_cpus() -> u64 {
    // SAFETY: sysconf has no preconditions.
    let n = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) }.clamp(1, 64) as u32;
    if n == 64 {
        u64::MAX
    } else {
        (1u64 << n) - 1
    }
}

fn set_affinity(tid: i32, mask: u64) -> bool {
    // SAFETY: cpu_set_t is plain data; CPU_ZERO/CPU_SET only write within it.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_ZERO(&mut set);
        for c in 0..64 {
            if mask & (1 << c) != 0 {
                libc::CPU_SET(c, &mut set);
            }
        }
        libc::sched_setaffinity(tid, std::mem::size_of::<libc::cpu_set_t>(), &set) == 0
    }
}

pub fn cpu_list(mask: u64) -> String {
    let cpus: Vec<String> = (0..64)
        .filter(|c| mask & (1 << c) != 0)
        .map(|c| c.to_string())
        .collect();
    cpus.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fastest_cpus_are_the_big_cluster_and_none_when_alike() {
        let rk3576 = |c: u32| (c < 8).then(|| if c < 4 { "485\n" } else { "1024\n" }.to_string());
        assert_eq!(cpu_list(fastest_cpus(&rk3576)), "4,5,6,7");
        let h700 = |c: u32| (c < 4).then(|| "1024".to_string());
        assert_eq!(fastest_cpus(&h700), 0);
        assert_eq!(fastest_cpus(&|_| None), 0);
    }

    #[test]
    fn with_no_file_the_layout_is_dsperates_own_at_rr_5() {
        let tune = Tune::parse("");
        assert!(tune.pin && tune.realtime && tune.ahead);
        assert!(!Tune::parse("ahead = off").ahead);
        assert_eq!(tune.rt_priority, 5);
        assert_eq!(tune.env, vec![("DS_PIN".to_string(), LAYOUT.to_string())]);
        assert_eq!(tune.cpus("emu"), 1 << 3);
        assert_eq!(tune.cpus("aux"), 1 << 0);
        assert_eq!(tune.cpus("band1"), 1 << 2);
    }

    #[test]
    fn the_file_turns_knobs_and_hands_ds_lines_to_dsperate() {
        let tune = Tune::parse(
            "# try the GPU\n\
             realtime = off\n\
             DS_GPU3D=1   # on the Mali\n\
             DS_IDLE_SKIP = all\n\
             DS_GPU3D=0\n\
             nonsense\n\
             colour = blue\n",
        );
        assert!(tune.pin);
        assert!(!tune.realtime);
        assert_eq!(
            tune.env,
            vec![
                ("DS_IDLE_SKIP".to_string(), "all".to_string()),
                ("DS_GPU3D".to_string(), "0".to_string()),
                ("DS_PIN".to_string(), LAYOUT.to_string()),
            ],
            "the last line for a key wins"
        );
    }

    #[test]
    fn a_layout_of_its_own_replaces_dsperates_and_pin_off_drops_any() {
        let tune = Tune::parse("DS_PIN=emu=2,band=0-1,aux=0-1\n");
        assert_eq!(tune.cpus("emu"), 1 << 2);
        assert_eq!(tune.cpus("aux"), 0b11);
        assert_eq!(tune.env.len(), 1);
        let off = Tune::parse("pin = off\nDS_PIN=emu=2\n");
        assert!(!off.pin);
        assert!(off.env.is_empty());
        assert_eq!(off.cpus("emu"), 0);
    }

    #[test]
    fn dsperate_442_plays_unless_341_is_asked_for_by_name() {
        assert!(Tune::parse("").next);
        let tune = Tune::parse("version = next\ntiming = Turbo\n");
        assert!(tune.next);
        assert_eq!(tune.timing.as_deref(), Some("turbo"));
        let tune = Tune::parse("version = 3.4.1\ntiming = warp\n");
        assert!(!tune.next);
        assert_eq!(tune.timing, None, "not one of DSperate's models");
    }

    #[test]
    fn frameskip_takes_dsperates_three_choices_and_off() {
        assert_eq!(Tune::parse("").frameskip, None);
        assert_eq!(
            Tune::parse("frameskip = off").frameskip.as_deref(),
            Some("disabled")
        );
        assert_eq!(
            Tune::parse("frameskip = slotplus").frameskip.as_deref(),
            Some("slotplus")
        );
        assert_eq!(Tune::parse("frameskip = sometimes").frameskip, None);
    }

    #[test]
    fn priorities_stay_in_range() {
        assert_eq!(Tune::parse("rt_priority = 500").rt_priority, 99);
        assert_eq!(Tune::parse("rt_priority = 0").rt_priority, 1);
        assert_eq!(Tune::parse("rt_priority = x").rt_priority, 5);
    }

    #[test]
    fn dsperates_threads_and_slots_emulation_thread_are_the_placed_ones() {
        for name in [
            "slot-emu",
            "r3d-band0",
            "r3d-band2",
            "2d-engine-a",
            "line-worker",
        ] {
            assert!(placed(name), "{name}");
        }
        for name in ["slot", "slot-audio", "slot-rewind", "slot-server-up"] {
            assert!(!placed(name), "{name}");
        }
    }

    #[test]
    fn cpu_lists_read_back() {
        assert_eq!(cpu_list(0b1001), "0,3");
        assert_eq!(role_mask("emu=3,line=2", "line"), 1 << 2);
        assert_eq!(role_mask("emu=3,line=2", "aux"), 0);
    }
}
