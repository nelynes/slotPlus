//! slotPlus 3.4: Add Game to PokeDaisy: the outline cart at the end of the PokeDaisy shelf,
//! its reel of the card's games PokeDaisy supports, and Move or Copy.

mod common;

use common::{clocked, tmp_root_with_carts};
use slot::app::App;
use slot_input::{Action, Btn};
use slot_store::pokedaisy_add::{is_add_cart, List};
use slot_store::{write_slot_state, Platform};

fn gba(path: &std::path::Path, code: &[u8; 4]) {
    let mut rom = vec![0u8; 0x400];
    rom[0xac..0xb0].copy_from_slice(code);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, rom).unwrap();
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
    a.update(0.02);
}

fn settle(a: &mut App) {
    for _ in 0..200 {
        a.update(0.02);
        if !a.daisy_finding() && !a.daisy_asking() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("still busy");
}

fn on_pokedaisy(gba_games: &[(&str, &[u8; 4])]) -> (tempfile::TempDir, App) {
    let d = tmp_root_with_carts(&[]);
    gba(&d.path().join("Games/PokeDaisy/Ruby.gba"), b"AXVE");
    for (name, code) in gba_games {
        gba(&d.path().join(format!("Games/GBA/{name}.gba")), code);
    }
    clocked(d.path());
    let mut s = slot_store::read_slot_state(d.path());
    s.shelf = Some("pokedaisy".into());
    s.shelf_cart = Some(slot_store::Recent {
        platform: Platform::PdGba,
        stem: "Ruby".into(),
    });
    // Emerald was played lately and is a favourite.
    s.recents = vec![slot_store::Recent {
        platform: Platform::Gba,
        stem: "Emerald".into(),
    }];
    s.favorites = s.recents.clone();
    write_slot_state(d.path(), &s).unwrap();
    let mut a = App::boot(d.path());
    // By code and revision, as PokeDaisy takes its retail Ruby and Sapphire.
    a.set_daisy_list(List::parse(
        "retail AXVE 0 Ruby\nretail BPEE 0 Emerald\nretail BPRE 0 FireRed\n",
    ));
    settle(&mut a);
    (d, a)
}

fn shelf_stems(a: &App) -> Vec<String> {
    a.shelf_carts().iter().map(|c| c.stem.clone()).collect()
}

#[test]
fn the_outline_cart_ends_the_pokedaisy_shelf_while_there_is_a_game_to_add() {
    let (_d, a) = on_pokedaisy(&[("Emerald", b"BPEE"), ("Metroid", b"AMTE")]);
    assert_eq!(
        a.daisy_candidates(),
        1,
        "Emerald; Metroid isn't PokeDaisy's"
    );
    let carts = a.shelf_carts();
    assert_eq!(carts.len(), 2);
    assert!(is_add_cart(carts.last().unwrap()));
    assert!(
        a.carts().all(|c| !is_add_cart(c)),
        "not a game: never in All Games or Pick for Me"
    );
    let (_d, a) = on_pokedaisy(&[("Metroid", b"AMTE")]);
    assert_eq!(a.daisy_candidates(), 0);
    assert_eq!(shelf_stems(&a), ["Ruby"], "nothing to add: no outline");
}

#[test]
fn a_game_moved_onto_the_pokedaisy_shelf_leaves_its_own() {
    let (d, mut a) = on_pokedaisy(&[("Emerald", b"BPEE")]);
    press(&mut a, Btn::Right);
    assert!(a.on_add_cart());
    press(&mut a, Btn::A);
    assert!(a.daisy_picking());
    assert_eq!(shelf_stems(&a), ["Emerald"]);
    let title = a.title_text().unwrap();
    assert!(title.contains("1 KB"), "{title}");
    assert!(title.contains("Game Boy Advance"), "{title}");
    press(&mut a, Btn::A);
    assert!(a.daisy_asking());
    assert_eq!(
        a.delete_ask_text().as_deref(),
        Some("Move or copy Emerald? 1 KB")
    );
    press(&mut a, Btn::A);
    settle(&mut a);
    assert!(!a.daisy_picking());
    assert!(!d.path().join("Games/GBA/Emerald.gba").exists());
    assert!(d.path().join("Games/PokeDaisy/Emerald.gba").is_file());
    assert_eq!(shelf_stems(&a), ["Emerald", "Ruby"], "nothing left to add");
    assert_eq!(a.selected_cart().map(|c| c.stem.as_str()), Some("Emerald"));
    assert_eq!(a.selected_cart().map(|c| c.platform), Some(Platform::PdGba));
    // It stays in Recents and Favorites, as the PokeDaisy shelf's.
    let want = vec![slot_store::Recent {
        platform: Platform::PdGba,
        stem: "Emerald".into(),
    }];
    for _ in 0..100 {
        let s = slot_store::read_slot_state(d.path());
        if s.recents == want && s.favorites == want {
            return;
        }
        a.update(0.02);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{:?}", slot_store::read_slot_state(d.path()).recents);
}

#[test]
fn a_copy_stays_on_its_own_shelf_too_and_b_backs_out() {
    let (d, mut a) = on_pokedaisy(&[("Emerald", b"BPEE"), ("FireRed", b"BPRE")]);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::A);
    assert_eq!(shelf_stems(&a), ["Emerald", "FireRed"]);
    // B on the question keeps the reel; B on the reel goes back to the outline cart.
    press(&mut a, Btn::A);
    press(&mut a, Btn::B);
    assert!(!a.daisy_asking() && a.daisy_picking());
    press(&mut a, Btn::B);
    assert!(!a.daisy_picking() && a.on_add_cart());
    press(&mut a, Btn::A);
    press(&mut a, Btn::Right);
    press(&mut a, Btn::A);
    press(&mut a, Btn::X);
    settle(&mut a);
    assert!(d.path().join("Games/GBA/FireRed.gba").is_file());
    assert!(d.path().join("Games/PokeDaisy/FireRed.gba").is_file());
    assert_eq!(a.daisy_candidates(), 1, "Emerald is still to add");
    assert!(shelf_stems(&a).contains(&"FireRed".to_string()));
    assert!(is_add_cart(a.shelf_carts().last().unwrap()));
}
