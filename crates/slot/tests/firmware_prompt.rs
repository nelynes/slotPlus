//! slotPlus (GKD): arqSNES refusing a game for want of a chip's firmware asks whether to play
//! the cart on Snes9x (the user, 2026-12-16).

mod common;

use common::{boot, tmp_root_with_carts};
use slot::app::{missing_firmware, App, Phase};
use slot_input::{Action, Btn};
use slot_store::Core;

const WHY: &str = "load: core refused /mnt/sdcard/Games/SNES/Kart.sfc: The NEC-LOROM board needs dsp1b.rom in the system folder";

fn refused(dir: &std::path::Path, core: Core, why: Option<&str>) -> App {
    let mut a = boot(dir);
    a.apply(Action::Insert);
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    a.set_core(core);
    a.on_core_failed_because(why);
    a
}

#[test]
fn the_missing_file_is_read_from_the_cores_own_words() {
    assert_eq!(missing_firmware(WHY).as_deref(), Some("dsp1b.rom"));
    assert_eq!(
        missing_firmware("The CX4 board needs cx4.rom in the system folder").as_deref(),
        Some("cx4.rom")
    );
    assert_eq!(missing_firmware("load: core refused /a/b.sfc"), None);
    assert_eq!(missing_firmware("it needs  in the system folder"), None);
}

#[test]
fn arqsnes_wanting_firmware_asks_and_b_goes_back_to_the_shelf() {
    let d = tmp_root_with_carts(&["Kart"]);
    let mut a = refused(d.path(), Core::ArqSnes, Some(WHY));
    let missing = a.firmware_prompt().expect("it asks").clone();
    assert_eq!(
        (missing.stem.as_str(), missing.file.as_str()),
        ("Kart", "dsp1b.rom")
    );
    assert_eq!(
        a.default_core_lines().expect("the prompt's words"),
        [
            "This game requires chip BIOS dsp1b.rom".to_string(),
            "in the /BIOS folder, and it is missing.".to_string(),
            "Switch to Snes9x core?".to_string(),
        ]
    );
    a.apply(Action::GbaDown(Btn::B));
    assert!(a.firmware_prompt().is_none());
    for _ in 0..240 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Shelf), "back on the shelf");
    let cores = std::fs::read_to_string(d.path().join(slot_store::SELECTED_CORE_FILE));
    assert!(
        !cores.unwrap_or_default().contains("snes9x"),
        "nothing changed"
    );
}

#[test]
fn a_switches_the_cart_to_snes9x_and_puts_it_in_again() {
    let d = tmp_root_with_carts(&["Kart"]);
    let mut a = refused(d.path(), Core::ArqSnes, Some(WHY));
    a.apply(Action::GbaDown(Btn::A));
    assert!(a.firmware_prompt().is_none());
    let cores = std::fs::read_to_string(d.path().join(slot_store::SELECTED_CORE_FILE)).unwrap();
    assert!(cores.contains("Kart = snes9x"), "{cores}");
    let mut back_in = false;
    for _ in 0..240 {
        a.update(1.0 / 60.0);
        back_in |= matches!(a.phase(), Phase::Inserting { .. });
    }
    assert!(back_in, "the cart went in again");
}

#[test]
fn any_other_refusal_asks_nothing() {
    let d = tmp_root_with_carts(&["Kart"]);
    // Another core naming a file, and arqSNES refusing without one.
    assert!(refused(d.path(), Core::Snes9x, Some(WHY))
        .firmware_prompt()
        .is_none());
    assert!(refused(d.path(), Core::ArqSnes, None)
        .firmware_prompt()
        .is_none());
    assert!(
        refused(d.path(), Core::ArqSnes, Some("load: core refused /a/b.sfc"))
            .firmware_prompt()
            .is_none()
    );
}
