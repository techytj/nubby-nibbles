//! Keeps TV boxes at full speed: watches the frame times while the new look is on, and if a
//! box can't keep up, steps down to lighter graphics, then to the Classic look (and then the
//! new one isn't offered there any more). PCs choose for themselves in Settings.

/// How far down it's gone: 0 as made for TVs, 1 lighter, 2 Classic only.
pub struct Pace {
    pub step: u8,
    on: bool,
    n: u32,
    late: u32,
    sum: f32,
    bad: u32,
    /// average frame time (ms) before the last step down, until it's been compared
    before: Option<f32>,
}

const FRAMES: u32 = 240;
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
        Pace { step: step.min(2), on: on && step < 2, n: 0, late: 0, sum: 0.0, bad: 0, before: None }
    }

    /// Every frame. `steady` is false while a level opens, a menu changes, or it's paused.
    pub fn frame(&mut self, dt: f32, steady: bool) -> Verdict {
        // (a long gap is somebody leaving the game and coming back)
        if !self.on || !steady || dt > 0.25 {
            return Verdict::Fine;
        }
        self.n += 1;
        self.sum += dt;
        self.late += (dt > LATE) as u32;
        if self.n < FRAMES {
            return Verdict::Fine;
        }
        let (avg, slow, every) = (self.sum / self.n as f32 * 1000.0, self.late * 100 > self.n * 10, self.late * 100 > self.n * 92);
        (self.n, self.late, self.sum) = (0, 0, 0.0);
        if let Some(b) = self.before.take() {
            // (every single frame late, and lighter graphics changed nothing)
            if every && avg > b * 0.93 {
                self.on = false;
                self.step -= 1;
                return Verdict::Restore;
            }
        }
        self.bad = if slow { self.bad + 1 } else { 0 };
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
    fn a_pc_is_never_touched() {
        let mut p = Pace::new(0, false);
        assert!(run(&mut p, 5000, |_| 0.05).is_empty());
    }
}
