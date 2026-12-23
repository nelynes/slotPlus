use std::sync::OnceLock;

use slot_ui::Maker;

/// What Android says it is running on: `ro.product.manufacturer`, `brand` and `model`.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Device {
    pub manufacturer: String,
    pub brand: String,
    pub model: String,
}

static DEVICE: OnceLock<Device> = OnceLock::new();

pub fn set_device(device: Device) {
    let _ = DEVICE.set(device);
}

/// The maker and model About prints for the device slot runs on.
pub fn plate() -> (Maker, String) {
    DEVICE.get().map_or((Maker::Android, String::new()), of)
}

pub fn of(device: &Device) -> (Maker, String) {
    let said = format!("{} {} {}", device.manufacturer, device.brand, device.model).to_lowercase();
    let packed: String = said.chars().filter(|c| c.is_alphanumeric()).collect();
    if packed.contains("konkr") || packed.contains("pocketadvance") {
        return (Maker::Konkr, String::new());
    }
    if packed.contains("one35") {
        return (Maker::Android, "MagicX One35".into());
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
