//! slotPlus 3.3.3: PICO-8 games kept in a folder of their own in `Games/PICO8`, as games made
//! of many carts are. The game is the cart named after the folder.

use std::fs;
use std::path::Path;

use slot_store::{scan_shelf, Platform};

fn cart(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"__lua__\n").unwrap();
}

fn stems(root: &Path) -> Vec<String> {
    let mut stems: Vec<String> = scan_shelf(root, Platform::Pico8)
        .unwrap()
        .into_iter()
        .filter(|c| !slot_store::pico8::is_splore(c))
        .map(|c| c.stem)
        .collect();
    stems.sort();
    stems
}

#[test]
fn a_game_in_its_own_folder_is_one_cart_on_the_shelf() {
    let d = tempfile::tempdir().unwrap();
    let shelf = d.path().join("Games/PICO8");
    cart(&shelf.join("Celeste.p8"));
    cart(&shelf.join("aw/aw.p8"));
    for n in 0..3 {
        cart(&shelf.join(format!("aw/bank_{n:02}.p8")));
    }
    assert_eq!(stems(d.path()), ["Celeste", "aw"]);
    let carts = scan_shelf(d.path(), Platform::Pico8).unwrap();
    let aw = carts.iter().find(|c| c.stem == "aw").unwrap();
    assert_eq!(aw.rom, shelf.join("aw/aw.p8"));
    assert!(slot_store::in_own_folder(aw));
    let celeste = carts.iter().find(|c| c.stem == "Celeste").unwrap();
    assert!(!slot_store::in_own_folder(celeste));
}

#[test]
fn the_main_cart_may_be_a_picture_cart_and_any_case() {
    let d = tempfile::tempdir().unwrap();
    let shelf = d.path().join("Games/PICO8");
    cart(&shelf.join("Another World/another world.P8.PNG"));
    cart(&shelf.join("Another World/bank_01.p8"));
    let carts = scan_shelf(d.path(), Platform::Pico8).unwrap();
    let game: Vec<_> = carts
        .iter()
        .filter(|c| !slot_store::pico8::is_splore(c))
        .collect();
    assert_eq!(game.len(), 1);
    assert_eq!(
        game[0].rom,
        shelf.join("Another World/another world.P8.PNG")
    );
}

#[test]
fn a_folder_with_no_cart_named_after_it_stays_off_the_shelf() {
    let d = tempfile::tempdir().unwrap();
    let shelf = d.path().join("Games/PICO8");
    cart(&shelf.join("Platformers/celeste.p8"));
    cart(&shelf.join(".hidden/.hidden.p8"));
    fs::create_dir_all(shelf.join("empty")).unwrap();
    assert!(stems(d.path()).is_empty());
}

#[test]
fn a_cart_loose_on_the_shelf_wins_over_a_folder_by_its_name() {
    let d = tempfile::tempdir().unwrap();
    let shelf = d.path().join("Games/PICO8");
    cart(&shelf.join("aw.p8"));
    cart(&shelf.join("aw/aw.p8"));
    let carts = scan_shelf(d.path(), Platform::Pico8).unwrap();
    let aw: Vec<_> = carts.iter().filter(|c| c.stem == "aw").collect();
    assert_eq!(aw.len(), 1);
    assert_eq!(aw[0].rom, shelf.join("aw.p8"));
}

#[test]
fn other_shelves_still_skip_folders() {
    let d = tempfile::tempdir().unwrap();
    cart(&d.path().join("Games/GBA/Zelda/Zelda.gba"));
    assert!(scan_shelf(d.path(), Platform::Gba).unwrap().is_empty());
}

#[test]
fn deleting_a_game_in_its_own_folder_takes_the_folder() {
    let d = tempfile::tempdir().unwrap();
    let shelf = d.path().join("Games/PICO8");
    cart(&shelf.join("aw/aw.p8"));
    cart(&shelf.join("aw/bank_01.p8"));
    cart(&shelf.join("Celeste.p8"));
    let carts = scan_shelf(d.path(), Platform::Pico8).unwrap();
    let aw = carts.iter().find(|c| c.stem == "aw").unwrap();
    slot::server::delete_from_shelf(d.path(), aw).unwrap();
    assert!(!shelf.join("aw").exists());
    assert!(shelf.join("Celeste.p8").exists());
    assert_eq!(stems(d.path()), ["Celeste"]);
}
