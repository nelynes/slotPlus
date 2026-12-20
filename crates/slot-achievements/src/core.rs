use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};

use slot_retro::{
    AchievementBlocks, AchievementMemory, AvInfo, ButtonMask, CoreError, Link, RetroCore, Rumble,
};

use crate::{network, Control, Frame, Live, Service, Status, QUEUE_SIZE};

static NEXT_GAME: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Tracked {
    core: Box<dyn RetroCore>,
    controls: mpsc::Sender<Control>,
    frames: mpsc::SyncSender<Frame>,
    recycled: mpsc::Receiver<Vec<u8>>,
    recycle: mpsc::SyncSender<Vec<u8>>,
    enabled: Arc<AtomicBool>,
    current: Arc<AtomicU64>,
    tracking: Arc<AtomicU64>,
    /// slotPlus: the game's RetroAchievements console, which decides its memory layout.
    console: u32,
    generation: u64,
    sequence: u64,
    timeline: u64,
    allocated: usize,
    /// slotPlus: asked about once a second whether the game is doing something that pauses
    /// achievements, as PokeDaisy's own apps pause them; nothing is checked while it is.
    pause: Option<Box<dyn FnMut() -> bool + Send>>,
    paused: bool,
    status: Arc<Status>,
    /// slotPlus (GKD): for an N64 game, the blocks of memory its set has read, marked by the
    /// worker; only these are copied (`slot_retro::copies_by_block`).
    blocks: Option<Arc<Blocks>>,
    blocks_said: u32,
    /// slotPlus 3.4: for a console checked live (the DS), the game's runtime once the worker
    /// has it, where the core keeps the memory it reads, the timeline it was last checked on
    /// (a new one resets it, as a gap does for copied frames), and earned achievements the
    /// worker's queue had no room for yet.
    live: Option<Live>,
    spans: Vec<slot_retro::LiveSpan>,
    live_timeline: u64,
    unsent: Vec<u32>,
}

/// slotPlus (GKD): the blocks a game's set has read, shared with the worker, which marks them.
pub(crate) struct Blocks(pub(crate) [std::sync::atomic::AtomicU64; 2]);

impl Blocks {
    pub(crate) fn wanted(&self) -> AchievementBlocks {
        [
            self.0[0].load(Ordering::Relaxed),
            self.0[1].load(Ordering::Relaxed),
        ]
    }
    pub(crate) fn mark(&self, read: &AchievementBlocks) {
        for (word, bits) in self.0.iter().zip(read) {
            if *bits != 0 {
                word.fetch_or(*bits, Ordering::Relaxed);
            }
        }
    }
}

/// How many frames apart `pause` is asked.
const PAUSE_EVERY: u64 = 60;

impl Tracked {
    pub fn new(core: Box<dyn RetroCore>, console: u32, service: &Service) -> Self {
        let (recycle, recycled) = mpsc::sync_channel(QUEUE_SIZE + 1);
        Self {
            core,
            controls: service.controls.clone(),
            frames: service.frames.clone(),
            recycled,
            recycle,
            enabled: service.enabled.clone(),
            current: service.current.clone(),
            tracking: service.tracking.clone(),
            console,
            generation: 0,
            sequence: 0,
            timeline: 0,
            allocated: 0,
            pause: None,
            paused: false,
            status: service.status.clone(),
            blocks: slot_retro::copies_by_block(console)
                .then(|| Arc::new(Blocks([AtomicU64::new(0), AtomicU64::new(0)]))),
            blocks_said: 0,
            live: None,
            spans: Vec::new(),
            live_timeline: 0,
            unsent: Vec::new(),
        }
    }

    pub fn pausing(mut self, pause: Box<dyn FnMut() -> bool + Send>) -> Self {
        self.pause = Some(pause);
        self
    }

    fn snapshot(&mut self) {
        self.sequence += 1;
        if self.sequence % PAUSE_EVERY == 1 {
            if let Some(pause) = &mut self.pause {
                self.paused = pause();
                let state = 1 + u8::from(self.paused);
                self.status.paused.store(state, Ordering::Release);
            }
        }
        // Skipped frames leave a gap in the sequence, which resets hit counts as a dropped
        // frame does, so nothing carries across the pause.
        if self.paused {
            return;
        }
        // slotPlus: RAM is copied only once this game's achievements are active, so a game
        // with none, or one still being identified, costs nothing per frame.
        if !self.enabled.load(Ordering::Acquire)
            || self.tracking.load(Ordering::Acquire) != self.generation
        {
            return;
        }
        if self.console == slot_retro::DS_CONSOLE {
            return self.check_live();
        }
        let mut ram = match self.recycled.try_recv() {
            Ok(ram) => ram,
            Err(_) if self.allocated < QUEUE_SIZE + 1 => {
                self.allocated += 1;
                // slotPlus (GKD): as big as this console's memory: 8 MB for an N64 game.
                vec![0; slot_retro::achievement_ram_size(self.console)]
            }
            Err(_) => return,
        };
        let present = self.blocks.as_ref().map(|b| b.wanted());
        let valid = match &present {
            Some(wanted) => self
                .core
                .achievement_memory_blocks(self.console, &mut ram, wanted),
            None => self.core.achievement_memory(self.console, &mut ram),
        };
        if let Some(wanted) = &present {
            let count: u32 = wanted.iter().map(|w| w.count_ones()).sum();
            if count != self.blocks_said {
                self.blocks_said = count;
                eprintln!(
                    "slot: achievements: copying {count} of {} blocks of memory a frame",
                    wanted.len() * 64
                );
            }
        }
        let frame = Frame {
            generation: self.generation,
            sequence: self.sequence,
            timeline: self.timeline,
            earned_at: network::now(),
            ram,
            valid,
            present,
            blocks: self.blocks.clone(),
            recycle: self.recycle.clone(),
            earned: None,
        };
        // In particular, never use send(): HTTPS, fsync, or evaluation must not backpressure
        // gameplay. Sequence gaps reset the worker's hit/delta state before it proceeds.
        if let Err(error) = self.frames.try_send(frame) {
            let (mpsc::TrySendError::Full(frame) | mpsc::TrySendError::Disconnected(frame)) = error;
            let _ = self.recycle.try_send(frame.ram);
        }
    }
}

impl Tracked {
    /// slotPlus 3.4: a frame of a console checked live, on the emulator's thread: the
    /// achievements are tested against the core's memory where it lies, and only what was
    /// earned goes to the worker. If the worker has the runtime just then, this frame is
    /// skipped rather than waited for.
    fn check_live(&mut self) {
        if self.live.is_none() {
            let live = self.status.live.lock().unwrap();
            self.live = live
                .as_ref()
                .filter(|(generation, _)| *generation == self.generation)
                .map(|(_, runtime)| runtime.clone());
        }
        if self.spans.is_empty() {
            self.spans = self.core.achievement_spans(self.console);
        }
        let (Some(live), false) = (&self.live, self.spans.is_empty()) else {
            return;
        };
        let Ok(mut runtime) = live.try_lock() else {
            return;
        };
        if self.live_timeline != self.timeline {
            runtime.reset();
            self.live_timeline = self.timeline;
        }
        let presence = self.sequence % PAUSE_EVERY == 1;
        let earned = runtime.frame_live(&self.spans, presence);
        self.unsent.extend_from_slice(earned);
        drop(runtime);
        if self.unsent.is_empty() {
            return;
        }
        let frame = Frame {
            generation: self.generation,
            sequence: self.sequence,
            timeline: self.timeline,
            earned_at: network::now(),
            ram: Vec::new(),
            valid: AchievementMemory::default(),
            recycle: self.recycle.clone(),
            earned: Some(std::mem::take(&mut self.unsent)),
            // A console checked live copies nothing, so there are no blocks to ask for.
            blocks: None,
            present: None,
        };
        if let Err(error) = self.frames.try_send(frame) {
            let (mpsc::TrySendError::Full(frame) | mpsc::TrySendError::Disconnected(frame)) = error;
            self.unsent = frame.earned.unwrap_or_default();
        }
    }
}

impl RetroCore for Tracked {
    fn load(&mut self, rom: &Path) -> Result<(), CoreError> {
        self.core.load(rom)?;
        self.generation = NEXT_GAME.fetch_add(1, Ordering::Relaxed);
        (self.live, self.spans) = (None, Vec::new());
        self.unsent.clear();
        self.current.store(self.generation, Ordering::Release);
        let _ = self.controls.send(Control::Load(network::Load {
            generation: self.generation,
            path: rom.to_path_buf(),
        }));
        Ok(())
    }
    fn run_frame(&mut self, input: ButtonMask) {
        self.core.run_frame(input);
        self.snapshot();
    }
    fn run_frame_linked(&mut self, p1: ButtonMask, p2: ButtonMask) {
        self.core.run_frame_linked(p1, p2);
        self.timeline += 1;
    }
    fn set_option(&mut self, key: &str, value: &str) {
        self.core.set_option(key, value);
    }
    fn set_frame_skip(&mut self, skip: bool) {
        self.core.set_frame_skip(skip);
    }
    // Everything the core does is passed through, defaults included: a call left to
    // RetroCore's default would be swallowed here. A reset starts a new timeline, as a loaded
    // state does, so no hit count carries across it.
    fn reset(&mut self) {
        self.core.reset();
        self.timeline += 1;
    }
    fn set_touch(&mut self, at: Option<(u8, u8)>) {
        self.core.set_touch(at);
    }
    fn set_pointer(&mut self, pointer: Option<slot_retro::Pointer>) {
        self.core.set_pointer(pointer);
    }
    // slotPlus (GKD): without this the trait's empty default swallowed the stick, so an N64 game
    // with an achievement set had no stick (2026-12-15).
    fn set_analog(&mut self, x: i16, y: i16) {
        self.core.set_analog(x, y);
    }
    fn set_lid(&mut self, shut: bool) {
        self.core.set_lid(shut);
    }
    fn set_throttle(&mut self, throttle: slot_retro::Throttle) {
        self.core.set_throttle(throttle);
    }
    fn takes_xy(&self) -> bool {
        self.core.takes_xy()
    }
    fn lcd_icons(&self) -> u8 {
        self.core.lcd_icons()
    }
    fn video_xrgb8888(&self) -> &[u8] {
        self.core.video_xrgb8888()
    }
    fn video_size(&self) -> (u32, u32) {
        self.core.video_size()
    }
    fn frame_size(&self) -> (u32, u32) {
        self.core.frame_size()
    }
    fn game_rect(&self) -> Option<[u32; 4]> {
        self.core.game_rect()
    }
    fn take_audio(&mut self) -> Vec<i16> {
        self.core.take_audio()
    }
    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        self.core.serialize()
    }
    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError> {
        self.core.unserialize(data)?;
        self.timeline += 1;
        Ok(())
    }
    fn save_ram(&self) -> Option<Vec<u8>> {
        self.core.save_ram()
    }
    fn load_save_ram(&mut self, data: &[u8]) -> Result<(), CoreError> {
        self.core.load_save_ram(data)
    }
    fn av_info(&self) -> AvInfo {
        self.core.av_info()
    }
    fn rumble(&self) -> Rumble {
        self.core.rumble()
    }
    fn net(&self) -> Link {
        self.core.net()
    }
    fn start_link(&mut self, client_id: u16) {
        self.timeline += 1;
        self.core.start_link(client_id);
    }
    fn pump_link(&mut self) {
        self.core.pump_link();
    }
    fn stop_link(&mut self) {
        self.core.stop_link();
        self.timeline += 1;
    }
    fn achievement_memory(&self, console: u32, ram: &mut [u8]) -> AchievementMemory {
        self.core.achievement_memory(console, ram)
    }
    fn achievement_memory_blocks(
        &self,
        console: u32,
        ram: &mut [u8],
        blocks: &AchievementBlocks,
    ) -> AchievementMemory {
        self.core.achievement_memory_blocks(console, ram, blocks)
    }
    fn achievement_spans(&self, console: u32) -> Vec<slot_retro::LiveSpan> {
        self.core.achievement_spans(console)
    }
}

impl Drop for Tracked {
    fn drop(&mut self) {
        let _ = self.controls.send(Control::Unload(self.generation));
        if self.pause.is_some() {
            self.status.paused.store(0, Ordering::Release);
        }
        let _ =
            self.current
                .compare_exchange(self.generation, 0, Ordering::AcqRel, Ordering::Relaxed);
    }
}
