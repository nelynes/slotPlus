use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use android_activity::input::{Axis, InputEvent, KeyAction};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent, WindowManagerFlags};
use slot::android_device::Hold;
use slot::app::Phase;
use slot::frontend::Frontend;
use slot::input::android::{consumes, takes_motion, unknown, AndroidKeys};
use slot::pacer::Pacer;
use slot_gfx::{AndroidSurface, Compositor, Surface};
use slot_input::{Btn, InputSource, RawEvent};
use slot_power::AndroidPlatform;

use crate::access;
use crate::lifecycle::{step_for, Step};

const STORAGE: &str = "/storage";
const SYSFS: &str = "/sys";
const IDLE: Duration = Duration::from_millis(16);
const STEP_TIMEOUT: Duration = Duration::from_millis(12);
const MIN_FRAME: Duration = Duration::from_millis(12);

static GENERATION: AtomicU64 = AtomicU64::new(0);
static TURN: Mutex<()> = Mutex::new(());

fn superseded(me: u64) -> bool {
    GENERATION.load(Ordering::SeqCst) != me
}

fn event_name(event: &MainEvent) -> &'static str {
    match event {
        MainEvent::Pause => "Pause",
        MainEvent::Resume { .. } => "Resume",
        MainEvent::Stop => "Stop",
        MainEvent::TerminateWindow { .. } => "TerminateWindow",
        MainEvent::InitWindow { .. } => "InitWindow",
        MainEvent::Destroy => "Destroy",
        MainEvent::Start => "Start",
        MainEvent::LostFocus => "LostFocus",
        MainEvent::GainedFocus => "GainedFocus",
        _ => "",
    }
}

fn poll_steps(app: &AndroidApp, timeout: Duration) -> Vec<Step> {
    let mut steps = Vec::new();
    app.poll_events(Some(timeout), |event| {
        if let PollEvent::Main(main) = event {
            match step_for(event_name(&main)) {
                Step::Nothing => {}
                step => steps.push(step),
            }
        }
    });
    steps
}

/// The axes a pad's sticks, D-pads and triggers can come through as.
const AXES: [Axis; 12] = [
    Axis::X,
    Axis::Y,
    Axis::Z,
    Axis::Rx,
    Axis::Ry,
    Axis::Rz,
    Axis::HatX,
    Axis::HatY,
    Axis::Ltrigger,
    Axis::Rtrigger,
    Axis::Gas,
    Axis::Brake,
];

/// Logs a button or an axis the first time it is used, so that a log tells how a handheld is wired.
fn heard(what: String) {
    static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut heard = HEARD.lock().unwrap_or_else(|e| e.into_inner());
    if !heard.contains(&what) {
        eprintln!("slot: first {what}");
        heard.push(what);
    }
}

fn names_in(dir: &Path) -> String {
    match std::fs::read_dir(dir) {
        Ok(entries) => {
            let mut names: Vec<_> = entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names.join(", ")
        }
        Err(e) => e.to_string(),
    }
}

/// Logs the cards Android has and where slot looks for games, for when it finds none.
fn log_cards(root: &Path, cards: &[PathBuf]) {
    eprintln!("slot: storage: {}", names_in(Path::new(STORAGE)));
    eprintln!("slot: cards Android names: {cards:?}");
    for line in std::fs::read_to_string("/proc/mounts")
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains(" /storage/") || l.contains("/media_rw/"))
    {
        eprintln!("slot: mount: {line}");
    }
    let games = root.join(slot_store::games_folder(root));
    eprintln!("slot: folders in {}: {}", games.display(), names_in(&games));
}

fn drain_input(app: &AndroidApp, keys: &mut AndroidKeys, turned: bool) {
    let Ok(mut events) = app.input_events_iter() else {
        return;
    };
    while events.next(|event| match event {
        InputEvent::KeyEvent(key) => {
            let sent = u32::from(key.key_code()) as i32;
            let code = match slot::android_device::hold() {
                Some(Hold::Right) => keys.one35(sent, key.action() == KeyAction::Down, turned),
                _ => sent,
            };
            if unknown(code) && key.action() == KeyAction::Down && key.repeat_count() == 0 {
                eprintln!(
                    "slot: no use for key {code} (scan code {})",
                    key.scan_code()
                );
            }
            if key.action() == KeyAction::Down {
                heard(format!("key {sent} (scan code {})", key.scan_code()));
            }
            match key.action() {
                KeyAction::Down => keys.key(code, true, key.repeat_count()),
                KeyAction::Up => keys.key(code, false, 0),
                _ => {}
            }
            match consumes(code) {
                true => InputStatus::Handled,
                false => InputStatus::Unhandled,
            }
        }
        InputEvent::MotionEvent(motion) if takes_motion(u32::from(motion.source())) => {
            let p = motion.pointer_at_index(0);
            for axis in AXES {
                let value = p.axis_value(axis);
                if value.abs() > 0.5 {
                    let end = if value > 0.0 { '+' } else { '-' };
                    heard(format!("axis {axis:?}{end}"));
                }
            }
            keys.axes(
                p.axis_value(Axis::HatX),
                p.axis_value(Axis::HatY),
                p.axis_value(Axis::X),
                p.axis_value(Axis::Y),
            );
            InputStatus::Handled
        }
        _ => InputStatus::Unhandled,
    }) {}
}

fn log_to(root: &Path) {
    let logs = root.join("Logs");
    let _ = std::fs::create_dir_all(&logs);
    let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(logs.join("slot.log"))
    else {
        return;
    };
    unsafe {
        libc::dup2(file.as_raw_fd(), 2);
    }
}

fn wait_for_window(app: &AndroidApp, me: u64) -> bool {
    let (mut window, mut resumed) = (false, false);
    while !(window && resumed) {
        if superseded(me) {
            return false;
        }
        for step in poll_steps(app, IDLE) {
            match step {
                Step::Attach => window = true,
                Step::Detach => window = false,
                Step::Resume => resumed = true,
                Step::Pause => resumed = false,
                Step::Quit => return false,
                _ => {}
            }
        }
    }
    true
}

fn reattach(app: &AndroidApp, surface: &mut AndroidSurface) {
    match window_ptr(app).map(|w| surface.attach(w)) {
        Some(Err(e)) => eprintln!("slot: {e}"),
        None => eprintln!("slot: attach without a window"),
        Some(Ok(())) => {}
    }
}

/// Shows the unsupported message until the window is a size slot draws for, which is at once
/// on a 3:2 handheld unless Android is still turning the screen.
fn wait_for_panel(
    app: &AndroidApp,
    surface: &mut AndroidSurface,
    compositor: &mut Compositor,
    me: u64,
) -> bool {
    let mut message = None;
    loop {
        surface.refresh_size();
        let window = surface.window_size();
        if slot::unsupported::supported_panel(window) {
            return true;
        }
        if surface.attached() {
            let tex = *message.get_or_insert_with(|| {
                eprintln!("slot: panel {}x{} is not supported", window.0, window.1);
                slot::unsupported::message_texture(compositor)
            });
            slot::unsupported::draw_face(compositor, window, tex);
            let _ = surface.swap();
        }
        for step in poll_steps(app, Duration::from_millis(100)) {
            match step {
                Step::Quit => return false,
                Step::Detach => surface.detach(),
                Step::Attach => reattach(app, surface),
                _ => {}
            }
        }
        if superseded(me) {
            return false;
        }
    }
}

fn gain_access(
    app: &AndroidApp,
    surface: &mut AndroidSurface,
    compositor: &mut Compositor,
    me: u64,
) -> bool {
    if access::granted(app) {
        return true;
    }
    let window = surface.window_size();
    let faces = slot::file_access::upload(compositor);
    let mut keys = AndroidKeys::new();
    let (mut resumed, mut asked) = (true, false);
    loop {
        if superseded(me) {
            return false;
        }
        for step in poll_steps(app, IDLE) {
            match step {
                Step::Resume => resumed = true,
                Step::Pause => resumed = false,
                Step::Quit => return false,
                Step::Detach => surface.detach(),
                Step::Attach => reattach(app, surface),
                _ => {}
            }
        }
        drain_input(app, &mut keys, false);
        let again = keys.poll(0).contains(&RawEvent::Down(Btn::A));
        if !resumed {
            continue;
        }
        if access::granted(app) {
            return true;
        }
        if !asked || again {
            access::request(app);
            asked = true;
        }
        if surface.attached() {
            slot::file_access::draw_access(compositor, window, faces);
            let _ = surface.swap();
        }
    }
}

fn property(name: &std::ffi::CStr) -> String {
    let mut value = [0u8; 92];
    let len = unsafe {
        libc::__system_property_get(name.as_ptr(), value.as_mut_ptr() as *mut libc::c_char)
    };
    String::from_utf8_lossy(&value[..len.max(0) as usize]).into_owned()
}

fn device() -> slot::android_device::Device {
    slot::android_device::Device {
        manufacturer: property(c"ro.product.manufacturer"),
        brand: property(c"ro.product.brand"),
        model: property(c"ro.product.model"),
    }
}

fn system_zone() -> Option<slot_store::Zone> {
    if let Some(zone) = slot_store::Zone::parse(&property(c"persist.sys.timezone")) {
        return Some(zone);
    }
    let utc = unsafe { libc::time(std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&utc, &mut tm) }.is_null() {
        return None;
    }
    Some(slot_store::Zone::for_offset(tm.tm_gmtoff / 60, utc))
}

fn install_web(app: &AndroidApp, root: &Path) {
    let assets = app.asset_manager();
    let read = |name: &str| {
        let name = std::ffi::CString::new(name).ok()?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut assets.open(&name)?, &mut bytes).ok()?;
        Some(bytes)
    };
    let Some(list) = read("web.list") else {
        return;
    };
    if slot::web_install::install_web(root, &list, read) {
        eprintln!("slot: web page installed");
    }
}

fn window_ptr(app: &AndroidApp) -> Option<std::ptr::NonNull<std::ffi::c_void>> {
    app.native_window().map(|w| w.ptr().cast())
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let me = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    app.set_window_flags(WindowManagerFlags::FULLSCREEN, WindowManagerFlags::empty());
    access::hide_bars(&app);
    if !wait_for_window(&app, me) {
        return;
    }
    let Some(native) = window_ptr(&app) else {
        eprintln!("slot: no window at boot");
        return;
    };
    let mut surface = match AndroidSurface::new(native) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    let mut compositor = match Compositor::new(&surface) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    if !wait_for_panel(&app, &mut surface, &mut compositor, me) {
        return;
    }
    let window = surface.window_size();
    if !gain_access(&app, &mut surface, &mut compositor, me) {
        return;
    }
    if let Some(dir) = access::native_lib_dir(&app) {
        eprintln!("slot: cores from {}", dir.display());
        slot::core::set_core_dir(dir);
    }
    let cards = access::cards(&app);
    let root: PathBuf = slot::root::android_root(Path::new(STORAGE), &cards);
    slot::root::ensure(&root);
    log_to(&root);
    eprintln!("slot: android root {}", root.display());
    let device = device();
    eprintln!("slot: {device:?}, panel {}x{}", window.0, window.1);
    eprintln!(
        "slot: device {:?}, name {:?}, board {:?}",
        property(c"ro.product.device"),
        property(c"ro.product.name"),
        property(c"ro.product.board")
    );
    slot::android_device::set_device(device);
    eprintln!("slot: sideways games: {:?}", slot::android_device::hold());
    log_cards(&root, &cards);
    install_web(&app, &root);
    let mut platform = AndroidPlatform::new(root.clone(), PathBuf::from(SYSFS));
    if let Some(reader) = access::battery_reader(&app) {
        platform = platform.with_battery(reader);
    }
    if let Some(setter) = access::volume_setter(&app) {
        platform = platform.with_volume(setter);
    }
    if let Some(check) = access::online_check(&app) {
        platform = platform.with_online(check);
    }
    let sink = slot::audio::opened_sink();
    let mut frontend = Frontend::boot_with(Box::new(platform), sink);
    frontend.app_mut().set_on_android(true);
    if let Some(launcher) = access::AndroidLauncher::new(&app) {
        frontend
            .app_mut()
            .set_launcher(std::sync::Arc::new(launcher));
    }
    frontend.app_mut().use_system_clock(system_zone());
    if let Some(volume) = access::system_volume(&app) {
        frontend.app_mut().adopt_system_volume(volume);
    }
    frontend.upload_boot_faces(&mut compositor);
    frontend.upload_bezel(&mut compositor, window);
    let mut keys = AndroidKeys::new();
    frontend.drive_emulator();
    let mut pacer = Pacer::new();
    let mut screen_kept = false;
    let mut away = false;
    loop {
        if superseded(me) {
            eprintln!("slot: another window took over");
            frontend.stop();
            return;
        }
        for step in poll_steps(&app, Duration::ZERO) {
            match step {
                Step::Pause => {
                    keys.set_resumed(false);
                    away = true;
                }
                Step::Resume => {
                    keys.set_resumed(true);
                    if std::mem::take(&mut away) {
                        frontend.app_mut().rescan_library();
                    }
                    if let Some(volume) = access::system_volume(&app) {
                        frontend.app_mut().adopt_system_volume(volume);
                    }
                }
                Step::Unfocus => keys.set_focused(false),
                Step::Focus => {
                    keys.set_focused(true);
                    access::hide_bars(&app);
                }
                Step::Save => {
                    frontend.stop();
                    frontend.close_audio();
                }
                Step::Start => frontend.reopen_audio(),
                Step::Detach => surface.detach(),
                Step::Attach => reattach(&app, &mut surface),
                Step::Quit => {
                    frontend.stop();
                    return;
                }
                Step::Nothing => {}
            }
        }
        drain_input(&app, &mut keys, frontend.plays_turned(Hold::Right));
        let playing = matches!(frontend.app().phase(), Phase::Playing { .. });
        if playing != screen_kept {
            screen_kept = playing;
            match playing {
                true => app.set_window_flags(
                    WindowManagerFlags::KEEP_SCREEN_ON,
                    WindowManagerFlags::empty(),
                ),
                false => app.set_window_flags(
                    WindowManagerFlags::empty(),
                    WindowManagerFlags::KEEP_SCREEN_ON,
                ),
            }
        }
        keys.steer_with_stick(frontend.app().left_stick_dpad());
        if !surface.attached() {
            frontend.advance(&mut keys);
            std::thread::sleep(IDLE);
            continue;
        }
        pacer.wait();
        let began = Instant::now();
        frontend.advance(&mut keys);
        if frontend.restarting() || frontend.powering_off() || frontend.relaunching() {
            frontend.stop();
            frontend.poweroff();
            return;
        }
        frontend.step_emulator(pacer.period(), STEP_TIMEOUT);
        frontend.render(&mut compositor, window);
        let swap = Instant::now();
        if let Err(e) = surface.swap() {
            eprintln!("slot: {e}");
        }
        let swap_took = swap.elapsed();
        pacer.swapped(swap - began, swap_took > Duration::from_millis(1));
        if let Some(left) = MIN_FRAME.checked_sub(began.elapsed()) {
            std::thread::sleep(left);
        }
    }
}
