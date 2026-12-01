//! slotPlus: a wired controller on the USB-C port, for playing on a TV.
//!
//! The handheld's kernel switches its USB-C port to host mode itself when an OTG adapter goes
//! in, and the controller turns up as one more `/dev/input/event*` node. A watcher looks for
//! new nodes about once a second; one on the USB bus with gamepad buttons gets a reader of its
//! own, which feeds the same queue as the built-in buttons. When the controller is pulled, its
//! node stops reading, and everything it held is let go.
//!
//! Buttons go by position, as on a GBA: the right face button is A, the bottom one B, the top
//! X and the left Y, whatever their labels say. The d-pad, the left stick and analogue
//! triggers all count. Single player: every controller steers the same game.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use slot_input::{Btn, RawEvent};

use super::evdev::{decode, device_name, has_bit, Ev, EVENT_BYTES, EV_ABS, EV_KEY};

/// How often the watcher looks for a controller plugged in.
const SCAN_EVERY: Duration = Duration::from_millis(1000);

/// The gamepad class's first button (BTN_SOUTH) and the joystick class's (BTN_TRIGGER).
const BTN_GAMEPAD: u16 = 0x130;
const BTN_JOYSTICK: u16 = 0x120;
const BTN_TL2: u16 = 0x138;
const BTN_TR2: u16 = 0x139;
const BTN_MODE: u16 = 0x13c;
const BTN_JOYSTICK_MENU: u16 = 0x12a;

const ABS_X: u16 = 0x00;
const ABS_Y: u16 = 0x01;
const ABS_Z: u16 = 0x02;
const ABS_RZ: u16 = 0x05;
const ABS_HAT0X: u16 = 0x10;
const ABS_HAT0Y: u16 = 0x11;

/// A controller came or went, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PadNotice {
    Connected(String),
    Unplugged(String),
}

/// Which of the kernel's two button sets the controller reports.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Class {
    /// BTN_SOUTH and on: Xbox, PlayStation, Switch and most modern pads.
    Gamepad,
    /// BTN_TRIGGER and on: cheap USB pads, SNES-style ones among them.
    Joystick,
}

impl Class {
    /// A console button for a key code, by position.
    pub fn btn(self, code: u16) -> Option<Btn> {
        match self {
            Class::Gamepad => gamepad_btn(code),
            Class::Joystick => joystick_btn(code),
        }
    }
}

fn gamepad_btn(code: u16) -> Option<Btn> {
    Some(match code {
        0x131 => Btn::A,      // east
        0x130 => Btn::B,      // south
        0x133 => Btn::X,      // north
        0x134 => Btn::Y,      // west
        0x136 => Btn::L1,     // TL
        0x137 => Btn::R1,     // TR
        0x138 => Btn::L2,     // TL2
        0x139 => Btn::R2,     // TR2
        0x13a => Btn::Select, // SELECT
        0x13b => Btn::Start,  // START
        0x13c => Btn::Menu,   // MODE (the guide or home button)
        0x220 => Btn::Up,
        0x221 => Btn::Down,
        0x222 => Btn::Left,
        0x223 => Btn::Right,
        _ => return None,
    })
}

/// The common USB SNES-style pad (and many like it): its buttons in joystick order are
/// X, A, B, Y, L, R, -, -, Select, Start.
fn joystick_btn(code: u16) -> Option<Btn> {
    Some(match code {
        0x120 => Btn::X,
        0x121 => Btn::A,
        0x122 => Btn::B,
        0x123 => Btn::Y,
        0x124 => Btn::L1,
        0x125 => Btn::R1,
        0x126 => Btn::L2,
        0x127 => Btn::R2,
        0x128 => Btn::Select,
        0x129 => Btn::Start,
        0x12a => Btn::Menu,
        _ => return None,
    })
}

/// An axis's range and where it rests, from EVIOCGABS.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AbsInfo {
    pub value: i32,
    pub min: i32,
    pub max: i32,
}

impl AbsInfo {
    fn centre(self) -> i32 {
        self.min + (self.max - self.min) / 2
    }

    /// -1, 0 or 1: a stick pushed half way to its edge or more, held until it comes back
    /// under a quarter, so a stick resting near the line doesn't flicker.
    fn tilt(self, v: i32, was: i32) -> i32 {
        let half = ((self.max - self.min) / 4).max(1);
        let quarter = (half / 2).max(1);
        let d = v - self.centre();
        match was {
            1 if d >= quarter => 1,
            -1 if d <= -quarter => -1,
            _ if d >= half => 1,
            _ if d <= -half => -1,
            _ => 0,
        }
    }

    /// An analogue trigger rests at its low end; pulled half way, it's pressed.
    fn rests_low(self) -> bool {
        self.max > self.min && self.value <= self.min + (self.max - self.min) / 8
    }

    fn pulled(self, v: i32) -> bool {
        v > self.centre()
    }
}

/// What a controller's node says about itself, read once when it's opened.
#[derive(Clone, Debug)]
pub struct Layout {
    pub class: Class,
    /// The left stick (ABS_X, ABS_Y), when it has one.
    pub stick: [Option<AbsInfo>; 2],
    /// Analogue triggers (ABS_Z, ABS_RZ) that stand for L2 and R2, on a pad without them as
    /// buttons.
    pub triggers: [Option<AbsInfo>; 2],
    /// Whether it has a button for Menu (a guide or home button). One without makes do with
    /// SELECT + START held together.
    pub has_menu: bool,
}

impl Layout {
    /// From the node's capabilities in sysfs and its axes' ranges.
    pub fn new(keys: &str, abs: impl Fn(u16) -> Option<AbsInfo>) -> Option<Layout> {
        let class = match (has_bit(keys, BTN_GAMEPAD), has_bit(keys, BTN_JOYSTICK)) {
            (true, _) => Class::Gamepad,
            (false, true) => Class::Joystick,
            _ => return None,
        };
        let trigger = |axis: u16, button: u16| {
            (class == Class::Gamepad && !has_bit(keys, button))
                .then(|| abs(axis))
                .flatten()
                .filter(|a| a.rests_low())
        };
        let menu = match class {
            Class::Gamepad => BTN_MODE,
            Class::Joystick => BTN_JOYSTICK_MENU,
        };
        Some(Layout {
            class,
            stick: [abs(ABS_X), abs(ABS_Y)],
            triggers: [trigger(ABS_Z, BTN_TL2), trigger(ABS_RZ, BTN_TR2)],
            has_menu: has_bit(keys, menu),
        })
    }
}

/// A controller's events turned into console buttons, holding what it holds.
pub struct Pad {
    layout: Layout,
    /// Settings → Controls → Swap A/B and X/Y, shared with every controller.
    swap: Arc<AtomicBool>,
    /// Per axis (x, y): the d-pad's buttons, the hat, the stick.
    keys: [i32; 2],
    hat: [i32; 2],
    stick: [i32; 2],
    held: Vec<Btn>,
    /// Which console button each key down pressed, so letting go matches even if the swap
    /// changed in between.
    pressed: Vec<(u16, Btn)>,
}

impl Pad {
    pub fn new(layout: Layout) -> Pad {
        Pad::swapping(layout, Arc::default())
    }

    /// A controller whose A/B and X/Y swap while `swap` says so.
    pub fn swapping(layout: Layout, swap: Arc<AtomicBool>) -> Pad {
        Pad {
            layout,
            swap,
            keys: [0; 2],
            hat: [0; 2],
            stick: [0; 2],
            held: Vec::new(),
            pressed: Vec::new(),
        }
    }

    pub fn feed(&mut self, ev: Ev) -> Vec<RawEvent> {
        match ev.kind {
            EV_KEY => match self.layout.class.btn(ev.code) {
                Some(b @ (Btn::Up | Btn::Down | Btn::Left | Btn::Right)) => {
                    let (axis, way) = match b {
                        Btn::Up => (1, -1),
                        Btn::Down => (1, 1),
                        Btn::Left => (0, -1),
                        _ => (0, 1),
                    };
                    match ev.value {
                        1 => self.steer(axis, |p| p.keys[axis] = way),
                        0 if self.keys[axis] == way => self.steer(axis, |p| p.keys[axis] = 0),
                        _ => Vec::new(),
                    }
                }
                Some(b) => {
                    let mut out = match ev.value {
                        1 => {
                            let b = self.swapped(b);
                            self.pressed.retain(|(c, _)| *c != ev.code);
                            self.pressed.push((ev.code, b));
                            self.press(b)
                        }
                        0 => {
                            let at = self.pressed.iter().position(|(c, _)| *c == ev.code);
                            let b = at.map_or(b, |i| self.pressed.remove(i).1);
                            self.release(b)
                        }
                        _ => return Vec::new(),
                    };
                    if !self.layout.has_menu && matches!(b, Btn::Select | Btn::Start) {
                        out.extend(self.menu_chord());
                    }
                    out
                }
                None => Vec::new(),
            },
            EV_ABS => match ev.code {
                ABS_HAT0X => self.steer(0, |p| p.hat[0] = ev.value.signum()),
                ABS_HAT0Y => self.steer(1, |p| p.hat[1] = ev.value.signum()),
                ABS_X | ABS_Y => {
                    let axis = usize::from(ev.code == ABS_Y);
                    match self.layout.stick[axis] {
                        Some(info) => {
                            self.steer(axis, |p| p.stick[axis] = info.tilt(ev.value, p.stick[axis]))
                        }
                        None => Vec::new(),
                    }
                }
                ABS_Z | ABS_RZ => {
                    let i = usize::from(ev.code == ABS_RZ);
                    let Some(info) = self.layout.triggers[i] else {
                        return Vec::new();
                    };
                    let b = [Btn::L2, Btn::R2][i];
                    match info.pulled(ev.value) {
                        true => self.press(b),
                        false => self.release(b),
                    }
                }
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    fn swapped(&self, b: Btn) -> Btn {
        if !self.swap.load(Ordering::Relaxed) {
            return b;
        }
        match b {
            Btn::A => Btn::B,
            Btn::B => Btn::A,
            Btn::X => Btn::Y,
            Btn::Y => Btn::X,
            other => other,
        }
    }

    /// On a controller without a Menu button, SELECT + START held together is Menu, until
    /// either is let go.
    fn menu_chord(&mut self) -> Vec<RawEvent> {
        let both = self.held.contains(&Btn::Select) && self.held.contains(&Btn::Start);
        match both {
            true => self.press(Btn::Menu),
            false => self.release(Btn::Menu),
        }
    }

    /// Let go of everything: the controller was pulled.
    pub fn release_all(&mut self) -> Vec<RawEvent> {
        self.pressed.clear();
        self.held.drain(..).map(RawEvent::Up).collect()
    }

    fn press(&mut self, b: Btn) -> Vec<RawEvent> {
        if self.held.contains(&b) {
            return Vec::new();
        }
        self.held.push(b);
        vec![RawEvent::Down(b)]
    }

    fn release(&mut self, b: Btn) -> Vec<RawEvent> {
        match self.held.iter().position(|h| *h == b) {
            Some(i) => {
                self.held.remove(i);
                vec![RawEvent::Up(b)]
            }
            None => Vec::new(),
        }
    }

    /// One direction axis changed: the d-pad's buttons, then the hat, then the stick, the
    /// first one pushed wins.
    fn steer(&mut self, axis: usize, change: impl FnOnce(&mut Pad)) -> Vec<RawEvent> {
        let way = |p: &Pad| {
            [p.keys[axis], p.hat[axis], p.stick[axis]]
                .into_iter()
                .find(|w| *w != 0)
                .unwrap_or(0)
        };
        let was = way(self);
        change(self);
        let now = way(self);
        if now == was {
            return Vec::new();
        }
        let ends = [[Btn::Left, Btn::Right], [Btn::Up, Btn::Down]][axis];
        let btn = |w: i32| ends[usize::from(w > 0)];
        let mut out = Vec::new();
        if was != 0 {
            out.extend(self.release(btn(was)));
        }
        if now != 0 {
            out.extend(self.press(btn(now)));
        }
        out
    }
}

/// Whether an input node is on the USB bus: its device's real path in sysfs runs through a
/// USB root hub (`usb1`, `usb2`...). The handheld's own buttons never do.
pub fn is_usb(sys: &Path, node: &Path) -> bool {
    let Some(name) = node.file_name() else {
        return false;
    };
    let root_hub = |c: std::path::Component| {
        c.as_os_str()
            .to_str()
            .and_then(|s| s.strip_prefix("usb"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    std::fs::canonicalize(sys.join(name).join("device")).is_ok_and(|p| p.components().any(root_hub))
}

fn keys_of(sys: &Path, node: &Path) -> String {
    node.file_name()
        .and_then(|n| std::fs::read_to_string(sys.join(n).join("device/capabilities/key")).ok())
        .unwrap_or_default()
}

/// The event nodes in `dev`, in order.
fn event_nodes(dev: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dev) else {
        return Vec::new();
    };
    let mut nodes: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("event"))
        })
        .collect();
    nodes.sort();
    nodes
}

/// Looks for controllers plugged in and reads them, off the frame loop.
pub struct Watcher {
    notices: Arc<Mutex<Vec<PadNotice>>>,
    swap: Arc<AtomicBool>,
}

impl Watcher {
    /// Start watching `dev` (with `sys` describing its nodes); a controller's buttons go to
    /// `queue`. The first look happens before this returns, so a controller plugged in at
    /// boot is read from the first frame.
    pub fn start(dev: &Path, sys: &Path, queue: Arc<Mutex<Vec<RawEvent>>>) -> Watcher {
        let notices: Arc<Mutex<Vec<PadNotice>>> = Arc::default();
        let open: Arc<Mutex<HashSet<PathBuf>>> = Arc::default();
        let swap: Arc<AtomicBool> = Arc::default();
        let scan = Scan {
            dev: dev.to_path_buf(),
            sys: sys.to_path_buf(),
            queue,
            notices: notices.clone(),
            open,
            swap: swap.clone(),
        };
        scan.once();
        let _ = std::thread::Builder::new()
            .name("slot-usb-pads".into())
            .spawn(move || loop {
                std::thread::sleep(SCAN_EVERY);
                scan.once();
            });
        Watcher { notices, swap }
    }

    /// Swap every controller's A/B and X/Y (or not); the built-in buttons never are.
    pub fn set_swap(&self, on: bool) {
        self.swap.store(on, Ordering::Relaxed);
    }

    /// Controllers that came or went since last asked.
    pub fn take_notices(&self) -> Vec<PadNotice> {
        std::mem::take(&mut *self.notices.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

struct Scan {
    dev: PathBuf,
    sys: PathBuf,
    queue: Arc<Mutex<Vec<RawEvent>>>,
    notices: Arc<Mutex<Vec<PadNotice>>>,
    open: Arc<Mutex<HashSet<PathBuf>>>,
    swap: Arc<AtomicBool>,
}

impl Scan {
    fn once(&self) {
        for node in event_nodes(&self.dev) {
            if self
                .open
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&node)
                || !is_usb(&self.sys, &node)
            {
                continue;
            }
            let keys = keys_of(&self.sys, &node);
            let name = device_name(&self.sys, &node);
            let Ok(file) = File::open(&node) else {
                continue;
            };
            let Some(layout) = Layout::new(&keys, |axis| abs_info(&file, axis)) else {
                continue;
            };
            eprintln!(
                "slot: usb pad {} ({name}): {:?}, key=[{}], stick {:?}, triggers {:?}",
                node.display(),
                layout.class,
                keys.trim(),
                layout.stick,
                layout.triggers
            );
            self.open
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(node.clone());
            push(&self.notices, PadNotice::Connected(name.clone()));
            let (queue, notices, open) =
                (self.queue.clone(), self.notices.clone(), self.open.clone());
            let pad = Pad::swapping(layout, self.swap.clone());
            let spawned = std::thread::Builder::new()
                .name("slot-usb-pad".into())
                .spawn(move || {
                    read_pad(file, pad, &queue);
                    eprintln!("slot: usb pad {} ({name}) unplugged", node.display());
                    open.lock().unwrap_or_else(|e| e.into_inner()).remove(&node);
                    push(&notices, PadNotice::Unplugged(name));
                });
            if let Err(e) = spawned {
                eprintln!("slot: usb pad: {e}");
            }
        }
    }
}

fn push<T>(list: &Mutex<Vec<T>>, item: T) {
    list.lock().unwrap_or_else(|e| e.into_inner()).push(item);
}

/// Read a controller until it's pulled (or the file ends), then let go of what it held.
pub fn read_pad(mut file: impl Read, mut pad: Pad, queue: &Mutex<Vec<RawEvent>>) {
    let mut buf = [0u8; EVENT_BYTES * 16];
    loop {
        let read = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        let events: Vec<RawEvent> = buf[..read]
            .chunks_exact(EVENT_BYTES)
            .filter_map(decode)
            .flat_map(|ev| pad.feed(ev))
            .collect();
        if !events.is_empty() {
            crate::latency::read();
            queue
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .extend(events);
        }
    }
    let left = pad.release_all();
    if !left.is_empty() {
        queue.lock().unwrap_or_else(|e| e.into_inner()).extend(left);
    }
}

/// An axis's range, by EVIOCGABS; none for a node without it.
fn abs_info(file: &File, axis: u16) -> Option<AbsInfo> {
    use std::os::unix::io::AsRawFd;
    // struct input_absinfo: value, minimum, maximum, fuzz, flat, resolution.
    let mut info = [0i32; 6];
    let size = std::mem::size_of_val(&info) as u64;
    let request = (2u64 << 30) | (size << 16) | ((b'E' as u64) << 8) | (0x40 + u64::from(axis));
    let got = unsafe { libc::ioctl(file.as_raw_fd(), request as _, info.as_mut_ptr()) };
    (got >= 0 && info[2] > info[1]).then_some(AbsInfo {
        value: info[0],
        min: info[1],
        max: info[2],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: u16, code: u16, value: i32) -> Ev {
        Ev { kind, code, value }
    }

    fn bytes(events: &[Ev]) -> Vec<u8> {
        let mut out = Vec::new();
        for e in events {
            out.extend([0u8; 16]);
            out.extend(e.kind.to_le_bytes());
            out.extend(e.code.to_le_bytes());
            out.extend(e.value.to_le_bytes());
        }
        out
    }

    /// An Xbox-style pad: BTN_SOUTH and on, a ±32768 stick, triggers 0..255 on Z and RZ.
    const XBOX_KEYS: &str = "7cdb000000000000 0 0 0 0";

    fn xbox() -> Layout {
        Layout::new(XBOX_KEYS, |axis| match axis {
            ABS_X | ABS_Y => Some(AbsInfo {
                value: 0,
                min: -32768,
                max: 32767,
            }),
            ABS_Z | ABS_RZ => Some(AbsInfo {
                value: 0,
                min: 0,
                max: 255,
            }),
            _ => None,
        })
        .unwrap()
    }

    #[test]
    fn face_buttons_go_by_position_as_on_a_gba() {
        let mut p = Pad::new(xbox());
        assert_eq!(
            p.feed(ev(EV_KEY, 0x131, 1)),
            [RawEvent::Down(Btn::A)],
            "east is A"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x130, 1)),
            [RawEvent::Down(Btn::B)],
            "south is B"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x133, 1)),
            [RawEvent::Down(Btn::X)],
            "north is X"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x134, 1)),
            [RawEvent::Down(Btn::Y)],
            "west is Y"
        );
        assert_eq!(p.feed(ev(EV_KEY, 0x13a, 1)), [RawEvent::Down(Btn::Select)]);
        assert_eq!(p.feed(ev(EV_KEY, 0x13b, 1)), [RawEvent::Down(Btn::Start)]);
        assert_eq!(
            p.feed(ev(EV_KEY, 0x13c, 1)),
            [RawEvent::Down(Btn::Menu)],
            "the guide button"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x131, 2)),
            [],
            "a key's repeat is nothing"
        );
        assert_eq!(p.feed(ev(EV_KEY, 0x131, 0)), [RawEvent::Up(Btn::A)]);
    }

    #[test]
    fn the_hat_the_dpad_and_the_stick_all_steer() {
        let mut p = Pad::new(xbox());
        assert_eq!(
            p.feed(ev(EV_ABS, ABS_HAT0X, -1)),
            [RawEvent::Down(Btn::Left)]
        );
        assert_eq!(
            p.feed(ev(EV_ABS, ABS_HAT0X, 1)),
            [RawEvent::Up(Btn::Left), RawEvent::Down(Btn::Right)]
        );
        assert_eq!(p.feed(ev(EV_ABS, ABS_HAT0X, 0)), [RawEvent::Up(Btn::Right)]);
        assert_eq!(
            p.feed(ev(EV_ABS, ABS_Y, -20000)),
            [RawEvent::Down(Btn::Up)],
            "half way up"
        );
        assert_eq!(
            p.feed(ev(EV_ABS, ABS_Y, -9000)),
            [],
            "held until under a quarter"
        );
        assert_eq!(p.feed(ev(EV_ABS, ABS_Y, -1000)), [RawEvent::Up(Btn::Up)]);
        assert_eq!(
            p.feed(ev(EV_ABS, ABS_Y, -9000)),
            [],
            "a quarter isn't enough to press"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x221, 1)),
            [RawEvent::Down(Btn::Down)],
            "d-pad buttons"
        );
        assert_eq!(p.feed(ev(EV_KEY, 0x221, 0)), [RawEvent::Up(Btn::Down)]);
    }

    #[test]
    fn analogue_triggers_press_l2_and_r2_half_way_in() {
        let mut p = Pad::new(xbox());
        assert_eq!(p.feed(ev(EV_ABS, ABS_Z, 100)), []);
        assert_eq!(p.feed(ev(EV_ABS, ABS_Z, 200)), [RawEvent::Down(Btn::L2)]);
        assert_eq!(p.feed(ev(EV_ABS, ABS_Z, 250)), [], "held once");
        assert_eq!(p.feed(ev(EV_ABS, ABS_RZ, 255)), [RawEvent::Down(Btn::R2)]);
        assert_eq!(p.feed(ev(EV_ABS, ABS_Z, 10)), [RawEvent::Up(Btn::L2)]);
    }

    #[test]
    fn a_right_stick_on_z_is_not_taken_for_a_trigger() {
        // A pad with digital L2/R2 and its right stick on Z/RZ, resting in the middle.
        let keys = "ffff000000000000 0 0 0 0";
        let l = Layout::new(keys, |axis| match axis {
            ABS_Z | ABS_RZ => Some(AbsInfo {
                value: 128,
                min: 0,
                max: 255,
            }),
            _ => None,
        })
        .unwrap();
        assert_eq!(l.triggers, [None, None]);
        let only_axes = "7cdb000000000000 0 0 0 0";
        let l = Layout::new(only_axes, |axis| match axis {
            ABS_Z | ABS_RZ => Some(AbsInfo {
                value: 128,
                min: 0,
                max: 255,
            }),
            _ => None,
        })
        .unwrap();
        assert_eq!(l.triggers, [None, None], "resting mid-way, it's a stick");
    }

    #[test]
    fn a_usb_snes_pad_is_read_in_its_joystick_order() {
        // BTN_TRIGGER..BTN_BASE6 only, its d-pad on ABS_X/ABS_Y from 0 to 255.
        let l = Layout::new("fff00000000 0 0 0 0", |axis| match axis {
            ABS_X | ABS_Y => Some(AbsInfo {
                value: 127,
                min: 0,
                max: 255,
            }),
            _ => None,
        })
        .unwrap();
        assert_eq!(l.class, Class::Joystick);
        let mut p = Pad::new(l);
        assert_eq!(p.feed(ev(EV_KEY, 0x121, 1)), [RawEvent::Down(Btn::A)]);
        assert_eq!(p.feed(ev(EV_KEY, 0x122, 1)), [RawEvent::Down(Btn::B)]);
        assert_eq!(p.feed(ev(EV_KEY, 0x129, 1)), [RawEvent::Down(Btn::Start)]);
        assert_eq!(p.feed(ev(EV_ABS, ABS_X, 0)), [RawEvent::Down(Btn::Left)]);
        assert_eq!(p.feed(ev(EV_ABS, ABS_X, 127)), [RawEvent::Up(Btn::Left)]);
        assert_eq!(p.feed(ev(EV_ABS, ABS_Y, 255)), [RawEvent::Down(Btn::Down)]);
    }

    #[test]
    fn without_a_menu_button_select_and_start_together_are_menu() {
        assert!(xbox().has_menu, "the guide button");
        let snes = Layout::new("3ff00000000 0 0 0 0", |_| None).unwrap();
        assert!(!snes.has_menu, "ten buttons, BTN_TRIGGER..BTN_BASE4");
        let mut p = Pad::new(snes);
        assert_eq!(p.feed(ev(EV_KEY, 0x128, 1)), [RawEvent::Down(Btn::Select)]);
        assert_eq!(
            p.feed(ev(EV_KEY, 0x129, 1)),
            [RawEvent::Down(Btn::Start), RawEvent::Down(Btn::Menu)]
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x128, 0)),
            [RawEvent::Up(Btn::Select), RawEvent::Up(Btn::Menu)]
        );
        assert_eq!(p.feed(ev(EV_KEY, 0x129, 0)), [RawEvent::Up(Btn::Start)]);
        let mut x = Pad::new(xbox());
        x.feed(ev(EV_KEY, 0x13a, 1));
        assert_eq!(
            x.feed(ev(EV_KEY, 0x13b, 1)),
            [RawEvent::Down(Btn::Start)],
            "it has one"
        );
    }

    #[test]
    fn the_swap_turns_a_b_and_x_y_round_and_lets_go_of_what_was_pressed() {
        let swap = Arc::new(AtomicBool::new(true));
        let mut p = Pad::swapping(xbox(), swap.clone());
        assert_eq!(
            p.feed(ev(EV_KEY, 0x130, 1)),
            [RawEvent::Down(Btn::A)],
            "south is A"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x131, 1)),
            [RawEvent::Down(Btn::B)],
            "east is B"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x133, 1)),
            [RawEvent::Down(Btn::Y)],
            "north is Y"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x134, 1)),
            [RawEvent::Down(Btn::X)],
            "west is X"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x13b, 1)),
            [RawEvent::Down(Btn::Start)],
            "the rest stay"
        );
        swap.store(false, Ordering::Relaxed);
        assert_eq!(
            p.feed(ev(EV_KEY, 0x130, 0)),
            [RawEvent::Up(Btn::A)],
            "turned off while held, the A it pressed is let go"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x131, 0)),
            [RawEvent::Up(Btn::B)],
            "and the B"
        );
        assert_eq!(
            p.feed(ev(EV_KEY, 0x130, 1)),
            [RawEvent::Down(Btn::B)],
            "south is B again"
        );
    }

    #[test]
    fn a_keyboard_or_mouse_is_not_a_controller() {
        assert!(Layout::new("ffff 0 0 0 0 0 0 0", |_| None).is_none());
        assert!(Layout::new("", |_| None).is_none());
    }

    #[test]
    fn pulling_the_controller_lets_go_of_what_it_held() {
        let queue = Mutex::new(Vec::new());
        let file = bytes(&[ev(EV_KEY, 0x131, 1), ev(EV_ABS, ABS_HAT0X, 1)]);
        read_pad(std::io::Cursor::new(file), Pad::new(xbox()), &queue);
        assert_eq!(
            queue.into_inner().unwrap(),
            [
                RawEvent::Down(Btn::A),
                RawEvent::Down(Btn::Right),
                RawEvent::Up(Btn::A),
                RawEvent::Up(Btn::Right)
            ]
        );
    }

    #[test]
    fn only_nodes_on_the_usb_bus_count() {
        let d = tempfile::tempdir().unwrap();
        let sys = d.path().join("sys");
        let devices = d.path().join("devices");
        let usb = devices.join("platform/soc/usbc0/usb1/1-1/input/input5");
        let gpio = devices.join("platform/soc/usbc0-keys/gpio-keys/input/input0");
        for (event, target) in [("event5", &usb), ("event0", &gpio)] {
            std::fs::create_dir_all(target).unwrap();
            std::fs::create_dir_all(sys.join(event)).unwrap();
            std::os::unix::fs::symlink(target, sys.join(event).join("device")).unwrap();
        }
        assert!(is_usb(&sys, Path::new("/dev/input/event5")));
        assert!(!is_usb(&sys, Path::new("/dev/input/event0")));
        assert!(!is_usb(&sys, Path::new("/dev/input/event9")), "gone");
    }
}
