//! slotPlus 4.0: the words of a system's own menu pages: their titles, its buttons' names, and
//! the help for both. They depend on which system, so their pictures are made as they're needed
//! rather than with every other row's.

use crate::lang::{t, tf, to_translate};
use crate::QuickRow;
use slot_store::{GameButton, Platform};

/// Every name a system's button has (`GameButton::name`).
pub const BUTTON_NAMES: [&str; 51] = [
    to_translate("Up"),
    to_translate("Down"),
    to_translate("Left"),
    to_translate("Right"),
    to_translate("Select"),
    to_translate("Start"),
    to_translate("A Button"),
    to_translate("B Button"),
    to_translate("C Button"),
    to_translate("L Button"),
    to_translate("R Button"),
    to_translate("O Button"),
    to_translate("X Button"),
    to_translate("Y Button"),
    to_translate("Z Button"),
    to_translate("Z Trigger"),
    to_translate("C Up"),
    to_translate("C Down"),
    to_translate("C Left"),
    to_translate("C Right"),
    to_translate("Y Up"),
    to_translate("Y Down"),
    to_translate("Y Left"),
    to_translate("Y Right"),
    to_translate("Y Pad (D-Pad)"),
    to_translate("Y Pad (Buttons)"),
    to_translate("Mode"),
    to_translate("Option"),
    to_translate("Option 1"),
    to_translate("Option 2"),
    to_translate("Button 1"),
    to_translate("Button 2"),
    to_translate("Button I"),
    to_translate("Button II"),
    to_translate("Pause"),
    to_translate("Run"),
    to_translate("Power"),
    to_translate("Shake"),
    to_translate("Turn Picture"),
    to_translate("Flip Disk"),
    to_translate("Eject Disk"),
    to_translate("Companion"),
    to_translate("Quick Menu"),
    to_translate("Turbo A"),
    to_translate("Turbo B"),
    to_translate("Turbo X"),
    to_translate("Turbo O"),
    to_translate("Turbo 1"),
    to_translate("Turbo 2"),
    to_translate("Turbo I"),
    to_translate("Turbo II"),
];

/// What's written over the rows of `row`'s page (`QuickRow::titled`).
pub fn title(row: QuickRow, system: Platform) -> String {
    let name = [("system", system.name())];
    match row.page() {
        page if page == QuickRow::MAIN => t(QuickRow::AllSettings.english()).to_string(),
        page if page == QuickRow::GAME => tf("{system} Play", &name),
        page if page == QuickRow::CONTROLS => tf("{system} Controls", &name),
        _ if row.on_system_screen() => tf("{system} Screen", &name),
        _ => system.name().to_string(),
    }
}

/// A Controls row's name: `system`'s own for the button.
pub fn button_label(row: QuickRow, system: Platform) -> Option<String> {
    row.button(system).map(|g| t(g.name(system)).to_string())
}

/// A button's name inside a sentence: "presses A", not "presses A Button".
fn said(name: &'static str) -> &'static str {
    name.strip_suffix(" Button").unwrap_or(t(name))
}

/// The help of a row that's one system's. `core`: slotPlus Core, whose Play has less in it.
pub fn help(row: QuickRow, system: Platform, core: bool) -> Option<String> {
    let name = ("system", system.name());
    match row {
        QuickRow::ShelfScreen => return Some(tf("How {system} games look.", &[name])),
        QuickRow::ShelfPlay => {
            let words = match core {
                true => to_translate("Fast forward and rewind."),
                false => to_translate("Fast forward, rewind, rumble and resuming games."),
            };
            return Some(t(words).to_string());
        }
        QuickRow::ShelfControls => {
            return Some(tf("Which button presses what in {system}.", &[name]))
        }
        _ => {}
    }
    let button = row.button(system)?;
    Some(match (system, button) {
        (Platform::Ws, GameButton::L) => t("Hold it to use the D-pad as the Y pad.").to_string(),
        (Platform::Ws, GameButton::R) => {
            t("Hold it to use A, B, X and Y as the Y pad.").to_string()
        }
        (Platform::Ws | Platform::Lynx, GameButton::Select) => {
            t("Turns the picture, for games held upright.").to_string()
        }
        (Platform::PdGba | Platform::PdGb | Platform::PdGbc, GameButton::TurboA) => {
            t("Opens PokeDaisy's companion.").to_string()
        }
        (Platform::PdGba | Platform::PdGb | Platform::PdGbc, GameButton::TurboB) => {
            t("Opens PokeDaisy's quick menu.").to_string()
        }
        (Platform::Nes, GameButton::L) => t("Turns a Disk System disk over.").to_string(),
        (Platform::Nes, GameButton::R) => t("Takes a Disk System disk out or in.").to_string(),
        (_, g) if g.is_turbo(system) => {
            let pressed = match g {
                GameButton::TurboA => GameButton::A,
                _ => GameButton::B,
            };
            tf(
                "Presses {button} over and over while you hold it.",
                &[("button", said(pressed.name(system)))],
            )
        }
        (_, g) => tf(
            "The handheld button that presses {button}.",
            &[("button", said(g.name(system)))],
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_systems_buttons_have_a_row_and_a_name_for_the_languages() {
        for system in Platform::ALL {
            let buttons = GameButton::of(system);
            assert!(buttons.len() <= QuickRow::CONTROLS.len(), "{system:?}");
            for &g in buttons {
                assert!(BUTTON_NAMES.contains(&g.name(system)), "{system:?} {g:?}");
                let row = QuickRow::of_button(system, g).unwrap();
                assert_eq!(row.button(system), Some(g));
                assert!(button_label(row, system).is_some());
            }
        }
    }

    #[test]
    fn every_help_line_fits_on_one_line() {
        let mut long = Vec::new();
        for system in Platform::ALL {
            for row in QuickRow::SHELF_MENU.into_iter().chain(QuickRow::CONTROLS) {
                let Some(help) = help(row, system, false) else {
                    continue;
                };
                assert!(help.ends_with('.') && !help.contains('{'), "{help}");
                let face = crate::quick_description_face(&[&help]);
                if face.w > 640 || face.h > 23 {
                    long.push(format!("{}px: {help}", face.w));
                }
            }
        }
        assert!(long.is_empty(), "{}", long.join("\n"));
    }

    #[test]
    fn no_system_names_two_buttons_alike() {
        for system in Platform::ALL {
            let mut names: Vec<_> = GameButton::of(system)
                .iter()
                .map(|g| g.name(system))
                .collect();
            let n = names.len();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), n, "{system:?}");
        }
    }
}
