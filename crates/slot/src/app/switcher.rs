//! The cart switcher: a double tap of MENU in a game (or Swap Cart in its menu) shows the Recents
//! shelf over the paused game, and A swaps to the chosen one without going back to the shelf.

use super::*;

/// The switcher while it is open: where Recents was before, to put it back.
pub(super) struct CartSwitcher {
    before: usize,
    /// The Recents seat chosen, and since when.
    hover: (usize, Millis),
    /// The picture of the chosen cart's resume state, once it has been chosen for
    /// `PEEK_AFTER_MS`: the seat it is for, and the file, if it has one.
    peek: Option<(usize, Option<PathBuf>)>,
}

/// How long a cart is chosen in the switcher before the picture of where it would pick up fades
/// in, and how long the fade takes.
const PEEK_AFTER_MS: Millis = 1500;
const PEEK_FADE_MS: Millis = 300;

/// A swap under way: the Recents seat of the cart going in, and when the old cart landed.
pub(super) struct Swap {
    to: usize,
    landed: Option<Millis>,
}

/// How many recent games the switcher offers, after the one playing.
const SWITCHER_SHOWN: usize = 6;
/// How long the shelf glides to the chosen cart before it goes in.
const SWAP_GLIDE_MS: Millis = 550;

impl App {
    /// A cart swap is under way, from the old cart coming out to the new one playing. It stays in
    /// the switcher's dark, with none of the shelf's own dressing.
    pub(super) fn swapping(&self) -> bool {
        self.swap.is_some() || self.swap_home
    }

    /// The old cart is back on Recents: the shelf glides to the chosen one.
    pub(super) fn swap_landed(&mut self) {
        let now = self.now();
        if let Some(swap) = self.swap.as_mut().filter(|s| s.landed.is_none()) {
            swap.landed = Some(now);
            let to = swap.to;
            self.shelves[RECENTS_AT].1.glide_to(to);
        }
    }

    pub(super) fn step_switcher(&mut self, dt: f32) {
        if self.switcher.is_some() {
            self.shelves[RECENTS_AT].1.update(dt);
            self.peek_tick();
        }
        self.swap_tick();
        self.swap_home_tick();
    }

    /// Whether a double tap of MENU in a game opens the switcher: unless Shortcuts says
    /// States.
    pub(super) fn switcher_on_double_tap(&self) -> bool {
        !self.state.double_tap_states
    }

    pub fn switcher_open(&self) -> bool {
        self.switcher.is_some()
    }

    /// The recent games with the cart playing first, as they are once a game is in, and the
    /// last of the six after it that the switcher offers. None when there's no other game.
    pub(super) fn switcher_row(&self) -> Option<usize> {
        let playing = self.seated_cart()?;
        let recents = self.recent_carts();
        let first = recents.first()?;
        let first_is_playing = first.platform == playing.platform && first.stem == playing.stem;
        (first_is_playing && recents.len() > 1).then(|| (recents.len() - 1).min(SWITCHER_SHOWN))
    }

    /// Whether the switcher can open: in play, with another recent game, and not during a
    /// link.
    pub(super) fn may_switch(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self.swap.is_none()
            && !self.link_active()
            && self.switcher_row().is_some()
    }

    /// Open the switcher over the game, paused: the Recents shelf, the cart playing gone
    /// from its place at the far left (it's in the slot), and the next most recent chosen.
    pub fn open_switcher(&mut self) {
        let Some(last) = self.switcher_row().filter(|_| self.may_switch()) else {
            return self.refuse();
        };
        self.in_game_menu = None;
        let before = self.shelves[RECENTS_AT].1.index;
        self.switcher = Some(CartSwitcher {
            before,
            hover: (1, self.now()),
            peek: None,
        });
        // Filled for the switcher even when Recents isn't shown on the shelf.
        self.restock_recents();
        let recents = &mut self.shelves[RECENTS_AT].1;
        recents.set_linear(Some(last));
        recents.select(1);
    }

    pub(super) fn close_switcher(&mut self) {
        if let Some(sw) = self.switcher.take() {
            let recents = &mut self.shelves[RECENTS_AT].1;
            recents.set_linear(None);
            recents.select(sw.before.min(recents.carts.len().saturating_sub(1)));
            if !self.state.show_recents {
                self.restock_recents();
            }
        }
    }

    pub(super) fn switcher_input(&mut self, action: Action) {
        let recents = &mut self.shelves[RECENTS_AT].1;
        match action {
            // The far left is the cart playing's own place: nothing to choose there.
            Action::GbaDown(Btn::Left) | Action::ShelfLeft if recents.index > 1 => recents.left(),
            Action::GbaDown(Btn::Right) | Action::ShelfRight => recents.right(),
            Action::GbaDown(Btn::A) => self.swap_cart(),
            Action::GbaDown(Btn::B) | Action::QuickMenu | Action::Polaroids | Action::GameMenu => {
                self.close_switcher()
            }
            Action::Eject => {
                self.close_switcher();
                self.eject();
            }
            _ => {}
        }
        // A newly chosen cart starts its wait for the picture again.
        let (index, now) = (self.shelves[RECENTS_AT].1.index, self.now());
        if let Some(sw) = self.switcher.as_mut().filter(|sw| sw.hover.0 != index) {
            sw.hover = (index, now);
            sw.peek = None;
        }
    }

    /// Once a cart has been chosen long enough, find the picture of the state it would
    /// pick up from: on the core it would open on.
    pub(super) fn peek_tick(&mut self) {
        let (Some(sw), Some(root)) = (&self.switcher, &self.root) else {
            return;
        };
        let (at, since) = sw.hover;
        if sw.peek.is_some() || self.now().saturating_sub(since) < PEEK_AFTER_MS {
            return;
        }
        let file = self.shelves[RECENTS_AT].1.carts.get(at).and_then(|c| {
            let core = slot_store::core_for_platform(root, &c.stem, c.platform, self.gb_core());
            persist::current_resume_thumb(root, c.platform, core, &c.stem)
        });
        if let Some(sw) = self.switcher.as_mut() {
            sw.peek = Some((at, file));
        }
    }

    /// The picture to fade in behind the switcher's shelf, for the frontend to load.
    pub fn switcher_peek_path(&self) -> Option<PathBuf> {
        self.switcher.as_ref()?.peek.as_ref()?.1.clone()
    }

    pub fn set_switcher_peek_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.switcher_peek = face;
    }

    /// How far the picture has faded in, 0 to 1.
    pub(super) fn peek_alpha(&self) -> f32 {
        let Some(sw) = &self.switcher else {
            return 0.0;
        };
        let shown = self.now().saturating_sub(sw.hover.1 + PEEK_AFTER_MS);
        (shown as f32 / PEEK_FADE_MS as f32).clamp(0.0, 1.0)
    }

    /// The chosen game: Recents becomes the shelf, back at the far left where the cart
    /// playing goes; that cart saves and ejects into its place, the shelf glides to the
    /// chosen one, and it goes in.
    pub(super) fn swap_cart(&mut self) {
        if self.switcher.take().is_none() {
            return;
        }
        let recents = &mut self.shelves[RECENTS_AT].1;
        let to = recents.index;
        if to == 0 || to >= recents.carts.len() {
            recents.set_linear(None);
            self.restock_recents();
            return self.refuse();
        }
        if self.shelf_at != RECENTS_AT {
            self.land_on(RECENTS_AT);
        }
        self.shelves[RECENTS_AT].1.select(0);
        self.swap = Some(Swap { to, landed: None });
        self.eject();
        if !matches!(self.phase, Phase::Ejecting { .. }) {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
        }
    }

    /// Once the shelf has glided to the chosen cart, it goes in.
    pub(super) fn swap_tick(&mut self) {
        let Some(landed) = self.swap.as_ref().and_then(|s| s.landed) else {
            return;
        };
        if !matches!(self.phase, Phase::Shelf) {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
            return;
        }
        if self.now().saturating_sub(landed) >= SWAP_GLIDE_MS {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
            // Set before it goes in, so the cart's going in leaves Recents as it is.
            self.swap_home = true;
            self.insert(false);
            self.swap_home = matches!(self.phase, Phase::Inserting { .. });
        }
    }

    /// Once the swapped-in game plays, or has come back out, the shelf behind it is its own system's again, as if
    /// it had gone in from there, and a Recents that isn't shown is emptied again.
    pub(super) fn swap_home_tick(&mut self) {
        if !self.swap_home {
            return;
        }
        if matches!(self.phase, Phase::Inserting { .. } | Phase::Ejecting { .. }) {
            return;
        }
        self.swap_home = false;
        let Some(cart) = self.seated_cart().or(self.selected_cart()).cloned() else {
            return self.restock_recents();
        };
        let home = self.rack_at(Rack::Of(cart.platform)).and_then(|at| {
            let shelf = &self.shelves[at].1;
            let i = shelf
                .carts
                .iter()
                .position(|c| c.platform == cart.platform && c.stem == cart.stem)?;
            Some((at, i))
        });
        if let Some((at, i)) = home {
            self.land_on(at);
            self.shelves[at].1.select(i);
        }
        // Recents, held as it was through the swap, is put in play order (or emptied, when
        // it isn't shown) once the game is on its own shelf.
        self.restock_recents();
    }

    /// The chosen game's name, for the frontend to print over the slot, as the shelf's is.
    pub fn switcher_title(&self) -> Option<String> {
        self.switcher.as_ref()?;
        let recents = &self.shelves[RECENTS_AT].1;
        recents.carts.get(recents.index).map(slot_ui::label_text)
    }

    pub fn set_switcher_title_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.switcher_title = face;
    }

    pub fn set_switcher_legend_faces(&mut self, faces: [[(TexId, u32); 2]; 2]) {
        self.switcher_legends = Some(faces);
    }

    /// The Recents shelf over the dimmed game, as the shelf itself looks: its carts above the
    /// empty slot, the chosen one's name, and B Back and A Swap on the slot.
    pub(super) fn draw_switcher(&self, out: &mut Vec<Draw>) {
        if self.switcher.is_none() {
            return;
        }
        let canvas = self.canvas();
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            colour: [0.0, 0.0, 0.0, 0.72],
        });
        // Where the chosen cart would pick up, once it has been chosen a moment: the cart
        // fades out and the picture fades in in its place, as big as the cart.
        let playing = self.seated_cart().map(|c| c.stem.as_str());
        let recents = &self.shelves[RECENTS_AT].1;
        let fade = match self.switcher_peek {
            Some(_) => self.peek_alpha(),
            None => 0.0,
        };
        recents.draw_row_fading_chosen(canvas, playing, 1.0 - fade, out);
        if let (Some((tex, w, h)), Some([x, y, cw, ch]), true) =
            (self.switcher_peek, recents.chosen_rect(canvas), fade > 0.0)
        {
            let k = (cw / w as f32).min(ch / h as f32);
            let (w, h) = (w as f32 * k, h as f32 * k);
            out.push(Draw::Tex {
                x: (x + (cw - w) / 2.0).round(),
                y: (y + (ch - h) / 2.0).round(),
                w,
                h,
                tex,
                alpha: fade,
            });
        }
        draw_empty_slot(canvas, self.slot_faces, out);
        if let Some((tex, w, _)) = self.switcher_title {
            slot_ui::draw_slot_title(canvas, slot_ui::Printed::new(tex, w), 1.0, out);
        }
        if let Some(faces) = self.switcher_legends {
            let ink = usize::from(self.light());
            self.draw_spread_legends(&faces[ink], self.legend_y(), 1.0, out);
        }
    }
}
