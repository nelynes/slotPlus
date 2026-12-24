use slot_input::{anywhere, Action, Contexts, Entry};
use slot_store::{
    Binding, CarouselAction, CarouselKeys, Controls, Device, KidMode, Modifier, Platform,
    ShortcutKeys,
};
use slot_ui::QuickRow;

use super::bind::{chord, shortcut_action};

#[derive(Copy, Clone, Debug)]
struct Row {
    row: QuickRow,
    binding: Binding,
    action: Option<Action>,
    contexts: Contexts,
}

pub struct Table {
    rows: Vec<Row>,
    /// L2 or R2, where the game takes it ahead of the shortcuts (see `claims`).
    claimed: Vec<Device>,
}

/// slotPlus 4.0: whether a system's own controls take `device`, ahead of the shortcut on it. Only
/// L2 and R2, whose shortcuts (rewind, fast forward) are one press: where one of them starts a
/// pair of the game's, and on the N64, which has a Z trigger, where it presses anything.
pub fn claims(system: Platform, controls: &Controls, device: Device) -> bool {
    matches!(device, Device::L2 | Device::R2)
        && (controls.holds(device) || system == Platform::N64 && controls.presses(device))
}

impl Table {
    pub fn new(
        system: Platform,
        controls: &Controls,
        shortcuts: &ShortcutKeys,
        carousel: &CarouselKeys,
    ) -> Table {
        let rows = QuickRow::ALL
            .into_iter()
            .filter_map(|row| {
                if let Some(g) = row.button(system) {
                    return controls.game(g).map(|binding| Row {
                        row,
                        binding,
                        action: None,
                        contexts: Contexts::GAME,
                    });
                }
                if let Some(s) = row.shortcut() {
                    let action = shortcut_action(s);
                    return shortcuts.get(s).map(|binding| Row {
                        row,
                        binding,
                        action: Some(action),
                        contexts: match (anywhere(action), binding.modifier) {
                            (false, _) => Contexts::GAME,
                            (true, None) => Contexts::GAME.with(Contexts::SHELF),
                            (true, Some(_)) => Contexts::ALL,
                        },
                    });
                }
                let a = row.carousel_action()?;
                carousel.get(a).map(|binding| Row {
                    row,
                    binding,
                    action: Some(shelf_action(a)),
                    contexts: Contexts::SHELF,
                })
            })
            .collect();
        let claimed = [Device::L2, Device::R2]
            .into_iter()
            .filter(|d| claims(system, controls, *d))
            .collect();
        Table { rows, claimed }
    }

    pub fn kid(
        system: Platform,
        controls: &Controls,
        shortcuts: &ShortcutKeys,
        carousel: &CarouselKeys,
        mode: KidMode,
    ) -> Table {
        let Table { rows, claimed } = Table::new(system, controls, shortcuts, carousel);
        let mut rows: Vec<Row> = rows
            .into_iter()
            .filter(|r| match (r.action, r.contexts == Contexts::SHELF) {
                (None, _) => true,
                (Some(a), true) => {
                    mode == KidMode::Shelves
                        && matches!(
                            a,
                            Action::PreviousShelf
                                | Action::NextShelf
                                | Action::PreviousCollection
                                | Action::NextCollection
                        )
                }
                (Some(_), false) => false,
            })
            .collect();
        for (button, row, action) in [
            (Device::L2, QuickRow::ScBrightDown, Action::BrightnessDown),
            (Device::R2, QuickRow::ScBrightUp, Action::BrightnessUp),
        ] {
            let Some(binding) = Binding::plain(button) else {
                continue;
            };
            let taken = claimed.contains(&button)
                || rows
                    .iter()
                    .any(|r| r.action.is_none() && r.binding == binding);
            if !taken {
                rows.push(Row {
                    row,
                    binding,
                    action: Some(action),
                    contexts: match mode {
                        KidMode::OneShelf => Contexts::GAME.with(Contexts::SHELF),
                        _ => Contexts::GAME,
                    },
                });
            }
        }
        Table { rows, claimed }
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.rows
            .iter()
            .filter_map(|r| {
                r.action.map(|action| Entry {
                    chord: chord(r.binding),
                    action,
                    contexts: r.contexts,
                })
            })
            .collect()
    }

    pub fn clash(&self, row: QuickRow) -> Option<QuickRow> {
        let mine = self.rows.iter().find(|r| r.row == row)?;
        let console = |r: &Row| r.action.is_none();
        self.rows
            .iter()
            .filter(|r| r.row != row && r.contexts.meets(mine.contexts))
            // The game has it, and the shortcut waits for a game that doesn't.
            .filter(|r| {
                console(r) == console(mine)
                    || mine.binding.modifier.is_some()
                    || !self.claimed.contains(&mine.binding.button)
            })
            .find(|r| {
                r.binding == mine.binding
                    || (!console(mine)
                        && !console(r)
                        && (overlaps(mine.binding, r.binding) || overlaps(r.binding, mine.binding)))
            })
            .map(|r| r.row)
    }
}

fn shelf_action(a: CarouselAction) -> Action {
    match a {
        CarouselAction::PreviousShelf => Action::PreviousShelf,
        CarouselAction::NextShelf => Action::NextShelf,
        CarouselAction::Favorite => Action::Favorite,
        CarouselAction::ForgetRecent => Action::ForgetRecent,
        CarouselAction::PreviousCollection => Action::PreviousCollection,
        CarouselAction::NextCollection => Action::NextCollection,
    }
}

fn overlaps(pair: Binding, single: Binding) -> bool {
    let Some(Modifier::Button(first)) = pair.modifier else {
        return false;
    };
    single.modifier.is_none()
        && (single.button == first || (!first.leads() && single.button == pair.button))
}
