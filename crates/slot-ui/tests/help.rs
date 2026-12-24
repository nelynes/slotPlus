use slot_ui::{quick_description_face, QuickRow};

#[test]
fn every_row_has_a_sentence_of_help_that_fits_on_one_line() {
    let mut long = Vec::new();
    for (row, core) in QuickRow::ALL
        .into_iter()
        .flat_map(|r| [(r, false), (r, true)])
    {
        let help = row.help_for(core);
        if help.is_empty() {
            // One of a system's own rows, whose help names it (see `system_menu`).
            let system = slot_store::Platform::Ws;
            assert!(
                slot_ui::system_menu::help(row, system, core).is_some(),
                "{row:?} has no help"
            );
            continue;
        }
        assert!(help.ends_with('.'), "{row:?}: {help}");
        assert!(
            help.chars().next().is_some_and(char::is_uppercase),
            "{row:?}: {help}"
        );
        let face = quick_description_face(&[help]);
        // One line, with room either side on the 720px screen.
        if face.w > 640 || face.h > 23 {
            long.push(format!("{row:?} is {}px: {help}", face.w));
        }
    }
    assert!(long.is_empty(), "{}", long.join("\n"));
}

#[test]
fn shelf_life_help_names_only_its_three_steps() {
    // Shelf Life's hidden step stays out of everything a player reads.
    for row in [
        QuickRow::ShelfLife,
        QuickRow::Wear,
        QuickRow::Dust,
        QuickRow::ShrinkWrap,
    ] {
        let help = row.help().to_lowercase();
        for word in ["100", "stain", "level 4", "secret"] {
            assert!(!help.contains(word), "{row:?}: {help}");
        }
    }
}

/// Every row's help is made as a picture at boot, the ones with nothing to say included.
#[test]
fn a_row_with_no_help_of_its_own_still_makes_a_picture() {
    let f = slot_ui::quick_description_face(&[""]);
    assert!(f.w > 0 && f.h > 0);
    assert_eq!(f.rgba.len(), (f.w * f.h * 4) as usize);
}
