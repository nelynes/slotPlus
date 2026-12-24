use slot_store::{scan, ws_vertical, Cart, Platform};

fn rom(flags: u8, len: usize) -> Vec<u8> {
    let mut rom = vec![0u8; len];
    rom[len - 4] = flags;
    rom
}

#[test]
fn the_footer_says_which_way_a_game_is_held() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("game.ws");
    for (flags, vertical) in [(0x04, false), (0x05, true), (0x01, true), (0xfe, false)] {
        std::fs::write(&path, rom(flags, 128 * 1024)).unwrap();
        assert_eq!(ws_vertical(&path), vertical, "{flags:#x}");
    }
    std::fs::write(&path, rom(0x01, 100)).unwrap();
    assert!(!ws_vertical(&path), "too short to be a game");
    assert!(!ws_vertical(&d.path().join("gone.ws")));
}

#[test]
fn the_ws_folder_is_a_shelf() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("Games/WS");
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["Gunpey.ws", "Gunpey EX.wsc", "Tetris.gb"] {
        std::fs::write(dir.join(name), rom(0x04, 1024)).unwrap();
    }
    let mut stems: Vec<_> = scan(d.path())
        .unwrap()
        .into_iter()
        .map(|c| (c.platform, c.stem))
        .collect();
    stems.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        stems,
        [
            (Platform::Ws, "Gunpey".to_string()),
            (Platform::Ws, "Gunpey EX".to_string())
        ]
    );
}

#[test]
fn a_wonderswan_game_is_not_read_for_a_game_boy_title() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("game.ws");
    let mut bytes = rom(0x04, 1024);
    bytes[0x134..0x138].copy_from_slice(b"JUNK");
    std::fs::write(&path, bytes).unwrap();
    let mut cart = Cart {
        platform: Platform::Ws,
        stem: "game".into(),
        rom: path,
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    };
    cart.read_header();
    assert_eq!(cart.title, "");
}
