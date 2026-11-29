//! slotPlus: the monthly summary, printed on the Game Boy Printer.
//!
//! At the start of a month the shelf prints the month before: how long was played, the
//! games played most, and the achievements earned. It prints once, and Settings → Look →
//! Shelf Life → Print Last Month prints it again. Each print is kept as a picture under
//! `Screenshots/Monthly/`.
//!
//! Play is counted by month in the play log from slotPlus 3.2 on, so the first summary
//! covers the first month played after updating.

use std::path::{Path, PathBuf};

use slot_store::{Cart, PlayLog, Zone};
use slot_ui::printout::{MonthGame, PrintBadge, PrintMonth, Printout};

/// How many games the summary lists.
pub const MOST_PLAYED: usize = 5;

const MONTH_NAMES: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];

/// "NOVEMBER 2026" for "2026-11".
pub fn month_title(month: &str) -> String {
    let (y, m) = month.split_once('-').unwrap_or((month, "1"));
    let m = m.parse::<usize>().unwrap_or(1).clamp(1, 12);
    format!("{} {y}", MONTH_NAMES[m - 1])
}

/// Where a month's print is kept.
pub fn keep_path(root: &Path, month: &str) -> PathBuf {
    root.join(slot_store::SCREENSHOTS_DIR)
        .join("Monthly")
        .join(format!("{month}.png"))
}

/// Lay out `month` ("2026-11") from the play log, the carts on the card and the
/// achievements earned; `None` when nothing was played that month.
pub fn build(
    root: &Path,
    log: &PlayLog,
    carts: &[Cart],
    month: &str,
    zone: Zone,
    now: u64,
) -> Option<Printout> {
    let plays = log.month(month);
    if plays.is_empty() {
        return None;
    }
    let cart_of = |system: &str, stem: &str| {
        carts
            .iter()
            .find(|c| c.stem == stem && c.platform.hardware().dir_name() == system)
    };
    let games = plays
        .iter()
        .take(MOST_PLAYED)
        .map(|p| {
            let cart = cart_of(&p.system, &p.stem);
            MonthGame {
                title: cart.map_or_else(|| p.stem.clone(), |c| c.title.clone()),
                seconds: p.seconds,
                label: cart
                    .and_then(|c| c.label.as_deref())
                    .and_then(slot_ui::decode_png)
                    .map(|(rgba, w, h)| PrintBadge { w, h, rgba }),
                first: p.first,
            }
        })
        .collect();
    let earned = match slot_store::month_span(month) {
        Some((from, to)) => slot_achievements::earned_between(
            root,
            zone.utc(from).max(0) as u64,
            zone.utc(to).max(0) as u64,
        ),
        None => Vec::new(),
    };
    let mut by_game: Vec<(String, usize)> = Vec::new();
    for e in &earned {
        match by_game.iter_mut().find(|(g, _)| *g == e.game) {
            Some((_, n)) => *n += 1,
            None => by_game.push((e.game.clone(), 1)),
        }
    }
    by_game.sort_by(|a, b| b.1.cmp(&a.1));
    Some(Printout::month(&PrintMonth {
        month: month_title(month),
        games,
        played: plays.len(),
        new: plays.iter().filter(|p| p.first).count(),
        seconds: plays.iter().map(|p| p.seconds).sum(),
        achievements: earned.len(),
        points: earned.iter().map(|e| e.points).sum(),
        achievement_games: by_game,
        printed: crate::set_print::day_text(now, zone),
    }))
}
