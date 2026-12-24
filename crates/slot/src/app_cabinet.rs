//! slotPlus 4.0: the shelf picker. Hold MENU on a shelf (or SELECT + L1 or R1, as before) and
//! step back from it: every system with a game stands on a cabinet as itself, with Recents,
//! Favorites and the collections beside them. Left, Right, Up and Down choose, A picks the
//! system up and its shelf comes in under it, B puts back the one you came from, and MENU opens
//! All Settings over it.
//! How the cabinet looks is `slot_ui::cabinet`'s.

use slot_input::{Action, Btn};
use slot_store::Platform;
use slot_ui::cabinet::{self, CabinetFaces, CabinetView, Column, Item, Shown, Tex};
use slot_ui::lang::{t, tf};
use slot_ui::Draw;

use super::{App, Millis, Phase, Rack};

/// How long a system takes from its stand to its shelf, or back. Any press skips it.
pub const CARRY_MS: Millis = 450;
/// How long a system takes to light up, or go dark.
const GLOW_MS: f32 = 140.0;
/// How fast the cabinet slides after the choice, in shares of the way left a second.
const SLIDE: f32 = 16.0;
/// A system chosen this long has the picture for its screen looked for.
const SETTLE_MS: Millis = 90;
/// How dark the cabinet is behind All Settings.
const BEHIND_DIM: f32 = 0.72;

/// One thing on the cabinet, as the frontend needs it to draw its plate and name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exhibit {
    /// Its place in `cabinet::pieces`.
    pub piece: usize,
    pub name: String,
    pub count: String,
    /// The box it's in has its name written on.
    pub written: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Step {
    /// Coming from a shelf: its system is being put down. Waits for the pictures to start.
    Opening(Option<Millis>),
    Choosing,
    /// Going to a shelf, the item in hand.
    Leaving(usize, Millis),
}

pub(super) struct Cabinet {
    /// The shelf each item leads to.
    shelves: Vec<usize>,
    exhibits: Vec<Exhibit>,
    columns: Vec<Column>,
    /// The chosen column and board.
    at: (usize, usize),
    since: Millis,
    /// The item for the shelf it was opened from.
    home: usize,
    step: Step,
    camera: f32,
    glow: Vec<f32>,
    ticked: Millis,
    /// All Settings is open over it.
    behind: bool,
}

impl Cabinet {
    fn chosen(&self) -> usize {
        self.columns[self.at.0][self.at.1].unwrap_or(0)
    }

    fn cell_of(&self, item: usize) -> (usize, usize) {
        self.columns
            .iter()
            .enumerate()
            .find_map(|(c, col)| col.iter().position(|i| *i == Some(item)).map(|r| (c, r)))
            .unwrap_or((0, 0))
    }

    fn go(&mut self, to: (usize, usize), now: Millis) {
        if to != self.at {
            (self.at, self.since) = (to, now);
        }
    }

    /// Along to another column, on the same board where there's something on it.
    fn along(&mut self, by: i32, now: Millis) {
        let last = self.columns.len() as i32 - 1;
        let c = (self.at.0 as i32 + by).clamp(0, last) as usize;
        let r = match self.columns[c][self.at.1] {
            Some(_) => self.at.1,
            None => 1 - self.at.1,
        };
        self.go((c, r), now);
    }

    fn to_board(&mut self, r: usize, now: Millis) {
        if self.columns[self.at.0][r].is_some() {
            self.go((self.at.0, r), now);
        }
    }

    /// The item in hand and how far it is to its shelf.
    fn held(&self, now: Millis) -> Option<(usize, f32)> {
        let along =
            |since: Millis| (now.saturating_sub(since) as f32 / CARRY_MS as f32).clamp(0.0, 1.0);
        match self.step {
            Step::Opening(None) => Some((self.home, 1.0)),
            Step::Opening(Some(since)) => Some((self.home, 1.0 - along(since))),
            Step::Choosing => None,
            Step::Leaving(item, since) => Some((item, along(since))),
        }
    }
}

/// The pictures the frontend has put on the graphics chip for the cabinet.
#[derive(Default)]
pub(super) struct CabinetArtFaces {
    room: Option<CabinetFaces>,
    items: Vec<Item>,
    /// The piece it's of, whole, and what goes over its screen.
    full: Option<(usize, Tex, Option<Tex>)>,
    /// The item it's for, and what's on its screens.
    screen: Option<(usize, [Shown; 2])>,
}

/// What a lit system's screen shows, best first: the game as it was left, else its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenWant {
    pub item: usize,
    pub platform: Platform,
    pub game: Option<std::path::PathBuf>,
    pub label: Option<std::path::PathBuf>,
}

impl App {
    /// slotPlus 3.3: the shelf picker (Ultra) opens on the shelf with nothing else open, and
    /// not in a locked Kid Mode.
    pub fn shelf_picker_offered(&self) -> bool {
        !crate::edition::is_core()
            && matches!(self.phase, Phase::Shelf)
            && !self.kid_locked()
            && !self.picker_open()
            && !self.spinning()
            && !self.swapping()
            && !self.daisy_picking()
            && self.edit.is_none()
            && self.studio.is_none()
            && self.deleting.is_none()
            && self.tear.is_none()
            && !self.shelf_picker_open()
    }

    /// Every shelf there is to go to, in the order they stand: Recents and Favorites, the
    /// handhelds, the consoles, the collections; and how many of each.
    fn cabinet_shelves(&self) -> (Vec<usize>, [usize; 4]) {
        let mut kinds: [Vec<usize>; 4] = Default::default();
        for (at, (rack, shelf)) in self.shelves.iter().enumerate() {
            let kind = match rack {
                Rack::Recents | Rack::Favorites => 0,
                Rack::Of(p) if cabinet::is_console(*p) => 2,
                Rack::Of(_) => 1,
                Rack::Collection(_) => 3,
                Rack::AllGames | Rack::Adding => continue,
            };
            // Favorites and the collections share one place on the shelves' round, where
            // here each stands by itself.
            let to = match rack {
                Rack::Favorites | Rack::Collection(_) if !self.kid_one_shelf() => {
                    (!shelf.carts.is_empty()).then_some(at)
                }
                _ => self.row_target(at),
            };
            if let Some(to) = to.filter(|to| !kinds[kind].contains(to)) {
                kinds[kind].push(to);
            }
        }
        let counts = [0, 1, 2, 3].map(|k| kinds[k].len());
        (kinds.concat(), counts)
    }

    fn exhibit(&self, at: usize) -> Exhibit {
        let (rack, shelf) = &self.shelves[at];
        let piece = match rack {
            Rack::Recents => cabinet::piece_at("recents"),
            Rack::Favorites => cabinet::piece_at("favorites"),
            // The 32X stands behind the Genesis when that shelf has any of its games.
            Rack::Of(Platform::Md)
                if shelf.carts.iter().any(|c| c.platform == Platform::Sega32x) =>
            {
                cabinet::piece_for(Platform::Sega32x)
            }
            Rack::Of(p) => cabinet::piece_for(*p),
            _ => cabinet::piece_at("box"),
        };
        Exhibit {
            piece,
            name: self.rack_name(*rack).to_string(),
            count: match shelf.carts.len() {
                1 => t("1 game").to_string(),
                n => tf("{n} games", &[("n", &n.to_string())]),
            },
            written: piece == cabinet::piece_at("box"),
        }
    }

    /// The cabinet as the card fills it now, on the shelf the carousel is on. None with nothing
    /// to put on it.
    fn stock_cabinet(&self) -> Option<Cabinet> {
        let (shelves, [first, hand, consoles, last]) = self.cabinet_shelves();
        if shelves.is_empty() {
            return None;
        }
        let here = self.shelf_at;
        let home = shelves
            .iter()
            .position(|&s| s == here)
            .or_else(|| {
                shelves
                    .iter()
                    .position(|&s| self.row_seat(s) == self.row_seat(here))
            })
            .unwrap_or(0);
        let now = self.now();
        let mut open = Cabinet {
            exhibits: shelves.iter().map(|&s| self.exhibit(s)).collect(),
            columns: cabinet::arrange(first, hand, consoles, last),
            at: (0, 0),
            since: now,
            home,
            step: Step::Opening(None),
            camera: 0.0,
            glow: vec![0.0; shelves.len()],
            shelves,
            ticked: now,
            behind: false,
        };
        self.stand_at(&mut open, home);
        Some(open)
    }

    /// Choose an item at once, lit and in view.
    fn stand_at(&self, open: &mut Cabinet, item: usize) {
        open.at = open.cell_of(item);
        open.glow.fill(0.0);
        open.glow[item] = 1.0;
        open.camera = self.cabinet_camera(open);
    }

    pub(super) fn open_shelf_picker(&mut self) {
        let Some(open) = self.stock_cabinet() else {
            return self.refuse();
        };
        self.shelf_mut().release_hold();
        self.play_held = None;
        self.press = None;
        self.cabinet_art.screen = None;
        self.cabinet = Some(open);
    }

    /// Back on the shelf's side of All Settings: the cabinet it was opened from is there again,
    /// as the settings have left it, with the same one chosen.
    pub(super) fn back_to_cabinet(&mut self) {
        if !matches!(self.phase, Phase::Shelf) {
            return;
        }
        let Some(before) = self.cabinet.take_if(|c| c.behind) else {
            return;
        };
        if self.kid_locked() {
            return;
        }
        let was = &before.exhibits[before.chosen()];
        self.cabinet = self.stock_cabinet().map(|mut open| {
            open.step = Step::Choosing;
            let same = |e: &Exhibit| e.piece == was.piece && e.name == was.name;
            if let Some(item) = open.exhibits.iter().position(same) {
                self.stand_at(&mut open, item);
            }
            open
        });
    }

    /// The cabinet behind All Settings, dimmed. Whether there is one.
    pub(super) fn draw_cabinet_behind(&self, out: &mut Vec<Draw>) -> bool {
        if !self.cabinet_ready() || !self.cabinet.as_ref().is_some_and(|c| c.behind) {
            return false;
        }
        self.draw_furniture(false, out);
        let canvas = self.canvas();
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            colour: [0.0, 0.0, 0.0, BEHIND_DIM],
        });
        true
    }

    fn cabinet_camera(&self, open: &Cabinet) -> f32 {
        cabinet::Room::of(self.canvas()).camera(open.columns.len(), open.at.0)
    }

    /// Whether the cabinet is there to choose from. On the way to a shelf it no longer is.
    pub fn shelf_picker_open(&self) -> bool {
        self.cabinet
            .as_ref()
            .is_some_and(|c| !c.behind && !matches!(c.step, Step::Leaving(..)))
    }

    /// The name on the plate of the chosen one.
    pub fn shelf_picker_on(&self) -> Option<&str> {
        let open = self.cabinet.as_ref()?;
        Some(&open.exhibits[open.chosen()].name)
    }

    /// What stands on the cabinet, for the frontend to make its plates.
    pub fn cabinet_exhibits(&self) -> Option<&[Exhibit]> {
        self.cabinet.as_ref().map(|c| c.exhibits.as_slice())
    }

    /// The columns, each the names on its top and bottom boards.
    pub fn cabinet_layout(&self) -> Vec<[Option<&str>; 2]> {
        let Some(open) = &self.cabinet else {
            return Vec::new();
        };
        let name = |i: usize| open.exhibits[i].name.as_str();
        open.columns
            .iter()
            .map(|c| c.map(|i| i.map(name)))
            .collect()
    }

    pub(super) fn cabinet_input(&mut self, action: Action) {
        let now = self.now();
        let Some(open) = &mut self.cabinet else {
            return;
        };
        if matches!(action, Action::GbaDown(_)) && matches!(open.step, Step::Opening(_)) {
            open.step = Step::Choosing;
        }
        match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => open.along(-1, now),
            Action::GbaDown(Btn::Right) | Action::ShelfRight => open.along(1, now),
            Action::PreviousShelf => open.along(-3, now),
            Action::NextShelf => open.along(3, now),
            Action::GbaDown(Btn::Up) => open.to_board(0, now),
            Action::GbaDown(Btn::Down) => open.to_board(1, now),
            Action::GbaDown(Btn::A) | Action::Insert => {
                let item = open.chosen();
                return self.leave_cabinet(item);
            }
            Action::QuickMenu => {
                open.step = Step::Choosing;
                open.behind = true;
                return self.open_all_settings();
            }
            Action::GbaDown(Btn::B) | Action::ShelfPicker => {
                let home = open.home;
                open.at = open.cell_of(home);
                return self.leave_cabinet(home);
            }
            _ => {}
        }
    }

    /// Pick an item up and go to its shelf, which is there from now on, under it.
    fn leave_cabinet(&mut self, item: usize) {
        let now = self.now();
        let Some(open) = &mut self.cabinet else {
            return;
        };
        open.step = Step::Leaving(item, now);
        let (to, home) = (open.shelves[item], item == open.home);
        if !home {
            self.land_on(to);
            self.note_shelf();
        }
    }

    /// A press while a system is on its way to its shelf: it's there, and the press is the
    /// shelf's.
    pub(super) fn hurry_cabinet(&mut self, action: Action) {
        let leaving = |c: &Cabinet| matches!(c.step, Step::Leaving(..));
        if matches!(action, Action::GbaDown(_) | Action::QuickMenu)
            && self.cabinet.as_ref().is_some_and(leaving)
        {
            self.cabinet = None;
        }
    }

    pub(super) fn cabinet_tick(&mut self) {
        let now = self.now();
        let ready = self.cabinet_ready();
        let Some(open) = &self.cabinet else {
            return;
        };
        let camera = self.cabinet_camera(open);
        let shelf = matches!(self.phase, Phase::Shelf);
        let settings = matches!(
            self.phase,
            Phase::QuickMenu { .. }
                | Phase::About
                | Phase::SetClock { .. }
                | Phase::Networks { .. }
                | Phase::NetworkScan { .. }
                | Phase::NetworkPage { .. }
                | Phase::RommPair
        );
        let Some(open) = &mut self.cabinet else {
            return;
        };
        let dt = now.saturating_sub(open.ticked) as f32;
        open.ticked = now;
        let chosen = open.chosen();
        for (i, glow) in open.glow.iter_mut().enumerate() {
            let by = dt / GLOW_MS;
            *glow = match i == chosen {
                true => (*glow + by).min(1.0),
                false => (*glow - by).max(0.0),
            };
        }
        let left = camera - open.camera;
        open.camera = match left.abs() < 0.002 {
            true => camera,
            false => open.camera + left * (1.0 - (-dt / 1000.0 * SLIDE).exp()),
        };
        let behind = open.behind;
        match open.step {
            Step::Opening(None) if ready => open.step = Step::Opening(Some(now)),
            Step::Opening(Some(since)) if now.saturating_sub(since) >= CARRY_MS => {
                open.step = Step::Choosing
            }
            Step::Leaving(_, since) if now.saturating_sub(since) >= CARRY_MS => self.cabinet = None,
            _ => {}
        }
        match (shelf, behind) {
            // However the menu was left.
            (true, true) => self.back_to_cabinet(),
            (false, true) if settings => {}
            (false, _) => self.cabinet = None,
            (true, false) => {}
        }
    }

    /// Whether the cabinet hides the shelf entirely, so it needn't be drawn.
    pub(super) fn cabinet_covers(&self) -> bool {
        self.cabinet_ready()
            && self
                .cabinet
                .as_ref()
                .is_some_and(|c| c.step == Step::Choosing)
    }

    fn cabinet_ready(&self) -> bool {
        let Some(open) = &self.cabinet else {
            return false;
        };
        self.cabinet_art.room.is_some() && self.cabinet_art.items.len() == open.exhibits.len()
    }

    /// How far down the shelf still is while its system is carried to it.
    pub(super) fn cabinet_rise(&self) -> f32 {
        let held = self.cabinet.as_ref().and_then(|c| c.held(self.now()));
        match held.filter(|_| self.cabinet_ready()) {
            Some((_, p)) => cabinet::shelf_rise(p),
            None => 0.0,
        }
    }

    pub fn set_cabinet_room(&mut self, room: Option<CabinetFaces>) {
        self.cabinet_art.room = room;
    }

    pub fn set_cabinet_items(&mut self, items: Vec<Item>) {
        self.cabinet_art.items = items;
    }

    pub fn set_cabinet_full(&mut self, piece: usize, off: Tex, lit: Option<Tex>) {
        self.cabinet_art.full = Some((piece, off, lit));
    }

    pub fn set_cabinet_screen(&mut self, item: usize, screens: [Shown; 2]) {
        self.cabinet_art.screen = Some((item, screens));
    }

    /// The piece whose whole picture is wanted, to be held up.
    pub fn cabinet_full_wanted(&self) -> Option<usize> {
        let open = self.cabinet.as_ref()?;
        let item = open.held(self.now()).map_or(open.chosen(), |(i, _)| i);
        Some(open.exhibits[item].piece)
    }

    /// Whose screen wants a picture, once the choice has settled on it, and since when it's
    /// been chosen: asked for once each time.
    pub fn cabinet_screen_turn(&self) -> Option<(usize, Millis)> {
        let open = self.cabinet.as_ref().filter(|c| !c.behind)?;
        let settled = match open.step {
            Step::Opening(_) => true,
            Step::Choosing => self.now().saturating_sub(open.since) >= SETTLE_MS,
            Step::Leaving(..) => false,
        };
        let item = open.chosen();
        let screens = &cabinet::pieces()[open.exhibits[item].piece].screens;
        (settled && !screens.is_empty()).then_some((item, open.since))
    }

    /// What that screen would show. Looks on the card.
    pub fn cabinet_screen_wanted(&self) -> Option<ScreenWant> {
        let open = self.cabinet.as_ref()?;
        let item = open.chosen();
        let shelf = &self.shelves[open.shelves[item]].1;
        // The game last played on it, else the one its shelf is on.
        let cart = shelf
            .carts
            .iter()
            .filter(|c| !slot_store::music::is_music(c))
            .filter_map(|c| {
                let last = self.play_log.record(c.platform, &c.stem).last?;
                Some((last, c))
            })
            .max_by_key(|(last, _)| *last)
            .map(|(_, c)| c)
            .or_else(|| shelf.carts.get(shelf.index))?;
        let game = self.root.as_deref().and_then(|root| {
            let core =
                slot_store::core_for_platform(root, &cart.stem, cart.platform, self.gb_core());
            crate::persist::current_resume_thumb(root, cart.platform, core, &cart.stem).or_else(
                || {
                    slot_store::StateRing::new(root, cart.platform, core, &cart.stem)
                        .list()
                        .ok()?
                        .into_iter()
                        .next()
                        .map(|s| s.thumb)
                },
            )
        });
        Some(ScreenWant {
            item,
            platform: cart.platform,
            game,
            label: cart.label.clone(),
        })
    }

    pub(super) fn draw_cabinet(&self, out: &mut Vec<Draw>) {
        if !self.cabinet_ready() {
            return;
        }
        self.draw_furniture(true, out);
        slot_ui::draw_empty_slot(self.canvas(), self.slot_now(), out);
        self.draw_shelf_foot(out);
    }

    fn draw_furniture(&self, captions: bool, out: &mut Vec<Draw>) {
        let (Some(open), Some(faces)) = (&self.cabinet, &self.cabinet_art.room) else {
            return;
        };
        let held = open.held(self.now());
        let in_hand = held.map_or(open.chosen(), |(i, _)| i);
        let piece = open.exhibits[in_hand].piece;
        let (on, screens) = match self.cabinet_art.screen {
            Some((item, screens)) => (Some(item), screens),
            None => (None, [None; 2]),
        };
        CabinetView {
            canvas: self.canvas(),
            faces,
            items: &self.cabinet_art.items,
            columns: &open.columns,
            camera: open.camera,
            glow: &open.glow,
            on,
            screens,
            held,
            full: self
                .cabinet_art
                .full
                .filter(|(p, ..)| *p == piece)
                .map(|(_, off, lit)| (off, lit)),
            captions,
        }
        .draw(out);
    }
}
