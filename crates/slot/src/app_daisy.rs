//! slotPlus 3.4: Add Game to PokeDaisy. While the card has games PokeDaisy supports on other
//! shelves, the PokeDaisy shelf ends with the outline of a cart, "Add Game to PokeDaisy". A on
//! it fades in a reel of those games (`Rack::Adding`), each with its size under it; A on one
//! asks Move or Copy, and the game goes onto the PokeDaisy shelf. Once no game is left to
//! add, the outline is gone.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

use slot_input::{Action, Btn};
use slot_store::pokedaisy_add::{self, Candidate, List, Transfer};
use slot_store::{Cart, Platform};
use slot_ui::Draw;

use super::{App, Millis, Phase, Rack};

/// How long the reel of games to add takes to fade in.
pub const FADE_MS: Millis = 300;

#[derive(Default)]
pub(super) struct DaisyAdd {
    list: Option<Arc<List>>,
    /// The games that can be added, once looked for.
    candidates: Vec<Candidate>,
    finding: Option<Receiver<Vec<Candidate>>>,
    /// The reel is up: since when.
    picking: Option<Millis>,
    /// Move or Copy is asked about the chosen game.
    asking: bool,
    busy: Option<Busy>,
    /// The first look has been started.
    looked: bool,
}

struct Busy {
    how: Transfer,
    /// The game's own system, before it moved.
    from: Platform,
    name: String,
    done: Arc<AtomicU64>,
    total: u64,
    result: Receiver<Result<PathBuf, String>>,
}

impl App {
    fn daisy_list(&mut self) -> Arc<List> {
        self.daisy
            .list
            .get_or_insert_with(|| Arc::new(List::shipped()))
            .clone()
    }

    /// The list of what PokeDaisy supports, in place of the one slotPlus ships (tests).
    pub fn set_daisy_list(&mut self, list: List) {
        self.daisy.list = Some(Arc::new(list));
        self.daisy.looked = false;
    }

    /// The carts on the shelf in front.
    pub fn shelf_carts(&self) -> &[Cart] {
        &self.shelf().carts
    }

    /// The games that can be added, as last found.
    pub fn daisy_candidates(&self) -> usize {
        self.daisy.candidates.len()
    }

    /// Whether the games that can be added are still being looked for.
    pub fn daisy_finding(&self) -> bool {
        self.daisy.finding.is_some() || !self.daisy.looked
    }

    /// Look again for the games that can be added, off the main thread (a hack is told by
    /// its hash, taken once per file).
    pub(super) fn find_daisy_games(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let list = self.daisy_list();
        if list.is_empty() || crate::edition::is_core() {
            return;
        }
        let carts: Vec<Cart> = self.carts().cloned().collect();
        let (tx, rx) = channel();
        self.daisy.finding = Some(rx);
        std::thread::Builder::new()
            .name("slot-daisy-find".into())
            .spawn(move || {
                let _ = tx.send(pokedaisy_add::candidates(&root, &list, &carts));
            })
            .ok();
    }

    /// Each frame: the games found, and a move or copy finished.
    pub(super) fn daisy_tick(&mut self) {
        // In and out with a locked Kid Mode, and whenever the shelf changes.
        if self.daisy.picking.is_none() {
            self.place_add_cart();
        }
        if !self.daisy.looked && self.root.is_some() && matches!(self.phase, Phase::Shelf) {
            self.daisy.looked = true;
            self.find_daisy_games();
        }
        if let Some(rx) = &self.daisy.finding {
            match rx.try_recv() {
                Ok(found) => {
                    self.daisy.finding = None;
                    self.daisy.candidates = found;
                    self.place_add_cart();
                }
                Err(TryRecvError::Disconnected) => self.daisy.finding = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let Some(busy) = &self.daisy.busy else {
            return;
        };
        let result = match busy.result.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("stopped".into()),
        };
        let busy = self.daisy.busy.take().expect("busy");
        self.daisy.asking = false;
        match result {
            Ok(rom) => {
                if busy.how == Transfer::Move {
                    self.daisy_follow(&busy.from, &busy.name);
                }
                eprintln!(
                    "slot: pokedaisy: {} {} to {}",
                    match busy.how {
                        Transfer::Move => "moved",
                        Transfer::Copy => "copied",
                    },
                    busy.name,
                    rom.display()
                );
                self.daisy_added(&rom);
            }
            Err(e) => {
                eprintln!("slot: pokedaisy: {} not added: {e}", busy.name);
                self.refuse();
            }
        }
    }

    /// The outline cart at the end of the PokeDaisy shelf while there are games to add.
    fn place_add_cart(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(at) = self.rack_at(Rack::Of(Platform::PdGba)) else {
            return;
        };
        let shelf = &self.shelves[at].1;
        let has = shelf.carts.last().is_some_and(pokedaisy_add::is_add_cart);
        // Only on a PokeDaisy shelf the player has started: it doesn't appear for the outline.
        let games = shelf.carts.iter().any(|c| !pokedaisy_add::is_add_cart(c));
        let wants = games && !self.daisy.candidates.is_empty() && !self.kid_locked();
        if has == wants {
            return;
        }
        let index = shelf.index;
        let mut carts: Vec<Cart> = shelf
            .carts
            .iter()
            .filter(|c| !pokedaisy_add::is_add_cart(c))
            .cloned()
            .collect();
        if wants {
            carts.push(pokedaisy_add::add_cart(&root));
        }
        self.restock(at, carts);
        let shelf = &mut self.shelves[at].1;
        if !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
    }

    /// The cart in front on the shelf is "Add Game to PokeDaisy".
    pub fn on_add_cart(&self) -> bool {
        self.shelf()
            .carts
            .get(self.shelf().index)
            .is_some_and(pokedaisy_add::is_add_cart)
    }

    pub fn daisy_picking(&self) -> bool {
        self.daisy.picking.is_some()
    }

    fn open_daisy_reel(&mut self) {
        let Some(to) = self.rack_at(Rack::Adding) else {
            return;
        };
        if self.daisy.candidates.is_empty() {
            return self.refuse();
        }
        let carts: Vec<Cart> = self
            .daisy
            .candidates
            .iter()
            .map(|c| c.cart.clone())
            .collect();
        self.restock(to, carts);
        self.shelves[to].1.select(0);
        self.daisy.picking = Some(self.now());
        self.land_on(to);
    }

    fn close_daisy_reel(&mut self) {
        self.daisy.picking = None;
        self.daisy.asking = false;
        if let Some(to) = self.rack_at(Rack::Of(Platform::PdGba)) {
            self.land_on(to);
            let shelf = &mut self.shelves[to].1;
            if let Some(i) = shelf.carts.iter().position(pokedaisy_add::is_add_cart) {
                shelf.select(i);
            }
        }
        if let Some(at) = self.rack_at(Rack::Adding) {
            self.restock(at, Vec::new());
        }
    }

    fn chosen_candidate(&self) -> Option<&Candidate> {
        if self.shelves[self.shelf_at].0 != Rack::Adding {
            return None;
        }
        let cart = self.shelf().carts.get(self.shelf().index)?;
        self.daisy
            .candidates
            .iter()
            .find(|c| c.cart.rom == cart.rom)
    }

    /// The chosen game's size and shelf, printed under it on the reel.
    pub(super) fn daisy_title(&self) -> Option<String> {
        if self.daisy.asking || self.daisy.busy.is_some() {
            return None;
        }
        let c = self.chosen_candidate()?;
        let name = slot_ui::label_text(&c.cart);
        // A long name is cut short, not the size and shelf after it (the user, 2026-12-20),
        // where the language puts the name first.
        let line = slot_ui::lang::tf(
            "{name} · {size} · {shelf}",
            &[
                ("name", "\u{0}"),
                ("size", &pokedaisy_add::size_text(c.bytes)),
                ("shelf", slot_ui::lang::t(c.cart.platform.name())),
            ],
        );
        Some(match line.split_once('\u{0}') {
            Some(("", rest)) => slot_ui::title_line_keeping_end(&name, rest),
            Some((before, after)) => format!("{before}{name}{after}"),
            None => line,
        })
    }

    /// The question about the chosen game, or how its move or copy is going.
    pub(super) fn daisy_ask_text(&self) -> Option<String> {
        if let Some(busy) = &self.daisy.busy {
            return Some(match busy.how {
                Transfer::Move => slot_ui::lang::t("Moving...").to_string(),
                Transfer::Copy => {
                    let pct = busy.done.load(Ordering::Relaxed) * 100 / busy.total.max(1);
                    slot_ui::lang::tf("Copying... {pct}%", &[("pct", &pct.to_string())])
                }
            });
        }
        if !self.daisy.asking {
            return None;
        }
        let c = self.chosen_candidate()?;
        Some(slot_ui::lang::tf(
            "Move or copy {name}? {size}",
            &[
                ("name", &slot_ui::label_text(&c.cart)),
                ("size", &pokedaisy_add::size_text(c.bytes)),
            ],
        ))
    }

    pub fn daisy_asking(&self) -> bool {
        self.daisy.asking || self.daisy.busy.is_some()
    }

    fn start_daisy_transfer(&mut self, how: Transfer) {
        let (Some(root), Some(c)) = (self.root.clone(), self.chosen_candidate().cloned()) else {
            return;
        };
        let done = Arc::new(AtomicU64::new(0));
        let (tx, rx) = channel();
        let progress = done.clone();
        let rom = c.cart.rom.clone();
        std::thread::Builder::new()
            .name("slot-daisy-add".into())
            .spawn(move || {
                let result = pokedaisy_add::transfer(&root, &rom, how, |d, _| {
                    progress.store(d, Ordering::Relaxed)
                })
                .map_err(|e| e.to_string());
                let _ = tx.send(result);
            })
            .ok();
        self.daisy.busy = Some(Busy {
            how,
            from: c.cart.platform,
            name: c.cart.stem.clone(),
            done,
            total: c.bytes,
            result: rx,
        });
    }

    /// A game moved onto the PokeDaisy shelf stays in Recents, Favorites and its
    /// collections, now as the PokeDaisy shelf's.
    fn daisy_follow(&mut self, from: &Platform, stem: &str) {
        let to = pokedaisy_add::daisy_platform(*from);
        let moved = |r: &slot_store::Recent| r.platform == *from && r.stem == stem;
        for list in [&mut self.state.recents, &mut self.state.favorites] {
            for r in list.iter_mut().filter(|r| moved(r)) {
                r.platform = to;
            }
        }
        if let Some(root) = self.root.clone() {
            let mut collections = slot_store::read_collections(&root);
            for c in collections.iter_mut() {
                if c.games.iter().any(moved) {
                    for g in c.games.iter_mut().filter(|g| moved(g)) {
                        g.platform = to;
                    }
                    let _ = slot_store::write_collection(&root, c);
                }
            }
            self.install_collections(collections);
        }
        self.persist();
    }

    /// The game is on the PokeDaisy shelf: the library is read again, the reel closes and
    /// the shelf shows the game.
    fn daisy_added(&mut self, rom: &std::path::Path) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let carts = slot_store::scan(&root).unwrap_or_default();
        self.adopt_rescan(carts);
        self.daisy.picking = None;
        if let Some(at) = self.rack_at(Rack::Adding) {
            self.restock(at, Vec::new());
        }
        if let Some(to) = self.rack_at(Rack::Of(Platform::PdGba)) {
            self.land_on(to);
            let shelf = &mut self.shelves[to].1;
            if let Some(i) = shelf.carts.iter().position(|c| c.rom == rom) {
                shelf.select(i);
            }
            self.note_shelf();
        }
    }

    /// The reel and the outline cart take their presses here first; true when taken.
    pub(super) fn daisy_input(&mut self, action: Action) -> bool {
        if !matches!(self.phase, Phase::Shelf) {
            return false;
        }
        if self.daisy.busy.is_some() {
            return true;
        }
        if self.daisy.asking {
            match action {
                Action::GbaDown(Btn::A) => self.start_daisy_transfer(Transfer::Move),
                Action::GbaDown(Btn::X) => self.start_daisy_transfer(Transfer::Copy),
                Action::GbaDown(Btn::B) => self.daisy.asking = false,
                _ => {}
            }
            return true;
        }
        if self.daisy.picking.is_some() {
            return match action {
                Action::GbaDown(Btn::A) | Action::Insert => {
                    if self.chosen_candidate().is_some() {
                        self.daisy.asking = true;
                    }
                    true
                }
                Action::GbaDown(Btn::B) | Action::QuickMenu => {
                    self.close_daisy_reel();
                    true
                }
                // Moving along the reel, as on any shelf.
                Action::ShelfLeft
                | Action::ShelfRight
                | Action::GbaDown(Btn::Left | Btn::Right | Btn::Up | Btn::Down)
                | Action::GbaUp(_) => false,
                _ => true,
            };
        }
        if self.on_add_cart() {
            return match action {
                Action::GbaDown(Btn::A) | Action::Insert => {
                    self.open_daisy_reel();
                    true
                }
                // Not a game: nothing to favourite, rename, delete, clean, open or edit.
                Action::Favorite
                | Action::FavoriteHold
                | Action::SelectTap
                | Action::SelectHold
                | Action::GbaDown(Btn::Start | Btn::X | Btn::Y | Btn::B)
                | Action::GbaUp(Btn::A) => true,
                _ => false,
            };
        }
        false
    }

    pub fn set_daisy_legend_faces(&mut self, faces: [[(slot_ui::TexId, u32); 5]; 2]) {
        self.daisy_legends = Some(faces);
    }

    /// The reel fading in, and B Back / A Add at its foot.
    pub(super) fn draw_daisy(&self, out: &mut Vec<Draw>) {
        let Some(since) = self.daisy.picking else {
            return;
        };
        if self.daisy_asking() {
            return;
        }
        let t = self.now().saturating_sub(since) as f32 / FADE_MS as f32;
        if t < 1.0 {
            self.draw_dim_at(1.0 - t, out);
        }
        if let Some(faces) = self.daisy_legends {
            let ink = usize::from(self.band_light());
            let [back, add, ..] = faces[ink];
            self.draw_spread_legends(&[back, add], self.legend_y(), t.min(1.0), out);
        }
    }

    /// The question: the chosen game in the light, the rest dimmed, "Move or copy <name>?
    /// <size>" and B Cancel / X Copy / A Move; while it goes, "Moving..." or "Copying... 40%".
    pub(super) fn draw_daisy_ask(&self, out: &mut Vec<Draw>) -> bool {
        if !self.daisy_asking() || self.shelves[self.shelf_at].0 != Rack::Adding {
            return false;
        }
        let shelf = self.shelf();
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return false;
        };
        let canvas = self.canvas();
        shelf.draw_row(canvas, Some(&cart.stem), 0.0, 0.0, 1.0, out);
        let (x, scale) = shelf.selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let rect = [x, slot_ui::foot_y(canvas, ch as f32) - h, w, h];
        self.draw_dim_at(1.0, out);
        shelf.draw_cart_at(shelf.index, rect, out);
        super::draw_empty_slot(canvas, self.slot_now(), out);
        if let Some((tex, w, _)) = self.delete_ask {
            slot_ui::draw_slot_title(canvas, slot_ui::Printed::new(tex, w), 1.0, out);
        }
        if let (Some(faces), None) = (self.daisy_legends, &self.daisy.busy) {
            let ink = usize::from(self.band_light());
            let [_, _, cancel, copy, mv] = faces[ink];
            // B Cancel at the left; X Copy beside A Move at the right, clear of the slot.
            let y = self.legend_y();
            self.draw_side_legend(cancel, false, y, out);
            self.draw_side_legend(mv, true, y, out);
            let seen = |w: u32| w.saturating_sub(slot_ui::HINT_EDGE) as f32;
            let x = self.canvas().w - super::LINK_LEGEND_EDGE - seen(mv.1) - 20.0 - seen(copy.1);
            out.push(Draw::Tex {
                x: x.round(),
                y,
                w: copy.1 as f32,
                h: slot_ui::MOUTH_H,
                tex: copy.0,
                alpha: 1.0,
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_size_on_the_reel_reads_plainly() {
        use slot_store::pokedaisy_add::size_text;
        assert_eq!(size_text(512 * 1024), "512 KB");
        assert_eq!(size_text(16 * 1024 * 1024), "16 MB");
        assert_eq!(size_text(128 * 1024 * 1024), "128 MB");
    }
}
