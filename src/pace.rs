//! Keeps TV boxes at full speed: watches the frame times while the new look is on, and if a
//! box can't keep up, steps down to lighter graphics, then to the Classic look (and then the
//! new one isn't offered there any more). PCs choose for themselves in Settings.
//!
//! Three looks at it: the graphics chip's name before anything is loaded (`too_weak`), a few
//! frames drawn behind the loading screen (`hopeless`), and then a watch kept over the first
//! minutes of play. Whatever comes of it is written down (settings.txt: newlook=yes or no,
//! and the chip it was decided on) and that's the end of it: it's never looked at again.

/// The verdict saved for this chip, if there is one.
pub fn saved(settings: &str, gpu: &str) -> Option<bool> {
    let v = settings.lines().find_map(|l| l.trim().strip_prefix("newlook="))?;
    let (yes, on) = v.split_once(' ').unwrap_or((v, ""));
    (on.trim() == gpu.trim()).then_some(yes == "yes")
}

/// Graphics chips known to be far too slow for the new look: those of streaming sticks and
/// cheap TV boxes, and PCs with no graphics driver at all.
pub fn too_weak(gpu: &str) -> bool {
    let g = gpu.to_ascii_lowercase();
    let number = |after: &str| -> Option<u32> {
        let rest = &g[g.find(after)? + after.len()..];
        rest.trim_start_matches(|c: char| !c.is_ascii_digit()).split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    if g.contains("mali") {
        // Mali-4xx, G31 (Chromecast with Google TV), G51, G52, G57, T7xx and T8xx
        return if g.contains("mali-g") { number("mali-g").is_some_and(|n| n <= 57) } else { g.contains("mali-t") || number("mali").is_some_and(|n| n < 500) };
    }
    if g.contains("powervr") {
        // the Rogue GE8xxx and GE9xxx of Fire TV sticks and the Google TV Streamer
        return g.contains(" ge8") || g.contains(" ge9") || g.contains("sgx") || g.contains("g6110");
    }
    if g.contains("adreno") {
        return number("adreno").is_some_and(|n| n < 600);
    }
    ["videocore", "v3d", "vivante", "llvmpipe", "softpipe", "swiftshader", "gdi generic", "microsoft basic render"].iter().any(|k| g.contains(k))
}

/// Frames this long are no TV's refresh rate: it's nowhere near keeping up.
const HOPELESS: f32 = 0.046;

/// Did hardly any of these frames come in under about 1/22 s?
pub fn hopeless(frames: &[f32]) -> bool {
    frames.len() >= 6 && frames.iter().filter(|&&t| t > HOPELESS).count() * 100 >= frames.len() * 80
}

/// How far down it's gone: 0 as made for TVs, 1 lighter, 2 Classic only.
pub struct Pace {
    pub step: u8,
    on: bool,
    n: u32,
    late: u32,
    awful: u32,
    /// seconds of play it has kept up for
    proved: f32,
    sum: f32,
    bad: u32,
    /// average frame time (ms) before the last step down, until it's been compared
    before: Option<f32>,
}

const FRAMES: u32 = 240;
/// Keeping up for this many seconds of play settles it.
const PROOF: f32 = 120.0;
/// (or this many seconds, if that's sooner)
const SECS: f32 = 4.0;
/// How soon it gives up on the new look when it's hopeless, and in how few frames.
const GIVE_UP: (f32, u32) = (2.5, 4);
/// A frame that missed its turn at 50 or 60 Hz.
const LATE: f32 = 0.0215;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verdict {
    Fine,
    /// go down a step
    Lighter,
    /// it made no difference (the TV itself runs at 24 or 30 Hz): go back up and stop looking
    Restore,
}

impl Pace {
    pub fn new(step: u8, on: bool) -> Pace {
        Pace { step: step.min(2), on: on && step < 2, n: 0, late: 0, awful: 0, proved: 0.0, sum: 0.0, bad: 0, before: None }
    }

    pub fn watching(&self) -> bool {
        self.on && self.step < 2
    }

    /// Has it been decided, one way or the other?
    pub fn settled(&self) -> bool {
        !self.on
    }

    /// Every frame. `steady` is false while a level opens, a menu changes, or it's paused.
    pub fn frame(&mut self, dt: f32, steady: bool) -> Verdict {
        // (a very long gap is somebody leaving the game and coming back)
        if !self.on || !steady || dt > 1.5 {
            return Verdict::Fine;
        }
        self.n += 1;
        self.sum += dt;
        self.late += (dt > LATE) as u32;
        self.awful += (dt > HOPELESS) as u32;
        if self.sum >= GIVE_UP.0 && self.n >= GIVE_UP.1 && self.awful * 100 >= self.n * 80 {
            // lighter graphics couldn't save this: Classic, now
            self.step = 2;
            self.on = false;
            return Verdict::Lighter;
        }
        if self.n < FRAMES && self.sum < SECS {
            return Verdict::Fine;
        }
        let (avg, slow, every) = (self.sum / self.n as f32 * 1000.0, self.late * 100 > self.n * 10, self.late * 100 > self.n * 92);
        let n = self.n;
        (self.n, self.late, self.awful, self.sum) = (0, 0, 0, 0.0);
        if let Some(b) = self.before.take() {
            // (every single frame late, and lighter graphics changed nothing)
            if every && avg > b * 0.93 {
                self.on = false;
                self.step -= 1;
                return Verdict::Restore;
            }
        }
        self.bad = if slow { self.bad + 1 } else { 0 };
        if !slow {
            self.proved += avg * n as f32 / 1000.0;
            // (that was the last look at it)
            self.on = self.proved < PROOF;
        }
        if self.bad < 2 {
            return Verdict::Fine;
        }
        self.bad = 0;
        self.step += 1;
        self.before = (self.step == 1).then_some(avg);
        self.on = self.step < 2;
        Verdict::Lighter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(p: &mut Pace, frames: u32, dt: impl Fn(u32) -> f32) -> Vec<Verdict> {
        (0..frames).map(|i| p.frame(dt(i), true)).filter(|v| *v != Verdict::Fine).collect()
    }

    #[test]
    fn a_fast_box_is_left_alone() {
        let mut p = Pace::new(0, true);
        // sixty a second with the odd hiccup
        assert!(run(&mut p, 20_000, |i| if i % 50 == 0 { 0.033 } else { 0.0167 }).is_empty());
        assert_eq!(p.step, 0);
    }

    #[test]
    fn a_slow_box_steps_down_until_it_keeps_up() {
        let mut p = Pace::new(0, true);
        assert_eq!(run(&mut p, FRAMES * 2, |i| if i % 3 == 0 { 0.033 } else { 0.0167 }), vec![Verdict::Lighter]);
        assert!(run(&mut p, FRAMES * 20, |_| 0.0167).is_empty());
        assert_eq!(p.step, 1);
        // and once more if it has to
        assert_eq!(run(&mut p, FRAMES * 2, |i| if i % 4 == 0 { 0.033 } else { 0.0167 }), vec![Verdict::Lighter]);
        assert_eq!(p.step, 2);
        assert!(run(&mut p, 5000, |_| 0.05).is_empty());
    }

    #[test]
    fn a_box_that_no_graphics_can_help_goes_classic() {
        let mut p = Pace::new(0, true);
        assert_eq!(run(&mut p, FRAMES * 8, |i| if i % 2 == 0 { 0.033 } else { 0.0167 }), vec![Verdict::Lighter, Verdict::Lighter]);
        assert_eq!(p.step, 2);
    }

    #[test]
    fn a_thirty_hertz_tv_keeps_its_picture() {
        let mut p = Pace::new(0, true);
        assert_eq!(run(&mut p, FRAMES * 8, |_| 0.0333), vec![Verdict::Lighter, Verdict::Restore]);
        assert_eq!(p.step, 0);
    }

    #[test]
    fn a_hopeless_box_goes_classic_within_seconds() {
        for ms in [50.0f32, 90.0, 200.0, 400.0, 900.0] {
            let mut p = Pace::new(0, true);
            let mut t = 0.0;
            while p.step < 2 {
                p.frame(ms / 1000.0, true);
                t += ms / 1000.0;
                assert!(t < 7.0, "{ms} ms a frame and still trying after {t} s");
            }
        }
        // one long hitch isn't that
        let mut p = Pace::new(0, true);
        assert!(run(&mut p, 5000, |i| if i % 400 == 0 { 0.9 } else { 0.0167 }).is_empty());
        assert!(hopeless(&[0.2; 12]) && !hopeless(&[0.017; 12]) && !hopeless(&[0.034; 12]));
    }

    #[test]
    fn its_decided_once_and_for_all() {
        let mut p = Pace::new(0, true);
        run(&mut p, (PROOF / 0.0167) as u32 + 300, |_| 0.0167);
        assert!(p.settled() && p.step == 0);
        // whatever happens after that
        assert!(run(&mut p, 5000, |_| 0.2).is_empty());
        assert_eq!(saved("music=3\nnewlook=no Mali-G31\nlook=new\n", "Mali-G31"), Some(false));
        assert_eq!(saved("newlook=yes NVIDIA Tegra", "NVIDIA Tegra"), Some(true));
        // (a PC with a new graphics card is another machine)
        assert_eq!(saved("newlook=no llvmpipe", "AMD Radeon"), None);
        assert_eq!(saved("pace=0\n", "Mali-G31"), None);
    }

    #[test]
    fn weak_chips_are_known_by_name() {
        for g in ["Mali-G31", "Mali-G31 MP2", "Mali-450 MP", "Mali-T860", "Mali-G52 MC2", "Mali-G57", "PowerVR Rogue GE8300", "PowerVR Rogue GE9215", "Adreno (TM) 506", "llvmpipe (LLVM 21.1, 256 bits)", "GDI Generic"] {
            assert!(too_weak(g), "{g}");
        }
        for g in ["NVIDIA Tegra", "NVIDIA GeForce RTX 3080/PCIe/SSE2", "Mali-G78", "Mali-G610", "Adreno (TM) 740", "AMD Radeon Graphics (radeonsi)", "Mesa Intel(R) UHD Graphics 620", "Apple M1", ""] {
            assert!(!too_weak(g), "{g}");
        }
    }

    #[test]
    fn a_pc_is_never_touched() {
        let mut p = Pace::new(0, false);
        assert!(run(&mut p, 5000, |_| 0.05).is_empty());
    }
}
