//! slotPlus (GKD): Home is the shortcuts' modifier in place of SELECT. Its own test binary,
//! as the switch is global.

use slot_store::{read_shortcuts, set_home_modifier, Binding, Device, Modifier, Shortcut};

fn home(b: Device) -> Option<Binding> {
    Binding::with(Modifier::Button(Device::Home), b)
}

#[test]
fn home_leads_the_shortcuts_and_a_card_on_selects_defaults_follows() {
    set_home_modifier(true);
    let fresh = slot_store::ShortcutKeys::default();
    assert_eq!(fresh.get(Shortcut::SaveState), home(Device::R1));
    assert_eq!(fresh.get(Shortcut::Turbo), home(Device::Start));
    assert_eq!(fresh.get(Shortcut::FastForward), Binding::plain(Device::R2));

    // A card written with SELECT's defaults moves to Home's; a shortcut the player set stays.
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    std::fs::write(
        d.path().join("Config/shortcuts.txt"),
        "save_state=select+r1\nload_state=select+a\nscreenshot=select+x\n",
    )
    .unwrap();
    let keys = read_shortcuts(d.path());
    assert_eq!(keys.get(Shortcut::SaveState), home(Device::R1));
    assert_eq!(keys.get(Shortcut::Screenshot), home(Device::X));
    assert_eq!(keys.get(Shortcut::LoadState), Binding::with(Modifier::Select, Device::A));

    // Home held with a button is a Home chord, whichever is pressed first.
    assert_eq!(Binding::pair(Device::Home, Device::X), home(Device::X));
    assert_eq!(Binding::pair(Device::X, Device::Home), home(Device::X));
    assert_eq!(Binding::text(home(Device::X)), "HOME+X");
    set_home_modifier(false);
}
