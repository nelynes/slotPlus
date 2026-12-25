//! Shelf Life: a cart shows how it has been kept, and the card remembers how long each game has been
//! played. A game never played comes in shrink wrap, which tears off as it goes in, a cart left
//! alone gathers dust, a well-played one wears, and holding B wipes it.

use slot_store::play_log::write_play_log;
use slot_ui::shelf_life::{dust_level, seed_of, wear_level, Look, Stamp};

use super::*;

const WIPE_HOLD_MS: Millis = 600;
const WIPE_SHINE_MS: Millis = 450;
pub const CLEAN_ALL_HOLD_MS: Millis = 5000;
const CLEAN_ALL_TAP_MS: Millis = 400;
const CLEAN_ALL_BAR_W: f32 = 260.0;

/// Holding B on a cart to wipe it, then the shine left across it.
pub(super) enum Wipe {
    Holding(Millis),
    Shining(Millis),
}

/// How long shrink wrap takes to tear off a cart before it goes in.
pub const TEAR_MS: Millis = 520;
/// How long the cart waits for its film to be drawn before it goes in without the rip.
pub const FILM_WAIT_MS: Millis = 2_500;
/// How many strips the film is torn into down its height, each split a little off-centre.
const TEAR_STRIPS: usize = 14;

/// A cart's shrink wrap being torn off before it goes into the slot.
pub(super) struct Tear {
    asked: Millis,
    /// When the rip began: not before there's a film to show it with.
    at: Option<Millis>,
    clean: bool,
    cart: Cart,
    /// The film alone, drawn over the bare cart.
    film: Option<TexId>,
}

/// The play log's writes, numbered so that one overtaken by a later one is dropped.
#[derive(Default)]
pub(super) struct LogWrites {
    issued: std::sync::atomic::AtomicU64,
    written: std::sync::Mutex<u64>,
}

/// How high a card rises as it turns over.
const FLIP_RISE: f32 = 30.0;

impl App {
    pub(super) fn unix_now(&self) -> u64 {
        self.utc_secs().max(0) as u64
    }

    /// How a cart has been kept, as its face should show it. A cart asked
    /// to come wrapped still comes unwrapped when the card holds a save for it.
    pub fn face_look(&self, cart: &Cart) -> Look {
        let record = self.play_log.get(cart.platform, &cart.stem);
        let recent = self
            .state
            .recents
            .iter()
            .any(|r| r.platform == cart.platform && r.stem == cart.stem);
        let played = recent || record.is_some_and(|r| r.unwrapped());
        let dust = match (self.state.dust, record.and_then(|r| r.idle_since())) {
            (true, Some(since)) if self.state.clock_set => {
                dust_level(self.unix_now().saturating_sub(since))
            }
            _ => 0,
        };
        let wear = match (self.state.wear, record) {
            (true, Some(r)) => wear_level(r.worn_seconds()),
            _ => 0,
        };
        // The stamp for a game beaten or mastered (RetroAchievements).
        let stamp = match self.state.stamps && crate::ACHIEVEMENTS {
            true => self.achievement_awards.get(&cart.rom).map(|a| match a {
                slot_achievements::Award::Beaten => Stamp::Beaten,
                slot_achievements::Award::Mastered => Stamp::Mastered,
            }),
            false => None,
        };
        Look {
            wrap: self.state.shrink_wrap && !played,
            dust,
            wear,
            stamp,
        }
    }

    /// Seconds the game has been played on this card, if it has been.
    pub fn play_seconds(&self, cart: &Cart) -> Option<u64> {
        self.play_log
            .get(cart.platform, &cart.stem)
            .filter(|r| r.seconds >= 60)
            .map(|r| r.seconds)
    }

    /// Write the play log off the main thread. Writes can't land out of order: a
    /// write older than the last one written is dropped.
    pub(super) fn save_play_log(&self) {
        use std::sync::atomic::Ordering;
        let Some(root) = self.root.clone() else {
            return;
        };
        let log = self.play_log.clone();
        let writes = self.log_writes.clone();
        let n = writes.issued.fetch_add(1, Ordering::SeqCst) + 1;
        let write = move || {
            let mut last = writes.written.lock().unwrap_or_else(|e| e.into_inner());
            if *last > n {
                return;
            }
            if let Err(e) = write_play_log(&root, &log) {
                eprintln!("slot: play log: {e}");
            }
            *last = n;
        };
        if std::thread::Builder::new()
            .name("slot-play-log".into())
            .spawn(write)
            .is_err()
        {
            eprintln!("slot: play log: writer thread failed to start");
        }
    }

    /// Note when each game on the card first sat on a shelf, so its dust starts from then.
    /// A game the card hasn't seen before has just arrived (from RomM,
    /// Gamebit or a computer), and its achievement set is fetched for it quietly. Not on a
    /// card with no log yet, where every game would look new.
    pub(super) fn see_carts(&mut self) {
        if !self.state.clock_set || self.root.is_none() {
            return;
        }
        let now = self.unix_now();
        let games: Vec<(Platform, String)> =
            self.carts().map(|c| (c.platform, c.stem.clone())).collect();
        if !self.play_log.is_empty() {
            let arrived: Vec<PathBuf> = self
                .carts()
                .filter(|c| {
                    self.play_log
                        .get(c.platform, &c.stem)
                        .is_none_or(|r| r.seen.is_none())
                })
                .map(|c| c.rom.clone())
                .collect();
            for rom in arrived {
                if !self.arrivals.contains(&rom) {
                    self.arrivals.push(rom);
                }
            }
        }
        if self
            .play_log
            .see(games.iter().map(|(p, s)| (*p, s.as_str())), now)
        {
            self.save_play_log();
        }
    }

    pub(super) fn reface_if(&mut self, platform: Platform, stem: &str, before: Option<Look>) {
        let cart = self
            .carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .cloned();
        if let Some(cart) = cart {
            if before != Some(self.face_look(&cart)) {
                self.reface(stem);
            }
        }
    }

    pub(super) fn look_of(&self, platform: Platform, stem: &str) -> Option<Look> {
        self.carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .map(|c| self.face_look(c))
    }

    /// A cart going into the slot: its shrink wrap comes off, and its dust starts again.
    /// Its face is redrawn whenever either changes, so a dusty cart comes back out clean.
    pub(super) fn note_inserted(&mut self, platform: Platform, stem: &str) {
        if !self.state.clock_set {
            return;
        }
        let before = self.look_of(platform, stem);
        let now = self.unix_now();
        self.play_log.add_play(platform, stem, 0, now);
        self.reface_if(platform, stem, before);
    }

    /// Time spent playing a game, counted by the session while it runs.
    pub fn add_play_time(&mut self, platform: Platform, stem: &str, seconds: u64) {
        if seconds == 0 {
            return;
        }
        let before = self.look_of(platform, stem);
        let now = self.unix_now();
        self.play_log.add_play(platform, stem, seconds, now);
        // And toward this month, for the monthly summary, once the clock is set.
        if self.state.clock_set {
            let month = slot_store::month_key(self.wall_secs());
            self.play_log.add_month(platform, stem, &month, seconds);
        }
        self.save_play_log();
        self.reface_if(platform, stem, before);
    }

    /// Wipe the selected cart. True when there was anything to wipe.
    pub fn clean_selected(&mut self) -> bool {
        let Some(cart) = self.selected_cart().cloned() else {
            return false;
        };
        // Clean Button Resets says what a wipe takes off; with none of that on the cart
        // there's nothing to wipe.
        let resets = self.state.clean_resets;
        let look = self.face_look(&cart);
        let (dust, wear) = (
            resets.dust() && look.dust > 0,
            resets.wear() && look.wear > 0,
        );
        if !dust && !wear {
            return false;
        }
        let now = self.unix_now();
        self.play_log
            .clean_only(cart.platform, &cart.stem, now, resets.dust(), resets.wear());
        self.save_play_log();
        self.reface(&cart.stem);
        true
    }

    /// The beaten and mastered games, for the stamps on the shelf.
    pub fn set_achievement_awards(
        &mut self,
        awards: std::sync::Arc<std::collections::HashMap<PathBuf, slot_achievements::Award>>,
    ) {
        // Only the carts whose stamp changed are drawn again.
        let changed: Vec<String> = awards
            .iter()
            .filter(|(rom, a)| self.achievement_awards.get(*rom) != Some(*a))
            .map(|(rom, _)| rom)
            .chain(
                self.achievement_awards
                    .keys()
                    .filter(|rom| !awards.contains_key(*rom)),
            )
            .filter_map(|rom| rom.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect();
        self.achievement_awards = awards;
        for stem in changed {
            self.reface(&stem);
        }
    }

    /// The games that have just arrived on the card, for the achievements
    /// service to fetch their sets.
    pub fn take_arrivals(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.arrivals)
    }

    /// A wrapped cart has its film torn off first, and goes in after.
    /// True when a tear has started. The rip waits for the film, `set_tear_film`: until
    /// then the cart stays as it is, wrapped.
    pub(super) fn start_tear(&mut self, clean: bool) -> bool {
        if self.tear.is_some() || self.swapping() || !self.shows_tears || !self.state.clock_set {
            return false;
        }
        let Some(cart) = self.selected_cart().cloned() else {
            return false;
        };
        let saved = self
            .root
            .as_deref()
            .is_some_and(|root| crate::persist::has_save(root, cart.platform, &cart.stem));
        if saved || !self.face_look(&cart).wrap {
            return false;
        }
        self.play_held = None;
        self.tear = Some(Tear {
            asked: self.now(),
            at: None,
            clean,
            cart,
            film: None,
        });
        true
    }

    /// Once the film is off, the cart goes in.
    pub(super) fn tear_step(&mut self) {
        let now = self.now();
        let Some(tear) = &mut self.tear else {
            return;
        };
        let done = match tear.at {
            Some(at) => now.saturating_sub(at) >= TEAR_MS,
            // The film is there from the last frame: its time starts now, however long
            // that frame took.
            None if tear.film.is_some() => {
                tear.at = Some(now);
                self.sfx = Some(Sfx::WrapTear);
                false
            }
            None => now.saturating_sub(tear.asked) >= FILM_WAIT_MS,
        };
        if !done && self.on_shelf() {
            return;
        }
        if let Some(tear) = self.tear.take() {
            self.orphaned.extend(tear.film);
            if tear.film.is_none() {
                self.note_inserted(tear.cart.platform, &tear.cart.stem);
            }
            if self.on_shelf() {
                self.insert(tear.clean);
            }
        }
    }

    /// Cart faces are being drawn, so a wrapped cart's film can be shown tearing off.
    pub fn show_tears(&mut self) {
        self.shows_tears = true;
    }

    pub fn tearing(&self) -> bool {
        self.tear.is_some()
    }

    /// The cart whose film is wanted as a texture, for the tear.
    pub fn tear_wants(&self) -> Option<&Cart> {
        self.tear
            .as_ref()
            .filter(|t| t.film.is_none())
            .map(|t| &t.cart)
    }

    pub fn set_tear_film(&mut self, tex: TexId) {
        let cart = match &mut self.tear {
            Some(tear) if tear.film.is_none() => {
                tear.film = Some(tex);
                tear.cart.clone()
            }
            _ => return self.orphaned.push(tex),
        };
        // The film is drawn apart from here on, over the cart without it.
        self.note_inserted(cart.platform, &cart.stem);
    }

    /// The wrapped cart whose film would come off next, and how it looks without it, so
    /// both can be drawn before A is pressed.
    pub fn tear_next(&self) -> Option<(&Cart, Look)> {
        let cart = match &self.tear {
            Some(t) if t.film.is_none() => &t.cart,
            Some(_) => return None,
            None if self.on_shelf() && self.state.clock_set => self.selected_cart()?,
            None => return None,
        };
        let look = self.face_look(cart);
        let bare = Look {
            wrap: false,
            dust: 0,
            ..look
        };
        look.wrap.then_some((cart, bare))
    }

    /// The selected cart's seat, as (shelf, index).
    pub fn selected_seat(&self) -> (usize, usize) {
        (self.shelf_at, self.shelf().index)
    }

    /// The film splitting down the middle and peeling off to both sides, top first.
    pub(super) fn draw_tear(&self, out: &mut Vec<Draw>) {
        let Some(Tear {
            at,
            cart,
            film: Some(tex),
            ..
        }) = &self.tear
        else {
            return;
        };
        let gone = at.map_or(0, |at| self.now().saturating_sub(at));
        let t = (gone as f32 / TEAR_MS as f32).clamp(0.0, 1.0);
        let canvas = self.canvas();
        let (x, scale) = self.shelf().selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let top = slot_ui::foot_y(canvas, ch as f32) - h;
        let seed = seed_of(cart);
        let jag = |i: usize| {
            let n = seed.rotate_left(i as u32 * 7) ^ (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            0.5 + ((n >> 20) % 1000) as f32 / 1000.0 * 0.10 - 0.05
        };
        // Each half swings out about its outer bottom corner, so the rip opens from the
        // top, then slides away and fades.
        let open = ease((t / 0.75).min(1.0));
        let away = ease(((t - 0.2) / 0.8).clamp(0.0, 1.0));
        let alpha = (1.0 - ((t - 0.45) / 0.55).clamp(0.0, 1.0).powi(2)).clamp(0.0, 1.0);
        for side in [-1.0f32, 1.0] {
            let pivot = [if side < 0.0 { x } else { x + w }, top + h];
            let (sin, cos) = (side * open * 0.62).sin_cos();
            let (dx, dy) = (side * away * w * 0.22, away * away * h * 0.10);
            let place = |px: f32, py: f32| {
                let (rx, ry) = (px - pivot[0], py - pivot[1]);
                [
                    pivot[0] + rx * cos - ry * sin + dx,
                    pivot[1] + rx * sin + ry * cos + dy,
                ]
            };
            for i in 0..TEAR_STRIPS {
                let (v0, v1) = (
                    i as f32 / TEAR_STRIPS as f32,
                    (i + 1) as f32 / TEAR_STRIPS as f32,
                );
                // The rip wanders from row to row, a ragged edge down the middle.
                let (u0, u1) = if side < 0.0 {
                    (0.0, jag(i))
                } else {
                    (jag(i), 1.0)
                };
                let (xa, xb) = (x + w * u0, x + w * u1);
                let (ya, yb) = (top + h * v0, top + h * v1);
                out.push(Draw::Quad {
                    corners: [place(xa, ya), place(xb, ya), place(xb, yb), place(xa, yb)],
                    tex: *tex,
                    // Where the strip starts in the film, and its share of it.
                    uv: [u0, v0, u1 - u0, v1 - v0],
                    alpha,
                });
            }
        }
    }

    /// Holding B wipes a cart, unless Clean Button Resets turns it off, or
    /// there's nothing it's set to take off that Shelf Life shows.
    pub(super) fn can_wipe(&self) -> bool {
        let r = self.state.clean_resets;
        (r.dust() && self.state.dust) || (r.wear() && self.state.wear)
    }

    pub(super) fn wipe_hold(&mut self) {
        let now = self.now();
        if !matches!(self.phase, Phase::Shelf) || self.core_picker.is_some() || self.edit.is_some()
        {
            self.wipe = None;
            return;
        }
        match self.wipe {
            Some(Wipe::Holding(at)) if now.saturating_sub(at) >= WIPE_HOLD_MS => {
                self.wipe = self.clean_selected().then_some(Wipe::Shining(now));
            }
            Some(Wipe::Shining(at)) if now.saturating_sub(at) >= WIPE_SHINE_MS => {
                self.wipe = None;
            }
            _ => {}
        }
    }

    /// The shine left across a cart just wiped.
    pub(super) fn draw_wipe(&self, out: &mut Vec<Draw>) {
        let Some(Wipe::Shining(at)) = self.wipe else {
            return;
        };
        let Some(cart) = self.selected_cart() else {
            return;
        };
        let t = (self.now().saturating_sub(at) as f32 / WIPE_SHINE_MS as f32).clamp(0.0, 1.0);
        let canvas = self.canvas();
        let (x, scale) = self.shelf().selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let top = slot_ui::foot_y(canvas, ch as f32) - h;
        // A soft band of light crossing the cart, inset from its rounded corners.
        let band = w * 0.16;
        let inset = h * 0.06;
        let centre = x - band + (w + 2.0 * band) * ease(t);
        let fade = (1.0 - t).min(t * 4.0).clamp(0.0, 1.0);
        for (k, alpha) in [(-1.0, 0.10), (0.0, 0.28), (1.0, 0.10)] {
            let left = (centre + k * band / 3.0 - band / 6.0).max(x + inset);
            let right = (centre + k * band / 3.0 + band / 6.0).min(x + w - inset);
            if right <= left {
                continue;
            }
            out.push(Draw::Rect {
                x: left,
                y: top + inset,
                w: right - left,
                h: h - 2.0 * inset,
                colour: [1.0, 1.0, 1.0, alpha * fade],
            });
        }
    }

    /// Every face is drawn again, as a setting changed how carts look.
    pub(super) fn reface_all(&mut self) {
        for (_, shelf) in self.shelves.iter_mut() {
            for i in 0..shelf.carts.len() {
                self.orphaned.extend(shelf.take_face(i));
            }
        }
        self.core_stale = true;
    }

    pub fn set_clean_all_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.clean_all_faces = faces;
    }

    /// The Clean All Carts prompt is up.
    pub fn clean_all_prompt(&self) -> bool {
        self.clean_all.is_some()
    }

    /// Whole seconds of B still to hold, while it's held.
    pub fn clean_all_countdown(&self) -> Option<u64> {
        let since = self.clean_all.flatten()?;
        let left = CLEAN_ALL_HOLD_MS.saturating_sub(self.now().saturating_sub(since));
        Some(left.div_ceil(1000).max(1))
    }

    pub(super) fn clean_all_input(&mut self, action: Action) {
        let now = self.now();
        match action {
            Action::GbaDown(Btn::B) => self.clean_all = Some(Some(now)),
            // A quick tap of B backs out, as B does anywhere; let go during the count and
            // it starts again.
            Action::GbaUp(Btn::B) => match self.clean_all.flatten() {
                Some(at) if now.saturating_sub(at) < CLEAN_ALL_TAP_MS => self.clean_all = None,
                _ => self.clean_all = Some(None),
            },
            Action::GbaDown(Btn::A) => self.clean_all = None,
            _ => {}
        }
    }

    pub(super) fn clean_all_tick(&mut self) {
        let Some(Some(at)) = self.clean_all else {
            return;
        };
        if self.now().saturating_sub(at) >= CLEAN_ALL_HOLD_MS {
            self.clean_all = None;
            self.clean_all_carts();
        }
    }

    /// Every cart on the card wiped of its dust and wear, and every
    /// sealed one opened, whatever Clean Button Resets says.
    pub fn clean_all_carts(&mut self) {
        let now = self.unix_now();
        let games: Vec<(Platform, String)> =
            self.carts().map(|c| (c.platform, c.stem.clone())).collect();
        self.play_log
            .clean_all(games.iter().map(|(p, s)| (*p, s.as_str())), now);
        self.save_play_log();
        self.reface_all();
        self.hud.toast(Toast::CartsCleaned, self.now());
    }

    pub(super) fn draw_clean_all(&self, out: &mut Vec<Draw>) {
        let faces = &self.clean_all_faces;
        let [title, d1, d2, d3, no, yes, keep, counts @ ..] = &faces[..] else {
            return;
        };
        let Some(left) = self.clean_all_countdown() else {
            return self.draw_prompt(&[*title, *d1, *d2, *d3, *no, *yes], out);
        };
        let n = (left as usize).clamp(1, counts.len().max(1));
        let Some(count) = counts.get(counts.len().saturating_sub(n)) else {
            return;
        };
        self.draw_prompt(&[*title, *keep, *count, *no, *yes], out);
        // A bar filling as the count runs down.
        let since = self.clean_all.flatten().unwrap_or(self.now());
        let done = (self.now().saturating_sub(since) as f32 / CLEAN_ALL_HOLD_MS as f32).min(1.0);
        let (w, h) = (CLEAN_ALL_BAR_W, 6.0);
        let x = self.canvas().centred(w).floor();
        let y = (self.canvas().h * 0.74).floor();
        out.push(Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [1.0, 1.0, 1.0, 0.18],
        });
        out.push(Draw::Rect {
            x,
            y,
            w: w * done,
            h,
            colour: [1.0, 1.0, 1.0, 0.9],
        });
    }

    pub(super) fn start_wipe(&mut self, now: Millis) {
        if self.can_wipe() {
            self.wipe = Some(Wipe::Holding(now));
        }
    }

    pub(super) fn release_wipe(&mut self) {
        if matches!(self.wipe, Some(Wipe::Holding(_))) {
            self.wipe = None;
        }
    }

    pub(super) fn step_life(&mut self) {
        self.wipe_hold();
        self.clean_all_tick();
        self.tear_step();
    }

    /// A Lynx card has nothing inside to open: it comes up off the shelf to the middle of the
    /// screen, turning over on the way to show its back.
    pub(super) fn draw_turned_card(&self, openness: f32, out: &mut Vec<Draw>) {
        let progress = ease(openness);
        let canvas = self.canvas();
        let (cw, ch) = self.selected_box();
        let (cw, ch) = (cw as f32, ch as f32);
        let (rest_x, scale) = self.shelf().selected_at(canvas);
        let rest_y = slot_ui::foot_y(canvas, ch) - ch * scale;
        let to = (
            canvas.centred(cw),
            ((self.legend_y() - ch) / 2.0).round().max(0.0),
        );
        let (w, h) = (
            cw * (scale + (1.0 - scale) * progress),
            ch * (scale + (1.0 - scale) * progress),
        );
        let x = rest_x + (to.0 - rest_x) * progress;
        let y = rest_y + (to.1 - rest_y) * progress
            - FLIP_RISE * (std::f32::consts::PI * progress).sin();
        // It narrows to an edge halfway and widens again showing its back.
        let squeeze = (std::f32::consts::PI * progress).cos();
        let seen = squeeze.abs().max(0.02);
        let (x, w) = (x + w * (1.0 - seen) / 2.0, w * seen);
        let face = match (self.core_faces_ready(), squeeze < 0.0) {
            (true, true) => self.core_board_face.map(|tex| (tex, 0.0)),
            (true, false) => self.core_lid_face.map(|tex| (tex, TURN_PAD as f32)),
            (false, _) => self
                .selected_stem()
                .and_then(|stem| self.shelf().find(stem))
                .and_then(|(_, tex)| tex)
                .map(|tex| (tex, 0.0)),
        };
        if let Some((tex, pad)) = face {
            let (pad_x, pad_y) = (pad * w / cw, pad * h / ch);
            out.push(Draw::Tex {
                x: x - pad_x,
                y: y - pad_y,
                w: w + 2.0 * pad_x,
                h: h + 2.0 * pad_y,
                tex,
                alpha: 1.0,
            });
        }
        self.draw_picker_legends(true, progress, out);
    }
}
