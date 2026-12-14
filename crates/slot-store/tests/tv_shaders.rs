//! slotPlus (GKD): the NES and SNES shelves' TV looks.

use slot_store::Shader;

#[test]
fn the_nes_and_snes_shelves_offer_scanlines_and_two_crts_by_name() {
    for (shader, name) in [
        (Shader::Scanlines, "scanlines"),
        (Shader::Crt, "crt"),
        (Shader::CurvedCrt, "curved_crt"),
    ] {
        assert!(Shader::NES.contains(&shader));
        assert_eq!(shader.name(), name);
        assert_eq!(Shader::parse(name), Some(shader));
        // Only the TV shelves have them.
        assert!(!Shader::GBA.contains(&shader) && !Shader::GB.contains(&shader));
    }
    assert_eq!(Shader::Shimmerless.step(&Shader::NES, false), Shader::Off);
    assert_eq!(Shader::Simpletex.step(&Shader::NES, true), Shader::Scanlines);
    assert_eq!(Shader::CurvedCrt.step(&Shader::NES, true), Shader::Off);
}
