use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::cable::{self, Cable};
use slot_retro::{
    mask_for, ButtonMask, Link, LinkChannel, Pointer, RetroCore, Rumble, NETPACKET_RELIABLE,
};

use crate::audio::Ring;
use crate::drc::{drc_ratio, drc_target};
use crate::frames::{FrameRef, Frames};
use crate::link_state;
use crate::persist::Snapshot;
use crate::resample::Resampler;
use crate::rewind::{RewindThread, REWIND_BYTES};

const PRESENT: Duration = Duration::from_nanos(16_666_667);

pub const FAST_STEPS: u32 = 6;

pub const FAST_STEPS_MAX: u32 = 6;

const FAST_TARGET: Duration = Duration::from_micros(14_000);

const COST_BLEND: u32 = 4;

const SNAPSHOT_EVERY: u32 = 2;

const STALL: Duration = Duration::from_millis(25);

/// A core above this many frames a second is owed more than one frame a
/// present. Every core Slot ran before sits at or just under 60, and keeps
/// the one frame a present it always had.
const FAST_CORE_FPS: f64 = 62.0;

const RATE_WINDOW: u32 = 300;

const MAX_CATCH_UP: u64 = 3;

const TRACE_EVERY: u64 = 300;

const MAX_LINK_PACKETS_PER_PRESENT: u32 = 256;

const ANSWER_WAIT: Duration = Duration::from_secs(2);

const STOP_WAIT: Duration = Duration::from_secs(10);

/// How many core frames to run for each present. A core near 60 frames a
/// second is owed one. A faster one (the Lynx's 75) is owed a fraction more,
/// so it runs one or two, carrying the remainder from present to present.
///
/// The Lynx's 75 is only a nominal figure: each game sets its own screen
/// refresh, so the audio a frame carries says how long the frame really is.
/// A fast core's `per_present` therefore follows the rate its audio implies,
/// and the game runs at its own speed rather than at 75 whatever it asked for.
struct Owed {
    nominal: f64,
    per_present: f64,
    carry: f64,
    adapts: bool,
    frames: f64,
    samples: f64,
}

/// How much of the running audio tally a present keeps: about 1 / (1 - this)
/// presents of history, a little over half a second.
const OWED_MEMORY: f64 = 0.97;

/// The slowest and fastest a game's refresh may be taken to be.
const OWED_FPS_RANGE: (f64, f64) = (50.0, 85.0);

impl Owed {
    fn new(fps: f64) -> Owed {
        let adapts = fps > FAST_CORE_FPS;
        let nominal = match adapts {
            true => fps * PRESENT.as_secs_f64(),
            false => 1.0,
        };
        Owed {
            nominal,
            per_present: nominal,
            carry: 0.0,
            adapts,
            frames: 0.0,
            samples: 0.0,
        }
    }

    /// How many core frames a present is owed on the core's nominal rate:
    /// 1.0 for a core near 60 frames a second, 1.25 for the Lynx's 75. The
    /// audio ratio is built on this, and it never changes.
    fn nominal(&self) -> f64 {
        self.nominal
    }

    /// Fold in a present that ran `ran` frames and made `samples` stereo
    /// samples (frames of audio) at `rate` Hz.
    fn observe(&mut self, ran: u32, samples: usize, rate: f64) {
        if !self.adapts || ran == 0 || samples == 0 || rate <= 0.0 {
            return;
        }
        self.frames = self.frames * OWED_MEMORY + f64::from(ran);
        self.samples = self.samples * OWED_MEMORY + samples as f64;
        let fps = (rate * self.frames / self.samples).clamp(OWED_FPS_RANGE.0, OWED_FPS_RANGE.1);
        self.per_present = fps * PRESENT.as_secs_f64();
    }

    /// The frame rate the audio implies, or None for a core that keeps one
    /// frame a present.
    fn implied_fps(&self) -> Option<f64> {
        self.adapts
            .then(|| self.per_present / PRESENT.as_secs_f64())
    }

    fn take(&mut self) -> u32 {
        self.carry += self.per_present;
        let whole = self.carry.floor();
        self.carry -= whole;
        whole as u32
    }
}

/// How many presents' worth of sound a locked present makes: the presents it covers,
/// never the frames it ran. Slot 1.16 used the frames, which is the same number for a
/// 60 fps core. A 75 fps core (the WonderSwan) runs two frames in some presents, and each
/// of those then made two presents of sound: 40% too much, so the sound queue stayed full,
/// the game waited on it every present and ran slow and stuttering, with most of its sound
/// thrown away.
fn locked_span(due: u32) -> u32 {
    due.max(1)
}

/// slotPlus: how a game kept up at normal speed, for one line in the log when it stops:
/// how many presents ran, how many core frames they ran, how long the core took a present
/// on average and at worst, and how many presents the core finished too late for. A game
/// that feels slow on the handheld shows here as a core near or past the present's 16.7 ms.
#[derive(Default)]
struct Pace {
    presents: u64,
    frames: u64,
    core: Duration,
    worst: Duration,
    late: u64,
    /// slotPlus (GKD): the frames the core was handed the stick off centre, and how far it went.
    stick_frames: u64,
    stick_far: (u16, u16),
}

impl Pace {
    /// slotPlus (GKD): the stick as this frame handed it to the core.
    fn stick(&mut self, x: i16, y: i16) {
        if x != 0 || y != 0 {
            self.stick_frames += 1;
            self.stick_far = (
                self.stick_far.0.max(x.unsigned_abs()),
                self.stick_far.1.max(y.unsigned_abs()),
            );
        }
    }

    /// slotPlus (GKD): said when the game stops, if the stick was ever moved, so a log shows
    /// whether a stick that seemed dead reached the core.
    fn said_stick(&self) -> Option<String> {
        (self.stick_frames > 0).then(|| {
            format!(
                "the stick reached the core off centre in {} frames, as far as x {} y {}",
                self.stick_frames, self.stick_far.0, self.stick_far.1
            )
        })
    }

    fn ran(&mut self, frames: u32, core: Duration) {
        self.presents += 1;
        self.frames += u64::from(frames);
        self.core += core;
        self.worst = self.worst.max(core);
    }

    fn said(&self, nominal_fps: f64, implied_fps: Option<f64>) -> Option<String> {
        if self.presents == 0 {
            return None;
        }
        let per = |d: Duration| d.as_secs_f64() * 1000.0;
        Some(format!(
            "{} presents at normal speed, {:.2} core frames a present (game {:.2} fps, running {:.2}), core {:.1} ms a present (worst {:.1}), {} late",
            self.presents,
            self.frames as f64 / self.presents as f64,
            nominal_fps,
            implied_fps.unwrap_or(nominal_fps),
            per(self.core) / self.presents as f64,
            per(self.worst),
            self.late,
        ))
    }
}

/// The resampler's ratio is built so that `expected` core frames of audio fill
/// one present. At normal speed that is the *average* number of frames a
/// present is owed, not the number this present happened to run: a 75 fps core
/// runs one frame in some presents and two in others, and scaling by the
/// count each time would stretch the sound in one present and squash it in the
/// next, a pitch wobble on every note. Fast forward runs a chosen number of
/// frames a present, so there the count that ran is the right divisor.
///
/// slotPlus 3.4: a locked present catching up on `span` display ticks runs `span` presents'
/// frames, so at normal speed `span` times the average is expected too. Slot 1.16 divided by
/// one present's average, so each catch-up made `span` times the sound it was owed (four
/// presents of sound for two): the queue filled after every late frame and the extra was
/// thrown away, a skip in the sound each time.
fn audio_span(speed: Speed, owed: f64, span: u32, ran: u32) -> f64 {
    let expected = match speed {
        Speed::Normal => owed * f64::from(span),
        _ => f64::from(ran),
    };
    f64::from(span) / expected
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Speed {
    Paused,
    Normal,
    Fast,
}

impl Speed {
    fn from_u8(v: u8) -> Speed {
        match v {
            0 => Speed::Paused,
            1 => Speed::Normal,
            _ => Speed::Fast,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum CoreState {
    Loading,
    Ready,
    Failed,
}

pub struct EmuHandle {
    frames: Arc<Frames>,
    shared: Arc<Shared>,
    cmds: Sender<Cmd>,
    join: Option<JoinHandle<()>>,
    rumble: Rumble,
    link: Link,
}

enum Cmd {
    Load(Vec<u8>),
    Save(Sender<Vec<u8>>),
    Sav(Sender<Option<Vec<u8>>>),
    Thumb(Sender<Option<Vec<u8>>>),
    BeginLink(u16, Box<dyn LinkChannel>),
    EndLink,
    BeginCable(u8, Box<dyn LinkChannel>),
    SetOption(String, String),
    Refresh,
    Reset,
}

struct Shared {
    input: AtomicU16,
    touch: AtomicU32,
    lid: AtomicBool,
    speed: AtomicU8,
    observed: AtomicU8,
    /// slotPlus: the LCD icons a WonderSwan game last had lit.
    lcd_icons: AtomicU8,
    state: AtomicU8,
    /// slotPlus (GKD): why the core didn't take the game, once `state` is Failed.
    failure: Mutex<Option<String>>,
    rewind: AtomicBool,
    rewind_fill: AtomicU8,
    /// The core takes X and Y as buttons of its own (the DS), so turbo leaves
    /// them be.
    face_xy: AtomicBool,
    /// slotPlus: the core's buttons whose turbo is on (`ButtonMask` bits): held, they press
    /// and let go every three frames.
    turbo: std::sync::atomic::AtomicU16,
    /// The core skips drawing the frame after one that ran slow (the DS):
    /// slot runs a frame a present, so a slow one only makes the present
    /// late, and the core is never otherwise told it is behind.
    skip_slow: AtomicBool,
    /// The touch screen's pointer, packed by `pack_pointer`; 0 is none.
    pointer: AtomicU64,
    /// slotPlus (GKD): the left stick for a core that reads one, X low and Y high.
    analog: AtomicU32,
    recording: AtomicBool,
    stop: AtomicBool,
    volume: AtomicU8,
    fast_quarters: AtomicU32,
    ff_sound: AtomicBool,
    published: AtomicU64,
    cuts: AtomicU64,
    resume_refused: AtomicBool,
    sav_refused: AtomicBool,
    link_lost: AtomicBool,
    linked: AtomicU64,
    peer_ended: AtomicBool,
    bios_mismatch: AtomicBool,
    driven: AtomicBool,
    fixed_present: AtomicBool,
    locked: AtomicBool,
    present_ns: AtomicU64,
    /// slotPlus 3.4: the game's own frame rate in mHz, as its core gave it (0: not yet).
    game_mhz: AtomicU32,
    requested: AtomicBool,
    clock: Mutex<Clock>,
    clocked: Condvar,
}

#[derive(Default)]
struct Clock {
    tick: u64,
    done: u64,
    sent: Option<Instant>,
}

impl Shared {
    fn next_tick(&self, served: u64, until: Instant) -> Wait {
        let mut clock = self.clock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if clock.tick > served {
                return Wait::Tick(clock.tick, clock.sent.unwrap_or_else(Instant::now));
            }
            if self.requested.swap(false, Ordering::AcqRel) {
                return Wait::Request;
            }
            let Some(left) = until.checked_duration_since(Instant::now()) else {
                return Wait::Late;
            };
            if self.stop.load(Ordering::Relaxed) || !self.driven.load(Ordering::Relaxed) {
                return Wait::Late;
            }
            clock = match self.clocked.wait_timeout(clock, left) {
                Ok((c, _)) => c,
                Err(e) => e.into_inner().0,
            };
        }
    }
}

impl EmuHandle {
    pub fn spawn(
        core: Box<dyn RetroCore>,
        rom: PathBuf,
        ring: Arc<Ring>,
        sav: Option<Vec<u8>>,
        resume: Option<Vec<u8>>,
    ) -> Self {
        Self::spawn_as(core, rom, ring, sav, resume, None)
    }

    pub fn spawn_linked(
        core: Box<dyn RetroCore>,
        rom: PathBuf,
        ring: Arc<Ring>,
        sav: Option<Vec<u8>>,
        resume: Option<Vec<u8>>,
        player: u8,
    ) -> Self {
        Self::spawn_as(core, rom, ring, sav, resume, Some(player))
    }

    pub fn refuse_save_ram(&self) {
        self.shared.sav_refused.store(true, Ordering::Release);
    }

    pub fn refuse_resume(&self) {
        self.shared.resume_refused.store(true, Ordering::Release);
    }

    fn spawn_as(
        core: Box<dyn RetroCore>,
        rom: PathBuf,
        ring: Arc<Ring>,
        sav: Option<Vec<u8>>,
        resume: Option<Vec<u8>>,
        player: Option<u8>,
    ) -> Self {
        let rumble = core.rumble();
        let link = core.net();
        let (vw, vh) = core.video_size();
        let frames = Frames::sized(vw, vh);
        let shared = Arc::new(Shared {
            input: AtomicU16::new(0),
            touch: AtomicU32::new(NO_TOUCH),
            lid: AtomicBool::new(false),
            speed: AtomicU8::new(Speed::Paused as u8),
            observed: AtomicU8::new(Speed::Paused as u8),
            lcd_icons: AtomicU8::new(0),
            state: AtomicU8::new(CoreState::Loading as u8),
            failure: Mutex::new(None),
            rewind: AtomicBool::new(false),
            rewind_fill: AtomicU8::new(0),
            face_xy: AtomicBool::new(false),
            turbo: std::sync::atomic::AtomicU16::new(0),
            skip_slow: AtomicBool::new(false),
            pointer: AtomicU64::new(0),
            analog: AtomicU32::new(0),
            recording: AtomicBool::new(true),
            stop: AtomicBool::new(false),
            volume: AtomicU8::new(100),
            fast_quarters: AtomicU32::new(FAST_STEPS * 4),
            ff_sound: AtomicBool::new(false),
            published: AtomicU64::new(0),
            cuts: AtomicU64::new(0),
            resume_refused: AtomicBool::new(false),
            sav_refused: AtomicBool::new(false),
            link_lost: AtomicBool::new(false),
            linked: AtomicU64::new(0),
            peer_ended: AtomicBool::new(false),
            bios_mismatch: AtomicBool::new(false),
            driven: AtomicBool::new(false),
            fixed_present: AtomicBool::new(false),
            locked: AtomicBool::new(false),
            present_ns: AtomicU64::new(PRESENT.as_nanos() as u64),
            game_mhz: AtomicU32::new(0),
            requested: AtomicBool::new(false),
            clock: Mutex::new(Clock::default()),
            clocked: Condvar::new(),
        });
        let (tx, rx) = channel();
        let worker = Worker {
            frames: frames.clone(),
            shared: shared.clone(),
            cmds: rx,
            player,
        };
        let worker_link = link.clone();
        let join = std::thread::Builder::new()
            .name("slot-emu".into())
            .spawn(move || worker.run(core, rom, ring, sav, resume, worker_link))
            .ok();
        if join.is_none() {
            shared
                .state
                .store(CoreState::Failed as u8, Ordering::Release);
        }
        EmuHandle {
            frames,
            shared,
            cmds: tx,
            join,
            rumble,
            link,
        }
    }

    pub fn rumble(&self) -> &Rumble {
        &self.rumble
    }

    pub fn net(&self) -> &Link {
        &self.link
    }

    pub fn linked_frames(&self) -> u64 {
        self.shared.linked.load(Ordering::Relaxed)
    }

    pub fn link_lost(&self) -> bool {
        self.shared.link_lost.load(Ordering::Relaxed)
    }

    pub fn peer_ended(&self) -> bool {
        self.shared.peer_ended.load(Ordering::Relaxed)
    }

    pub fn bios_mismatch(&self) -> bool {
        self.shared.bios_mismatch.load(Ordering::Relaxed)
    }

    pub fn begin_link(&self, client_id: u16, transport: Box<dyn LinkChannel>) {
        request(
            &self.cmds,
            &self.shared,
            Cmd::BeginLink(client_id, transport),
        );
    }

    pub fn begin_cable(&self, player: u8, transport: Box<dyn LinkChannel>) {
        request(&self.cmds, &self.shared, Cmd::BeginCable(player, transport));
    }

    pub fn end_link(&self) {
        request(&self.cmds, &self.shared, Cmd::EndLink);
    }

    pub fn set_option(&self, key: &str, value: &str) {
        request(
            &self.cmds,
            &self.shared,
            Cmd::SetOption(key.to_owned(), value.to_owned()),
        );
    }

    pub fn set_fixed_present(&self, fixed: bool) {
        self.shared.fixed_present.store(fixed, Ordering::Relaxed);
    }

    pub fn set_driven(&self, driven: bool) {
        self.shared.driven.store(driven, Ordering::Relaxed);
        self.shared.clocked.notify_all();
    }

    pub fn locked(&self) -> bool {
        self.shared.locked.load(Ordering::Acquire)
    }

    pub fn tick(&self, present: Duration) {
        self.shared
            .present_ns
            .store(present.as_nanos() as u64, Ordering::Relaxed);
        let mut clock = self.shared.clock.lock().unwrap_or_else(|e| e.into_inner());
        clock.tick += 1;
        clock.sent = Some(Instant::now());
        self.shared.clocked.notify_all();
    }

    pub fn step_ahead(&self, present: Duration, timeout: Duration) -> bool {
        let ready = self.wait_frame(timeout);
        self.tick(present);
        !ready && self.locked()
    }

    pub fn wait_frame(&self, timeout: Duration) -> bool {
        let until = Instant::now() + timeout;
        let mut clock = self.shared.clock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if !self.locked() {
                return false;
            }
            if clock.done >= clock.tick {
                return true;
            }
            let Some(left) = until.checked_duration_since(Instant::now()) else {
                return false;
            };
            clock = match self.shared.clocked.wait_timeout(clock, left) {
                Ok((c, _)) => c,
                Err(e) => e.into_inner().0,
            };
        }
    }

    pub fn set_input(&self, mask: ButtonMask) {
        let before = self.shared.input.swap(mask.0, Ordering::Relaxed);
        crate::latency::applied(before, mask.0);
    }

    pub fn set_touch(&self, at: Option<(u8, u8)>) {
        self.shared.touch.store(pack_touch(at), Ordering::Relaxed);
    }

    pub fn set_lid(&self, shut: bool) {
        self.shared.lid.store(shut, Ordering::Relaxed);
    }

    pub fn input(&self) -> ButtonMask {
        ButtonMask(self.shared.input.load(Ordering::Relaxed))
    }

    pub fn latest_frame(&self) -> Option<FrameRef> {
        self.frames.latest()
    }

    /// slotPlus 3.4: the game's own frame rate, once its core has said.
    pub fn game_fps(&self) -> Option<f64> {
        match self.shared.game_mhz.load(Ordering::Relaxed) {
            0 => None,
            mhz => Some(f64::from(mhz) / 1000.0),
        }
    }

    pub fn set_speed(&self, speed: Speed) {
        self.shared.speed.store(speed as u8, Ordering::Relaxed);
    }

    pub fn has_published(&self) -> bool {
        self.shared.published.load(Ordering::Relaxed) > 0
    }

    pub fn frame_ready(&self) -> bool {
        self.frames.is_ready()
    }

    pub fn frames_taken(&self) -> u64 {
        self.frames.taken()
    }

    pub fn cuts(&self) -> u64 {
        self.shared.cuts.load(Ordering::Relaxed)
    }

    pub fn published_count(&self) -> u64 {
        self.shared.published.load(Ordering::Relaxed)
    }

    /// slotPlus: the LCD icons the WonderSwan game last had lit, 0 for any other core.
    pub fn lcd_icons(&self) -> u8 {
        self.shared.lcd_icons.load(Ordering::Relaxed)
    }

    pub fn observed_speed(&self) -> Speed {
        Speed::from_u8(self.shared.observed.load(Ordering::Acquire))
    }

    pub fn set_volume(&self, level: u8) {
        self.shared.volume.store(level.min(100), Ordering::Relaxed);
    }

    pub fn set_fast_quarters(&self, quarters: u32) {
        self.shared
            .fast_quarters
            .store(quarters.clamp(4, FAST_STEPS_MAX * 4), Ordering::Relaxed);
    }

    pub fn fast_quarters(&self) -> u32 {
        self.shared.fast_quarters.load(Ordering::Relaxed)
    }

    pub fn set_ff_sound(&self, on: bool) {
        self.shared.ff_sound.store(on, Ordering::Relaxed);
    }

    pub fn ff_sound(&self) -> bool {
        self.shared.ff_sound.load(Ordering::Relaxed)
    }

    pub fn set_rewinding(&self, on: bool) {
        self.shared.rewind.store(on, Ordering::Relaxed);
    }

    /// slotPlus: the buttons whose turbo is on, as `ButtonMask` bits.
    pub fn set_turbo(&self, bits: u16) {
        self.shared.turbo.store(bits, Ordering::Relaxed);
    }

    pub fn set_face_xy(&self, on: bool) {
        self.shared.face_xy.store(on, Ordering::Relaxed);
    }

    pub fn set_skip_slow(&self, on: bool) {
        self.shared.skip_slow.store(on, Ordering::Relaxed);
    }

    /// Where the stylus points, for a core with a touch screen.
    /// slotPlus (GKD): the left stick, for a core that reads one (arqN64).
    pub fn set_analog(&self, (x, y): (i16, i16)) {
        self.shared.analog.store(
            u32::from(x as u16) | (u32::from(y as u16) << 16),
            Ordering::Relaxed,
        );
    }

    pub fn set_pointer(&self, pointer: Option<Pointer>) {
        self.shared
            .pointer
            .store(pack_pointer(pointer), Ordering::Relaxed);
    }

    pub fn set_rewind_recording(&self, on: bool) {
        self.shared.recording.store(on, Ordering::Relaxed);
    }

    pub fn rewind_fill(&self) -> u8 {
        self.shared.rewind_fill.load(Ordering::Relaxed)
    }

    /// slotPlus (GKD): why the load failed, in the core's words where it gave any.
    pub fn failure(&self) -> Option<String> {
        self.shared.failure.lock().ok().and_then(|why| why.clone())
    }

    pub fn state(&self) -> CoreState {
        match self.shared.state.load(Ordering::Acquire) {
            0 => CoreState::Loading,
            1 => CoreState::Ready,
            _ => CoreState::Failed,
        }
    }

    pub fn request_state(&self) -> Receiver<Vec<u8>> {
        let (tx, rx) = channel();
        request(&self.cmds, &self.shared, Cmd::Save(tx));
        rx
    }

    pub fn refresh(&self) {
        request(&self.cmds, &self.shared, Cmd::Refresh);
    }

    pub fn request_load(&self, state: Vec<u8>) {
        request(&self.cmds, &self.shared, Cmd::Load(state));
    }

    pub fn snapshot(&self) -> EmuSnapshot {
        EmuSnapshot {
            cmds: self.cmds.clone(),
            shared: self.shared.clone(),
        }
    }
}

#[derive(Clone)]
pub struct EmuSnapshot {
    cmds: Sender<Cmd>,
    shared: Arc<Shared>,
}

impl Snapshot for EmuSnapshot {
    fn state(&self) -> Option<Vec<u8>> {
        let (tx, rx) = channel();
        request(&self.cmds, &self.shared, Cmd::Save(tx)).then_some(())?;
        answer(rx, "state")
    }

    fn save_ram(&self) -> Option<Vec<u8>> {
        let (tx, rx) = channel();
        request(&self.cmds, &self.shared, Cmd::Sav(tx)).then_some(())?;
        answer(rx, "save ram").flatten()
    }

    fn thumb(&self) -> Option<Vec<u8>> {
        let (tx, rx) = channel();
        request(&self.cmds, &self.shared, Cmd::Thumb(tx)).then_some(())?;
        answer(rx, "thumbnail").flatten()
    }

    fn load(&self, state: Vec<u8>) {
        request(&self.cmds, &self.shared, Cmd::Load(state));
    }

    fn reset(&self) {
        request(&self.cmds, &self.shared, Cmd::Reset);
    }

    fn resume_trusted(&self) -> bool {
        !self.shared.resume_refused.load(Ordering::Acquire)
    }

    fn save_ram_trusted(&self) -> bool {
        !self.shared.sav_refused.load(Ordering::Acquire)
    }
}

fn answer<T>(rx: Receiver<T>, what: &str) -> Option<T> {
    match rx.recv_timeout(ANSWER_WAIT) {
        Ok(v) => Some(v),
        Err(RecvTimeoutError::Timeout) => {
            eprintln!(
                "slot: emu: no {what} after {} s, the core is not answering",
                ANSWER_WAIT.as_secs()
            );
            None
        }
        Err(RecvTimeoutError::Disconnected) => None,
    }
}

fn request(cmds: &Sender<Cmd>, shared: &Shared, cmd: Cmd) -> bool {
    if cmds.send(cmd).is_err() {
        return false;
    }
    shared.requested.store(true, Ordering::Release);
    let _clock = shared.clock.lock().unwrap_or_else(|e| e.into_inner());
    shared.clocked.notify_all();
    true
}

enum Wait {
    Tick(u64, Instant),
    Request,
    Late,
}

impl Drop for EmuHandle {
    fn drop(&mut self) {
        eprintln!("slot: emu: stopping at {:.1} ms", crate::boot_time::ms());
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(join) = self.join.take() {
            let deadline = Instant::now() + STOP_WAIT;
            while !join.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            if !join.is_finished() {
                eprintln!(
                    "slot: emu: the core has not stopped after {} s",
                    STOP_WAIT.as_secs()
                );
                #[cfg(feature = "device")]
                unsafe {
                    libc::_exit(75)
                };
            }
            let _ = join.join();
        }
        eprintln!("slot: emu: stopped at {:.1} ms", crate::boot_time::ms());
    }
}

struct Worker {
    frames: Arc<Frames>,
    shared: Arc<Shared>,
    cmds: Receiver<Cmd>,
    player: Option<u8>,
}

impl Worker {
    fn for_core(&self, state: Vec<u8>) -> Vec<u8> {
        match self.player {
            Some(_) if !link_state::is_pair(&state) => link_state::pair(&state),
            _ => state,
        }
    }

    fn for_card(&self, state: Vec<u8>) -> Vec<u8> {
        self.player
            .and_then(|p| link_state::local(&state, p))
            .unwrap_or(state)
    }

    fn run(
        self,
        mut core: Box<dyn RetroCore>,
        rom: PathBuf,
        ring: Arc<Ring>,
        sav: Option<Vec<u8>>,
        resume: Option<Vec<u8>>,
        link: Link,
    ) {
        // slotPlus 3.3: a DS game's emulation thread takes its core first.
        crate::ds_tune::enter_emu_thread();
        eprintln!(
            "slot: emu: loading {} at {:.1} ms",
            rom.display(),
            crate::boot_time::ms()
        );
        // slotPlus: a romhack or translation patch beside the game is applied here.
        let rom = crate::rom_patch::prepare(&rom);
        if let Err(e) = core.load(&rom) {
            eprintln!("slot: {e}");
            if let Ok(mut why) = self.shared.failure.lock() {
                *why = Some(e.to_string());
            }
            self.shared
                .state
                .store(CoreState::Failed as u8, Ordering::Release);
            return;
        }
        if let Some(sav) = sav {
            eprintln!(
                "slot: emu: save ram, {} bytes, at {:.1} ms",
                sav.len(),
                crate::boot_time::ms()
            );
            if let Err(e) = core.load_save_ram(&sav) {
                eprintln!("slot: save ram: {e}");
                self.shared.sav_refused.store(true, Ordering::Release);
            }
        }
        if let Some(resume) = resume {
            eprintln!(
                "slot: emu: resume state, {} bytes, at {:.1} ms",
                resume.len(),
                crate::boot_time::ms()
            );
            if let Err(e) = core.unserialize(&self.for_core(resume)) {
                eprintln!("slot: resume: {e}");
                self.shared.resume_refused.store(true, Ordering::Release);
            }
        }
        let av = core.av_info();
        self.shared
            .game_mhz
            .store((av.fps.max(0.0) * 1000.0).round() as u32, Ordering::Relaxed);
        ring.fit();
        let device_hz = match ring.sample_rate() {
            0 => av.sample_rate,
            hz => hz as f64,
        };
        let core_hz = match av.fps {
            fps if fps > 0.0 => av.sample_rate / (fps * PRESENT.as_secs_f64()),
            _ => av.sample_rate,
        };
        let mut resampler = Resampler::new(core_hz, device_hz);
        ring.clear_faults();
        self.shared
            .state
            .store(CoreState::Ready as u8, Ordering::Release);
        eprintln!("slot: emu: ready at {:.1} ms", crate::boot_time::ms());

        let mut out = Vec::new();
        let mut gated = (false, false);
        let rewind = RewindThread::spawn(REWIND_BYTES);
        let mut since_snapshot = 0;
        let mut cost = FrameCost::seed();
        let mut post_cost = PRESENT - FAST_TARGET;
        let mut fast_span: Option<(Instant, Duration)> = None;
        let mut deadline = Instant::now();
        let mut served = 0u64;
        let mut due = 0u32;
        let mut paced = 0u64;
        let mut core_trace = CoreTrace::new();
        // The last frame's time, and whether the core was asked to skip after
        // it: DSperate decides a frame ahead, so the frame after an ask is the
        // one it does not draw.
        let mut last_took = Duration::ZERO;
        let mut asked = false;
        let mut scale = 0.0f64;
        let mut rate = TickRate::new(Instant::now(), 0);
        let mut stalled = false;
        let mut turbo_frame = 0u32;
        let mut owed = Owed::new(av.fps);
        // slotPlus: how the game kept up, said once when it stops (see `Pace`).
        let mut pace = Pace::default();
        let mut transport: Option<Box<dyn LinkChannel>> = None;
        let mut cable: Option<Cable> = None;
        let mut cable_presents = 0u32;
        let mut cable_stalls = 0u32;
        let mut cable_said = Instant::now();
        let mut cable_core = Duration::ZERO;
        let mut cable_wait = Duration::ZERO;
        let mut ff = (0u32, 0u32, Duration::ZERO, Instant::now());
        // Fast forward's quarter frames owed, for its 1.5x (slotPlus's `owed`
        // is the normal-speed pacer above).
        let mut ff_owed = 0u32;
        let mut traffic = LinkTraffic::new();
        while !self.shared.stop.load(Ordering::Relaxed) {
            for cmd in self.cmds.try_iter() {
                self.apply(cmd, core.as_mut(), &mut transport, &mut cable, &link);
            }

            let mut heard_now = 0;
            if let Some(t) = transport.as_mut() {
                match cable.as_mut() {
                    Some(c) => {
                        while let Some(buf) = t.try_recv() {
                            c.accept(&buf);
                        }
                        if let Some(state) = c.take_state() {
                            let own = core.serialize().unwrap_or_default();
                            if !link_state::same_bios(&state, &own) {
                                eprintln!("slot: cable: the host runs another GBA BIOS");
                                self.shared.bios_mismatch.store(true, Ordering::Relaxed);
                            } else {
                                match core.unserialize(&state) {
                                    Ok(()) => {
                                        self.shared.cuts.fetch_add(1, Ordering::Relaxed);
                                        eprintln!(
                                        "slot: cable: restored {} bytes, running the host's game",
                                        state.len()
                                    );
                                        self.shared.sav_refused.store(true, Ordering::Release);
                                        self.shared.resume_refused.store(true, Ordering::Release);
                                        c.prime();
                                        t.send(NETPACKET_RELIABLE, &cable::ready_packet());
                                    }
                                    Err(e) => eprintln!("slot: cable: the state was refused: {e}"),
                                }
                            }
                        }
                    }
                    None => {
                        heard_now = drain_transport(t.as_mut(), &link, MAX_LINK_PACKETS_PER_PRESENT)
                    }
                }
                if t.peer_ended() {
                    self.shared.peer_ended.store(true, Ordering::Relaxed);
                }
                if t.is_closed() {
                    self.shared.link_lost.store(true, Ordering::Relaxed);
                }
            }
            core.pump_link();
            let mut sent_now = flush_outbound(&mut transport, &link);

            let speed = self.speed();
            self.shared.observed.store(speed as u8, Ordering::Release);
            let ff_sound = self.shared.ff_sound.load(Ordering::Relaxed);
            let rewinding = speed != Speed::Paused && self.shared.rewind.load(Ordering::Relaxed);
            let gate = (
                speed == Speed::Fast && !ff_sound,
                speed == Speed::Paused || rewinding,
            );
            if gate != gated {
                ring.set_muted(gate.0);
                ring.set_idle(gate.1);
                gated = gate;
            }
            let lock = self.shared.driven.load(Ordering::Relaxed)
                && speed == Speed::Normal
                && !rewinding
                && transport.is_none();
            if lock != self.shared.locked.load(Ordering::Relaxed) {
                self.shared.locked.store(lock, Ordering::Release);
                deadline = Instant::now();
                rate.restart(deadline, self.current_tick());
                self.shared.clocked.notify_all();
            }
            core.set_throttle(match speed {
                _ if rewinding => slot_retro::Throttle::Rewinding,
                Speed::Paused => slot_retro::Throttle::Paused,
                Speed::Normal => slot_retro::Throttle::Normal,
                Speed::Fast => slot_retro::Throttle::FastForward {
                    rate: self.shared.fast_quarters.load(Ordering::Relaxed) as f32 / 4.0,
                },
            });
            let input = ButtonMask(self.shared.input.load(Ordering::Relaxed));
            core.set_touch(unpack_touch(self.shared.touch.load(Ordering::Relaxed)));
            core.set_lid(self.shared.lid.load(Ordering::Relaxed));
            crate::latency::emu_frame(input.0);
            let mut span = 1u32;
            let ceiling = match speed {
                Speed::Paused => 0,
                // Each display tick the core missed is owed its share of frames.
                Speed::Normal if lock => (0..due).map(|_| owed.take()).sum(),
                Speed::Normal => owed.take(),
                Speed::Fast => {
                    ff_owed += self.shared.fast_quarters.load(Ordering::Relaxed);
                    let whole = ff_owed / 4;
                    ff_owed %= 4;
                    whole
                }
            };
            if speed != Speed::Fast {
                ff_owed = 0;
            }
            if rewinding {
                if let Some(state) = rewind.pop() {
                    if let Err(e) = core.unserialize(&state) {
                        eprintln!("slot: rewind: {e}");
                    }
                    core.set_frame_skip(false);
                    core.run_frame(ButtonMask(0));
                    self.publish(core.video_xrgb8888(), core.frame_size(), core.game_rect());
                    self.shared
                        .lcd_icons
                        .store(core.lcd_icons(), Ordering::Relaxed);
                }
                self.shared
                    .rewind_fill
                    .store(rewind.fill(), Ordering::Relaxed);
                let _ = core.take_audio();
            } else if ceiling > 0 {
                let one = FAST_TARGET.saturating_sub(post_cost);
                if speed == Speed::Fast {
                    span = cost.span(one, ceiling);
                }
                if lock && speed == Speed::Normal {
                    span = locked_span(due);
                }
                let ceiling = match lock && speed == Speed::Normal {
                    true => ceiling,
                    false => ceiling * span,
                };
                let budget = one + PRESENT * (span - 1);
                let began = Instant::now();
                let mut ran = 0u32;
                let (mut skipped, mut drawn) = (None::<Duration>, Duration::ZERO);
                loop {
                    ran += 1;
                    // At normal speed the frames a present is owed are all
                    // run: dropping one when the estimate says it won't fit
                    // never gets it back, and the game just runs slow. Only
                    // fast forward trims to the time it has.
                    let last = ran >= ceiling
                        || (speed == Speed::Fast && cost.last(began.elapsed(), budget));
                    let face_xy = self.shared.face_xy.load(Ordering::Relaxed);
                    let mut input = mask_for(face_xy || core.takes_xy(), input, turbo_frame);
                    // slotPlus: a button with its turbo on is let go every other three frames.
                    if !(turbo_frame / 3).is_multiple_of(2) {
                        input.0 &= !self.shared.turbo.load(Ordering::Relaxed);
                    }
                    turbo_frame = turbo_frame.wrapping_add(1);
                    let ask = !last
                        || (speed == Speed::Normal
                            && self.shared.skip_slow.load(Ordering::Relaxed)
                            && last_took > SLOW_FRAME);
                    core.set_frame_skip(ask);
                    let after_ask = asked;
                    asked = ask;
                    let frame_began = Instant::now();
                    match cable.as_mut() {
                        Some(c) => {
                            if let Some(t) = transport.as_deref_mut() {
                                t.send(NETPACKET_RELIABLE, &c.sample(input));
                            }
                            let waited = Instant::now();
                            let ready = loop {
                                if let Some(pair) = c.ready() {
                                    break Some(pair);
                                }
                                if began.elapsed() + cost.draw > budget {
                                    break None;
                                }
                                if let Some(t) = transport.as_deref_mut() {
                                    while let Some(buf) = t.try_recv() {
                                        c.accept(&buf);
                                    }
                                }
                                std::thread::sleep(Duration::from_micros(250));
                            };
                            cable_wait += waited.elapsed();
                            match ready {
                                Some((p0, p1)) => {
                                    core.run_frame_linked(p0, p1);
                                    c.advance();
                                    self.shared.linked.fetch_add(1, Ordering::Relaxed);
                                }
                                None => {
                                    cable_stalls += 1;
                                    c.stall();
                                    self.shared.link_lost.store(
                                        c.stalled() >= cable::QUIET_FRAMES,
                                        Ordering::Relaxed,
                                    );
                                    break;
                                }
                            }
                        }
                        None => {
                            core.set_pointer(unpack_pointer(
                                self.shared.pointer.load(Ordering::Relaxed),
                            ));
                            let stick = self.shared.analog.load(Ordering::Relaxed);
                            let (x, y) = (stick as u16 as i16, (stick >> 16) as u16 as i16);
                            pace.stick(x, y);
                            core.set_analog(x, y);
                            core.run_frame(input)
                        }
                    }
                    let took = frame_began.elapsed();
                    last_took = took;
                    core_trace.frame(took, after_ask);
                    if last {
                        drawn = took;
                    } else {
                        skipped = Some(skipped.map_or(took, |w| w.max(took)));
                    }
                    if last {
                        break;
                    }
                }
                let core_time = began.elapsed();
                cost.measured(skipped, drawn);
                core_trace.report_when_due();
                if speed == Speed::Normal {
                    pace.ran(ran, core_time);
                }
                if cable.is_some() {
                    cable_presents += 1;
                    cable_core += core_time;
                    if cable_said.elapsed() >= Duration::from_secs(5) {
                        let secs = cable_said.elapsed().as_secs_f32();
                        eprintln!(
                            "slot: cable: {} presents, {} stalled, {:.1} fps, {:.1} ms core ({:.1} ms waiting) of {:.1} ms present",
                            cable_presents,
                            cable_stalls,
                            (cable_presents - cable_stalls) as f32 / secs,
                            cable_core.as_secs_f32() * 1000.0 / cable_presents as f32,
                            cable_wait.as_secs_f32() * 1000.0 / cable_presents as f32,
                            secs * 1000.0 / cable_presents as f32,
                        );
                        cable_presents = 0;
                        cable_stalls = 0;
                        cable_core = Duration::ZERO;
                        cable_wait = Duration::ZERO;
                        cable_said = Instant::now();
                    }
                }
                fast_span = Some((began, core_time));
                if speed != Speed::Fast {
                    ff = (0, 0, Duration::ZERO, Instant::now());
                } else if crate::session::trace() {
                    ff = (ff.0 + 1, ff.1 + ran, ff.2 + core_time, ff.3);
                    if ff.0 == 300 {
                        let secs = ff.3.elapsed().as_secs_f32();
                        eprintln!(
                            "slot: ff: {:.1} frames a present, {:.0} fps, {:.1} ms core of {:.1} ms present, {:.1} ms after",
                            ff.1 as f32 / 300.0,
                            ff.1 as f32 / secs,
                            ff.2.as_secs_f32() * 1000.0 / 300.0,
                            secs * 1000.0 / 300.0,
                            post_cost.as_secs_f32() * 1000.0,
                        );
                        ff = (0, 0, Duration::ZERO, Instant::now());
                    }
                }
                sent_now += flush_outbound(&mut transport, &link);
                if transport.is_some() && crate::session::trace() {
                    if let Some(line) = traffic.present(heard_now, sent_now, Instant::now()) {
                        eprintln!("{line}");
                    }
                }
                self.publish(core.video_xrgb8888(), core.frame_size(), core.game_rect());
                self.shared
                    .lcd_icons
                    .store(core.lcd_icons(), Ordering::Relaxed);
                self.frame_done(served);

                since_snapshot += 1;
                if cable.is_some()
                    || speed == Speed::Fast
                    || !self.shared.recording.load(Ordering::Relaxed)
                {
                    since_snapshot = 0;
                }
                if since_snapshot >= SNAPSHOT_EVERY {
                    since_snapshot = 0;
                    if let Ok(state) = core.serialize() {
                        rewind.push(state);
                        self.shared
                            .rewind_fill
                            .store(rewind.fill(), Ordering::Relaxed);
                    }
                }

                let audio = core.take_audio();
                if speed == Speed::Normal {
                    owed.observe(ran, audio.len() / 2, av.sample_rate);
                }
                if speed == Speed::Normal || ff_sound {
                    let target = drc_target(ring.capacity_frames());
                    let queued = ring.queued_frames();
                    if lock && scale == 0.0 {
                        scale = self.shared.present_ns.load(Ordering::Relaxed) as f64
                            / PRESENT.as_nanos() as f64;
                    }
                    let base = if lock { scale } else { 1.0 };
                    resampler.set_ratio(
                        drc_ratio(queued, target)
                            * base
                            * audio_span(speed, owed.nominal(), span, ran),
                    );
                    resampler.process(&audio, &mut out);
                    crate::audio::volume::apply(
                        &mut out,
                        self.shared.volume.load(Ordering::Relaxed),
                    );
                    ring.push_blocking(&out);
                    paced += 1;
                    if crate::session::trace() && paced.is_multiple_of(TRACE_EVERY) {
                        let (dropped, starved) = (ring.overruns(), ring.underruns());
                        eprintln!(
                            "slot: audio: {queued}/{target} queued, {dropped} dropped, {starved} starved, {} xruns, locked {lock} at {scale:.5}, core {:.2} fps",
                            ring.xruns(),
                            owed.implied_fps().unwrap_or(av.fps)
                        );
                    }
                }
            }

            if let Some((began, core_time)) = fast_span.take() {
                post_cost = blend(post_cost, began.elapsed().saturating_sub(core_time));
            }
            self.frame_done(served);
            if lock {
                let patience = if stalled { PRESENT } else { STALL };
                let until = Instant::now() + patience;
                loop {
                    match self.shared.next_tick(served, until) {
                        Wait::Tick(tick, sent) => {
                            due = match tick - served {
                                n if n <= MAX_CATCH_UP => n as u32,
                                _ => 1,
                            };
                            served = tick;
                            stalled = false;
                            let fixed = self.shared.fixed_present.load(Ordering::Relaxed);
                            if fixed {
                                scale = self.shared.present_ns.load(Ordering::Relaxed) as f64
                                    / PRESENT.as_nanos() as f64;
                            }
                            if let Some(measured) = lock_scale(fixed, &mut rate, sent, tick) {
                                scale = measured;
                            }
                        }
                        Wait::Request => {
                            for cmd in self.cmds.try_iter() {
                                self.apply(cmd, core.as_mut(), &mut transport, &mut cable, &link);
                            }
                            continue;
                        }
                        Wait::Late => {
                            pace.late += 1;
                            rate.stalled();
                            stalled = true;
                            due = 1;
                        }
                    }
                    break;
                }
                continue;
            }
            due = 0;
            deadline += PRESENT * span;
            let now = Instant::now();
            match deadline.checked_duration_since(now) {
                Some(wait) => std::thread::sleep(wait),
                None => deadline = now,
            }
        }
        for cmd in self.cmds.try_iter() {
            self.apply(cmd, core.as_mut(), &mut transport, &mut cable, &link);
        }
        ring.set_muted(false);
        ring.set_idle(false);
        if let Some(said) = pace.said(av.fps, owed.implied_fps()) {
            eprintln!("slot: emu: {said}");
        }
        if let Some(said) = pace.said_stick() {
            eprintln!("slot: emu: {said}");
        }
        let (dropped, starved, xruns) = (ring.overruns(), ring.underruns(), ring.xruns());
        if dropped > 0 || starved > 0 || xruns > 0 || crate::session::trace() {
            eprintln!("slot: audio: {dropped} samples dropped, {starved} starved, {xruns} xruns");
        }
    }

    fn apply(
        &self,
        cmd: Cmd,
        core: &mut dyn RetroCore,
        transport: &mut Option<Box<dyn LinkChannel>>,
        cable: &mut Option<Cable>,
        link: &Link,
    ) {
        match cmd {
            Cmd::Save(reply) => match core.serialize() {
                Ok(state) => {
                    let _ = reply.send(self.for_card(state));
                }
                Err(e) => eprintln!("slot: {e}"),
            },
            Cmd::Load(state) => {
                if let Err(e) = core.unserialize(&self.for_core(state)) {
                    eprintln!("slot: {e}");
                }
                self.shared.cuts.fetch_add(1, Ordering::Relaxed);
            }
            Cmd::Refresh => match core.serialize() {
                Ok(state) => {
                    self.shared.cuts.fetch_add(1, Ordering::Relaxed);
                    core.set_frame_skip(true);
                    core.run_frame(ButtonMask(0));
                    core.set_frame_skip(false);
                    core.run_frame(ButtonMask(0));
                    self.publish(core.video_xrgb8888(), core.frame_size(), core.game_rect());
                    self.shared
                        .lcd_icons
                        .store(core.lcd_icons(), Ordering::Relaxed);
                    let _ = core.take_audio();
                    if let Err(e) = core.unserialize(&state) {
                        eprintln!("slot: refresh: {e}");
                    }
                }
                Err(e) => eprintln!("slot: refresh: {e}"),
            },
            Cmd::Sav(reply) => {
                let _ = reply.send(core.save_ram());
            }
            Cmd::Thumb(reply) => {
                let _ = reply.send(crate::thumb::png_of(
                    core.video_xrgb8888(),
                    core.video_size(),
                ));
            }
            Cmd::BeginLink(client_id, t) => {
                self.shared.link_lost.store(false, Ordering::Relaxed);
                self.shared.peer_ended.store(false, Ordering::Relaxed);
                self.shared.bios_mismatch.store(false, Ordering::Relaxed);
                link.clear();
                core.start_link(client_id);
                link.set_active(true);
                *transport = Some(t);
            }
            Cmd::BeginCable(player, t) => {
                self.shared.link_lost.store(false, Ordering::Relaxed);
                self.shared.peer_ended.store(false, Ordering::Relaxed);
                self.shared.bios_mismatch.store(false, Ordering::Relaxed);
                let mut c = Cable::new(player);
                let mut wire = t;
                if player == 0 {
                    match core.serialize() {
                        Ok(state) => {
                            eprintln!("slot: cable: sending {} bytes of state", state.len());
                            for p in cable::state_packets(&state) {
                                wire.send(NETPACKET_RELIABLE, &p);
                            }
                        }
                        Err(e) => eprintln!("slot: cable: the core would not serialize: {e}"),
                    }
                    c.prime();
                }
                *cable = Some(c);
                *transport = Some(wire);
            }
            Cmd::SetOption(key, value) => {
                core.set_option(&key, &value);
            }
            Cmd::Reset => {
                core.reset();
                self.shared.cuts.fetch_add(1, Ordering::Relaxed);
            }
            Cmd::EndLink => {
                self.shared.link_lost.store(false, Ordering::Relaxed);
                self.shared.peer_ended.store(false, Ordering::Relaxed);
                self.shared.bios_mismatch.store(false, Ordering::Relaxed);
                *cable = None;
                core.stop_link();
                if let Some(t) = transport.as_mut() {
                    t.send_end();
                }
                *transport = None;
                link.clear();
                link.set_active(false);
            }
        }
    }

    fn frame_done(&self, served: u64) {
        let mut clock = self.shared.clock.lock().unwrap_or_else(|e| e.into_inner());
        if clock.done < served {
            clock.done = served;
            self.shared.clocked.notify_all();
        }
    }

    fn current_tick(&self) -> u64 {
        self.shared
            .clock
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .tick
    }

    fn publish(&self, video: &[u8], shown: (u32, u32), game_rect: Option<[u32; 4]>) {
        self.frames.set_shown(shown);
        self.frames.set_game_rect(game_rect);
        let mut buf = self.frames.take_write();
        buf.clear();
        buf.extend_from_slice(video);
        self.frames
            .publish(buf, self.shared.cuts.load(Ordering::Relaxed));
        self.shared.published.fetch_add(1, Ordering::Relaxed);
        crate::latency::published();
    }

    fn speed(&self) -> Speed {
        Speed::from_u8(self.shared.speed.load(Ordering::Relaxed))
    }
}

const NO_TOUCH: u32 = u32::MAX;

fn pack_touch(at: Option<(u8, u8)>) -> u32 {
    at.map_or(NO_TOUCH, |(x, y)| (x as u32) << 8 | y as u32)
}

fn unpack_touch(packed: u32) -> Option<(u8, u8)> {
    (packed != NO_TOUCH).then_some(((packed >> 8) as u8, packed as u8))
}

fn flush_outbound(transport: &mut Option<Box<dyn LinkChannel>>, link: &Link) -> u32 {
    let Some(t) = transport.as_deref_mut() else {
        return 0;
    };
    let mut sent = 0;
    while let Some(packet) = link.take_outbound() {
        t.send(NETPACKET_RELIABLE, &packet);
        sent += 1;
    }
    sent
}

/// A link's traffic as the emulator sees it, for `Config/trace`: packets in and out, the most
/// that arrived in one present, and the longest wait between presents that brought any. A burst
/// after a silence is what Wi-Fi does to a link that sends a packet a frame (armGBA's Wireless
/// Adapter keeps only four unread).
struct LinkTraffic {
    presents: u32,
    sent: u32,
    heard: u32,
    most: u32,
    bursts: u32,
    last_heard: Option<Instant>,
    silence: Duration,
}

impl LinkTraffic {
    const EVERY: u32 = 300;
    /// More than armGBA's Wireless Adapter queue holds.
    const BURST: u32 = 4;

    fn new() -> Self {
        LinkTraffic {
            presents: 0,
            sent: 0,
            heard: 0,
            most: 0,
            bursts: 0,
            last_heard: None,
            silence: Duration::ZERO,
        }
    }

    fn present(&mut self, heard: u32, sent: u32, now: Instant) -> Option<String> {
        self.presents += 1;
        self.sent += sent;
        self.heard += heard;
        self.most = self.most.max(heard);
        if heard > Self::BURST {
            self.bursts += 1;
        }
        if heard > 0 {
            if let Some(last) = self.last_heard {
                self.silence = self.silence.max(now - last);
            }
            self.last_heard = Some(now);
        }
        if self.presents < Self::EVERY {
            return None;
        }
        let line = format!(
            "slot: link: {} in, {} out over {} presents; most {} in one present, {} presents over {}; longest silence {:.0} ms",
            self.heard,
            self.sent,
            self.presents,
            self.most,
            self.bursts,
            Self::BURST,
            self.silence.as_secs_f64() * 1000.0
        );
        let last = self.last_heard;
        *self = LinkTraffic::new();
        self.last_heard = last;
        Some(line)
    }
}

fn blend(estimate: Duration, measured: Duration) -> Duration {
    (estimate * (COST_BLEND - 1) + measured) / COST_BLEND
}

struct FrameCost {
    skip: Duration,
    draw: Duration,
    seeded: bool,
}

impl FrameCost {
    fn seed() -> Self {
        FrameCost {
            skip: PRESENT,
            draw: PRESENT,
            seeded: true,
        }
    }

    fn last(&self, elapsed: Duration, budget: Duration) -> bool {
        elapsed + self.skip + self.draw > budget
    }

    fn frames(&self, budget: Duration, ceiling: u32) -> u32 {
        let mut elapsed = Duration::ZERO;
        let mut ran = 0;
        loop {
            ran += 1;
            let last = ran >= ceiling || self.last(elapsed, budget);
            elapsed += if last { self.draw } else { self.skip };
            if last {
                return ran;
            }
        }
    }

    fn span(&self, budget: Duration, ceiling: u32) -> u32 {
        if self.seeded {
            return 1;
        }
        if self.frames(budget, ceiling) < ceiling {
            2
        } else {
            1
        }
    }

    fn measured(&mut self, skip: Option<Duration>, draw: Duration) {
        if self.seeded {
            self.seeded = false;
            self.draw = draw;
            self.skip = skip.unwrap_or(draw).min(draw);
            return;
        }
        let follow = |estimate: Duration, seen: Duration| {
            if seen > estimate {
                seen
            } else {
                blend(estimate, seen)
            }
        };
        self.draw = follow(self.draw, draw);
        self.skip = match skip {
            Some(skip) => follow(self.skip, skip),
            None => self.skip.min(self.draw),
        };
    }
}

struct TickRate {
    began: Instant,
    start_tick: u64,
    clean: bool,
}

impl TickRate {
    fn new(now: Instant, tick: u64) -> Self {
        TickRate {
            began: now,
            start_tick: tick,
            clean: true,
        }
    }

    fn restart(&mut self, now: Instant, tick: u64) {
        *self = TickRate::new(now, tick);
    }

    fn stalled(&mut self) {
        self.clean = false;
    }

    fn served(&mut self, now: Instant, tick: u64) -> Option<f64> {
        let ticks = tick.saturating_sub(self.start_tick);
        if ticks < u64::from(RATE_WINDOW) {
            return None;
        }
        let present = (now - self.began).as_secs_f64() / ticks as f64;
        let clean = self.clean;
        self.restart(now, tick);
        clean.then(|| present / PRESENT.as_secs_f64())
    }
}

fn lock_scale(fixed: bool, rate: &mut TickRate, sent: Instant, tick: u64) -> Option<f64> {
    let measured = rate.served(sent, tick);
    (!fixed).then_some(measured).flatten()
}

fn drain_transport(transport: &mut dyn LinkChannel, link: &Link, cap: u32) -> u32 {
    let mut heard = 0;
    for _ in 0..cap {
        let Some(packet) = transport.try_recv() else {
            break;
        };
        link.push_inbound(packet);
        heard += 1;
    }
    heard
}

#[cfg(test)]
mod tests {
    #[test]
    fn link_traffic_reports_bursts_and_silences_every_300_presents() {
        let mut t = super::LinkTraffic::new();
        let start = std::time::Instant::now();
        let ms = |n: u64| start + std::time::Duration::from_millis(n);
        let mut line = None;
        for p in 0..300u64 {
            // A packet a present, but none for presents 100-109, then the ten arrive together.
            let heard = match p {
                100..=109 => 0,
                110 => 11,
                _ => 1,
            };
            line = t.present(heard, 1, ms(p * 16));
        }
        let line = line.expect("a line at the 300th present");
        assert!(line.contains("300 out"), "{line}");
        assert!(
            line.contains("most 11 in one present, 1 presents over 4"),
            "{line}"
        );
        assert!(line.contains("longest silence 176 ms"), "{line}");
        assert!(t.present(1, 1, ms(4800)).is_none(), "counts start again");
    }

    #[test]
    fn a_core_near_sixty_is_owed_one_frame_every_present() {
        for fps in [0.0, 59.73, 59.8, 60.0] {
            let mut owed = Owed::new(fps);
            for present in 0..1000 {
                assert_eq!(owed.take(), 1, "{fps} fps, present {present}");
            }
        }
    }

    #[test]
    fn audio_is_stretched_by_the_same_amount_every_present_at_normal_speed() {
        let mut owed = Owed::new(75.0);
        let ratios: Vec<f64> = (0..40)
            .map(|_| {
                let ran = owed.take();
                audio_span(Speed::Normal, owed.nominal(), 1, ran)
            })
            .collect();
        assert!(
            ratios.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-12),
            "the ratio changed from present to present: {ratios:?}"
        );
        assert!((ratios[0] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_core_near_sixty_keeps_a_ratio_of_one_at_normal_speed() {
        let owed = Owed::new(59.7);
        assert_eq!(audio_span(Speed::Normal, owed.nominal(), 1, 1), 1.0);
    }

    #[test]
    fn fast_forward_still_divides_by_the_frames_that_ran() {
        assert_eq!(audio_span(Speed::Fast, 1.25, 1, 4), 0.25);
        assert_eq!(audio_span(Speed::Fast, 1.0, 2, 6), 2.0 / 6.0);
    }

    #[test]
    fn a_75_fps_core_is_owed_five_frames_every_four_presents() {
        let mut owed = Owed::new(75.0);
        let runs: Vec<u32> = (0..400).map(|_| owed.take()).collect();
        assert!(runs.iter().all(|n| (1..=2).contains(n)), "{runs:?}");
        assert_eq!(runs.iter().sum::<u32>(), 500);
        assert_eq!(&runs[..4], &[1, 1, 1, 2]);
    }

    /// Run `presents` presents of a game whose frames each carry
    /// `samples_per_frame` stereo samples, and return what the core is then
    /// taken to run at.
    fn settled_fps(owed: &mut Owed, samples_per_frame: usize, presents: u32) -> f64 {
        for _ in 0..presents {
            let ran = owed.take();
            owed.observe(ran, ran as usize * samples_per_frame, 44_100.0);
        }
        owed.implied_fps().unwrap()
    }

    #[test]
    fn a_fast_core_follows_the_refresh_its_audio_implies() {
        let mut owed = Owed::new(75.0);
        let fps = settled_fps(&mut owed, 630, 600);
        assert!((fps - 70.0).abs() < 0.5, "{fps}");
        let runs: u32 = (0..700).map(|_| owed.take()).sum();
        assert!(
            (runs as i32 - 817).abs() <= 2,
            "{runs} frames in 700 presents"
        );
    }

    #[test]
    fn a_game_at_the_nominal_rate_stays_there() {
        let mut owed = Owed::new(75.0);
        let fps = settled_fps(&mut owed, 588, 600);
        assert!((fps - 75.0).abs() < 0.5, "{fps}");
    }

    #[test]
    fn a_wild_audio_reading_cannot_push_the_rate_out_of_range() {
        let mut owed = Owed::new(75.0);
        let fps = settled_fps(&mut owed, 5_000, 600);
        assert_eq!(fps, OWED_FPS_RANGE.0);
        let mut owed = Owed::new(75.0);
        let fps = settled_fps(&mut owed, 10, 600);
        assert_eq!(fps, OWED_FPS_RANGE.1);
    }

    #[test]
    fn a_core_near_sixty_never_adapts() {
        let mut owed = Owed::new(59.7);
        owed.observe(1, 100, 44_100.0);
        assert!(owed.implied_fps().is_none());
        assert_eq!((0..5).map(|_| owed.take()).collect::<Vec<_>>(), [1; 5]);
    }

    #[test]
    fn a_present_with_no_audio_is_ignored() {
        let mut owed = Owed::new(75.0);
        owed.observe(2, 0, 44_100.0);
        owed.observe(0, 600, 44_100.0);
        assert!((owed.implied_fps().unwrap() - 75.0).abs() < 1e-6);
    }

    use super::*;
    use slot_retro::LoopbackLink;

    const PANEL: Duration = Duration::from_micros(16_760);

    fn frames_in(cost: &FrameCost, budget: Duration, ceiling: u32) -> u32 {
        cost.frames(budget, ceiling)
    }

    #[test]
    fn a_core_that_cannot_reach_its_ceiling_in_one_refresh_spans_two() {
        let cost = FrameCost {
            skip: ms(4.8),
            draw: ms(5.7),
            seeded: false,
        };
        assert_eq!(cost.span(ms(11.9), 6), 2);
        assert!(frames_in(&cost, ms(11.9) + PRESENT, 12) >= 5);
    }

    #[test]
    fn an_unmeasured_core_keeps_one_refresh() {
        let cost = FrameCost::seed();
        assert_eq!(cost.span(ms(11.9), 6), 1);
    }

    #[test]
    fn a_core_that_reaches_its_ceiling_keeps_one_refresh() {
        let cost = FrameCost {
            skip: ms(1.2),
            draw: ms(2.0),
            seeded: false,
        };
        assert_eq!(cost.span(ms(11.9), 6), 1);
    }

    fn ms(ms: f64) -> Duration {
        Duration::from_secs_f64(ms / 1000.0)
    }

    #[test]
    fn a_core_whose_skipped_frames_fit_runs_more_than_one_a_present() {
        let cost = FrameCost {
            skip: ms(4.8),
            draw: ms(5.7),
            seeded: false,
        };
        assert_eq!(frames_in(&cost, ms(11.9), 6), 2);
    }

    #[test]
    fn cheap_frames_run_up_to_the_ceiling() {
        let cost = FrameCost {
            skip: ms(1.2),
            draw: ms(2.0),
            seeded: false,
        };
        assert_eq!(frames_in(&cost, ms(11.9), 6), 6);
    }

    #[test]
    fn a_present_never_plans_past_its_budget() {
        let cost = FrameCost {
            skip: ms(4.8),
            draw: ms(5.7),
            seeded: false,
        };
        for budget in [5.0, 8.0, 11.9, 14.0, 20.0] {
            let n = frames_in(&cost, ms(budget), 6);
            let planned = cost.skip * (n - 1) + cost.draw;
            assert!(
                n == 1 || planned <= ms(budget),
                "{n} frames plan {planned:?} into {budget} ms"
            );
        }
    }

    #[test]
    fn with_no_skipped_frame_yet_the_skip_estimate_follows_the_drawn_one() {
        let mut cost = FrameCost::seed();
        for _ in 0..12 {
            cost.measured(None, ms(3.6));
        }
        assert_eq!(cost.skip, cost.draw);
        assert!(frames_in(&cost, ms(13.6), 6) > 1);
    }

    #[test]
    fn a_slow_frame_raises_its_estimate_at_once_and_a_fast_one_lowers_it_slowly() {
        let mut cost = FrameCost {
            skip: ms(4.0),
            draw: ms(5.0),
            seeded: false,
        };
        cost.measured(Some(ms(9.0)), ms(5.0));
        assert_eq!(cost.skip, ms(9.0));
        cost.measured(Some(ms(1.0)), ms(5.0));
        assert!(cost.skip > ms(6.0) && cost.skip < ms(9.0));
        cost.measured(None, ms(5.0));
        assert!(
            cost.skip <= cost.draw,
            "a skipped frame was costed above a drawn one"
        );
    }

    fn run_window(rate: &mut TickRate, start: Instant, ticks_per_frame: u64) -> Option<f64> {
        let mut scale = None;
        let mut tick = rate.start_tick;
        while scale.is_none() {
            tick += ticks_per_frame;
            scale = rate.served(start + PANEL * (tick - rate.start_tick) as u32, tick);
        }
        scale
    }

    fn near_panel(scale: Option<f64>) -> bool {
        scale.is_some_and(|s| (s - PANEL.as_secs_f64() / PRESENT.as_secs_f64()).abs() < 1e-3)
    }

    #[test]
    fn a_worker_serving_two_ticks_a_frame_still_measures_the_panel() {
        let start = Instant::now();
        let mut rate = TickRate::new(start, 0);
        let scale = run_window(&mut rate, start, 2);
        assert!(near_panel(scale), "measured {scale:?}");
    }

    #[test]
    fn a_pause_before_the_lock_returns_is_not_measured() {
        let start = Instant::now();
        let mut rate = TickRate::new(start, 0);
        rate.served(start + PANEL * 10, 10);
        let back = start + PANEL * 10 + Duration::from_secs(6);
        rate.restart(back, 370);
        let scale = run_window(&mut rate, back, 1);
        assert!(near_panel(scale), "measured {scale:?}");
    }

    #[test]
    fn a_tick_keeps_the_time_the_loop_sent_it() {
        let ring = Arc::new(crate::audio::Ring::new(4096));
        let handle = EmuHandle::spawn(
            Box::new(slot_retro::MockCore::new()),
            "mock".into(),
            ring,
            None,
            None,
        );
        let sent = Instant::now();
        handle.tick(PRESENT);
        std::thread::sleep(Duration::from_millis(40));
        match handle
            .shared
            .next_tick(0, Instant::now() + Duration::from_millis(1))
        {
            Wait::Tick(_, at) => assert!(
                at.duration_since(sent) < Duration::from_millis(10),
                "the tick was stamped when the worker read it, {:?} after it was sent",
                at.duration_since(sent)
            ),
            _ => panic!("no tick"),
        }
    }

    #[test]
    fn a_fixed_panel_period_is_never_remeasured_from_a_slow_loop() {
        let start = Instant::now();
        let slow = PANEL + Duration::from_millis(3);
        let mut fixed = TickRate::new(start, 0);
        let mut free = TickRate::new(start, 0);
        let (mut from_fixed, mut from_free) = (None, None);
        for t in 1..=u64::from(RATE_WINDOW) {
            let at = start + slow * t as u32;
            from_fixed = from_fixed.or(lock_scale(true, &mut fixed, at, t));
            from_free = from_free.or(lock_scale(false, &mut free, at, t));
        }
        assert_eq!(
            from_fixed, None,
            "a fixed panel period was re-measured from a late loop"
        );
        assert!(
            from_free.is_some_and(|s| s > 1.1),
            "a free period was not measured: {from_free:?}"
        );
    }

    #[test]
    fn a_window_with_a_stall_is_dropped() {
        let start = Instant::now();
        let mut rate = TickRate::new(start, 0);
        rate.stalled();
        let first: Vec<_> = (1..=u64::from(RATE_WINDOW))
            .filter_map(|t| rate.served(start + PANEL * t as u32, t))
            .collect();
        assert!(first.is_empty(), "a stalled window gave {first:?}");
        let next = start + PANEL * RATE_WINDOW;
        assert!(near_panel(run_window(&mut rate, next, 1)));
    }

    #[test]
    fn drain_transport_stops_at_the_cap_and_leaves_the_rest_queued() {
        let mut transport = LoopbackLink::default();
        for i in 0..10u8 {
            transport.send(0, &[i]);
        }
        let link = Link::default();

        drain_transport(&mut transport, &link, 4);

        let mut got = Vec::new();
        while let Some(p) = link.take_inbound() {
            got.push(p[0]);
        }
        assert_eq!(
            got,
            vec![0, 1, 2, 3],
            "the cap must stop the drain, not just slow it"
        );
        assert_eq!(
            transport.try_recv(),
            Some(vec![4]),
            "packets past the cap must stay queued in the transport, not be dropped"
        );
    }

    #[test]
    fn drain_transport_moves_everything_under_the_cap() {
        let mut transport = LoopbackLink::default();
        transport.send(0, b"one");
        transport.send(0, b"two");
        let link = Link::default();

        drain_transport(&mut transport, &link, MAX_LINK_PACKETS_PER_PRESENT);

        assert_eq!(link.take_inbound().as_deref(), Some(&b"one"[..]));
        assert_eq!(link.take_inbound().as_deref(), Some(&b"two"[..]));
        assert_eq!(link.take_inbound(), None);
    }

    #[test]
    fn a_game_s_pace_is_said_once_it_has_run() {
        let mut pace = Pace::default();
        assert!(
            pace.said(75.47, Some(75.4)).is_none(),
            "nothing ran, nothing to say"
        );
        pace.ran(1, Duration::from_millis(8));
        pace.ran(2, Duration::from_millis(18));
        pace.late = 1;
        assert_eq!(
            pace.said(75.47, Some(75.4)).unwrap(),
            "2 presents at normal speed, 1.50 core frames a present (game 75.47 fps, running 75.40), core 13.0 ms a present (worst 18.0), 1 late"
        );
    }

    #[test]
    fn a_75_fps_core_makes_one_present_of_sound_a_present_when_locked() {
        // Sound made is in proportion to frames run x the span's stretch. Over many presents
        // it must come to one present's worth each, whichever presents ran two frames.
        let mut owed = Owed::new(75.47);
        let (mut made, presents) = (0.0, 6000);
        for _ in 0..presents {
            let ran = owed.take();
            made += f64::from(ran) * audio_span(Speed::Normal, owed.nominal(), locked_span(1), ran);
        }
        let per_present = made / f64::from(presents);
        assert!((per_present - 1.0).abs() < 0.001, "{per_present}");
        // Catching up on two presents at once makes two presents of sound.
        assert_eq!(locked_span(2), 2);
    }

    #[test]
    fn catching_up_on_two_presents_makes_two_presents_of_sound() {
        // slotPlus 3.4: a 60 fps core late for a display tick runs two frames in the next
        // present; their sound is two presents' worth, not four.
        let mut owed = Owed::new(59.83);
        let ran: u32 = (0..2).map(|_| owed.take()).sum();
        let span = locked_span(2);
        let made = f64::from(ran) * audio_span(Speed::Normal, owed.nominal(), span, ran);
        assert!((made - 2.0).abs() < 1e-9, "{made}");
        // And the 75 fps WonderSwan, two ticks at once, the same.
        let mut owed = Owed::new(75.47);
        let (mut made, mut presents) = (0.0, 0);
        for _ in 0..3000 {
            let ran: u32 = (0..2).map(|_| owed.take()).sum();
            let stretch = audio_span(Speed::Normal, owed.nominal(), locked_span(2), ran);
            made += f64::from(ran) * stretch;
            presents += 2;
        }
        assert!((made / f64::from(presents) - 1.0).abs() < 0.001, "{made}");
    }
}

/// A pointer in one word for the emulator thread: bit 33 says there is one,
/// bit 32 that it is pressed, and the low 32 bits hold x and y.
fn pack_pointer(pointer: Option<Pointer>) -> u64 {
    pointer.map_or(0, |p| {
        1 << 33 | u64::from(p.pressed) << 32 | u64::from(p.x as u16) << 16 | u64::from(p.y as u16)
    })
}

/// With tracing on, how long the core takes over its frames, said every
/// five seconds: its frame rate, its mean and slowest frame, and how many
/// frames took longer than a 60 Hz frame has.
struct CoreTrace {
    since: Instant,
    frames: u32,
    total: Duration,
    slowest: Duration,
    over: u32,
    /// Frames run after the core was asked to skip, and their time.
    skipped: u32,
    skipped_total: Duration,
}

/// A frame slower than this leaves too little of a 60 Hz present for the
/// rest of it, so a core that skips when slow skips the next one.
const SLOW_FRAME: Duration = Duration::from_millis(15);

/// The CPU's clock now and at most, in MHz, for the trace.
fn cpu_mhz() -> Option<(u32, u32)> {
    let read = |f: &str| {
        std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu0/cpufreq/{f}"))
            .ok()?
            .trim()
            .parse::<u32>()
            .ok()
    };
    Some((
        read("scaling_cur_freq")? / 1000,
        read("scaling_max_freq")? / 1000,
    ))
}

impl CoreTrace {
    const EVERY: Duration = Duration::from_secs(5);
    const BUDGET: Duration = Duration::from_micros(16_667);

    fn new() -> CoreTrace {
        CoreTrace {
            since: Instant::now(),
            frames: 0,
            total: Duration::ZERO,
            slowest: Duration::ZERO,
            over: 0,
            skipped: 0,
            skipped_total: Duration::ZERO,
        }
    }

    fn frame(&mut self, took: Duration, skipped: bool) {
        if !crate::session::trace() {
            return;
        }
        self.frames += 1;
        if skipped {
            self.skipped += 1;
            self.skipped_total += took;
        }
        self.total += took;
        self.slowest = self.slowest.max(took);
        self.over += u32::from(took > Self::BUDGET);
    }

    fn report_when_due(&mut self) {
        let span = self.since.elapsed();
        if !crate::session::trace() || span < Self::EVERY {
            return;
        }
        if self.frames > 0 {
            let ms = |d: Duration| d.as_secs_f64() * 1000.0;
            let drawn = self.frames - self.skipped;
            let mean = |total: Duration, n: u32| match n {
                0 => "-".to_string(),
                n => format!("{:.1}", ms(total) / f64::from(n)),
            };
            let cpu =
                cpu_mhz().map_or(String::new(), |(now, max)| format!(", cpu {now}/{max} MHz"));
            eprintln!(
                "slot: core: {} frames in {:.1} s ({:.1} fps), mean {:.1} ms, slowest {:.1} ms, {} over 16.7 ms; {} skipped at {} ms, {} drawn at {} ms{cpu}",
                self.frames,
                span.as_secs_f64(),
                f64::from(self.frames) / span.as_secs_f64(),
                ms(self.total) / f64::from(self.frames),
                ms(self.slowest),
                self.over,
                self.skipped,
                mean(self.skipped_total, self.skipped),
                drawn,
                mean(self.total - self.skipped_total, drawn),
            );
        }
        *self = CoreTrace::new();
    }
}

fn unpack_pointer(word: u64) -> Option<Pointer> {
    (word & 1 << 33 != 0).then_some(Pointer {
        x: (word >> 16) as u16 as i16,
        y: word as u16 as i16,
        pressed: word & 1 << 32 != 0,
    })
}

#[cfg(test)]
mod pointer_word {
    use super::*;

    #[test]
    fn a_pointer_survives_the_word_it_is_packed_into() {
        assert_eq!(unpack_pointer(pack_pointer(None)), None);
        for p in [
            Pointer {
                x: -0x7fff,
                y: 0x7fff,
                pressed: true,
            },
            Pointer {
                x: 12,
                y: -3,
                pressed: false,
            },
        ] {
            assert_eq!(unpack_pointer(pack_pointer(Some(p))), Some(p));
        }
    }
}
