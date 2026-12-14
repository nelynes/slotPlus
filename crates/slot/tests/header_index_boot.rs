use slot::app::App;
use slot_store::Platform;

/// slotPlus 3.4: the header index is the whole test process's, and every boot loads it, so
/// the tests here take turns.
fn index_lock() -> std::sync::MutexGuard<'static, ()> {
    static INDEX: std::sync::Mutex<()> = std::sync::Mutex::new(());
    INDEX.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn boot_takes_game_boy_shapes_from_the_saved_index() {
    let _index = index_lock();
    let d = tempfile::tempdir().unwrap();
    let rom = d.path().join("Games/GBC/Pak.gbc");
    std::fs::create_dir_all(rom.parent().unwrap()).unwrap();
    std::fs::write(&rom, vec![0u8; 0x150]).unwrap();
    std::fs::create_dir_all(d.path().join("Cache")).unwrap();
    std::fs::write(
        d.path().join("Cache/headers"),
        "G\tGames/GBC/Pak.gbc\t336\t0\t192\t0\t\tPAK\n",
    )
    .unwrap();
    let app = App::boot(d.path());
    let cart = app
        .carts()
        .find(|c| c.platform == Platform::Gbc)
        .expect("the pak was scanned");
    assert_eq!(
        slot_ui::shelf_shape(cart).0,
        Some(slot_ui::GbShell::Rounded)
    );
}

#[test]
fn boot_drops_index_entries_for_games_no_longer_on_the_card() {
    let _index = index_lock();
    let d = tempfile::tempdir().unwrap();
    let rom = d.path().join("Games/GB/Here.gb");
    std::fs::create_dir_all(rom.parent().unwrap()).unwrap();
    std::fs::write(&rom, vec![0u8; 0x150]).unwrap();
    std::fs::create_dir_all(d.path().join("Cache")).unwrap();
    std::fs::write(
        d.path().join("Cache/headers"),
        "G\tGames/GB/Here.gb\t336\t0\t0\t0\t\tHERE\nG\tGames/GB/Gone.gb\t336\t0\t192\t0\t\tGONE\n",
    )
    .unwrap();
    let _app = App::boot(d.path());
    assert!(slot_store::header_index::peek_gb_header(&rom).is_some());
    assert_eq!(
        slot_store::header_index::peek_gb_header(&d.path().join("Games/GB/Gone.gb")),
        None
    );
}
