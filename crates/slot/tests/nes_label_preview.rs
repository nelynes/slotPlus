//! slotPlus (GKD): with NES_LABELS=<scans dir> and NES_PREVIEW=<out dir>, make the labels
//! the art set's scans give and lay each on its cart (NES and SNES), to look at. Does nothing
//! otherwise; scans not in the directory are passed over.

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
        ("fantasyzone_USA_2B137C87.png", "Fantasy Zone (USA) (Tengen) (Unl).nes"),
        ("klax_USA_7F7F7DB9.png", "Klax (USA) (Tengen) (Unl).nes"),
        ("rbibaseball2_USA_B39DB82E.png", "R.B.I. Baseball 2 (USA) (Unl).nes"),
        ("rbibaseball3_USA_D82198F4.png", "R.B.I. Baseball 3 (USA) (Unl).nes"),
        ("shinobi_USA_6580E686.png", "Shinobi (USA) (Tengen) (Unl).nes"),
        ("A3F4A010.png", "Dragon Ball - Daimaou Fukkatsu (Japan).nes"),
        ("BC08186B.png", "Akuma-kun - Makai no Wana (Japan).nes"),
        ("2506FB77.png", "Dragon Ball - Shen Long no Nazo (Japan).nes"),
        ("8ECC2798.png", "Kinnikuman - Muscle Tag Match (Japan).nes"),
        ("567B112A.png", "Magical Taruruuto-kun - Fantastic World!! (Japan).nes"),
        ("F7A0DC81.png", "Family Trainer 1 - Athletic World (Japan).nes"),
        ("40AA5816.png", "Family Trainer 2 - Running Stadium (Japan).nes"),
        ("83E42C5B.png", "Family Trainer 3 - Aerobics Studio (Japan).nes"),
        ("4A215C52.png", "Family Trainer 5 - Meiro Daisakusen (Japan).nes"),
        ("50B44F3F.png", "Big Nose the Caveman (USA) (Unl).nes"),
        ("4289771B.png", "Fire Hawk (USA) (Unl).nes"),
        ("AB6B628E.png", "MiG 29 - Soviet Fighter (USA, Europe) (Unl).nes"),
        ("73969599.png", "Linus Spacehead's Cosmic Crusade (USA) (Unl).nes"),
        ("8B03A899.png", "Bee 52 (USA) (Unl).nes"),
        ("EE7F1751.png", "Rockman 2 - Dr. Wily no Nazo (Japan).nes"),
        // slotPlus (GKD): and the SNES shelf's, where the scans are there.
        ("us_supermarioworld.png", "Super Mario World (USA).sfc"),
        ("us_mightymorphinpowerrangersthefightingedition.png", "Power Rangers (USA).sfc"),
        ("jp_nbalive95.png", "NBA Live 95 (Japan).sfc"),
        ("jp_taiketsubrassnumbers.png", "Taiketsu Brass Numbers (Japan).sfc"),
    ] {
        let path = std::path::Path::new(&scans).join(scan);
        if !path.exists() {
            continue;
        }
        let snes = rom.ends_with(".sfc");
        let cart = Cart {
            platform: if snes { Platform::Snes } else { Platform::Nes },
            stem: rom.rsplit_once('.').unwrap().0.into(),
            rom: format!("Games/{}/{rom}", if snes { "SNES" } else { "NES" }).into(),
            label: None,
            title: String::new(),
            code: String::new(),
            shell: None,
            tags: Vec::new(),
        };
        let bytes = std::fs::read(&path).unwrap();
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
