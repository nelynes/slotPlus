//! BasedOS from 0.0.1-pre.10 on exports `BASEDOS_*` in place of `BASEOS_*`. One test to its own
//! process, as it sets the environment.

#[test]
fn the_gkd_is_known_by_basedos_own_names() {
    std::env::remove_var("BASEOS_TARGET");
    std::env::set_var("BASEDOS_TARGET", "gkd350hultra");
    std::env::set_var("BASEDOS_VERSION", "0.0.3");
    assert!(slot::baseos::is_gkd());
    assert_eq!(
        slot::baseos::var("BASEOS_VERSION").as_deref(),
        Some("0.0.3")
    );
    assert_eq!(
        slot::input::evdev::Keymap::of_system(),
        slot::input::evdev::Keymap::Gkd
    );
}
