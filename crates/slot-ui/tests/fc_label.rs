use slot_store::{Cart, Platform};

#[test]
fn a_cassette_label_shows_whole_with_the_shells_plastic_above_and_below() {
    let d = tempfile::tempdir().unwrap();
    let art = d.path().join("wide.png");
    // A scan the usual shape, 600x241, all red.
    {
        let mut enc = png::Encoder::new(std::fs::File::create(&art).unwrap(), 600, 241);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(&[220, 40, 40, 255].repeat(600 * 241))
            .unwrap();
    }
    let cart = Cart {
        platform: Platform::Nes,
        stem: "Super Mario Bros. 3 (Japan)".into(),
        rom: "Games/NES/Super Mario Bros. 3 (Japan).nes".into(),
        label: None,
        code: String::new(),
        shell: None,
        title: "Super Mario Bros. 3".into(),
        tags: Vec::new(),
    };
    assert!(slot_ui::is_cassette(slot_ui::mould_of(&cart)));
    let label = slot_ui::label_art(&cart, &art).expect("the label");
    let f = slot_ui::cart_face_with(&cart, Some(label));
    let at = |x: u32, y: u32| {
        let i = ((y * f.w + x) * 4) as usize;
        [f.rgba[i], f.rgba[i + 1], f.rgba[i + 2]]
    };
    let (x, y, w, h) = (
        slot_ui::FC_LABEL_X,
        slot_ui::FC_LABEL_Y,
        slot_ui::FC_LABEL_W,
        slot_ui::FC_LABEL_H,
    );
    // The middle is the label; the well's first and last rows are the shell's yellow, not
    // the label cut off at its sides nor bare grey.
    assert_eq!(at(x + w / 2, y + h / 2), [220, 40, 40]);
    for band in [at(x + w / 2, y + 3), at(x + w / 2, y + h - 4)] {
        assert!(band[0] > 150 && band[1] > 100 && band[2] < 90, "{band:?}");
    }
    // The label's sides reach the well's.
    assert_eq!(at(x + 4, y + h / 2), [220, 40, 40]);
}
