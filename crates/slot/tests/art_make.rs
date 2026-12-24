use slot::art::index::Look;
use slot::art::make::{logo_label, real_label, write_new};
use slot_store::{Cart, Platform};

fn cart(platform: Platform, stem: &str, rom: &str) -> Cart {
    Cart {
        platform,
        stem: stem.into(),
        rom: rom.into(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
    }
}

fn gba() -> Cart {
    cart(Platform::Gba, "Anything", "Games/GBA/Anything.gba")
}

fn encode(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(rgba).unwrap();
    }
    out
}

fn logo_png() -> Vec<u8> {
    let (w, h) = (200u32, 80u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 15..65 {
        for x in 20..180 {
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
    }
    encode(w, h, &rgba)
}

fn corner(png_bytes: &[u8]) -> [u8; 3] {
    let mut dec = png::Decoder::new(std::io::Cursor::new(png_bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    reader.next_frame(&mut buf).unwrap();
    [buf[0], buf[1], buf[2]]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter()
        .zip(b.iter())
        .all(|(x, y)| (*x as i32 - *y as i32).abs() <= 2)
}

#[test]
fn no_look_uses_the_shelf_hue() {
    let kirby = cart(
        Platform::Gb,
        "Kirby's Pinball Land (USA, Europe)",
        "Games/GB/Kirby's Pinball Land (USA, Europe).gb",
    );
    let png = logo_label(&logo_png(), None, &kirby).unwrap();
    assert!(near(corner(&png), [0x15, 0x65, 0x4c]), "{:?}", corner(&png));
}

#[test]
fn a_sure_look_sets_the_ground() {
    let look = Look {
        ground: [0xf9, 0xca, 0x06],
        band: None,
    };
    let png = logo_label(&logo_png(), Some(&look), &gba()).unwrap();
    assert!(near(corner(&png), [0xf9, 0xca, 0x06]), "{:?}", corner(&png));
}

#[test]
fn html_is_not_a_label() {
    assert!(real_label(b"<html>404</html>", &gba()).is_none());
    assert!(logo_label(b"<html>404</html>", None, &gba()).is_none());
}

#[test]
fn write_new_keeps_an_existing_label() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("Labels/GB/Kirby.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"mine").unwrap();
    assert!(!write_new(&path, b"theirs").unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), b"mine");
    assert!(!path.with_extension("png.part").exists());
}

#[test]
fn write_new_writes_when_absent() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("Labels/GB/Kirby.png");
    assert!(write_new(&path, b"new").unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
}

#[test]
fn a_jpeg_scan_makes_a_real_label() {
    let jpeg = include_bytes!("fixtures/solid_scan.jpg");
    let png = real_label(jpeg, &gba()).unwrap();
    let c = corner(&png);
    assert!(
        (c[0] as i32 - 200).abs() <= 6 && (c[1] as i32 - 40).abs() <= 6,
        "{c:?}"
    );
}

/// slotPlus (GKD): a label is made at its own cart's shape: tall for a Game Pak, wide for a
/// Famicom cassette and a disk card, though all three are on the NES shelf.
#[test]
fn an_nes_shelf_label_takes_its_own_carts_shape() {
    let scan = encode(600, 288, &[180u8, 60, 60, 255].repeat(600 * 288));
    let size = |rom: &str| {
        let png = real_label(&scan, &cart(Platform::Nes, "X", rom)).unwrap();
        let d = png::Decoder::new(&png[..]).read_info().unwrap();
        let i = d.info();
        (i.width, i.height)
    };
    let (pw, ph) = size("Games/NES/X (USA).nes");
    let (fw, fh) = size("Games/NES/X (Japan).nes");
    let (dw, dh) = size("Games/NES/X (Japan).fds");
    assert!(ph > pw, "a pak's label is tall: {pw}x{ph}");
    assert!(fw > fh * 2, "a cassette's label is wide: {fw}x{fh}");
    assert!(dw > dh * 2, "a disk card's label is wide: {dw}x{dh}");
}

/// slotPlus (GKD): the art set's Tengen scans that aren't the label alone. Each is painted as
/// a grid to see which part of it lands on the label.
#[test]
fn a_tengen_label_is_found_in_a_scan_of_another_shape() {
    let made = |stem: &str, w: u32, h: u32, at: &dyn Fn(u32, u32) -> [u8; 4]| {
        let px: Vec<u8> = (0..w * h).flat_map(|i| at(i % w, i / w)).collect();
        let rom = format!("Games/NES/{stem}.nes");
        let png = real_label(&encode(w, h, &px), &cart(Platform::Nes, stem, &rom)).unwrap();
        slot_ui::decode_png_bytes(&png).unwrap()
    };
    let px = |(rgba, w, h): &(Vec<u8>, u32, u32), x: f32, y: f32| {
        let at = |of: f32, n: u32| ((of * n as f32) as u32).min(n - 1);
        let i = ((at(y, *h) * w + at(x, *w)) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2]]
    };
    const LABEL: [u8; 4] = [160, 130, 60, 255];
    const SHELL: [u8; 4] = [0, 0, 2, 255];

    // A picture of the whole cart: only the label is left, to its corners.
    let whole = made("Fantasy Zone (USA) (Tengen) (Unl)", 432, 490, &|x, y| match (x, y) {
        (0..=22 | 409.., 0..=88) => [0; 4],
        (53..=378, 150..=473) => LABEL,
        _ => SHELL,
    });
    for (x, y) in [(0.01, 0.01), (0.99, 0.01), (0.5, 0.5), (0.01, 0.99), (0.99, 0.99)] {
        assert_eq!(px(&whole, x, y), [160, 130, 60], "at {x} {y}");
    }

    // One squeezed tall keeps all of itself.
    let halves = |_: u32, y: u32| if y < 60 || y >= 540 { LABEL } else { SHELL };
    let klax = made("Klax (USA) (Tengen) (Unl)", 365, 600, &halves);
    assert_eq!(px(&klax, 0.5, 0.03), [160, 130, 60]);
    assert_eq!(px(&klax, 0.5, 0.97), [160, 130, 60]);
    // One that's tall in truth keeps its top, where the title is.
    let rbi = made("R.B.I. Baseball 3 (USA) (Unl)", 365, 600, &halves);
    assert_eq!(px(&rbi, 0.5, 0.03), [160, 130, 60]);
    assert_eq!(px(&rbi, 0.5, 0.97), [0, 0, 2]);
}

/// slotPlus (GKD): the art set has most of Bandai's wide labels at the other cassettes' shape:
/// they are pulled back to their own, keeping their top and foot.
#[test]
fn a_bandai_label_keeps_its_top_and_foot() {
    let stem = "Dragon Ball - Daimaou Fukkatsu (Japan)";
    let c = cart(Platform::Nes, stem, &format!("Games/NES/{stem}.nes"));
    for (w, h) in [(600u32, 289u32), (600, 258)] {
        let px: Vec<u8> = (0..w * h)
            .flat_map(|i| match i / w {
                y if y < 8 || y >= h - 8 => [160, 130, 60, 255],
                _ => [0, 0, 2, 255],
            })
            .collect();
        let png = real_label(&encode(w, h, &px), &c).unwrap();
        let (rgba, lw, lh) = slot_ui::decode_png_bytes(&png).unwrap();
        let shape = lw as f32 / lh as f32;
        assert!((shape - 218.0 / 93.0).abs() < 0.02, "{lw}x{lh}");
        for y in [1, lh - 2] {
            let i = ((y * lw + lw / 2) * 4) as usize;
            assert!(rgba[i] > 120, "{w}x{h}: row {y} of {lh} is {:?}", &rgba[i..i + 3]);
        }
    }
}

/// slotPlus (GKD): Camerica's labels and the Family Trainers' are pulled back to their own
/// shapes, and the cart's ribs cut from under Linus Spacehead's.
#[test]
fn camerica_and_family_trainer_labels_come_back_to_shape() {
    // Red for the label's top tenth and green for its last tenth, blue between, and white
    // below `foot`, where the cart shows.
    let made = |stem: &str, w: u32, h: u32, foot: u32| {
        let c = cart(Platform::Nes, stem, &format!("Games/NES/{stem}.nes"));
        let px: Vec<u8> = (0..w * h)
            .flat_map(|i| match i / w {
                y if y >= foot => [255, 255, 255, 255],
                y if y < foot / 10 => [220, 0, 0, 255],
                y if y >= foot - foot / 10 => [0, 220, 0, 255],
                _ => [0, 0, 220, 255],
            })
            .collect();
        let png = real_label(&encode(w, h, &px), &c).unwrap();
        let (rgba, lw, lh) = slot_ui::decode_png_bytes(&png).unwrap();
        let at = |y: u32| {
            let i = ((y * lw + lw / 2) * 4) as usize;
            [rgba[i], rgba[i + 1], rgba[i + 2]]
        };
        assert!(at(2)[0] > 180, "{stem}: the top is {:?}", at(2));
        let low = at(lh - 3);
        assert!(low[1] > 180 && low[0] < 60, "{stem}: the foot is {low:?}");
        lw as f32 / lh as f32
    };
    let camerica = 160.0 / 190.0;
    for (stem, h, foot) in [
        ("Fire Hawk (USA) (Unl)", 600, 600),
        ("MiG 29 - Soviet Fighter (USA, Europe) (Unl)", 468, 468),
        ("Linus Spacehead's Cosmic Crusade (USA) (Unl)", 600, 455),
    ] {
        let shape = made(stem, 365, h, foot);
        assert!((shape - camerica).abs() < 0.02, "{stem}: {shape}");
    }
    let shape = made("Family Trainer 2 - Running Stadium (Japan)", 600, 288, 288);
    assert!((shape - 212.0 / 139.0).abs() < 0.02, "{shape}");
}
