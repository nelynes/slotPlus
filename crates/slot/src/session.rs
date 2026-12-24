use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use slot_input::{Action, Btn, Chord, Contexts, Entry, Gestures, Millis, Mod, RawEvent};
use slot_retro::{Rumble, WsLayout, HANDHELD_TURN_OPTION, LCD_VERTICAL};
use slot_store::{Core, Platform};
use slot_ui::FfState;

pub const RUMBLE_MIN_MS: Millis = 100;
pub const RUMBLE_MAX_MS: Millis = 150;

use crate::app::{App, Phase};
use crate::audio::{opened_sink, AudioSink, Ring, Sfx};
use crate::core::{open_core, Opened};
use crate::emu::{CoreState, EmuHandle, Speed};
use crate::frames::FrameRef;
use crate::input::Pad;
use crate::persist;
use crate::prefetch::Prefetch;
use crate::print_scene::Cue;

pub struct Session {
    /// slotPlus 3.3: when each lid button (L1, R1, L2, R2) went down, while it waits out
    /// Accidental Hit Prevention, and the time of the input being read.
    lid_down: [Option<Millis>; 4],
    lid_now: Millis,
    /// slotPlus (GKD): R2 went down as a DS game's SELECT + R2 (fast forward), so its release is no stylus.
    ds_chord_r2: bool,
    /// slotPlus (GKD): L2 and R2 held as an N64 game's own buttons (see `game_takes`).
    own_triggers: [bool; 2],
    achievements: slot_achievements::Service,
    /// Slot's Wi-Fi was up last frame, so RetroAchievements hears when it comes back.
    wifi_up: bool,
    /// slotPlus: the last list of ROMs with a set handed to the shelf.
    achievement_sets_seen: Option<u64>,
    achievement_awards_seen: Option<u64>,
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
    sent: u16,
    rewinding: bool,
    fast: bool,
    motor: u16,
    pulse: Option<(Millis, u16)>,
    prefetch: Prefetch,
    reloading: bool,
    driven: bool,
    ws_vertical: bool,
    /// SELECT flips this Lynx game between the turned and the upright layout.
    lynx_select: bool,
    /// The Lynx game is held the usual way, drawn upright with bars at the sides.
    lynx_upright: bool,
    /// How the handheld is held for the Lynx game playing, as the host is told.
    lynx_held: &'static str,
    fixed_present: bool,
    sunlight_sent: Option<u8>,
    buzz_ends: Option<Instant>,
    /// slotPlus: the game being played and the play not yet written to the play log.
    play_clock: Option<PlayClock>,
}

/// slotPlus: play time counted for a game, written to the play log when play stops and every
/// few minutes along the way, so a flat battery loses little.
struct PlayClock {
    platform: slot_store::Platform,
    stem: String,
    secs: f64,
}

const PLAY_FLUSH_SECS: f64 = 300.0;

impl Session {
    pub fn boot(root: PathBuf) -> Self {
        Self::boot_with(root, opened_sink())
    }

    pub fn boot_with(root: PathBuf, sink: Box<dyn AudioSink>) -> Self {
        let mut session = Session {
            lid_down: [None; 4],
            lid_now: 0,
            ds_chord_r2: false,
            own_triggers: [false; 2],
            achievements: crate::achievement_service(&root),
            wifi_up: false,
            achievement_sets_seen: None,
            achievement_awards_seen: None,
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
            sent: 0,
            rewinding: false,
            fast: false,
            motor: 0,
            pulse: None,
            prefetch: Prefetch::default(),
            reloading: false,
            driven: false,
            ws_vertical: false,
            lynx_select: false,
            lynx_upright: false,
            lynx_held: "off",
            fixed_present: false,
            sunlight_sent: None,
            buzz_ends: None,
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
        let mut samples = sfx.render(rate);
        crate::audio::volume::apply(&mut samples, self.app.output_volume());
        ring.mix(&samples);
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

    /// A clip prepared off-thread, mixed at the current volume when it reaches the screen.
    pub(crate) fn mix_sfx(&mut self, mut samples: Vec<i16>) {
        if samples.is_empty() {
            return;
        }
        crate::audio::volume::apply(&mut samples, self.app.output_volume());
        self.sink.ring().mix(&samples);
    }

    pub fn audio_ring(&self) -> std::sync::Arc<Ring> {
        self.sink.ring()
    }

    pub fn close_audio(&mut self) {
        self.sink.close();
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

    pub fn take_achievement_notice(&self) -> Option<slot_achievements::Notice> {
        self.achievements.take_notice()
    }

    /// slotPlus: true once, as the game in play's achievement set comes ready.
    pub fn take_achievements_ready(&self) -> bool {
        self.achievements.take_set_ready()
    }

    /// slotPlus: whether the game in play has its achievements paused (PokeDaisy's Flight
    /// Area set to Anywhere). None when it can't pause or has no set active.
    pub fn achievements_paused(&self) -> Option<bool> {
        self.achievements.paused()
    }

    pub fn achievement_flush_ready(&self) -> bool {
        self.achievements.flush_ready()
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

    pub fn ring(&self) -> std::sync::Arc<crate::audio::Ring> {
        self.sink.ring()
    }

    pub fn app_mut(&mut self) -> &mut App {
        &mut self.app
    }

    pub fn emu(&self) -> Option<&EmuHandle> {
        self.emu.as_ref()
    }

    /// slotPlus 3.4: the rate to run the panel at: the playing game's own with Match Refresh
    /// Rate on, else None (the panel's own).
    pub fn matched_fps(&self) -> Option<f64> {
        if !self.app.matches_refresh() || !matches!(self.app.phase(), Phase::Playing { .. }) {
            return None;
        }
        self.emu.as_ref()?.game_fps()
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
        // slotPlus 3.3: a DS game on the RG SP runs a frame ahead too, as on the RG DS: its frame
        // is started as the last one goes on screen, so it has the whole of a present to run
        // in, not what's left of the step timeout (Mario Kart DS's races take 11-13 ms a frame).
        let ahead = crate::ds_view::playing(self)
            || (self.app.core().is_dsperate()
                && matches!(self.app.phase(), Phase::Playing { .. })
                && crate::ds_tune::ahead());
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
        self.lid_now = now;
        let mut actions = Vec::new();
        let latched = self.gestures.ff_latched();
        self.gestures.set_context(self.app.input_context());
        let mut entries = self.app.binding_table().entries();
        // slotPlus 3.4: a PokeDaisy DS game's own controls get the buttons slot's shortcuts
        // would take (`pokedaisy_ds_takes`).
        if self.app.pokedaisy_ds_playing() {
            entries.retain(|e| !pokedaisy_ds_takes(e));
        }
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
        // slotPlus 3.3: SELECT + L1 or R1 opens the shelf picker (Ultra), where those are free:
        // they save and load states only in a game.
        if self.app.shelf_picker_offered() {
            for button in [Btn::L1, Btn::R1] {
                entries.push(Entry {
                    chord: Chord {
                        modifier: Some(Mod::Select),
                        button,
                    },
                    action: Action::ShelfPicker,
                    contexts: Contexts::SHELF,
                });
            }
        }
        // slotPlus 3.4: MENU + R2 takes a picture of the whole screen, anywhere. A shortcut the
        // player gave MENU + R2 comes first.
        entries.push(Entry {
            chord: Chord {
                modifier: Some(Mod::Menu),
                button: Btn::R2,
            },
            action: Action::WholeScreenShot,
            contexts: Contexts::ALL,
        });
        // slotPlus 3.4: SELECT + Y spins the shelf to a cart picked at random.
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
            // slotPlus: the in-game Screen page counts a 3-second hold of SELECT itself.
            match ev {
                RawEvent::Down(Btn::Select) => self.app.select_raw(true),
                RawEvent::Up(Btn::Select) => self.app.select_raw(false),
                _ => {}
            }
            // slotPlus: L3 takes a development screenshot, anywhere; nothing else uses it.
            if let RawEvent::Down(Btn::L3) | RawEvent::Up(Btn::L3) = ev {
                if ev == RawEvent::Down(Btn::L3) {
                    self.app.want_dev_shot();
                }
                self.gestures.observe(ev);
                continue;
            }
            if self.lid_takes(ev) {
                self.gestures.observe(ev);
                continue;
            }
            if self.ds_takes(ev, now, &mut actions) {
                self.gestures.observe(ev);
                continue;
            }
            if self.game_takes(ev, now, &mut actions) {
                self.gestures.observe(ev);
                continue;
            }
            actions.extend(self.gestures.feed(ev, now));
        }
        actions.extend(self.gestures.tick(now));
        self.lid_held(now);
        if !latched && self.app.in_game_menu().is_some() {
            actions.extend(self.gestures.drop_ff_latch());
        }
        for action in actions {
            self.act(action);
        }
        self.sync_pad();
    }

    /// slotPlus 3.3: with the lid shut on Play-On, the shoulder buttons do what the player
    /// chose in its More box (Lid Buttons): the volume here, anything else handed to the
    /// player. They do nothing else meanwhile, and nothing for a moment after the lid shuts.
    fn lid_takes(&mut self, ev: RawEvent) -> bool {
        if !self.app.music_dark() {
            return false;
        }
        let (RawEvent::Down(b) | RawEvent::Up(b)) = ev;
        let Some(i) = [Btn::L1, Btn::R1, Btn::L2, Btn::R2]
            .iter()
            .position(|x| *x == b)
        else {
            return false;
        };
        use crate::music::lid_keys;
        match ev {
            // With Accidental Hit Prevention on, a press counts once it's been held a
            // moment (see `lid_held`); let go sooner and it never did.
            RawEvent::Down(_) if lid_keys::hold() => self.lid_down[i] = Some(self.lid_now),
            RawEvent::Down(_) => self.lid_job(i),
            RawEvent::Up(_) => self.lid_down[i] = None,
        }
        true
    }

    /// slotPlus 3.3: a lid button's job, once the lid has been shut a moment.
    fn lid_job(&mut self, i: usize) {
        use crate::music::lid_keys::{self, LidKey};
        if !self.app.lid_keys_live() {
            return;
        }
        match lid_keys::key(i) {
            LidKey::VolumeUp => self.act(Action::VolumeUp),
            LidKey::VolumeDown => self.act(Action::VolumeDown),
            LidKey::Nothing => {}
            job => lid_keys::ask(job),
        }
    }

    /// slotPlus 3.3: with Accidental Hit Prevention on, a lid button held long enough does
    /// its job, once per press.
    fn lid_held(&mut self, now: Millis) {
        self.lid_now = now;
        if !self.app.music_dark() {
            self.lid_down = [None; 4];
            return;
        }
        for i in 0..4 {
            if let Some(at) = self.lid_down[i] {
                if now.saturating_sub(at) >= crate::music::lid_keys::HOLD_MS {
                    self.lid_down[i] = None;
                    self.lid_job(i);
                }
            }
        }
    }

    /// A DS game's own controls, ahead of slot's: L2 swaps its main screen,
    /// SELECT + L2 steps through its layouts,
    /// and R2 holds the stylus out, which the D-pad moves and A touches. They
    /// are taken from slot's L2 and R2 shortcuts (rewind and fast forward) in
    /// a DS game. Letting go of a stylus button still reaches the game, so
    /// nothing it held when the stylus came out stays down.
    fn ds_takes(&mut self, ev: RawEvent, now: Millis, actions: &mut Vec<Action>) -> bool {
        if !self.app.ds_controls() {
            return false;
        }
        match ev {
            // slotPlus (GKD): SELECT + R2 switches fast forward on or off; a hold can be
            // set in Shortcuts as for any game.
            RawEvent::Down(Btn::R2)
                if crate::baseos::is_gkd() && self.gestures.take_select_chord(now) =>
            {
                self.ds_chord_r2 = true;
                actions.extend(self.gestures.toggle_fast_forward());
                true
            }
            RawEvent::Up(Btn::R2) if std::mem::take(&mut self.ds_chord_r2) => true,
            RawEvent::Down(Btn::L2) if self.gestures.take_select_chord(now) => {
                self.app.next_ds_layout();
                true
            }
            RawEvent::Down(Btn::L2) => {
                self.app.swap_ds_screens();
                true
            }
            RawEvent::Up(Btn::L2) => true,
            RawEvent::Down(Btn::R2) => {
                self.app.stylus_out(true);
                true
            }
            RawEvent::Up(Btn::R2) => {
                self.app.stylus_out(false);
                true
            }
            RawEvent::Down(b) if self.app.stylus_takes(b) => {
                self.app.stylus_press(b, true);
                true
            }
            RawEvent::Up(b) if self.app.stylus_takes(b) => {
                self.app.stylus_press(b, false);
                false
            }
            _ => false,
        }
    }

    /// slotPlus: L2 and R2 where the game's own controls need them (`App::game_claims`), ahead of
    /// slot's rewind and fast forward: the N64's Z, and R2 held for its C buttons. SELECT + R2
    /// still switches fast forward on or off, as in a DS game. With MENU held they are left to
    /// the shortcuts.
    fn game_takes(&mut self, ev: RawEvent, now: Millis, actions: &mut Vec<Action>) -> bool {
        let (RawEvent::Down(b) | RawEvent::Up(b)) = ev;
        let Some(i) = [Btn::L2, Btn::R2].iter().position(|x| *x == b) else {
            return false;
        };
        match ev {
            // Let go after the game was closed or a menu opened: the game still lets go.
            RawEvent::Up(_) if std::mem::take(&mut self.own_triggers[i]) => {
                actions.push(Action::GbaUp(b));
                true
            }
            RawEvent::Up(Btn::R2) if std::mem::take(&mut self.ds_chord_r2) => true,
            _ if !self.app.game_claims(b) => false,
            RawEvent::Down(Btn::R2)
                if !self.app.game_has_select_r2() && self.gestures.take_select_chord(now) =>
            {
                self.ds_chord_r2 = true;
                actions.extend(self.gestures.toggle_fast_forward());
                true
            }
            RawEvent::Down(_) if self.gestures.menu_is_held() => false,
            RawEvent::Down(_) => {
                self.own_triggers[i] = true;
                actions.push(Action::GbaDown(b));
                true
            }
            RawEvent::Up(_) => false,
        }
    }

    fn sync_pad(&mut self) {
        for btn in self.app.taken_buttons() {
            self.pad.apply(Action::GbaUp(btn));
        }
        if let Some(emu) = &self.emu {
            let controls = self.app.controls();
            let mask = match self.app.core() {
                // slotPlus: the music cart's X (More) and Y (play order), as Muse's.
                Core::Music => self.pad.mask_with_own_xy(&self.app.shared_controls()),
                _ => self.pad.mask(self.app.playing_platform(), &controls),
            };
            // slotPlus 3.4: PokeDaisy DS's L2 (its companion) and R2 (the other screen).
            let mask = match self.app.core() {
                Core::PokedaisyNds => {
                    use slot_retro::ButtonMask;
                    let mut bits = mask.0;
                    for (btn, bit) in [(Btn::L2, ButtonMask::L2), (Btn::R2, ButtonMask::R2)] {
                        if self.pad.holds(btn) {
                            bits |= bit;
                        }
                    }
                    ButtonMask(bits)
                }
                _ => mask,
            };
            let mask = match self.app.core() {
                Core::Cygne => {
                    let layout = self.ws_layout();
                    let mask = mask.wonderswan_for(layout);
                    match layout {
                        WsLayout::Horizontal => {
                            slot_retro::ButtonMask(mask.0 | self.pad.y_pad(&controls))
                        }
                        // Held upright, the whole pad is laid out anew.
                        _ => mask,
                    }
                }
                Core::Lynx if self.lynx_select => mask.lynx_options().without_select(),
                Core::Lynx => mask.lynx_options(),
                // Gearsystem takes SELECT as a console reset, which the Game
                // Gear does not have.
                Core::Gearsystem => mask.without_select(),
                _ => mask,
            };
            if trace() && mask.0 != self.sent {
                eprintln!("slot: pad {:#06x}", mask.0);
            }
            self.sent = mask.0;
            emu.set_input(mask);
        }
    }

    /// Power the handheld off. A core that writes its own save file does so
    /// when its game is unloaded, so once Slot's own saves have settled, that
    /// core is stopped before the power goes.
    pub fn poweroff(&mut self) {
        self.stop_self_saving_core();
        self.app.poweroff();
    }

    /// Get ready for Slot to exit and be started again: write the resume
    /// state for the game in the slot and every pending save, and stop a core
    /// that writes its own saves, so the game comes back where it was.
    pub fn relaunch(&mut self) {
        self.app.flush_resume();
        self.stop_self_saving_core();
    }

    /// Restart the handheld, stopping a core that writes its own saves first,
    /// as `poweroff` does.
    pub fn restart(&mut self) {
        self.stop_self_saving_core();
        self.app.restart();
    }

    /// Step aside for the SD card repair, stopping a core that writes its own
    /// saves first, as `restart` does, in case the card still takes them.
    pub fn repair(&mut self) {
        self.stop_self_saving_core();
        self.app.repair();
    }

    fn stop_self_saving_core(&mut self) {
        self.app.settle_saves();
        if crate::core::writes_own_saves(self.app.core()) {
            self.emu = None;
        }
    }

    fn ws_layout(&self) -> WsLayout {
        // A game held on its side is one the cart says is vertical, or one that
        // has lit the WonderSwan's vertical icon: Klonoa turns some of its
        // stages on their side and lights it, so the buttons turn with them.
        let icons = self.emu.as_ref().map_or(0, EmuHandle::lcd_icons);
        let vertical = self.ws_vertical || icons & LCD_VERTICAL != 0;
        // A tall frame is upright whichever way the game was made: SELECT
        // turns either kind.
        match (vertical, self.app.frame_is_tall()) {
            (_, true) => WsLayout::Upright,
            (true, false) => WsLayout::Sideways,
            (false, false) => WsLayout::Horizontal,
        }
    }

    /// SELECT switches between the way the handheld was being held and the
    /// other natural way: upright, or the way the game is made to be held.
    fn flip_lynx_layout(&mut self) {
        self.lynx_upright = !self.lynx_upright;
        let value = match self.lynx_upright {
            true => crate::hold_picker::select_held(self.lynx_held),
            false => self.lynx_held,
        };
        if trace() {
            eprintln!("slot: lynx: {HANDHELD_TURN_OPTION}={value}");
        }
        if let Some(emu) = &self.emu {
            emu.set_option(HANDHELD_TURN_OPTION, value);
        }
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
        let menu_open = self.app.in_game_menu().is_some();
        if matches!(action, Action::GbaDown(Btn::Select))
            && self.lynx_select
            && !menu_open
            && self.playing()
            && !self.overlaid()
        {
            self.flip_lynx_layout();
        }
        if action == Action::WholeScreenShot {
            self.app.want_whole_screen_shot();
            return;
        }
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
                emu.set_volume(self.app.output_volume());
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
        // Slot's Wi-Fi is up on the shelf; unlocks earned in a game wait for it.
        let up = self.app.wifi_up();
        if up && !self.wifi_up {
            self.achievements.network_available();
        }
        self.wifi_up = up;
        if self.app.take_achievements_changed() {
            // The account or Encore changed in Settings: start again with the new file.
            // Unlocks are already on the card, so nothing is lost.
            self.achievements = crate::achievement_service(&self.root);
            self.achievement_sets_seen = None;
            self.achievement_awards_seen = None;
        }
        // slotPlus 3.3: sets for games just arrived on the card, fetched quietly.
        let arrived = self.app.take_arrivals();
        if !arrived.is_empty() {
            self.achievements.fetch_arrivals(arrived);
        }
        // slotPlus: Download Achievement Sets runs on the achievements worker.
        match self.app.take_ra_scan_command() {
            Some(crate::app::RaScanCommand::Start) => self.achievements.start_scan(),
            Some(crate::app::RaScanCommand::Refresh) => self.achievements.start_refresh(),
            Some(crate::app::RaScanCommand::Stop) => self.achievements.stop_scan(),
            None => {}
        }
        if self.app.ra_scan_started() {
            self.app.set_ra_scan_report(self.achievements.scan_report());
        }
        // slotPlus 3.4: Wi-Fi stays up in a game while its badges are still to come.
        self.app
            .set_badges_wanted(self.achievements.badges_wanted());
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
        self.sink.hold_open(self.app.headphones());
        self.sink.ring().set_mono(self.app.mono());
        if let Some(emu) = &self.emu {
            emu.set_volume(self.app.output_volume());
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

    /// slotPlus: count the time a game is actually played: not paused in a menu, not loading,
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
                self.app.kid_tick(dt);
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
    fn flush_play(&mut self) {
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
            || self.app.invite_card().is_some()
    }

    fn dozing(&self) -> bool {
        matches!(self.app.phase(), Phase::Doze { .. })
    }

    fn ejecting(&self) -> bool {
        matches!(self.app.phase(), Phase::Ejecting { .. })
    }

    fn sync_speed(&self) {
        let mut ds_running = false;
        let mut game_running = false;
        if let Some(emu) = &self.emu {
            emu.set_fast_quarters(u32::from(self.app.ff_speed()));
            emu.set_ff_sound(self.app.ff_sound());
            let speed = if self.inserting()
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
            };
            emu.set_speed(speed);
            emu.set_rewinding(self.actually_rewinding());
            emu.set_face_xy(self.app.core() == Core::Dsperate);
            emu.set_turbo(self.app.turbo_bits());
            emu.set_skip_slow(self.app.core().is_dsperate());
            emu.set_pointer(self.app.pointer());
            emu.set_analog(self.app.analog());
            emu.set_rewind_recording(self.app.records_rewind());
            ds_running = self.app.core().is_dsperate() && speed != Speed::Paused;
            // On the GKD a loaded game holds full speed through its menus too: let go,
            // the in-game menu took 33-97 ms a frame under schedutil (2026-12-10). Only
            // sleep lets go there.
            game_running = !self.dozing();
        }
        crate::cpu_governor::hold_full(crate::cpu_governor::wants_full(
            ds_running,
            game_running,
            crate::cpu_governor::every_game(),
        ));
        crate::ds_tune::hold(ds_running);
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
        // slotPlus 3.3: handing off already; the cart stays in until slot steps aside.
        if self.app.hand_off_pending() {
            return;
        }
        // slotPlus 3.3: Splore is the player's own PICO-8, not a core: slot steps aside for it
        // once the cart is in.
        if self
            .app
            .seated_cart()
            .is_some_and(slot_store::pico8::is_splore)
        {
            if self.app.splore_ready() {
                let fill = self.app.splore_fill();
                self.app
                    .begin_hand_off(crate::app::HandOff::Splore { fill });
            }
            return;
        }
        // slotPlus 3.3: a PICO-8 cart picked to play on the player's own PICO-8: the same,
        // without waiting for Wi-Fi.
        let gb = self.app.gb_core();
        if self.app.seated_cart().is_some_and(|c| {
            c.platform == slot_store::Platform::Pico8
                && slot_store::core_for_platform(&self.root, &c.stem, c.platform, gb)
                    == slot_store::Core::Pico8
        }) {
            if let Some(rom) = self.app.native_pico8_seated() {
                let fill = self.app.splore_fill();
                self.app
                    .begin_hand_off(crate::app::HandOff::Cart { rom, fill });
            }
            return;
        }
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
                        crate::core::palette_options(self.app.core(), self.app.shown_gb_colors())
                    {
                        emu.set_option(key, value);
                    }
                }
                self.app.on_core_ready()
            }
            Some(CoreState::Failed) | None => {
                let why = self.emu.as_ref().and_then(EmuHandle::failure);
                self.emu = None;
                self.app.on_core_failed_because(why.as_deref());
            }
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
        // slotPlus: the music cart always plays on its own player.
        let music = self
            .app
            .seated_cart()
            .is_some_and(slot_store::music::is_music);
        let own = match music {
            true => slot_store::Core::Music,
            false => slot_store::core_for_platform(&self.root, stem, platform, self.app.gb_core()),
        };
        let core = self
            .app
            .link_core()
            .filter(|c| c.runs(platform))
            .unwrap_or(own);
        let switched = core != own;
        launch(&format!("opening {stem} on {}", core.as_str()));
        self.app.set_core(core);
        self.app.set_platform(platform);
        self.app.enter_game_screen(platform, stem);
        // slotPlus 3.4: a game not yet sized starts as its system's first picture.
        let picture = crate::video_mode::chosen_video_mode(&self.root, stem)
            .unwrap_or_else(|| self.app.first_picture(platform));
        self.app.set_video_mode(picture);
        self.app
            .set_ds_view(crate::video_mode::ds_view_for(&self.root, stem));
        self.app.set_link_loaded(serial);
        let root = self.root.clone();
        let stem = stem.to_owned();
        let clean = self.app.starting_clean() || switched;
        let player = self.app.link_player();
        let chosen = self.app.gb_colors();
        let colour = self.app.colour_correction_for(platform);
        // slotPlus 3.4: a Super Game Boy game wears its border on a TV.
        crate::core::set_sgb_borders(self.app.external_display());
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
                launch("core opened");
                let sav = persist::read_sav(&root, platform, &stem);
                launch("save read");
                // A Lynx game's turn and a WonderSwan game's orientation come
                // from files too, so they are read here with the rest.
                let ws_vertical = platform == Platform::Ws && slot_store::ws_vertical(&rom);
                let lynx_turn = (platform == Platform::Lynx)
                    .then(|| crate::hold_picker::lynx_setup(&root, &stem));
                let takes_sgb = palette.is_some() && crate::core::takes_sgb(core, &rom);
                Loaded {
                    takes_sgb,
                    opened,
                    rom,
                    platform,
                    player,
                    palette_live: palette.is_some(),
                    sav,
                    resume,
                    ws_vertical,
                    lynx_turn,
                    switched,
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
        self.app.set_palette_takes_sgb(loaded.takes_sgb);
        self.app.set_named_core(loaded.opened.named);
        let ring = self.sink.ring();
        let sav = self.app.card_read("save", loaded.sav);
        let resume = self.app.card_read("resume", loaded.resume);
        let (sav_unread, resume_unread) = (sav.is_none(), resume.is_none());
        // Tracked for the Game Boy family, the WonderSwan, the Lynx, the Game Gear, the
        // NeoGeo Pocket, the TurboGrafx-16, (slotPlus 3.4) the DS and (GKD) the NES, SNES and
        // N64, never over a link cable.
        // slotPlus: and the PokeDaisy shelf, paused while its Flight Area is Anywhere.
        let tracked = crate::achievements_on()
            && (matches!(
                loaded.platform,
                Platform::Gb
                    | Platform::Gbc
                    | Platform::Gba
                    | Platform::Ws
                    | Platform::Lynx
                    | Platform::Gg
                    | Platform::Ngp
                    | Platform::Tg16
                    | Platform::Nes
                    | Platform::Snes
                    // slotPlus (GKD): and the Master System, Genesis and 32X.
                    | Platform::Sms
                    | Platform::Md
                    | Platform::Sega32x
                    | Platform::Nds
            // slotPlus 3.4: not PokeDaisy's DS core, which has no memory for them to read.
            ) || (loaded.platform.is_pokedaisy() && loaded.platform != Platform::PdNds)
                // slotPlus (GKD): N64 achievements are off for now.
                || (loaded.platform == Platform::N64 && slot_achievements::N64_ACHIEVEMENTS))
            && loaded.player.is_none()
            // slotPlus: the music cart has no achievements.
            && !loaded.rom.is_dir();
        let core = match (
            tracked,
            self.app.root().filter(|_| loaded.platform.is_pokedaisy()),
        ) {
            (true, Some(root)) => self.achievements.wrap_pausing(
                loaded.opened.core,
                loaded.platform,
                Box::new(crate::pokedaisy::flying_anywhere(root)),
            ),
            (true, None) => self
                .achievements
                .wrap_for(loaded.opened.core, loaded.platform),
            (false, _) => loaded.opened.core,
        };
        let (core, rom, sav, resume) = (core, loaded.rom, sav.flatten(), resume.flatten());
        let emu = match loaded.player.filter(|_| loaded.platform == Platform::Gba) {
            Some(p) => EmuHandle::spawn_linked(core, rom, ring, sav, resume, p),
            None => EmuHandle::spawn(core, rom, ring, sav, resume),
        };
        if sav_unread {
            emu.refuse_save_ram();
        }
        if resume_unread || loaded.switched {
            emu.refuse_resume();
        }
        self.app.set_resume_unread(resume_unread || loaded.switched);
        self.ws_vertical = loaded.ws_vertical;
        self.lynx_select = false;
        self.lynx_upright = false;
        if let Some(setup) = loaded.lynx_turn {
            eprintln!(
                "slot: lynx: lynx_rot_screen={}, {HANDHELD_TURN_OPTION}={}",
                setup.core_turn, setup.held
            );
            emu.set_option("lynx_rot_screen", setup.core_turn);
            emu.set_option(HANDHELD_TURN_OPTION, setup.held);
            self.lynx_held = setup.held;
            self.lynx_select = crate::core::lynx_select_toggles(setup.core_turn);
        }
        emu.set_volume(self.app.output_volume());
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
    platform: Platform,
    player: Option<u8>,
    palette_live: bool,
    /// slotPlus 3.3: the game can run on mGBA's Super Game Boy (`core::takes_sgb`).
    takes_sgb: bool,
    sav: std::io::Result<Option<Vec<u8>>>,
    resume: std::io::Result<Option<Vec<u8>>>,
    ws_vertical: bool,
    lynx_turn: Option<crate::hold_picker::LynxSetup>,
    switched: bool,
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

/// slotPlus 3.4: the shortcuts left out while a PokeDaisy DS game plays, so its own controls
/// reach it. Rewind, as it records none. L2 and R2 alone: its companion and the other screen.
/// SELECT with the D-pad, A or Y: its stylus (SELECT held, the D-pad moves the pen, A touches,
/// Y switches touch on the screen shown), which slot takes for brightness and the blue light
/// (still in the in-game menu), and the shader and colour correction (which it doesn't have).
pub fn pokedaisy_ds_takes(e: &Entry) -> bool {
    e.action == Action::RewindStart
        || match e.chord.modifier {
            None => matches!(e.chord.button, Btn::L2 | Btn::R2),
            Some(Mod::Select) => matches!(
                e.chord.button,
                Btn::Up | Btn::Down | Btn::Left | Btn::Right | Btn::A | Btn::Y
            ),
            Some(_) => false,
        }
}
