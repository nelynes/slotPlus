use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use slot_input::{Action, Btn, Chord, Context, Contexts, Entry, Gestures, Millis, Mod, RawEvent};
use slot_retro::{
    ButtonMask, Rumble, WsLayout, HALF_TURN_OPTION, HANDHELD_TURN_OPTION, LCD_VERTICAL,
};
use slot_store::{Core, Platform};
use slot_ui::FfState;

pub const RUMBLE_MIN_MS: Millis = 100;
pub const RUMBLE_MAX_MS: Millis = 150;

use crate::android_device::{self, Hold};
use crate::app::{App, Phase, RaScanCommand};
use crate::audio::{opened_sink, AudioSink, Ring, Sfx};
use crate::core::{open_core, Opened};
use crate::emu::{CoreState, EmuHandle, Speed};
use crate::frames::FrameRef;
use crate::input::{Pad, SidePad};
use crate::persist;
use crate::prefetch::Prefetch;
use crate::print_scene::Cue;

/// An original Game Boy's work RAM. A Game Boy Color has four times that.
const GB_WORK_RAM: usize = 0x2000;

/// Whether the game's picture is lying on its side for a turned handheld.
fn on_side(emu: &EmuHandle) -> bool {
    emu.lcd_icons() & LCD_VERTICAL != 0
}

fn lynx_turn(hold: Option<Hold>) -> &'static str {
    match hold {
        Some(Hold::Left) => "left",
        Some(Hold::Right) => "right",
        None => "native",
    }
}

/// Play time counted for a game, written to the play log when play stops and every few minutes
/// along the way, so a flat battery loses little.
struct PlayClock {
    platform: slot_store::Platform,
    stem: String,
    secs: f64,
}

const PLAY_FLUSH_SECS: f64 = 300.0;

pub struct Session {
    root: PathBuf,
    app: App,
    emu: Option<EmuHandle>,
    launches: u64,
    opening: Option<Opening>,
    sink: Box<dyn AudioSink>,
    gestures: Gestures,
    entries: Vec<Entry>,
    captured: Vec<Btn>,
    pad: Pad,
    side: SidePad,
    /// How the handheld is turned for a sideways game, if slot has a layout for it.
    hold: Option<Hold>,
    ws_vertical: bool,
    /// Whether SELECT has stood up a Lynx game made to be held on its side.
    lynx_upright: bool,
    /// Whether a WonderSwan picture is drawn half way round, for a handheld turned clockwise.
    half_turned: bool,
    sent: u16,
    rewinding: bool,
    fast: bool,
    motor: u16,
    pulse: Option<(Millis, u16)>,
    prefetch: Prefetch,
    reloading: bool,
    driven: bool,
    fixed_present: bool,
    sunlight_sent: Option<u8>,
    buzz_ends: Option<Instant>,
    achievements: slot_achievements::Service,
    /// Whether the network was up last frame, so RetroAchievements hears when it comes back.
    network_up: bool,
    achievement_sets_seen: Option<u64>,
    achievement_awards_seen: Option<u64>,
    /// The game being played and the play not yet written to the play log.
    play_clock: Option<PlayClock>,
}

impl Session {
    pub fn boot(root: PathBuf) -> Self {
        Self::boot_with(root, opened_sink())
    }

    pub fn boot_with(root: PathBuf, sink: Box<dyn AudioSink>) -> Self {
        let achievements = crate::achievement_service(&root);
        let mut session = Session {
            app: App::boot(&root),
            root,
            emu: None,
            launches: 0,
            opening: None,
            sink,
            gestures: Gestures::new(),
            entries: Vec::new(),
            captured: Vec::new(),
            pad: Pad::default(),
            side: SidePad::default(),
            hold: android_device::hold(),
            sent: 0,
            ws_vertical: false,
            lynx_upright: false,
            half_turned: false,
            rewinding: false,
            fast: false,
            motor: 0,
            pulse: None,
            prefetch: Prefetch::default(),
            reloading: false,
            driven: false,
            fixed_present: false,
            sunlight_sent: None,
            buzz_ends: None,
            achievements,
            network_up: false,
            achievement_sets_seen: None,
            achievement_awards_seen: None,
            play_clock: None,
        };
        // A game left running comes straight back. Its core loads on its own thread, so start it
        // now and let the card read overlap the rest of the boot. Waiting for the first update
        // left a cold boot (after a power off) idle on the slot for the whole load.
        if session.inserting() {
            session.sync_core();
        }
        session
    }

    pub fn play_sfx(&mut self, sfx: Sfx) {
        let ring = self.sink.ring();
        let rate = ring.sample_rate();
        if rate == 0 {
            return;
        }
        self.mix_sfx(sfx.render(rate));
    }

    /// Play samples already at the output's rate, at the current volume.
    pub(crate) fn mix_sfx(&mut self, mut samples: Vec<i16>) {
        if samples.is_empty() {
            return;
        }
        crate::audio::volume::apply(&mut samples, self.app.applied_volume());
        self.sink.ring().mix(&samples);
    }

    pub fn audio_ring(&self) -> std::sync::Arc<Ring> {
        self.sink.ring()
    }

    pub fn take_achievement_notice(&self) -> Option<slot_achievements::Notice> {
        self.achievements.take_notice()
    }

    /// True once, as the game in play's achievement set comes ready.
    pub fn take_achievements_ready(&self) -> bool {
        self.achievements.take_set_ready()
    }

    /// Whether the game in play has its achievements paused (PokeDaisy's Flight
    /// Area set to Anywhere). None when it can't pause or has no set active.
    pub fn achievements_paused(&self) -> Option<bool> {
        self.achievements.paused()
    }

    pub fn achievement_flush_ready(&self) -> bool {
        self.achievements.flush_ready()
    }

    pub fn flush_achievements(&self, within: Duration) {
        self.achievements.flush_now(within);
    }

    pub fn achievement_sync_progress(&self) -> Option<u8> {
        self.achievements.sync_progress()
    }

    pub fn achievement_sync_pending(&self) -> bool {
        self.achievements.sync_pending()
    }

    pub fn achievement_sync_status(&self) -> slot_achievements::SyncStatus {
        self.achievements.sync_status()
    }

    fn play_print_cue(&mut self, cue: Cue) {
        match cue {
            Cue::Buzz => {
                self.play_sfx(Sfx::PrintBuzz);
                let left = Duration::from_secs_f32(Sfx::PrintBuzz.tail());
                self.buzz_ends = Some(Instant::now() + left);
            }
            Cue::Tear => self.play_sfx(Sfx::Tear),
            Cue::BuzzOff => {
                if self
                    .buzz_ends
                    .take()
                    .is_some_and(|end| Instant::now() < end)
                {
                    self.sink.ring().hush();
                }
            }
        }
    }

    pub fn audio_queued(&self) -> usize {
        self.sink.ring().queued_frames()
    }

    pub fn close_audio(&mut self) {
        self.sink.close();
    }

    pub fn reopen_audio(&mut self) {
        if let Err(e) = self.sink.open(crate::audio::OUTPUT_HZ) {
            eprintln!("slot: audio: {e}");
        }
    }

    pub fn rumble(&mut self, strength: u16) {
        if strength == self.motor {
            return;
        }
        self.motor = strength;
        self.app.set_rumble(strength);
    }

    pub fn prefetching(&self) -> Option<&std::path::Path> {
        self.prefetch.reading()
    }

    pub fn core_rumble(&self) -> Option<&Rumble> {
        self.emu.as_ref().map(EmuHandle::rumble)
    }

    pub fn app(&self) -> &App {
        &self.app
    }

    pub fn ring(&self) -> std::sync::Arc<crate::audio::Ring> {
        self.sink.ring()
    }

    pub fn app_mut(&mut self) -> &mut App {
        &mut self.app
    }

    pub fn emu(&self) -> Option<&EmuHandle> {
        self.emu.as_ref()
    }

    pub fn set_fixed_present(&mut self, fixed: bool) {
        self.fixed_present = fixed;
        if let Some(emu) = &self.emu {
            emu.set_fixed_present(fixed);
        }
    }

    pub fn set_driven(&mut self, driven: bool) {
        self.driven = driven;
        if let Some(emu) = &self.emu {
            emu.set_driven(driven);
        }
    }

    pub fn step_emulator(&self, present: Duration, timeout: Duration) -> bool {
        let ahead = crate::ds_view::playing(self);
        self.emu.as_ref().is_some_and(|emu| match ahead {
            true => emu.step_ahead(present, timeout),
            false => {
                emu.tick(present);
                !emu.wait_frame(timeout) && emu.locked()
            }
        })
    }

    pub fn frame(&self) -> Option<FrameRef> {
        self.emu.as_ref().and_then(|e| e.latest_frame())
    }

    pub fn core_settling(&self) -> bool {
        self.opening.is_some()
            || self
                .emu
                .as_ref()
                .is_some_and(|e| e.state() == CoreState::Loading)
    }

    pub fn has_core(&self) -> bool {
        self.emu.is_some() || self.opening.is_some()
    }

    pub fn frame_ready(&self) -> bool {
        self.emu.as_ref().is_some_and(EmuHandle::frame_ready)
    }

    pub fn launches(&self) -> u64 {
        self.launches
    }

    pub fn frames_published(&self) -> u64 {
        self.emu.as_ref().map_or(0, EmuHandle::published_count)
    }

    pub fn observed_speed(&self) -> Option<Speed> {
        self.emu.as_ref().map(EmuHandle::observed_speed)
    }

    pub fn frames_taken(&self) -> u64 {
        self.emu.as_ref().map_or(0, EmuHandle::frames_taken)
    }

    pub fn game_visible(&self) -> bool {
        self.app.game_visible()
    }

    pub fn feed(&mut self, events: impl IntoIterator<Item = RawEvent>, now: Millis) {
        let mut actions = Vec::new();
        let latched = self.gestures.ff_latched();
        self.gestures.set_context(self.app.input_context());
        let mut entries = self.app.binding_table().entries();
        if self.app.restart_chord() {
            entries.insert(
                0,
                Entry {
                    chord: Chord {
                        modifier: Some(Mod::Select),
                        button: Btn::Start,
                    },
                    action: Action::Restart,
                    contexts: Contexts::ALL,
                },
            );
        }
        // SELECT + Y spins the shelf to a cart picked at random.
        entries.push(Entry {
            chord: Chord {
                modifier: Some(Mod::Select),
                button: Btn::Y,
            },
            action: Action::PickForMe,
            contexts: Contexts::SHELF,
        });
        if self.app.repair_offered() {
            let chord = Chord {
                modifier: Some(Mod::Select),
                button: Btn::Start,
            };
            entries.insert(
                0,
                Entry {
                    chord,
                    action: Action::RepairCard,
                    contexts: Contexts::ALL,
                },
            );
        }
        if self.entries != entries {
            self.gestures.set_entries(entries.clone());
            self.entries = entries;
        }
        for ev in events {
            let on_side = self.plays_on_its_left();
            let Some(ev) = self.side.take(ev, on_side) else {
                continue;
            };
            // The in-game Settings page counts a 3-second hold of SELECT itself.
            match ev {
                RawEvent::Down(Btn::Select) => self.app.select_raw(true),
                RawEvent::Up(Btn::Select) => self.app.select_raw(false),
                _ => {}
            }
            if self.app.capturing() {
                match ev {
                    RawEvent::Down(b) => self.captured.push(b),
                    RawEvent::Up(b) => self.captured.retain(|x| *x != b),
                }
                self.gestures.observe(ev);
                self.app.capture_input(ev);
                continue;
            }
            if let RawEvent::Up(b) = ev {
                if let Some(at) = self.captured.iter().position(|x| *x == b) {
                    self.captured.remove(at);
                    self.gestures.observe(ev);
                    continue;
                }
            }
            actions.extend(self.gestures.feed(ev, now));
        }
        actions.extend(self.gestures.tick(now));
        if !latched && (self.app.in_game_menu().is_some() || self.app.switcher_open()) {
            actions.extend(self.gestures.drop_ff_latch());
        }
        for action in actions {
            self.act(action);
        }
        self.sync_pad();
    }

    fn sync_pad(&mut self) {
        for btn in self.app.taken_buttons() {
            self.pad.apply(Action::GbaUp(btn));
        }
        if let Some(emu) = &self.emu {
            let mask = self.pad.mask(&self.app.controls());
            let core = self.app.core();
            let side = match self.plays_on_its_left() {
                true => self.side.mask(core),
                false => 0,
            };
            let mask = match core {
                Core::Cygne => {
                    let layout = self.ws_layout(emu);
                    let half = layout == WsLayout::SidewaysRight;
                    if half != self.half_turned {
                        self.half_turned = half;
                        emu.set_option(HALF_TURN_OPTION, if half { "on" } else { "off" });
                    }
                    ButtonMask(mask.wonderswan_for(layout).0 | side)
                }
                Core::Lynx if self.hold == Some(Hold::Right) && on_side(emu) => {
                    mask.face_turned_right().lynx()
                }
                Core::Lynx => ButtonMask(mask.0 | side).lynx(),
                _ => mask,
            };
            if self.app.core() == Core::Lynx
                && mask.0 & !self.sent & ButtonMask::SELECT != 0
                && self.playing()
            {
                self.lynx_upright = !self.lynx_upright;
                let held = match self.lynx_upright {
                    true => "off",
                    false => lynx_turn(self.hold),
                };
                emu.set_option(HANDHELD_TURN_OPTION, held);
            }
            if trace() && mask.0 != self.sent {
                eprintln!("slot: pad {:#06x}", mask.0);
            }
            self.sent = mask.0;
            emu.set_input(mask);
        }
    }

    /// How a WonderSwan game is held. The cart says whether it was made to be held on its side, and
    /// some games made to be held level turn for a stage and light the vertical icon.
    fn ws_layout(&self, emu: &EmuHandle) -> WsLayout {
        let vertical = self.ws_vertical || on_side(emu);
        match (self.app.turned(), vertical) {
            (true, _) => WsLayout::Upright,
            (false, true) => match self.hold {
                Some(Hold::Left) => WsLayout::SidewaysLeft,
                Some(Hold::Right) => WsLayout::SidewaysRight,
                None => WsLayout::Sideways,
            },
            (false, false) => WsLayout::Horizontal,
        }
    }

    /// Whether a game is being played on its side on a handheld that is turned counter-clockwise for
    /// it, with the buttons that go with that.
    fn plays_on_its_left(&self) -> bool {
        self.plays_turned(Hold::Left)
    }

    /// Whether a game is being played on its side on a handheld turned `hold` for it.
    pub fn plays_turned(&self, hold: Hold) -> bool {
        let Some(emu) = &self.emu else {
            return false;
        };
        self.hold == Some(hold)
            && self.app.input_context() == Context::Game
            && match self.app.core() {
                Core::Cygne => matches!(
                    self.ws_layout(emu),
                    WsLayout::SidewaysLeft | WsLayout::SidewaysRight
                ),
                Core::Lynx => on_side(emu),
                _ => false,
            }
    }

    /// Lay a sideways game out for a handheld turned `hold`, whatever slot is running on.
    pub fn set_hold(&mut self, hold: Option<Hold>) {
        self.hold = hold;
    }

    fn bridge_link(&mut self, f: impl FnOnce(&mut App)) {
        let had_link = self.app.link_active();
        f(&mut self.app);
        if had_link && !self.app.link_active() {
            if let Some(emu) = &self.emu {
                emu.end_link();
            }
        }
    }

    fn act(&mut self, action: Action) {
        if trace() {
            eprintln!("slot: {action:?} in {:?}", self.app.phase());
        }
        let menu_open = self.app.in_game_menu().is_some() || self.app.switcher_open();
        match action {
            Action::RewindStart if !menu_open => self.rewinding = true,
            Action::RewindStop => self.rewinding = false,
            Action::FfStart if !menu_open => self.fast = true,
            Action::FfStop => self.fast = false,
            _ => {}
        }
        let menu = self.overlaid();
        self.bridge_link(|app| app.apply(action));
        if matches!(
            action,
            Action::VolumeUp | Action::VolumeDown | Action::MuteToggle
        ) {
            if let Some(emu) = &self.emu {
                emu.set_volume(self.app.applied_volume());
            }
        }
        if menu || self.overlaid() {
            self.pad.clear();
        } else if self.app.takes_from_the_game(action) {
            if let Action::GbaDown(btn) | Action::GbaUp(btn) = action {
                self.pad.apply(Action::GbaUp(btn));
            }
        } else {
            self.pad.apply(action);
        }
        self.sync_rumble();
    }

    pub fn update(&mut self, dt: f32) {
        self.bridge_link(|app| app.update(dt));
        self.count_play(dt);
        self.sync_achievements();
        self.sink.hold_open(self.app.headphones());
        if let Some(emu) = &self.emu {
            emu.set_volume(self.app.applied_volume());
        }
        if let Some((client_id, transport)) = self.app.take_link_transport() {
            match &self.emu {
                Some(emu) => match self.app.link_player() {
                    Some(player) => emu.begin_cable(player, transport),
                    None => emu.begin_link(client_id, transport),
                },
                None => eprintln!("slot: link: a transport arrived with no core to run it"),
            }
        }
        let mut recoloured = false;
        if let Some(ram) = self
            .emu
            .as_ref()
            .map(EmuHandle::system_ram)
            .filter(|r| *r > 0)
        {
            self.app.set_palette_console(ram > GB_WORK_RAM);
        }
        if let Some(p) = self.app.take_gb_colors() {
            if let Some(emu) = &self.emu {
                for (key, value) in crate::core::palette_options(self.app.core(), p) {
                    emu.set_option(key, value);
                }
                recoloured = true;
            }
        }
        if let Some(on) = self.app.take_colour_correction() {
            if let Some((key, value)) =
                crate::core::colour_option(self.app.core(), self.app.playing_platform(), on)
            {
                if let Some(emu) = &self.emu {
                    emu.set_option(key, value);
                    recoloured = true;
                }
            }
        }
        if let (Some(level), Some(emu)) = (self.app.sunlight(), &self.emu) {
            if self.sunlight_sent != Some(level) {
                emu.set_option(
                    crate::core::sunlight_option(self.app.core()),
                    &level.to_string(),
                );
                self.sunlight_sent = Some(level);
            }
        }
        if recoloured && self.held() && !self.app.link_active() {
            if let Some(emu) = &self.emu {
                emu.refresh();
            }
        }
        if let Some((stem, serial)) = self.app.take_link_reload() {
            self.reload_for_link(&stem, serial);
        }
        if self.app.link_active() {
            if self.emu.as_ref().is_some_and(EmuHandle::bios_mismatch) {
                self.bridge_link(|app| app.bios_mismatch());
            } else if self.emu.as_ref().is_some_and(EmuHandle::peer_ended) {
                self.bridge_link(|app| app.peer_ended());
            } else if self.emu.as_ref().is_some_and(EmuHandle::link_lost) {
                self.app.peer_lost();
            }
        }
        self.sink.ring().set_awake(self.app.expects_sound());
        if let Some(sfx) = self.app.take_sfx() {
            self.play_sfx(sfx);
        }
        for cue in self.app.take_print_cues() {
            self.play_print_cue(cue);
        }
        self.sync_core();
        self.sync_reload();
        if !self.has_core() {
            for action in self.gestures.drop_ff_latch() {
                self.act(action);
            }
        }
        let ready = self.emu.as_ref().is_some_and(EmuHandle::has_published);
        if ready && !self.app.game_ready() {
            launch("first frame shown");
        }
        self.app.set_game_ready(ready);
        self.sync_speed();
        self.sync_rewind_hud();
        self.sync_ff_hud();
        self.sync_rumble();
        self.sync_pad();
        let now = self.app.now();
        self.prefetch.browse(self.app.browsed_rom(), now);
    }

    fn sync_rumble(&mut self) {
        let asked = match &self.emu {
            Some(emu) if self.playing() && self.app.rumble_enabled() => emu.rumble().strength(),
            _ => {
                self.pulse = None;
                return self.rumble(0);
            }
        };
        let now = self.app.now();
        let want = match (asked, self.pulse) {
            (0, Some((at, strength))) if now.saturating_sub(at) < RUMBLE_MIN_MS => strength,
            (0, _) => {
                self.pulse = None;
                0
            }
            (asked, Some((at, _))) => {
                self.pulse = Some((at, asked));
                if now.saturating_sub(at) < RUMBLE_MAX_MS {
                    asked
                } else {
                    0
                }
            }
            (asked, None) => {
                self.pulse = Some((now, asked));
                asked
            }
        };
        self.rumble(want);
    }

    fn sync_ff_hud(&mut self) {
        let ff = match (self.actually_fast_forwarding(), self.gestures.ff_latched()) {
            (false, _) => FfState::Off,
            (true, false) => FfState::Held,
            (true, true) => FfState::Latched,
        };
        self.app.set_ff(ff);
    }

    fn sync_rewind_hud(&mut self) {
        let fill = self
            .actually_rewinding()
            .then(|| self.emu.as_ref().map(EmuHandle::rewind_fill))
            .flatten();
        match fill {
            Some(fill) => self.app.show_rewind(fill),
            None => self.app.hide_rewind(),
        }
    }

    fn actually_rewinding(&self) -> bool {
        self.rewinding && self.playing() && self.app.may_rewind()
    }

    fn actually_fast_forwarding(&self) -> bool {
        self.fast && self.playing() && self.app.may_fast_forward()
    }

    fn inserting(&self) -> bool {
        matches!(self.app.phase(), Phase::Inserting { .. })
    }

    fn showing_polaroids(&self) -> bool {
        matches!(self.app.phase(), Phase::Polaroids { .. })
    }

    fn overlaid(&self) -> bool {
        self.showing_polaroids() || self.held()
    }

    fn playing(&self) -> bool {
        matches!(self.app.phase(), Phase::Playing { .. }) && !self.held()
    }

    fn held(&self) -> bool {
        self.app.game_menu_open()
            || self.app.in_game_menu().is_some()
            || self.app.switcher_open()
            || self.app.repair_prompt()
            || self.app.shutting_down()
    }

    fn dozing(&self) -> bool {
        matches!(self.app.phase(), Phase::Doze { .. })
    }

    fn ejecting(&self) -> bool {
        matches!(self.app.phase(), Phase::Ejecting { .. })
    }

    fn sync_speed(&self) {
        if let Some(emu) = &self.emu {
            emu.set_fast_quarters(u32::from(self.app.ff_speed()));
            emu.set_ff_sound(self.app.ff_sound());
            emu.set_speed(
                if self.inserting()
                    || self.ejecting()
                    || self.showing_polaroids()
                    || self.dozing()
                    || (self.held() && !self.app.link_active())
                {
                    Speed::Paused
                } else if self.actually_fast_forwarding() {
                    Speed::Fast
                } else {
                    Speed::Normal
                },
            );
            emu.set_rewinding(self.actually_rewinding());
            emu.set_rewind_recording(self.app.records_rewind());
        }
    }

    fn no_core() -> bool {
        std::env::var_os("SLOT_NO_CORE").is_some_and(|v| v != "0")
    }

    fn sync_core(&mut self) {
        if Self::no_core() {
            return;
        }
        let stem = match self.app.phase() {
            Phase::Shelf => {
                self.opening = None;
                self.emu = None;
                return;
            }
            Phase::Inserting { cart, .. } => cart.clone(),
            _ => return,
        };
        if self.emu.is_none() && self.opening.is_none() {
            let (_, serial) = self.app.link_mode(&stem);
            self.spawn_core(&stem, serial);
        }
        if !self.finish_opening() {
            return;
        }
        match self.emu.as_ref().map(EmuHandle::state) {
            Some(CoreState::Loading) => {}
            Some(CoreState::Ready) => {
                if let (true, Some(emu)) = (self.app.palette_live(), &self.emu) {
                    for (key, value) in
                        crate::core::palette_options(self.app.core(), self.app.gb_colors())
                    {
                        emu.set_option(key, value);
                    }
                }
                self.app.on_core_ready()
            }
            Some(CoreState::Failed) | None => {
                self.emu = None;
                self.app.on_core_failed();
            }
        }
    }

    /// Count the time a game is actually played: not paused in a menu, not loading,
    /// not dozing.
    fn count_play(&mut self, dt: f32) {
        let playing = self
            .playing()
            .then(|| self.app.seated_cart())
            .flatten()
            .map(|c| (c.platform, c.stem.clone()));
        match playing {
            Some((platform, stem)) => {
                let same = self
                    .play_clock
                    .as_ref()
                    .is_some_and(|c| c.platform == platform && c.stem == stem);
                if !same {
                    self.flush_play();
                    self.play_clock = Some(PlayClock {
                        platform,
                        stem,
                        secs: 0.0,
                    });
                }
                if let Some(clock) = &mut self.play_clock {
                    // A long frame is a stall or a sleep, not play.
                    clock.secs += f64::from(dt.clamp(0.0, 0.5));
                    if clock.secs >= PLAY_FLUSH_SECS {
                        self.flush_play();
                    }
                }
            }
            None => {
                if self.play_clock.is_some() {
                    self.flush_play();
                    self.play_clock = None;
                }
            }
        }
    }

    /// Write the whole seconds counted so far; the rest stays on the clock.
    pub fn flush_play(&mut self) {
        let Some(clock) = &mut self.play_clock else {
            return;
        };
        let whole = clock.secs.floor();
        if whole < 1.0 {
            return;
        }
        clock.secs -= whole;
        let (platform, stem) = (clock.platform, clock.stem.clone());
        self.app.add_play_time(platform, &stem, whole as u64);
    }

    fn sync_achievements(&mut self) {
        // Android stays online in a game, so what is earned goes straight out.
        self.achievements.send_while_playing(self.app.on_android());
        let up = self.app.wifi_up();
        if up && !self.network_up {
            self.achievements.network_available();
        }
        self.network_up = up;
        if self.app.take_achievements_changed() {
            // The account or Encore changed in Settings: start again with the new file.
            // Unlocks are already on the card, so nothing is lost.
            self.achievements = crate::achievement_service(&self.root);
            self.achievement_sets_seen = None;
            self.achievement_awards_seen = None;
        }
        // The sets of games just arrived on the card, fetched quietly.
        let arrived = self.app.take_arrivals();
        if !arrived.is_empty() {
            self.achievements.fetch_arrivals(arrived);
        }
        match self.app.take_ra_scan_command() {
            Some(RaScanCommand::Start) => self.achievements.start_scan(),
            Some(RaScanCommand::Refresh) => self.achievements.start_refresh(),
            Some(RaScanCommand::Stop) => self.achievements.stop_scan(),
            None => {}
        }
        if self.app.ra_scan_started() {
            self.app.set_ra_scan_report(self.achievements.scan_report());
        }
        let (changed, sets) = self.achievements.achievement_sets();
        if self.achievement_sets_seen != Some(changed) {
            self.achievement_sets_seen = Some(changed);
            self.app.set_achievement_sets(sets);
        }
        let (changed, awards) = self.achievements.achievement_awards();
        if self.achievement_awards_seen != Some(changed) {
            self.achievement_awards_seen = Some(changed);
            self.app.set_achievement_awards(awards);
        }
    }

    fn spawn_core(&mut self, stem: &str, serial: &'static str) {
        let Some((rom, platform)) = self
            .app
            .seated_cart()
            .filter(|c| c.stem == stem)
            .map(|c| (c.rom.clone(), c.platform))
        else {
            return;
        };
        let core = slot_store::core_for_platform(&self.root, stem, platform, self.app.gb_core());
        if core == Core::Lynx && !crate::root::has_lynx_boot(&self.root) {
            eprintln!("slot: {stem} needs BIOS/lynxboot.img");
            self.app.lynx_boot_missing();
            return;
        }
        launch(&format!("opening {stem} on {}", core.as_str()));
        self.app.set_core(core);
        self.app.set_platform(platform);
        self.app.enter_game_screen(platform, stem);
        self.app
            .set_video_mode(crate::video_mode::video_mode_for(&self.root, stem));
        self.app.set_link_loaded(serial);
        let root = self.root.clone();
        let stem = stem.to_owned();
        let clean = self.app.starting_clean();
        let player = self.app.link_player();
        let chosen = self.app.gb_colors();
        let colour = self.app.colour_correction_for(platform);
        let hold = self.hold;
        let join = std::thread::Builder::new()
            .name("slot-open".into())
            .spawn(move || {
                let resume = match clean {
                    true => Ok(None),
                    false => persist::read_current_resume(&root, platform, core, &stem),
                };
                launch("resume state read");
                let palette = crate::core::palette_for(core, chosen, platform, &rom, player);
                let mut opened = open_core(&root, core, platform, serial, colour, palette, player);
                crate::core::apply_game_boy_player(&mut *opened.core, core, platform, &rom);
                if core == Core::Lynx {
                    let turn = crate::core::lynx_rotation(&root, &stem);
                    opened.core.set_option("lynx_rot_screen", turn);
                    opened
                        .core
                        .set_option(HANDHELD_TURN_OPTION, lynx_turn(hold));
                }
                launch("core opened");
                let sav = persist::read_sav(&root, platform, &stem);
                launch("save read");
                let ws_vertical = platform == Platform::Ws && slot_store::ws_vertical(&rom);
                Loaded {
                    opened,
                    rom,
                    platform,
                    ws_vertical,
                    player,
                    palette_live: palette.is_some(),
                    sav,
                    resume,
                }
            })
            .ok();
        self.opening = join.map(|join| Opening { join: Some(join) });
    }

    fn finish_opening(&mut self) -> bool {
        let Some(opening) = &mut self.opening else {
            return true;
        };
        if !opening.join.as_ref().is_some_and(JoinHandle::is_finished) {
            return false;
        }
        let loaded = opening.join.take().and_then(|j| j.join().ok());
        self.opening = None;
        let Some(loaded) = loaded else {
            return true;
        };
        self.app.set_palette_live(loaded.palette_live);
        self.app.set_named_core(loaded.opened.named);
        self.ws_vertical = loaded.ws_vertical;
        self.lynx_upright = false;
        self.half_turned = false;
        let ring = self.sink.ring();
        let sav = self.app.card_read("save", loaded.sav);
        let resume = self.app.card_read("resume", loaded.resume);
        let (sav_unread, resume_unread) = (sav.is_none(), resume.is_none());
        // A linked game isn't tracked, and GBA Video has nothing to earn.
        let tracked =
            crate::ACHIEVEMENTS && loaded.player.is_none() && loaded.platform != Platform::Gbav;
        let core = match tracked {
            true => self
                .achievements
                .wrap_for(loaded.opened.core, loaded.platform),
            false => loaded.opened.core,
        };
        let (core, rom, sav, resume) = (core, loaded.rom, sav.flatten(), resume.flatten());
        let emu = match loaded.player.filter(|_| loaded.platform == Platform::Gba) {
            Some(p) => EmuHandle::spawn_linked(core, rom, ring, sav, resume, p),
            None => EmuHandle::spawn(core, rom, ring, sav, resume),
        };
        if sav_unread {
            emu.refuse_save_ram();
        }
        if resume_unread {
            emu.refuse_resume();
        }
        self.app.set_resume_unread(resume_unread);
        emu.set_volume(self.app.applied_volume());
        emu.set_driven(self.driven);
        emu.set_fixed_present(self.fixed_present);
        self.app.set_snapshot(Box::new(emu.snapshot()));
        self.emu = Some(emu);
        self.launches += 1;
        self.sunlight_sent = None;
        true
    }

    fn reload_for_link(&mut self, stem: &str, serial: &'static str) {
        eprintln!("slot: link: loading {stem} again with gpsp_serial={serial}");
        if self.emu.is_some() {
            self.app.flush_resume();
        }
        self.opening = None;
        self.emu = None;
        self.spawn_core(stem, serial);
        self.reloading = true;
    }

    fn sync_reload(&mut self) {
        if !self.reloading || !self.finish_opening() {
            return;
        }
        match self.emu.as_ref().map(EmuHandle::state) {
            Some(CoreState::Loading) => {}
            Some(CoreState::Ready) => {
                self.reloading = false;
                self.app.link_reload_done();
            }
            Some(CoreState::Failed) | None => {
                self.reloading = false;
                self.emu = None;
                self.app.link_reload_failed();
                if let Some((stem, serial)) = self.app.take_link_reload() {
                    self.reload_for_link(&stem, serial);
                }
            }
        }
    }
}

struct Loaded {
    opened: Opened,
    rom: PathBuf,
    ws_vertical: bool,
    platform: Platform,
    player: Option<u8>,
    palette_live: bool,
    sav: std::io::Result<Option<Vec<u8>>>,
    resume: std::io::Result<Option<Vec<u8>>>,
}

struct Opening {
    join: Option<JoinHandle<Loaded>>,
}

impl Drop for Opening {
    fn drop(&mut self) {
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub(crate) fn trace() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("SLOT_TRACE").is_some())
}

fn launch(step: &str) {
    eprintln!("slot: launch: {step} at {:.1} ms", crate::boot_time::ms());
}
