macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

#[cfg(not(feature = "host"))]
mod device_app;
#[cfg(feature = "host")]
mod host_app;

fn main() {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("--install-bootlogo") {
        let Some(card) = std::env::var_os("SLOT_ROOT") else {
            eprintln!("slot: --install-bootlogo needs SLOT_ROOT");
            std::process::exit(2);
        };
        let card = std::path::Path::new(&card);
        slot::bootlogo::refresh(card);
        slot::bootlogo::remember(card);
        return;
    }
    // slotPlus 3.3: watching the player's own PICO-8's buttons (System/pico8/run.sh).
    if first.as_deref() == Some("--pico8-guard") {
        let (Some(pid), Some(root)) = (args.next().and_then(|p| p.parse().ok()), args.next())
        else {
            eprintln!("slot: --pico8-guard needs PICO-8's pid and the card");
            std::process::exit(2);
        };
        slot::pico8_native::guard(pid, std::path::Path::new(&root));
        return;
    }
    // slotPlus 3.3: PICO-8's sound at slot's volume, before it starts (System/pico8/run.sh).
    if first.as_deref() == Some("--pico8-sound") {
        let Some(root) = args.next() else {
            eprintln!("slot: --pico8-sound needs the card");
            std::process::exit(2);
        };
        std::process::exit(slot::pico8_sound::prepare(std::path::Path::new(&root)));
    }
    // slotPlus 3.3: Splore's downloads, over HTTPS (System/pico8/wget).
    if first.as_deref() == Some("--fetch") {
        std::process::exit(slot::pico8_native::fetch(args));
    }
    if first.as_deref() == Some("--init-root") {
        let Some(dir) = args.next() else {
            eprintln!("slot: --init-root needs a directory");
            std::process::exit(2);
        };
        slot_store::set_home_consoles(slot::baseos::is_gkd());
        slot::root::ensure(std::path::Path::new(&dir));
        return;
    }
    // GKD: the shelf and pages rest on the footer, the spare rows above them are wallpaper.
    slot_gfx::set_low_band(slot::baseos::is_gkd());
    // GKD: home consoles join the shelves there (the NES).
    slot_store::set_home_consoles(slot::baseos::is_gkd());
    // GKD: Home is the shortcuts' modifier, so SELECT always reaches the game.
    slot_store::set_home_modifier(slot::baseos::is_gkd());
    if slot::baseos::is_gkd() {
        slot_ui::set_shelf_zoom(slot::baseos::GKD_SHELF_ZOOM);
        // Cart faces at three times their box: a shelf cart covers about three of this
        // panel's pixels for each of its own.
        slot_ui::set_face_scale(3);
    }
    // GKD: PokeDaisy draws for its 800x720 canvas, so its frames need a buffer that size.
    if slot::baseos::is_gkd() {
        slot_store::set_pokedaisy_buffer(800, 720);
    }
    #[cfg(all(feature = "device", not(feature = "nds")))]
    if let Some(mode) = std::env::var_os("SLOT_BLE_PROBE") {
        slot::ble::probe(&mode.to_string_lossy());
        return;
    }
    slot::crash::install();

    #[cfg(feature = "host")]
    host_app::run();

    #[cfg(not(feature = "host"))]
    device_app::run();
}
