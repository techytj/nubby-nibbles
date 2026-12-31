//! Game controllers: Xbox and PlayStation pads (and most other standard
//! gamepads). Every connected pad is merged into one state.
//!
//! - Linux: reads the kernel's gamepad events straight from /dev/input, so no
//!   extra libraries are needed. The kernel drivers (xpad, hid-playstation,
//!   hid-sony, hid-microsoft) already report the standard button codes.
//! - Windows and macOS: use the gilrs library (on Windows, Xbox pads through XInput / Windows
//!   Gaming Input, PlayStation pads through raw game controller support).

/// One frame of controller input. Directions combine the d-pad and left stick.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct PadState {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// A on Xbox, Cross on PlayStation
    pub south: bool,
    /// B / Circle
    pub east: bool,
    /// X / Square and Y / Triangle (either)
    pub face_other: bool,
    /// Start / Menu / Options
    pub start: bool,
    /// Back / View / Share / Create
    pub select: bool,
    /// LB / RB on Xbox, L1 / R1 on PlayStation (either)
    pub bumper: bool,
    /// the left / right stick clicked in (L3 / R3)
    pub l3: bool,
    pub r3: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brand {
    Xbox,
    PlayStation,
    Other,
}

/// Guess the controller family from its name, for the on-screen button labels.
pub fn brand_of(name: &str) -> Brand {
    let n = name.to_ascii_lowercase();
    if n.contains("xbox") || n.contains("x-box") || n.contains("microsoft") || n.contains("xinput") {
        Brand::Xbox
    } else if n.contains("sony") || n.contains("playstation") || n.contains("dualsense") || n.contains("dualshock") || n.contains("wireless controller") {
        Brand::PlayStation
    } else {
        Brand::Other
    }
}

/// How far the stick must be pushed (of full travel) to count as a direction.
pub const STICK_DEADZONE: f32 = 0.5;

/// Turn a stick position (-1..1, y down) into direction flags, dominant axis only.
pub fn stick_dirs(x: f32, y: f32) -> (bool, bool, bool, bool) {
    if x.abs() < STICK_DEADZONE && y.abs() < STICK_DEADZONE {
        return (false, false, false, false);
    }
    if x.abs() > y.abs() {
        (false, false, x < 0.0, x > 0.0)
    } else {
        (y < 0.0, y > 0.0, false, false)
    }
}

pub struct Pads {
    backend: Backend,
    pub now: PadState,
    pub prev: PadState,
    /// name of the first connected pad, if any
    pub name: Option<String>,
    /// a pretend pad name for screenshots of the controller hints
    pub demo_name: Option<String>,
}

impl Pads {
    pub fn new() -> Self {
        Pads { backend: Backend::new(), now: PadState::default(), prev: PadState::default(), name: None, demo_name: None }
    }

    /// A pad that reads nothing (used by the self-test and screenshots).
    pub fn none() -> Self {
        Pads { backend: Backend::disabled(), now: PadState::default(), prev: PadState::default(), name: None, demo_name: None }
    }

    /// Read the controllers once per frame.
    pub fn poll(&mut self) {
        self.prev = self.now;
        let (s, name) = self.backend.poll();
        self.now = s;
        self.name = name.or_else(|| self.demo_name.clone());
    }

    pub fn brand(&self) -> Option<Brand> {
        self.name.as_deref().map(brand_of)
    }
}

/// Buttons that went down this frame.
pub fn pressed(now: &PadState, prev: &PadState) -> PadState {
    PadState {
        up: now.up && !prev.up,
        down: now.down && !prev.down,
        left: now.left && !prev.left,
        right: now.right && !prev.right,
        south: now.south && !prev.south,
        east: now.east && !prev.east,
        face_other: now.face_other && !prev.face_other,
        start: now.start && !prev.start,
        select: now.select && !prev.select,
        bumper: now.bumper && !prev.bumper,
        l3: now.l3 && !prev.l3,
        r3: now.r3 && !prev.r3,
    }
}

// ---------------------------------------------------------------------------
// Linux: evdev
// ---------------------------------------------------------------------------
#[cfg(target_os = "linux")]
mod linux {
    use super::PadState;
    use std::fs::File;
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::AsRawFd;

    const O_NONBLOCK: i32 = 0o4000;
    const EV_KEY: u16 = 1;
    const EV_ABS: u16 = 3;
    const BTN_SOUTH: u16 = 0x130;
    const BTN_EAST: u16 = 0x131;
    const BTN_NORTH: u16 = 0x133;
    const BTN_WEST: u16 = 0x134;
    const BTN_SELECT: u16 = 0x13a;
    const BTN_TL: u16 = 0x136;
    const BTN_TR: u16 = 0x137;
    const BTN_START: u16 = 0x13b;
    const BTN_THUMBL: u16 = 0x13d;
    const BTN_THUMBR: u16 = 0x13e;
    const BTN_DPAD_UP: u16 = 0x220;
    const BTN_DPAD_DOWN: u16 = 0x221;
    const BTN_DPAD_LEFT: u16 = 0x222;
    const BTN_DPAD_RIGHT: u16 = 0x223;
    const ABS_X: u16 = 0x00;
    const ABS_Y: u16 = 0x01;
    const ABS_HAT0X: u16 = 0x10;
    const ABS_HAT0Y: u16 = 0x11;

    extern "C" {
        fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
    }

    /// EVIOCGABS(axis): read min/max of an absolute axis.
    fn abs_range(fd: i32, axis: u16) -> Option<(i32, i32)> {
        let mut info = [0i32; 6]; // value, min, max, fuzz, flat, resolution
        let req: std::ffi::c_ulong = 0x8018_4540 + axis as std::ffi::c_ulong;
        let r = unsafe { ioctl(fd, req, info.as_mut_ptr()) };
        if r < 0 || info[2] <= info[1] {
            None
        } else {
            Some((info[1], info[2]))
        }
    }

    struct Dev {
        event: String,
        file: File,
        name: String,
        /// (min, max) for ABS_X, ABS_Y, HAT0X, HAT0Y
        ranges: [(i32, i32); 4],
        axes: [f32; 4],
        keys: PadState,
        hat: (i32, i32),
        dpad: (bool, bool, bool, bool),
    }

    impl Dev {
        fn state(&self) -> PadState {
            let (su, sd, sl, sr) = super::stick_dirs(self.axes[0], self.axes[1]);
            let mut s = self.keys;
            s.up |= su || self.hat.1 < 0 || self.dpad.0;
            s.down |= sd || self.hat.1 > 0 || self.dpad.1;
            s.left |= sl || self.hat.0 < 0 || self.dpad.2;
            s.right |= sr || self.hat.0 > 0 || self.dpad.3;
            s
        }

        /// Drain pending events; false if the device went away.
        fn read(&mut self) -> bool {
            let mut buf = [0u8; 24 * 64];
            loop {
                match self.file.read(&mut buf) {
                    Ok(0) => return false,
                    Ok(n) => {
                        for ev in buf[..n - n % 24].chunks_exact(24) {
                            let ty = u16::from_ne_bytes([ev[16], ev[17]]);
                            let code = u16::from_ne_bytes([ev[18], ev[19]]);
                            let value = i32::from_ne_bytes([ev[20], ev[21], ev[22], ev[23]]);
                            self.apply(ty, code, value);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return true,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => return false,
                }
            }
        }

        fn apply(&mut self, ty: u16, code: u16, value: i32) {
            if ty == EV_KEY {
                let down = value != 0;
                match code {
                    BTN_SOUTH => self.keys.south = down,
                    BTN_EAST => self.keys.east = down,
                    BTN_NORTH | BTN_WEST => self.keys.face_other = down,
                    BTN_SELECT => self.keys.select = down,
                    BTN_TL | BTN_TR => self.keys.bumper = down,
                    BTN_START => self.keys.start = down,
                    BTN_THUMBL => self.keys.l3 = down,
                    BTN_THUMBR => self.keys.r3 = down,
                    BTN_DPAD_UP => self.dpad.0 = down,
                    BTN_DPAD_DOWN => self.dpad.1 = down,
                    BTN_DPAD_LEFT => self.dpad.2 = down,
                    BTN_DPAD_RIGHT => self.dpad.3 = down,
                    _ => {}
                }
            } else if ty == EV_ABS {
                let slot = match code {
                    ABS_X => 0,
                    ABS_Y => 1,
                    ABS_HAT0X => 2,
                    ABS_HAT0Y => 3,
                    _ => return,
                };
                let (lo, hi) = self.ranges[slot];
                let mid = (lo as f32 + hi as f32) / 2.0;
                let half = ((hi - lo) as f32 / 2.0).max(1.0);
                let v = ((value as f32 - mid) / half).clamp(-1.0, 1.0);
                self.axes[slot] = v;
                if slot == 2 {
                    self.hat.0 = if v < -0.5 { -1 } else if v > 0.5 { 1 } else { 0 };
                }
                if slot == 3 {
                    self.hat.1 = if v < -0.5 { -1 } else if v > 0.5 { 1 } else { 0 };
                }
            }
        }
    }

    /// Does this input device have gamepad buttons? (BTN_SOUTH in its key bitmap)
    fn is_gamepad(event: &str) -> bool {
        let Ok(caps) = std::fs::read_to_string(format!("/sys/class/input/{}/device/capabilities/key", event)) else {
            return false;
        };
        // space-separated hex words, most significant first, each one machine word
        let words: Vec<&str> = caps.split_whitespace().rev().collect();
        let bits = usize::BITS as usize;
        let b = BTN_SOUTH as usize;
        words.get(b / bits).and_then(|w| u64::from_str_radix(w, 16).ok()).map_or(false, |w| w >> (b % bits) & 1 == 1)
    }

    #[cfg(test)]
    #[test]
    fn stick_clicks_are_read() {
        let file = File::open("/dev/null").unwrap();
        let mut d = Dev { event: String::new(), file, name: String::new(), ranges: [(-1, 1); 4], axes: [0.0; 4], keys: PadState::default(), hat: (0, 0), dpad: (false, false, false, false) };
        d.apply(EV_KEY, 0x13e, 1);
        assert_eq!(d.state(), PadState { r3: true, ..PadState::default() });
        d.apply(EV_KEY, 0x13e, 0);
        d.apply(EV_KEY, 0x13d, 1);
        assert_eq!(d.state(), PadState { l3: true, ..PadState::default() });
    }

    pub struct Backend {
        devs: Vec<Dev>,
        scan_in: u32,
        enabled: bool,
    }

    impl Backend {
        pub fn new() -> Self {
            Backend { devs: Vec::new(), scan_in: 0, enabled: true }
        }
        pub fn disabled() -> Self {
            Backend { devs: Vec::new(), scan_in: 0, enabled: false }
        }

        fn scan(&mut self) {
            let Ok(rd) = std::fs::read_dir("/sys/class/input") else { return };
            for e in rd.flatten() {
                let event = e.file_name().to_string_lossy().to_string();
                if !event.starts_with("event") || self.devs.iter().any(|d| d.event == event) || !is_gamepad(&event) {
                    continue;
                }
                let Ok(file) = std::fs::OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(format!("/dev/input/{}", event)) else {
                    continue; // no permission or gone; try again on the next scan
                };
                let fd = file.as_raw_fd();
                let ranges = [ABS_X, ABS_Y, ABS_HAT0X, ABS_HAT0Y].map(|a| abs_range(fd, a).unwrap_or((-1, 1)));
                let name = std::fs::read_to_string(format!("/sys/class/input/{}/device/name", event)).unwrap_or_default().trim().to_string();
                self.devs.push(Dev { event, file, name, ranges, axes: [0.0; 4], keys: PadState::default(), hat: (0, 0), dpad: (false, false, false, false) });
            }
        }

        pub fn poll(&mut self) -> (PadState, Option<String>) {
            if !self.enabled {
                return (PadState::default(), None);
            }
            // look for newly plugged pads about twice a second
            if self.scan_in == 0 {
                self.scan();
                self.scan_in = 30;
            }
            self.scan_in -= 1;
            self.devs.retain_mut(|d| d.read());
            let mut s = PadState::default();
            for d in &self.devs {
                let t = d.state();
                s.up |= t.up;
                s.down |= t.down;
                s.left |= t.left;
                s.right |= t.right;
                s.south |= t.south;
                s.east |= t.east;
                s.face_other |= t.face_other;
                s.start |= t.start;
                s.select |= t.select;
                s.bumper |= t.bumper;
                s.l3 |= t.l3;
                s.r3 |= t.r3;
            }
            (s, self.devs.first().map(|d| d.name.clone()))
        }
    }
}

// ---------------------------------------------------------------------------
// Windows and macOS: gilrs
// ---------------------------------------------------------------------------
#[cfg(any(windows, target_os = "macos"))]
mod win {
    use super::PadState;
    use gilrs::{Axis, Button, Gilrs};

    pub struct Backend {
        g: Option<Gilrs>,
    }

    impl Backend {
        pub fn new() -> Self {
            Backend { g: Gilrs::new().ok() }
        }
        pub fn disabled() -> Self {
            Backend { g: None }
        }
        pub fn poll(&mut self) -> (PadState, Option<String>) {
            let Some(g) = self.g.as_mut() else { return (PadState::default(), None) };
            while g.next_event().is_some() {}
            let mut s = PadState::default();
            let mut name = None;
            for (_, pad) in g.gamepads() {
                if !pad.is_connected() {
                    continue;
                }
                if name.is_none() {
                    name = Some(pad.name().to_string());
                }
                // gilrs sticks are y-up
                let (su, sd, sl, sr) = super::stick_dirs(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
                s.up |= su || pad.is_pressed(Button::DPadUp);
                s.down |= sd || pad.is_pressed(Button::DPadDown);
                s.left |= sl || pad.is_pressed(Button::DPadLeft);
                s.right |= sr || pad.is_pressed(Button::DPadRight);
                s.south |= pad.is_pressed(Button::South);
                s.east |= pad.is_pressed(Button::East);
                s.face_other |= pad.is_pressed(Button::North) || pad.is_pressed(Button::West);
                s.start |= pad.is_pressed(Button::Start);
                s.select |= pad.is_pressed(Button::Select);
                s.bumper |= pad.is_pressed(Button::LeftTrigger) || pad.is_pressed(Button::RightTrigger);
                s.l3 |= pad.is_pressed(Button::LeftThumb);
                s.r3 |= pad.is_pressed(Button::RightThumb);
            }
            (s, name)
        }
    }
}

// ---------------------------------------------------------------------------
// anything else: no controllers
// ---------------------------------------------------------------------------
#[cfg(not(any(target_os = "linux", target_os = "macos", windows, target_os = "android")))]
mod other {
    use super::PadState;
    pub struct Backend;
    impl Backend {
        pub fn new() -> Self {
            Backend
        }
        pub fn disabled() -> Self {
            Backend
        }
        pub fn poll(&mut self) -> (PadState, Option<String>) {
            (PadState::default(), None)
        }
    }
}

#[cfg(target_os = "linux")]
use linux::Backend;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows, target_os = "android")))]
use other::Backend;
#[cfg(target_os = "android")]
use tv::Backend;

// ---------------------------------------------------------------------------
// Android TV: the Shield controller and remote, handed over by the activity
// (packaging/android/ShieldPad.java -> src/android.rs)
// ---------------------------------------------------------------------------
#[cfg(target_os = "android")]
mod tv {
    use super::PadState;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// the remote's Back key since the last frame (read with `take_back`)
    pub static BACK: AtomicBool = AtomicBool::new(false);

    pub struct Backend;
    impl Backend {
        pub fn new() -> Self {
            Backend
        }
        pub fn disabled() -> Self {
            Backend
        }
        pub fn poll(&mut self) -> (PadState, Option<String>) {
            let (p, h, _, back) = crate::android::take(0.35);
            if back {
                BACK.store(true, Ordering::Relaxed);
            }
            let (su, sd, sl, sr) = super::stick_dirs(h.lx, -h.ly);
            let s = PadState {
                up: h.dy > 0 || su,
                down: h.dy < 0 || sd,
                left: h.dx < 0 || sl,
                right: h.dx > 0 || sr,
                // (taps shorter than a frame still show for one frame, so they press)
                south: p.a || h.fire,
                east: p.b,
                face_other: p.x || p.y,
                start: p.start,
                select: p.back,
                bumper: p.lb || p.rb || p.lt || p.rt,
                l3: p.l3,
                r3: p.r3,
            };
            (s, Some("SHIELD CONTROLLER".into()))
        }
    }

    pub fn take_back() -> bool {
        BACK.swap(false, Ordering::Relaxed)
    }
}

/// Android TV: the remote's Back key was pressed since the last call.
#[cfg(target_os = "android")]
pub fn take_back() -> bool {
    tv::take_back()
}
#[cfg(any(windows, target_os = "macos"))]
use win::Backend;
