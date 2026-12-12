//! slotPlus (GKD): with NES_LABELS=<scans dir> and NES_PREVIEW=<out dir>, make the labels
//! the art set's scans give and lay each on its cart, to look at. Does nothing otherwise.

use slot_store::{Cart, Platform};

#[test]
fn preview_real_labels_on_the_nes_shelfs_carts() {
    let (Ok(scans), Ok(out)) = (std::env::var("NES_LABELS"), std::env::var("NES_PREVIEW")) else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    for (scan, rom) in [
        ("80E08660.png", "Mega Man 2 (USA).nes"),
        ("316CFF69.png", "Legend of Zelda, The (USA).nes"),
        ("EE7F1751.png", "Rockman 2 - Dr. Wily no Nazo (Japan).nes"),
    ] {
        let cart = Cart {
            platform: Platform::Nes,
            stem: rom.rsplit_once('.').unwrap().0.into(),
            rom: format!("Games/NES/{rom}").into(),
            label: None,
            title: String::new(),
            code: String::new(),
            shell: None,
            tags: Vec::new(),
        };
        let bytes = std::fs::read(std::path::Path::new(&scans).join(scan)).unwrap();
        let png = slot::art::make::real_label(&bytes, &cart).expect(scan);
        let label = d.path().join(scan);
        std::fs::write(&label, &png).unwrap();
        let art = slot_ui::label_art(&cart, &label);
        let face = slot_ui::cart_face_with(&cart, art);
        let file = std::fs::File::create(std::path::Path::new(&out).join(format!("label_{scan}")))
            .unwrap();
        let mut enc = png::Encoder::new(file, face.w, face.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&face.rgba)
            .unwrap();
    }
}
