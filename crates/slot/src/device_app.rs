use std::path::PathBuf;
use std::time::{Duration, Instant};

use slot::app::BottomSource;
use slot::frontend::Frontend;
use slot::input::DeviceInput;
use slot::pacer::Pacer;
use slot::panel_turn::{panel_turn, PanelTurn};
use slot::screen::Screen;
use slot_gfx::hdmi::{self, CableWatch};
use slot_gfx::{Compositor, DsPass, DsScreen, FbdevSurface, KmsSurface, Surface};
use slot_power::{trace_first_frame, DevicePlatform};

const CARD: &str = "/mnt/sdcard";

const MIN_FRAME: Duration = Duration::from_millis(12);

const STEP_TIMEOUT: Duration = Duration::from_millis(12);

const LOG_SYNC: Duration = Duration::from_secs(1);
/// slotPlus 3.3: frames presented with the loading box before slot steps aside for PICO-8, so
/// it is the picture left on screen whichever buffer the panel shows.
const LOADING_FRAMES: u8 = 2;

/// The turn the system says its panel needs. On the GKD that is left to the panel's shape: from
/// 0.0.2, BasedOS says 0 because it turns every program's picture itself, unless it is told not
/// to (launch_frontend.sh does) or can't. A portrait panel still needs slot's turn; a landscape
/// one has been turned already.
fn system_turn() -> Option<String> {
    match slot::baseos::is_gkd() {
        true => None,
        false => slot::baseos::var("BASEOS_PANEL_ROTATION_CCW"),
    }
}

pub fn run() {
    slot::boot_time::mark("start");
    // Put the picture on a TV if an HDMI cable is in, or back on the panel if
    // it was on one and the cable is out. This has to happen before graphics
    // start, and before any other thread, so sound can be told where to go.
    let hdmi_paths = hdmi::Paths::default();
    let target = std::env::var("BASEOS_TARGET").ok();
    let synced = hdmi::sync(&hdmi_paths, hdmi::panel_for(target.as_deref()));
    let on_tv = synced.on_tv;
    if on_tv {
        std::env::set_var("SLOT_AUDIO_HDMI", "1");
    }
    slot::boot_time::mark("hdmi");
    let _ = std::thread::Builder::new()
        .name("slot-fonts".into())
        .spawn(slot_ui::warm_fonts);
    let audio = std::thread::Builder::new()
        .name("slot-audio-open".into())
        .spawn(slot::audio::opened_sink);
    let root = std::env::var_os("SLOT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(CARD));
    // At the size Slot just set, if it set one: after a switch the
    // framebuffer's mode file can still name the size it had before.
    let opened: Result<Box<dyn Surface>, _> = match slot::baseos::var("BASEOS_PLATFORM").as_deref()
    {
        Some("rk3568") => KmsSurface::new().map(|s| Box::new(s) as Box<dyn Surface>),
        // The GKD 350H Ultra on BasedOS: one DSI panel, drawn through KMS (no fbdev Mali there).
        Some("rk3576") => KmsSurface::one_panel().map(|s| Box::new(s) as Box<dyn Surface>),
        _ => match synced.fb {
            Some(size) => FbdevSurface::sized(size),
            None => FbdevSurface::new(),
        }
        .map(|s| Box::new(s) as Box<dyn Surface>),
    };
    let mut surface = match opened {
        Ok(s) => s,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    slot::boot_time::mark("surface");
    let mut compositor = match Compositor::new(&*surface) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    slot::boot_time::mark("compositor");
    let panel = surface.window_size();
    let env = |key| std::env::var(key).ok();
    // A TV is never turned, whatever the panel needs.
    let turn = match on_tv {
        true => PanelTurn::None,
        false => panel_turn(
            panel,
            system_turn().as_deref(),
            env("SLOT_ROTATE").as_deref(),
        ),
    };
    let turned = turn != PanelTurn::None;
    let window = if turned { (panel.1, panel.0) } else { panel };
    eprintln!(
        "slot: baseos target {}, model {}, rotation ccw {}",
        slot::baseos::var("BASEOS_TARGET").unwrap_or_default(),
        slot::baseos::var("BASEOS_MODEL").unwrap_or_default(),
        slot::baseos::var("BASEOS_PANEL_ROTATION_CCW").unwrap_or_default()
    );
    eprintln!(
        "slot: panel {}x{}, canvas {}x{}, turn {turn:?}",
        panel.0, panel.1, window.0, window.1
    );
    if turned {
        if let Err(e) = compositor.set_panel_turn(panel, turn == PanelTurn::Ccw) {
            eprintln!("slot: {e}");
            return;
        }
    }
    // slotPlus 3.3: back from the player's own PICO-8, with Splore's carts to bring in.
    let then_off = slot::pico8_native::came_back(&root);
    let platform = DevicePlatform::new(root.clone());
    eprintln!("slot: {}", platform.report());
    platform.trace_boot();
    slot::boot_time::mark("platform");
    let sink = match audio.map(|h| h.join()) {
        Ok(Ok(sink)) => sink,
        _ => slot::audio::opened_sink(),
    };
    slot::boot_time::mark("audio");
    let mut frontend = Frontend::boot_with(Box::new(platform), sink);
    frontend.set_external_display(on_tv);
    // slotPlus 3.3: Power was held while PICO-8 ran, or it slept too long.
    if then_off {
        frontend.app_mut().power_off_now();
    }
    slot::boot_time::mark("frontend");
    let target = slot::baseos::var("BASEOS_TARGET").unwrap_or_default();
    let keymap = slot::input::evdev::Keymap::of_system();
    frontend.set_left_stick(keymap.has_stick(&target));
    // slotPlus 3.4: BaseOS 1.6 sets the panel's refresh rate; a TV keeps its own. BaseOS loads
    // the driver beside slot's start, so it may not be there yet: looked for again every two
    // seconds for the first minute.
    let mut panel_rate = match on_tv {
        true => None,
        false => slot_power::PanelRate::open(),
    };
    let mut panel_rate_looked = Instant::now();
    let mut panel_rate_looks = 0;
    frontend.set_panel_rate(panel_rate.is_some());
    frontend.upload_boot_faces(&mut compositor);
    slot::boot_time::mark("faces");
    frontend.upload_bezel(&mut compositor, window);
    slot::boot_time::mark("bezel");
    let mut input = DeviceInput::open(keymap, &root);
    slot::boot_time::mark("input");
    if slot::kid::unlock_chord(input.held_at_open()) {
        frontend.app_mut().unlock_kid_mode();
    }
    let card = root.clone();
    let _ = std::thread::Builder::new()
        .name("slot-bootlogo".into())
        .spawn(move || {
            slot::bootlogo::refresh(&card);
            slot::root::sweep_temps(&card);
        });
    let _ = std::thread::Builder::new()
        .name("slot-logsync".into())
        .spawn(sync_log_writes);
    let mut drawn = false;
    let mut ds = match surface.panel_count() > 1 {
        true => DsPass::new()
            .map_err(|e| eprintln!("slot: ds pass: {e}"))
            .ok(),
        false => None,
    };
    frontend.set_two_panels(ds.is_some());
    let show_fps = root.join(SHOW_FPS).is_file();
    let mut ds_overlay = DsOverlayTextures::default();
    let mut fps = Fps::default();
    frontend.drive_emulator();
    let mut pacer = match surface.refresh_period() {
        Some(period) => {
            eprintln!(
                "slot: pace: fixed at the panel's {:.3} ms",
                period.as_secs_f64() * 1e3
            );
            frontend.fix_present();
            Pacer::fixed(period)
        }
        None => Pacer::new(),
    };
    let (mut frames, mut missed, mut early, mut stale) = (0u32, 0u32, 0u32, 0u32);
    let mut cable = CableWatch::new(hdmi_paths, on_tv);
    let (mut repeats, mut shown_at) = (0u32, None::<Instant>);
    let mut stages = Stages::default();
    let mut bottom_blank = false;
    let mut loading_shown = 0;
    loop {
        pacer.wait();
        let began = Instant::now();
        // The EGL driver cannot change size once started, so a cable plugged
        // in or pulled out means saving, exiting, and being started again by
        // BaseOS, which then puts the picture where the cable says.
        if cable.changed(began) {
            eprintln!("slot: hdmi: the cable changed, saving and starting again");
            frontend.relaunch();
            return;
        }
        if panel_rate.is_none()
            && !on_tv
            && panel_rate_looks < 30
            && began.duration_since(panel_rate_looked) >= Duration::from_secs(2)
        {
            panel_rate_looked = began;
            panel_rate_looks += 1;
            panel_rate = slot_power::PanelRate::open();
            if panel_rate.is_some() {
                eprintln!("slot: panel rate: BaseOS's driver is there");
                frontend.set_panel_rate(true);
            }
        }
        if let Some(rate) = panel_rate.as_mut() {
            rate.follow(frontend.matched_fps(), began);
        }
        input.steer_with_stick(frontend.app().left_stick_dpad());
        input.set_pad_swap(frontend.app().pad_swap());
        frontend.advance(&mut input);
        for notice in input.take_pad_notices() {
            let connected = matches!(notice, slot::input::PadNotice::Connected(_));
            frontend.app_mut().controller_plugged(connected);
        }
        frontend.set_ds_touch(input.touch());
        frontend.app_mut().set_stick(input.analog());
        if frontend.restarting() {
            frontend.restart();
        }
        if frontend.relaunching() {
            frontend.relaunch();
            return;
        }
        // slotPlus 3.3: Splore: save as for a relaunch, then become PICO-8's run script. First
        // the box saying it's loading goes on screen: it stays there while PICO-8 starts.
        if !frontend.app().hand_off_pending() {
            loading_shown = 0;
        } else if loading_shown < LOADING_FRAMES {
            loading_shown += 1;
        } else if let Some(to) = frontend.take_hand_off() {
            frontend.relaunch();
            // slot becomes PICO-8's script, so BaseOS doesn't see it exit: the panel's own
            // rate back first.
            if let Some(rate) = panel_rate.as_mut() {
                rate.follow(None, Instant::now());
            }
            let e = slot::pico8_native::hand_off(&root, to.clone());
            eprintln!("slot: could not hand off to {to:?}: {e}");
            return;
        }
        if frontend.repairing() {
            frontend.repair();
        }
        if frontend.powering_off() {
            frontend.poweroff();
            return;
        }
        if slot::crash::stopping() {
            eprintln!("slot: told to stop, saving first");
            frontend.stop();
            return;
        }
        let late = frontend.step_emulator(pacer.period(), STEP_TIMEOUT);
        let stepped = Instant::now();
        frontend.render(&mut compositor, window);
        let rendered = Instant::now();
        let ds_frame = frontend.ds_frame();
        if let (Some(pass), Some(frame)) = (ds.as_mut(), ds_frame) {
            pass.set_grade(compositor.grade());
            ds_overlay.sync(pass, frontend.ds_overlay());
            pass.upload(frame);
            if frontend.ds_direct() && show_fps {
                let shown = fps.sample(frontend.frames_published(), Instant::now());
                pass.draw_fps(shown, surface.window_size());
            }
        }
        let swap = Instant::now();
        let work = swap - began;
        if let Err(e) = surface.swap() {
            eprintln!("slot: {e}");
            frontend.stop();
            return;
        }
        let swap_took = swap.elapsed();
        let bottom_began = Instant::now();
        if let Some(pass) = ds.as_ref() {
            let power = frontend.ds_frame().map(|_| frontend.screen_power());
            let source = frontend.bottom_source();
            let drawn = match source {
                BottomSource::Compositor => {
                    draw_menu_below(&mut *surface, &mut frontend, &mut compositor, window)
                }
                BottomSource::DsScreen => draw_bottom(&mut *surface, pass, power),
                BottomSource::Black if bottom_blank => Ok(()),
                BottomSource::Black => draw_bottom(&mut *surface, pass, None),
            };
            bottom_blank = source == BottomSource::Black && drawn.is_ok();
            if let Err(e) = drawn {
                eprintln!("slot: bottom panel: {e}");
                ds = None;
                frontend.set_two_panels(false);
            }
        }
        let bottom_took = bottom_began.elapsed();
        slot::latency::swapped(swap_took.as_secs_f64() * 1000.0);
        let dropped = pacer.swapped(work, swap_took > Duration::from_millis(1));
        if let Some(vblank) = surface.last_vblank() {
            if let Some(prev) = shown_at.replace(vblank) {
                repeats +=
                    u32::from(vblank.saturating_duration_since(prev) > pacer.period().mul_f64(1.5));
            }
            pacer.lock_to(vblank);
        }
        if slot::latency::tracing() {
            frames += 1;
            missed += u32::from(dropped);
            early += u32::from(swap_took > pacer.period() / 2);
            stale += u32::from(late);
            stages.add([
                stepped - began,
                rendered - stepped,
                swap - rendered,
                swap_took,
                bottom_took,
            ]);
            if frames == 600 {
                eprintln!(
                    "slot: pace: 600 frames, {repeats} repeated on the top panel, {missed} missed a latch, {early} drawn early, {stale} stale, work {:.1} ms, period {:.2} ms, {}, panel phase {}",
                    pacer.work().as_secs_f64() * 1e3,
                    pacer.period().as_secs_f64() * 1e3,
                    stages.report(),
                    surface
                        .flip_times_us()
                        .map(|[top, bottom]| format!("{:.2} ms", (top as f64 - bottom as f64) / 1000.0))
                        .unwrap_or_else(|| "n/a".into())
                );
                (frames, missed, early, stale, repeats) = (0, 0, 0, 0, 0);
                stages = Stages::default();
            }
        }
        if !drawn {
            drawn = true;
            slot::boot_time::mark("first frame");
            trace_first_frame();
            // slotPlus 3.4: so the launcher keeps an update that got this far.
            slot::update::proven(&root);
        }
        if let Some(left) = MIN_FRAME.checked_sub(began.elapsed()) {
            std::thread::sleep(left);
        }
    }
}

const SHOW_FPS: &str = "System/show-fps.on";
const FPS_EVERY: Duration = Duration::from_millis(500);

#[derive(Default)]
struct Fps {
    since: Option<(Instant, u64)>,
    shown: f32,
}

impl Fps {
    fn sample(&mut self, published: u64, now: Instant) -> f32 {
        match self.since {
            Some((at, from)) if now - at >= FPS_EVERY => {
                self.shown = published.saturating_sub(from) as f32 / (now - at).as_secs_f32();
                self.since = Some((now, published));
            }
            Some(_) => {}
            None => self.since = Some((now, published)),
        }
        self.shown
    }
}

#[derive(Default)]
struct Stages {
    sum: [Duration; 5],
    max: [Duration; 5],
    n: u32,
}

impl Stages {
    fn add(&mut self, took: [Duration; 5]) {
        for (i, t) in took.into_iter().enumerate() {
            self.sum[i] += t;
            self.max[i] = self.max[i].max(t);
        }
        self.n += 1;
    }

    fn report(&self) -> String {
        let names = ["emu wait", "render", "ds draw", "top swap", "bottom"];
        let n = self.n.max(1);
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                format!(
                    "{name} {:.1}/{:.1}",
                    (self.sum[i] / n).as_secs_f64() * 1e3,
                    self.max[i].as_secs_f64() * 1e3
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Default)]
struct DsOverlayTextures {
    serial: u64,
    textures: Vec<u32>,
}

impl DsOverlayTextures {
    fn sync(&mut self, pass: &mut DsPass, decoded: Option<&slot::overlay::DecodedOverlay>) {
        let Some(decoded) = decoded.filter(|d| d.serial != self.serial) else {
            return;
        };
        self.serial = decoded.serial;
        for tex in self.textures.drain(..) {
            pass.delete_overlay_texture(tex);
        }
        let mut upload = |image: &Option<slot::overlay::Rgba>| {
            image.as_ref().map(|(w, h, rgba)| {
                let tex = pass.create_overlay_texture(*w, *h, rgba);
                self.textures.push(tex);
                (tex, *w, *h)
            })
        };
        let tile = upload(&decoded.tile);
        let both = upload(&decoded.both).map(|(tex, _, _)| tex);
        let top = upload(&decoded.top).map(|(tex, _, _)| tex).or(both);
        let bottom = upload(&decoded.bottom).map(|(tex, _, _)| tex).or(both);
        let shown = tile.is_some() || top.is_some() || bottom.is_some();
        pass.set_overlay(shown.then_some(slot_gfx::DsOverlay { tile, top, bottom }));
    }
}

fn draw_menu_below(
    surface: &mut dyn Surface,
    frontend: &mut Frontend,
    compositor: &mut Compositor,
    window: (u32, u32),
) -> Result<(), slot_gfx::GfxError> {
    surface.select_panel(1)?;
    frontend.render_screen(compositor, window, Screen::Bottom);
    let swapped = surface.swap();
    surface.select_panel(0)?;
    swapped
}

fn draw_bottom(
    surface: &mut dyn Surface,
    pass: &DsPass,
    power: Option<f32>,
) -> Result<(), slot_gfx::GfxError> {
    surface.select_panel(1)?;
    let panel = surface.window_size();
    match power {
        Some(t) => pass.draw_screen_powered(DsScreen::Bottom, panel, t),
        None => pass.clear(panel),
    }
    let swapped = surface.swap();
    surface.select_panel(0)?;
    swapped
}

fn sync_log_writes() {
    let mut synced = 0;
    loop {
        std::thread::sleep(LOG_SYNC);
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(2, &mut st) } != 0 {
            return;
        }
        if st.st_size != synced {
            #[cfg(target_os = "linux")]
            unsafe {
                libc::syncfs(2);
            }
            synced = st.st_size;
        }
    }
}
