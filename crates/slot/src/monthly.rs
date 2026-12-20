//! slotPlus: the monthly summary, printed on the Game Boy Printer.
//!
//! At the start of a month the shelf prints the month before: how long was played, the
//! games played most, and the achievements earned. It prints once, and Settings → Look →
//! Shelf Life → Print Last Month prints it again. Each print is kept as a picture under
//! `Screenshots/Monthly/`.
//!
//! Play is counted by month in the play log from slotPlus 3.2 on, so the first summary
//! covers the first month played after updating.

use slot_ui::lang::{t, to_translate};
use std::path::{Path, PathBuf};

use slot_store::{Cart, PlayLog, Zone};
use slot_ui::printout::{MonthGame, PrintBadge, PrintMonth, Printout};

/// How many games the summary lists.
pub const MOST_PLAYED: usize = 5;

const MONTH_NAMES: [&str; 12] = [
    to_translate("JANUARY"),
    to_translate("FEBRUARY"),
    to_translate("MARCH"),
    to_translate("APRIL"),
    to_translate("MAY"),
    to_translate("JUNE"),
    to_translate("JULY"),
    to_translate("AUGUST"),
    to_translate("SEPTEMBER"),
    to_translate("OCTOBER"),
    to_translate("NOVEMBER"),
    to_translate("DECEMBER"),
];

/// "NOVEMBER 2026" for "2026-11".
pub fn month_title(month: &str) -> String {
    let (y, m) = month.split_once('-').unwrap_or((month, "1"));
    let m = m.parse::<usize>().unwrap_or(1).clamp(1, 12);
    format!("{} {y}", t(MONTH_NAMES[m - 1]))
}

/// Where a month's print is kept.
pub fn keep_path(root: &Path, month: &str) -> PathBuf {
    root.join(slot_store::SCREENSHOTS_DIR)
        .join("Monthly")
        .join(format!("{month}.png"))
}

/// Lay out `month` ("2026-11") from the play log, the carts on the card and the
/// achievements earned; `None` when nothing was played that month.
/// slotPlus: a game's name on the receipt. A cart's title is only filled in for some
/// shelves (and then from the ROM header, in capitals cut short), so the file's name is
/// used, without its No-Intro tags: "Pokemon - Sapphire Version (USA, Europe) (Rev 2)"
/// prints as "Pokemon - Sapphire Version". Play-On is the one cart with a name of its own.
fn name_of(cart: &Cart) -> String {
    match slot_store::music::is_music(cart) {
        true => cart.title.clone(),
        false => game_name(&cart.stem),
    }
}

/// A ROM file's name without the bracketed tags after it.
fn game_name(stem: &str) -> String {
    let cut = stem
        .char_indices()
        .find(|&(i, c)| (c == '(' || c == '[') && i > 0)
        .map_or(stem.len(), |(i, _)| i);
    match stem[..cut].trim() {
        "" => stem.to_string(),
        name => name.to_string(),
    }
}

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
                title: cart.map_or_else(|| game_name(&p.stem), name_of),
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

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn a_game_prints_by_its_file_name_without_tags() {
        assert_eq!(
            game_name("Pokemon - Sapphire Version (USA, Europe) (Rev 2)"),
            "Pokemon - Sapphire Version"
        );
        assert_eq!(
            game_name("For the Frog the Bell Tolls (Japan) [T-En by Ryanbgstl v1.0] [n]"),
            "For the Frog the Bell Tolls"
        );
        assert_eq!(game_name("Tetris"), "Tetris");
        assert_eq!(game_name("(Bonus) Disc"), "(Bonus) Disc");
    }
}
