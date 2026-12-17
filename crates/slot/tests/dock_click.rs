//! slotPlus (GKD): a Satellaview memory pack clicks into its adapter cart, then the two click
//! into the slot (the user, 2026-12-16: the same sound as a cart going into a slot).

mod common;

use common::boot;
use slot::audio::Sfx;
use slot_gfx::TexId;
use slot_input::Action;

#[test]
fn a_memory_pack_clicks_into_its_adapter_and_then_into_the_slot() {
    slot_store::set_home_consoles(true);
    let d = tempfile::tempdir().unwrap();
    let snes = d.path().join("Games").join("SNES");
    std::fs::create_dir_all(&snes).unwrap();
    std::fs::write(snes.join("Zelda.bs"), vec![0u8; 0x8000]).unwrap();
    // Two games, so the card doesn't put its only cart in at start.
    std::fs::write(snes.join("Mario.sfc"), vec![0u8; 0x8000]).unwrap();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    let state = slot_store::SlotState {
        clock_set: true,
        shelf: Some("snes".into()),
        shelf_cart: Some(slot_store::Recent {
            platform: slot_store::Platform::Snes,
            stem: "Zelda".into(),
        }),
        ..slot_store::SlotState::default()
    };
    slot_store::write_slot_state(d.path(), &state).unwrap();
    let mut a = boot(d.path());
    assert_eq!(
        a.selected_cart().map(|c| c.stem.as_str()),
        Some("Zelda"),
        "on the SNES shelf"
    );
    a.set_bsx_adapter(TexId::from_raw(9));
    a.apply(Action::Insert);
    let mut heard: Vec<Sfx> = a.take_sfx().into_iter().collect();
    let mut docked_at = None;
    for frame in 0..240 {
        a.update(1.0 / 60.0);
        if let Some(s) = a.take_sfx() {
            heard.push(s);
            docked_at.get_or_insert((frame, a.dock()));
        }
    }
    assert_eq!(heard, vec![Sfx::Insert, Sfx::Insert], "{heard:?}");
    // The first comes as the pack comes to rest in the adapter, before the two go in.
    let (_, dock) = docked_at.unwrap();
    assert!(
        dock > 0.8 && dock < 1.0,
        "the first click at {dock} of the way through docking"
    );
}
