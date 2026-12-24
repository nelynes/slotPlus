use std::sync::OnceLock;

use slot_ui::Maker;

/// What Android says it is running on: `ro.product.manufacturer`, `brand` and `model`.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Device {
    pub manufacturer: String,
    pub brand: String,
    pub model: String,
}

/// Which way a handheld is always turned for a game made to be held on its side.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Hold {
    /// Counter-clockwise, as the Pocket Advance is: the D-pad stays in the left hand, and START and
    /// SELECT, below it, come under the right thumb.
    Left,
    /// Clockwise, as the One35 is: it has a second D-pad on its right for this, under ABXY.
    Right,
}

static DEVICE: OnceLock<Device> = OnceLock::new();

pub fn set_device(device: Device) {
    let _ = DEVICE.set(device);
}

/// The maker and model About prints for the device slot runs on.
pub fn plate() -> (Maker, String) {
    DEVICE.get().map_or((Maker::Android, String::new()), of)
}

/// How the device slot runs on is held for a sideways game. Only the handhelds slot knows have a
/// layout of their own for it.
pub fn hold() -> Option<Hold> {
    DEVICE.get().and_then(hold_of)
}

pub fn hold_of(device: &Device) -> Option<Hold> {
    match known(device)? {
        Known::PocketAdvance => Some(Hold::Left),
        Known::One35 => Some(Hold::Right),
    }
}

/// The Pocket Advance's firmware says it is an "ARBOR" "GT78-VN", and nothing about KONKR.
const POCKET_ADVANCE_MODEL: &str = "gt78vn";

enum Known {
    PocketAdvance,
    One35,
}

fn known(device: &Device) -> Option<Known> {
    let said = format!("{} {} {}", device.manufacturer, device.brand, device.model).to_lowercase();
    let packed: String = said.chars().filter(|c| c.is_alphanumeric()).collect();
    if ["konkr", "pocketadvance", POCKET_ADVANCE_MODEL]
        .iter()
        .any(|name| packed.contains(name))
    {
        return Some(Known::PocketAdvance);
    }
    packed.contains("one35").then_some(Known::One35)
}

pub fn of(device: &Device) -> (Maker, String) {
    match known(device) {
        Some(Known::PocketAdvance) => return (Maker::Konkr, String::new()),
        Some(Known::One35) => return (Maker::Android, "MagicX One35".into()),
        None => {}
    }
    let (maker, model) = (device.manufacturer.trim(), device.model.trim());
    let named = match model.to_lowercase().starts_with(&maker.to_lowercase()) {
        true => model.to_string(),
        false => format!("{maker} {model}"),
    };
    let printable: String = named
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    (
        Maker::Android,
        printable.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}
