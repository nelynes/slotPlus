use slot::android_device::{of, Device};
use slot_ui::{sticker_face, sticker_lines, Maker, StickerFields};

fn device(manufacturer: &str, brand: &str, model: &str) -> (Maker, String) {
    of(&Device {
        manufacturer: manufacturer.into(),
        brand: brand.into(),
        model: model.into(),
    })
}

#[test]
fn the_pocket_advance_keeps_its_konkr_plate() {
    assert_eq!(device("AYANEO", "KONKR", "Pocket ADVANCE").0, Maker::Konkr);
    assert_eq!(device("KONKR", "KONKR", "KPA").0, Maker::Konkr);
    assert_eq!(device("ARBOR", "ARBOR", "GT78-VN").0, Maker::Konkr);
}

#[test]
fn the_one35_is_named_however_its_model_is_spaced() {
    for model in ["One35", "One 35", "ONE-35", "MagicX One 35"] {
        assert_eq!(
            device("MagicX", "MagicX", model),
            (Maker::Android, "MagicX One35".into()),
            "{model}"
        );
    }
}

#[test]
fn any_other_handheld_goes_by_its_own_name() {
    assert_eq!(device("Acme", "acme", "Acme GP-1").1, "Acme GP 1");
    assert_eq!(device("Acme", "acme", "GP_1").1, "Acme GP 1");
    assert_eq!(device("", "", "").1, "");
}

fn fields(maker: Maker, model: &str) -> StickerFields<'_> {
    StickerFields {
        battery: Some(87),
        serial: "04738857",
        version: "0.1.0",
        baseos: None,
        model,
        maker,
    }
}

#[test]
fn an_android_plate_prints_the_model_and_no_underlying_os() {
    let one35 = sticker_face(&fields(Maker::Android, "MagicX One35"));
    let unnamed = sticker_face(&fields(Maker::Android, ""));
    let konkr = sticker_face(&fields(Maker::Konkr, ""));
    assert!(one35.rgba != unnamed.rgba);
    assert!(one35.rgba != konkr.rgba);
    let all = sticker_lines(&fields(Maker::Android, "MagicX One35")).join("\n");
    assert!(all.contains("MODEL NO. AGB-001"), "{all}");
    assert!(!all.contains("BASEOS"), "{all}");
}

#[test]
fn only_the_handhelds_slot_knows_have_a_way_to_be_turned() {
    use slot::android_device::{hold_of, Hold};
    let hold = |model: &str| {
        hold_of(&Device {
            model: model.into(),
            ..Device::default()
        })
    };
    assert_eq!(hold("Pocket ADVANCE"), Some(Hold::Left));
    assert_eq!(hold("GT78-VN"), Some(Hold::Left));
    assert_eq!(hold("One 35"), Some(Hold::Right));
    assert_eq!(hold("GP-1"), None);
}
