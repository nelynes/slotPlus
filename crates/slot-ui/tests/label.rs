#[test]
fn tags_are_the_groups_clean_label_drops() {
    let stem = "Pokemon - LeafGreen Version (USA, Europe) (Rev 1)";
    assert_eq!(
        slot_ui::label_tags(stem),
        vec!["USA, Europe".to_string(), "Rev 1".to_string()],
        "one tag per bracketed group, in filename order"
    );
    assert_eq!(slot_ui::clean_label(stem), "Pokemon LeafGreen Version");
}

#[test]
fn a_cart_with_no_tags_gets_none() {
    assert!(slot_ui::label_tags("Metroid Fusion").is_empty());
}

#[test]
fn a_comma_inside_one_group_does_not_make_two_tags() {
    assert_eq!(slot_ui::label_tags("Game (USA, Europe)").len(), 1);
}

/// slotPlus: the music cart is named under the slot as "Play-On, Music Cart", not by its
/// stem; a game is named by its own.
#[test]
fn the_music_cart_has_its_own_name_under_the_slot() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Music")).unwrap();
    let cart = slot_store::music::music_cart(d.path());
    assert_eq!(slot_ui::label_text(&cart), "Play-On, Music Cart");
    let game = slot_store::Cart {
        stem: "slotPlus Music".into(),
        rom: d.path().join("Games/GBA/slotPlus Music.gba"),
        ..cart
    };
    assert_eq!(slot_ui::label_text(&game), "slotPlus Music");
}
