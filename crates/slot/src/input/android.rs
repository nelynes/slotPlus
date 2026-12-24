use slot_input::{Btn, InputSource, Millis, RawEvent};

const KEYCODE_BACK: i32 = 4;
const SOURCE_CLASS_JOYSTICK: u32 = 0x10;
const SOURCE_GAMEPAD: u32 = 0x401;
const PRESSED: f32 = 0.5;

pub fn android_btn(keycode: i32) -> Option<Btn> {
    Some(match keycode {
        19 => Btn::Up,
        20 => Btn::Down,
        21 => Btn::Left,
        22 => Btn::Right,
        96 => Btn::A,
        97 | KEYCODE_BACK => Btn::B,
        99 => Btn::X,
        100 => Btn::Y,
        102 => Btn::L1,
        103 => Btn::R1,
        104 => Btn::L2,
        105 => Btn::R2,
        108 => Btn::Start,
        109 => Btn::Select,
        110 => Btn::Menu,
        24 => Btn::VolUp,
        25 => Btn::VolDown,
        _ => return None,
    })
}

/// The One35's own buttons, as the ones slot knows, with it `turned` clockwise for a sideways game
/// or held level. Its extra shoulders sit in the middle of its top edge (C) and its bottom edge (Z).
/// Turned, they are the right and the left shoulder; held level, the top one is MENU, which it
/// lacks. A click of its stick (THUMBL) and its back button are MENU either way, though Android may
/// take a hold of the back button to go home. Its right-hand D-pad needs nothing, as it sends the
/// D-pad's own keys. The left one is a hat.
pub fn one35_key(keycode: i32, turned: bool) -> i32 {
    match keycode {
        KEYCODE_BACK | 106 => 110,
        98 if turned => 103,
        98 => 110,
        101 => 102,
        other => other,
    }
}

/// Android's own keys (Home, Power, Mute, Recents), which slot never sees or leaves alone.
const SYSTEM_KEYS: [i32; 4] = [3, 26, 164, 187];

/// Whether a key is worth a line in the log: a handheld's button slot has no use for yet.
pub fn unknown(keycode: i32) -> bool {
    android_btn(keycode).is_none() && !SYSTEM_KEYS.contains(&keycode)
}

pub fn consumes(keycode: i32) -> bool {
    android_btn(keycode).is_some()
}

pub fn takes_motion(source: u32) -> bool {
    source & SOURCE_CLASS_JOYSTICK != 0 || source & SOURCE_GAMEPAD == SOURCE_GAMEPAD
}

pub struct AndroidKeys {
    queue: Vec<RawEvent>,
    held: Vec<Btn>,
    axis_held: [Option<Btn>; 2],
    /// What the One35's top shoulder went down as, for it to go up as the same.
    top: Option<i32>,
    stick: bool,
    resumed: bool,
    focused: bool,
    closed: bool,
}

impl Default for AndroidKeys {
    fn default() -> Self {
        AndroidKeys {
            queue: Vec::new(),
            held: Vec::new(),
            axis_held: [None; 2],
            top: None,
            stick: false,
            resumed: true,
            focused: true,
            closed: false,
        }
    }
}

impl AndroidKeys {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(&mut self, keycode: i32, down: bool, repeat: i32) {
        let Some(btn) = android_btn(keycode) else {
            return;
        };
        match down {
            true if repeat > 0 || self.held.contains(&btn) => {}
            true => {
                self.held.push(btn);
                self.queue.push(RawEvent::Down(btn));
            }
            false => {
                self.held.retain(|b| *b != btn);
                self.queue.push(RawEvent::Up(btn));
            }
        }
    }

    /// `one35_key` for a key going down or up. The top shoulder goes up as what it went down as, even
    /// when the game has been turned or left in between.
    pub fn one35(&mut self, keycode: i32, down: bool, turned: bool) -> i32 {
        let code = one35_key(keycode, turned);
        match (keycode, down) {
            (98, true) => *self.top.get_or_insert(code),
            (98, false) => self.top.take().unwrap_or(code),
            _ => code,
        }
    }

    pub fn axes(&mut self, hat_x: f32, hat_y: f32, stick_x: f32, stick_y: f32) {
        let (x, y) = match self.stick {
            true if hat_x == 0.0 && hat_y == 0.0 => (stick_x, stick_y),
            _ => (hat_x, hat_y),
        };
        self.axis(0, x, Btn::Left, Btn::Right);
        self.axis(1, y, Btn::Up, Btn::Down);
    }

    fn axis(&mut self, index: usize, value: f32, low: Btn, high: Btn) {
        let now = match value {
            v if v <= -PRESSED => Some(low),
            v if v >= PRESSED => Some(high),
            _ => None,
        };
        let was = self.axis_held[index];
        if now == was {
            return;
        }
        if let Some(btn) = was {
            self.queue.push(RawEvent::Up(btn));
        }
        if let Some(btn) = now {
            self.queue.push(RawEvent::Down(btn));
        }
        self.axis_held[index] = now;
    }

    pub fn steer_with_stick(&mut self, on: bool) {
        self.stick = on;
    }

    pub fn set_resumed(&mut self, on: bool) {
        self.resumed = on;
        self.sync_lid();
    }

    pub fn set_focused(&mut self, on: bool) {
        self.focused = on;
        self.sync_lid();
    }

    fn sync_lid(&mut self) {
        let closed = !(self.resumed && self.focused);
        if closed == self.closed {
            return;
        }
        self.closed = closed;
        if !closed {
            self.queue.push(RawEvent::Up(Btn::Lid));
            return;
        }
        let released = self
            .held
            .drain(..)
            .chain(self.axis_held.iter_mut().filter_map(Option::take));
        self.queue.extend(released.map(RawEvent::Up));
        self.queue.push(RawEvent::Down(Btn::Lid));
    }
}

impl InputSource for AndroidKeys {
    fn poll(&mut self, _now: Millis) -> Vec<RawEvent> {
        std::mem::take(&mut self.queue)
    }
}
