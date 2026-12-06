//! Anthemic rock cues, synthesised from scratch: overdriven power chords,
//! a punchy drum kit, a bass line and a heroic brass lead. All melodies and
//! patterns here are original; they aim for the feel of an 80s underdog
//! training montage, not any particular song.
//!
//! - `power_up`: Nubby eats a power pill (chord hit, cymbal, rising horns)
//! - `chase_loop`: the music while the power pill is active (seamless loop)
//! - `chaser_hit(k)`: eating the 1st/2nd/3rd chaser, rising each time
//! - `award`: all four chasers caught on one power pill (a big finish)

use std::f32::consts::TAU;

pub const SR: f32 = 22050.0;

fn note(m: f32) -> f32 {
    440.0 * 2f32.powf((m - 69.0) / 12.0)
}

fn saw(ph: f32) -> f32 {
    2.0 * ph.fract() - 1.0
}

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Add `src` into `dst` starting at second `at`. With `wrap`, anything past
/// the end continues from the start (so loops have no cut-off tails).
fn mix(dst: &mut [f32], at: f32, src: &[f32], gain: f32, wrap: bool) {
    let n = dst.len();
    let start = (at * SR) as usize;
    for (i, s) in src.iter().enumerate() {
        let j = start + i;
        if j < n {
            dst[j] += s * gain;
        } else if wrap {
            dst[j % n] += s * gain;
        } else {
            break;
        }
    }
}

fn buffer(secs: f32) -> Vec<f32> {
    vec![0.0; (secs * SR) as usize]
}

/// Overdriven guitar power chord (root, fifth, octave, two detuned strings
/// each). `mute` gives a short palm-muted chug, otherwise it rings out.
fn power_chord(root: f32, secs: f32, mute: bool) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let mut out = Vec::with_capacity(n);
    let freqs = [note(root), note(root + 7.0), note(root + 12.0)];
    let mut ph = [0.0f32; 6];
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    let cut = if mute { 0.16 } else { 0.32 };
    for i in 0..n {
        let t = i as f32 / SR;
        let mut x = 0.0;
        for (k, f) in freqs.iter().enumerate() {
            for d in 0..2 {
                let det = if d == 0 { 0.997 } else { 1.003 };
                let idx = k * 2 + d;
                ph[idx] += f * det / SR;
                x += saw(ph[idx]) * if k == 2 { 0.6 } else { 1.0 };
            }
        }
        let x = (x * 0.9).tanh();
        lp += cut * (x - lp);
        lp2 += cut * (lp - lp2);
        let env = if mute {
            (t * 600.0).min(1.0) * (-t * 26.0).exp()
        } else {
            (t * 400.0).min(1.0) * (0.55 * (-t * 1.4).exp() + 0.45 * (-t * 5.0).exp())
        };
        // fade the very end so short renders never click
        let tail = ((secs - t) * 80.0).clamp(0.0, 1.0);
        out.push(lp2 * env * tail);
    }
    out
}

fn kick() -> Vec<f32> {
    let n = (0.38 * SR) as usize;
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            ph += (48.0 + 120.0 * (-t * 28.0).exp()) / SR;
            let click = if t < 0.004 { 0.4 * (1.0 - t / 0.004) } else { 0.0 };
            ((ph * TAU).sin() * (-t * 8.0).exp() + click) * 0.9
        })
        .collect()
}

fn snare(seed: u32) -> Vec<f32> {
    let n = (0.26 * SR) as usize;
    let mut nz = Noise(seed);
    let mut lp = 0.0f32;
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let w = nz.next();
            lp += 0.35 * (w - lp);
            let bright = w - lp; // high-passed noise
            ph += 185.0 / SR;
            bright * (-t * 16.0).exp() * 0.75 + (ph * TAU).sin() * (-t * 30.0).exp() * 0.45
        })
        .collect()
}

fn hat(seed: u32, open: bool) -> Vec<f32> {
    let secs = if open { 0.3 } else { 0.06 };
    let n = (secs * SR) as usize;
    let mut nz = Noise(seed);
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let w = nz.next();
            lp += 0.6 * (w - lp);
            (w - lp) * (-t * if open { 12.0 } else { 70.0 }).exp() * 0.5
        })
        .collect()
}

fn crash(seed: u32, secs: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let mut nz = Noise(seed);
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let w = nz.next();
            lp += 0.45 * (w - lp);
            let shimmer = 1.0 + 0.15 * (t * 37.0).sin();
            (w - lp) * (-t * 2.2).exp() * shimmer * (t * 300.0).min(1.0) * 0.55
        })
        .collect()
}

/// Bass guitar note: rounded saw, plucked.
fn bass(m: f32, secs: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let f = note(m);
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            ph += f / SR;
            let x = saw(ph) * 0.6 + (ph * TAU).sin() * 0.6;
            lp += 0.12 * (x - lp);
            let tail = ((secs - t) * 60.0).clamp(0.0, 1.0);
            lp * (t * 500.0).min(1.0) * (-t * 3.0).exp() * tail
        })
        .collect()
}

/// Brass section: two detuned saws through a filter that opens with the
/// attack, with vibrato on held notes.
fn brass(m: f32, secs: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let f = note(m);
    let mut ph = [0.0f32; 3];
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let vib = if t > 0.18 { 1.0 + 0.006 * ((t - 0.18) * 5.5 * TAU).sin() * ((t - 0.18) * 4.0).min(1.0) } else { 1.0 };
            let mut x = 0.0;
            for (k, det) in [0.996f32, 1.0, 1.004].iter().enumerate() {
                ph[k] += f * det * vib / SR;
                x += saw(ph[k]);
            }
            let att = (t / 0.05).min(1.0);
            let rel = ((secs - t) / 0.08).clamp(0.0, 1.0);
            let env = att * rel * (0.75 + 0.25 * (-t * 3.0).exp());
            let cut = 0.06 + 0.22 * att * (0.6 + 0.4 * (-t * 2.0).exp());
            lp += cut * (x / 3.0 - lp);
            lp2 += cut * (lp - lp2);
            lp2 * env
        })
        .collect()
}

/// One-shot cues end with a short fade so they never click.
fn finish(mut v: Vec<f32>) -> Vec<f32> {
    let n = v.len();
    let fade = ((0.03 * SR) as usize).min(n / 2);
    for i in 0..fade {
        v[n - 1 - i] *= i as f32 / fade as f32;
    }
    v
}

/// Gentle limiter so stacked parts stay loud but never harsh.
fn master(mut v: Vec<f32>, drive: f32) -> Vec<f32> {
    for s in v.iter_mut() {
        *s = (*s * drive).tanh() * 0.85;
    }
    v
}

/// Nubby eats a power pill: a big ringing chord with kick and cymbal, and
/// the horns rising into a held note.
pub fn power_up() -> Vec<f32> {
    let secs = 1.35;
    let mut b = buffer(secs);
    mix(&mut b, 0.0, &kick(), 0.9, false);
    mix(&mut b, 0.0, &crash(7, 1.3), 0.45, false);
    mix(&mut b, 0.0, &power_chord(40.0, 1.3, false), 0.5, false);
    mix(&mut b, 0.0, &bass(28.0, 1.2), 0.45, false);
    for (k, (m, at, len)) in [(71.0, 0.02, 0.12), (76.0, 0.13, 0.12), (79.0, 0.24, 0.12), (83.0, 0.35, 0.9)].iter().enumerate() {
        mix(&mut b, *at, &brass(*m, *len), 0.42, false);
        if k == 3 {
            mix(&mut b, *at, &brass(*m - 12.0, *len), 0.25, false);
        }
    }
    finish(master(b, 1.4))
}

/// While the power pill is active: a driving four-bar rock loop at 138 BPM
/// (E minor, chords Em - C - D - B) with chugging guitar, drums, bass and a
/// heroic horn line. Tails wrap round so the loop is seamless.
pub fn chase_loop() -> Vec<f32> {
    let beat = 60.0 / 138.0;
    let e8 = beat / 2.0;
    let bars = 4;
    let secs = beat * 4.0 * bars as f32;
    let mut b = buffer(secs);
    let roots = [40.0, 36.0, 38.0, 35.0]; // E2, C2, D2, B1
    let chord_roots = [40.0, 48.0, 50.0, 47.0]; // guitar voicings
    let mut seed = 11u32;
    for bar in 0..bars {
        let t0 = bar as f32 * beat * 4.0;
        let cr = chord_roots[bar];
        for e in 0..8 {
            let t = t0 + e as f32 * e8;
            // guitar: ring the chord on the downbeat and the "and" of 3, chug the rest
            match e {
                0 => mix(&mut b, t, &power_chord(cr, e8 * 2.0, false), 0.34, true),
                5 => mix(&mut b, t, &power_chord(cr, e8 * 1.5, false), 0.26, true),
                1 | 6 => {}
                _ => mix(&mut b, t, &power_chord(cr, e8 * 0.9, true), 0.30, true),
            }
            // drums
            if e == 0 || e == 3 || e == 4 {
                mix(&mut b, t, &kick(), 0.75, true);
            }
            if e == 2 || e == 6 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                mix(&mut b, t, &snare(seed | 1), 0.42, true);
            }
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            mix(&mut b, t, &hat(seed | 1, e == 7 && bar == 3), if e % 2 == 0 { 0.12 } else { 0.08 }, true);
            // bass: root eighths, octave jump on the last eighth
            let m = roots[bar] + if e == 7 { 12.0 } else { 0.0 };
            mix(&mut b, t, &bass(m, e8 * 0.95), 0.32, true);
        }
        if bar == 0 {
            mix(&mut b, t0, &crash(3, 1.6), 0.28, true);
        }
    }
    // the horn line (bar, eighth, note, length in eighths)
    let lead: [(usize, usize, f32, f32); 12] = [
        (0, 0, 71.0, 3.0),
        (0, 3, 76.0, 3.0),
        (0, 6, 79.0, 2.0),
        (1, 0, 79.0, 3.0),
        (1, 3, 76.0, 2.0),
        (1, 5, 72.0, 3.0),
        (2, 0, 74.0, 2.0),
        (2, 2, 78.0, 2.0),
        (2, 4, 81.0, 4.0),
        (3, 0, 78.0, 4.0),
        (3, 4, 75.0, 2.0),
        (3, 6, 78.0, 2.0),
    ];
    for (bar, e, m, len) in lead {
        let t = bar as f32 * beat * 4.0 + e as f32 * e8;
        let s = brass(m, len * e8 * 0.95);
        mix(&mut b, t, &s, 0.24, true);
        mix(&mut b, t, &brass(m - 12.0, len * e8 * 0.95), 0.10, true);
    }
    master(b, 1.25)
}

/// Eating a chaser: a chord stab with kick and snare and a horn blast; `k`
/// (0, 1, 2) raises the pitch for each chaser caught on the same pill.
pub fn chaser_hit(k: usize) -> Vec<f32> {
    let lift = [0.0, 3.0, 5.0, 7.0][k.min(3)];
    let secs = 0.62;
    let mut b = buffer(secs);
    mix(&mut b, 0.0, &kick(), 0.8, false);
    mix(&mut b, 0.0, &snare(91 + k as u32), 0.45, false);
    mix(&mut b, 0.0, &power_chord(40.0 + lift, 0.6, false), 0.45, false);
    mix(&mut b, 0.0, &brass(76.0 + lift, 0.12), 0.35, false);
    mix(&mut b, 0.1, &brass(83.0 + lift, 0.48), 0.42, false);
    mix(&mut b, 0.1, &brass(71.0 + lift, 0.48), 0.22, false);
    finish(master(b, 1.4))
}

/// All four chasers caught on one power pill: a victory fanfare. Horns
/// climb to a held note, the band hits C - D - E (a rising "we made it"
/// cadence) under a drum fill and a cymbal crash, then a shimmering finish.
pub fn award() -> Vec<f32> {
    let secs = 3.9;
    let mut b = buffer(secs);
    // pickup fanfare
    mix(&mut b, 0.0, &kick(), 0.85, false);
    mix(&mut b, 0.0, &crash(5, 1.0), 0.35, false);
    for (m, at, len) in [(71.0, 0.0, 0.13), (76.0, 0.14, 0.13), (80.0, 0.28, 0.13), (83.0, 0.42, 0.42)] {
        mix(&mut b, at, &brass(m, len), 0.42, false);
        mix(&mut b, at, &brass(m - 12.0, len), 0.2, false);
    }
    mix(&mut b, 0.0, &power_chord(40.0, 0.85, false), 0.32, false);
    // the climb: C, D (with snare pushes) ...
    for (i, (root, horn)) in [(48.0, 84.0), (50.0, 86.0)].iter().enumerate() {
        let t = 0.9 + i as f32 * 0.45;
        mix(&mut b, t, &kick(), 0.8, false);
        mix(&mut b, t, &snare(31 + i as u32), 0.4, false);
        mix(&mut b, t, &power_chord(*root, 0.45, false), 0.42, false);
        mix(&mut b, t, &bass(*root - 12.0, 0.43), 0.4, false);
        mix(&mut b, t, &brass(*horn, 0.42), 0.36, false);
        mix(&mut b, t, &brass(*horn - 8.0, 0.42), 0.2, false);
    }
    // ... a quick snare fill ...
    for k in 0..6 {
        let t = 1.8 + k as f32 * 0.05;
        mix(&mut b, t, &snare(51 + k), 0.18 + 0.05 * k as f32, false);
    }
    // ... and land on E with everything
    let land = 2.1;
    mix(&mut b, land, &kick(), 1.0, false);
    mix(&mut b, land, &crash(9, 1.8), 0.55, false);
    mix(&mut b, land, &power_chord(52.0, 1.75, false), 0.5, false);
    mix(&mut b, land, &power_chord(40.0, 1.75, false), 0.3, false);
    mix(&mut b, land, &bass(28.0, 1.7), 0.5, false);
    for (m, g) in [(88.0, 0.36), (83.0, 0.24), (80.0, 0.2), (76.0, 0.2)] {
        mix(&mut b, land, &brass(m, 1.7), g, false);
    }
    // sparkle on top
    let n = (1.7 * SR) as usize;
    let bells: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let mut s = 0.0;
            for (k, m) in [100.0f32, 104.0, 107.0, 112.0].iter().enumerate() {
                let start = k as f32 * 0.09;
                if t >= start {
                    let tt = t - start;
                    s += (note(*m) * tt * TAU).sin() * (-tt * 3.5).exp();
                }
            }
            s * 0.12
        })
        .collect();
    mix(&mut b, land + 0.05, &bells, 1.0, false);
    // fade out the last moment
    let total = b.len();
    let fade = (0.25 * SR) as usize;
    for i in 0..fade {
        b[total - 1 - i] *= i as f32 / fade as f32;
    }
    finish(master(b, 1.3))
}

// ---------------------------------------------------------------------------
// The rest of the rock theme: every game sound redone with the same band
// (guitar, drums, bass, horns, plus a singing lead guitar for licks).
// ---------------------------------------------------------------------------

/// Scale so the loudest sample sits at `peak`.
fn normalize(mut v: Vec<f32>, peak: f32) -> Vec<f32> {
    let m = v.iter().fold(0.0f32, |a, s| a.max(s.abs()));
    if m > 1e-6 {
        for s in v.iter_mut() {
            *s *= peak / m;
        }
    }
    v
}

/// Singing overdriven lead guitar. `bend(t)` gives the pitch offset in
/// semitones over time (slides, dive bombs); held notes get vibrato.
fn lead(m: f32, secs: f32, bend: impl Fn(f32) -> f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let mut ph = [0.0f32; 2];
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let vib = if t > 0.15 { 0.25 * ((t - 0.15) * 6.0 * TAU).sin() * ((t - 0.15) * 5.0).min(1.0) } else { 0.0 };
            let f = note(m + bend(t) + vib);
            ph[0] += f / SR;
            ph[1] += f * 1.004 / SR;
            let x = ((saw(ph[0]) + saw(ph[1]) * 0.7) * 2.2).tanh();
            lp += 0.28 * (x - lp);
            lp2 += 0.28 * (lp - lp2);
            let env = (t * 500.0).min(1.0) * (0.7 + 0.3 * (-t * 4.0).exp());
            let tail = ((secs - t) / 0.04).clamp(0.0, 1.0);
            lp2 * env * tail * 0.6
        })
        .collect()
}

/// Dot chomp: the arcade chomp's two pitch glides (560 -> 340 Hz falling,
/// 340 -> 560 Hz rising, over 0.085 s) played as a plucked electric-acoustic
/// guitar string: a pick click, bright harmonics that fade faster than the
/// fundamental, a touch of pickup drive and a short ring at the end.
pub fn rock_chomp(k: usize) -> Vec<f32> {
    let glide = 0.085;
    let secs = 0.11;
    let n = (secs * SR) as usize;
    let freq = |t: f32| {
        let t = t.min(glide);
        if k == 0 {
            560.0 - 2600.0 * t
        } else {
            340.0 + 2600.0 * t
        }
    };
    let mut ph = 0.0f32;
    let mut nz = Noise(131 + k as u32);
    let mut nlp = 0.0f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SR;
        ph += freq(t) / SR;
        // string: harmonics 1..8, higher ones brighter at the pick and dying sooner
        let mut x = 0.0;
        for h in 1..=8 {
            let hf = h as f32;
            let amp = 1.0 / hf.powf(0.9) * (-t * (6.0 + 9.0 * hf)).exp();
            x += (ph * hf * TAU).sin() * amp;
        }
        // piezo/pickup bite
        let x = (x * 1.4).tanh();
        // the pick itself: a tiny bright noise click
        let w = nz.next();
        nlp += 0.5 * (w - nlp);
        let pick = (w - nlp) * (-t * 900.0).exp() * 0.6;
        let env = (t * 600.0).min(1.0) * (-t * 13.0).exp();
        out.push(x * env + pick);
    }
    finish(normalize(out, 0.6))
}

/// Background drive while dots remain: a one-bar chugging groove that gets
/// faster and more tense (k = 0..3) as the maze empties. Seamless loop.
pub fn rock_siren(k: usize) -> Vec<f32> {
    let bpm = 112.0 + 9.0 * k as f32;
    let beat = 60.0 / bpm;
    let e8 = beat / 2.0;
    let secs = beat * 4.0;
    let mut b = buffer(secs);
    // the riff note on each eighth climbs in tension with k
    let riffs: [[f32; 8]; 4] = [
        [40., 40., 40., 40., 40., 40., 40., 40.],
        [40., 40., 40., 40., 40., 40., 43., 43.],
        [40., 40., 41., 40., 40., 40., 43., 42.],
        [40., 41., 40., 43., 40., 41., 45., 43.],
    ];
    let mut seed = 21u32 + k as u32;
    for e in 0..8 {
        let t = e as f32 * e8;
        mix(&mut b, t, &power_chord(riffs[k][e], e8 * 0.9, true), if e % 2 == 0 { 0.34 } else { 0.26 }, true);
        if e == 0 || e == 4 || (k >= 2 && e == 5) {
            mix(&mut b, t, &kick(), 0.62, true);
        }
        if e == 2 || e == 6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            mix(&mut b, t, &snare(seed | 1), 0.22, true);
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        mix(&mut b, t, &hat(seed | 1, false), 0.09, true);
        if k >= 1 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            mix(&mut b, t + e8 / 2.0, &hat(seed | 1, false), 0.05, true);
        }
        mix(&mut b, t, &bass(riffs[k][e] - 12.0, e8 * 0.9), 0.26, true);
    }
    normalize(master(b, 1.2), 0.45)
}

/// Eyes racing home: fast tremolo-picked lead falling through a phrase. Loops.
pub fn rock_eyes() -> Vec<f32> {
    let s16 = 60.0 / 150.0 / 4.0;
    let notes = [88.0, 86.0, 83.0, 81.0];
    let mut b = buffer(s16 * notes.len() as f32);
    for (i, m) in notes.iter().enumerate() {
        mix(&mut b, i as f32 * s16, &lead(*m, s16 * 0.95, |_| 0.0), 0.8, true);
    }
    mix(&mut b, 0.0, &hat(5, false), 0.2, true);
    normalize(master(b, 1.2), 0.36)
}

/// Bonus belt: a quick ascending guitar lick ending on a bent, singing note.
pub fn rock_belt() -> Vec<f32> {
    let mut b = buffer(0.62);
    let notes = [76.0, 79.0, 81.0, 83.0, 86.0];
    for (i, m) in notes.iter().enumerate() {
        mix(&mut b, i as f32 * 0.055, &lead(*m, 0.07, |_| 0.0), 0.8, false);
    }
    mix(&mut b, 0.275, &lead(86.0, 0.34, |t| (t * 12.0).min(2.0)), 0.85, false);
    mix(&mut b, 0.275, &hat(61, true), 0.25, false);
    finish(normalize(master(b, 1.3), 0.62))
}

/// Star trap strikes a chaser: a slammed chord with a whammy dive bomb.
pub fn rock_trap_kill() -> Vec<f32> {
    let mut b = buffer(0.75);
    mix(&mut b, 0.0, &kick(), 0.9, false);
    mix(&mut b, 0.0, &snare(301), 0.4, false);
    mix(&mut b, 0.0, &crash(13, 0.7), 0.35, false);
    mix(&mut b, 0.0, &power_chord(40.0, 0.7, false), 0.45, false);
    mix(&mut b, 0.02, &lead(88.0, 0.6, |t| -24.0 * (t / 0.6).powf(1.4)), 0.55, false);
    finish(normalize(master(b, 1.4), 0.82))
}

/// Losing a life: a dive bomb over chords stepping down, ending on a thud.
pub fn rock_death() -> Vec<f32> {
    let secs = 1.6;
    let mut b = buffer(secs);
    for (i, root) in [40.0, 38.0, 36.0, 35.0].iter().enumerate() {
        let at = i as f32 * 0.3;
        let len = if i == 3 { 0.7 } else { 0.32 };
        mix(&mut b, at, &power_chord(*root, len, i != 3), if i == 3 { 0.5 } else { 0.4 }, false);
        mix(&mut b, at, &bass(*root - 12.0, len), 0.35, false);
    }
    mix(&mut b, 0.0, &lead(84.0, 1.05, |t| -30.0 * (t / 1.05).powf(1.6)), 0.5, false);
    mix(&mut b, 0.9, &kick(), 0.95, false);
    mix(&mut b, 0.9, &crash(17, 0.7), 0.3, false);
    mix(&mut b, 1.25, &kick(), 0.7, false);
    finish(normalize(master(b, 1.3), 0.82))
}

/// Extra life / star trap earned: a bright major horn call over a chord hit.
pub fn rock_extra() -> Vec<f32> {
    let mut b = buffer(0.95);
    mix(&mut b, 0.0, &kick(), 0.7, false);
    mix(&mut b, 0.0, &crash(19, 0.9), 0.3, false);
    mix(&mut b, 0.0, &power_chord(52.0, 0.9, false), 0.35, false);
    for (m, at, len) in [(76.0, 0.0, 0.09), (76.0, 0.1, 0.09), (80.0, 0.2, 0.09), (83.0, 0.3, 0.6)] {
        mix(&mut b, at, &brass(m, len), 0.45, false);
        mix(&mut b, at, &brass(m - 12.0, len), 0.2, false);
    }
    finish(normalize(master(b, 1.3), 0.8))
}

/// Game start: an original two-bar rock intro (riff, horns, big ending).
pub fn rock_intro() -> Vec<f32> {
    let beat = 60.0 / 138.0;
    let e8 = beat / 2.0;
    let secs = beat * 8.0 + 1.0;
    let mut b = buffer(secs);
    // bar 1: the riff on guitar and bass; bar 2: chord hits with the horns
    let riff: [(usize, f32, f32, bool); 7] = [
        (0, 40.0, 1.5, false),
        (3, 43.0, 0.9, true),
        (4, 45.0, 1.5, false),
        (7, 43.0, 0.9, true),
        (8, 48.0, 1.5, false),
        (11, 47.0, 0.9, true),
        (12, 45.0, 3.0, false),
    ];
    for (e, root, len, mute) in riff {
        let t = e as f32 * e8;
        mix(&mut b, t, &power_chord(root, len * e8, mute), 0.4, false);
        mix(&mut b, t, &bass(root - 12.0, len * e8), 0.35, false);
    }
    let mut seed = 41u32;
    for e in 0..16 {
        let t = e as f32 * e8;
        if e % 4 == 0 || e == 3 || e == 11 {
            mix(&mut b, t, &kick(), 0.75, false);
        }
        if e % 4 == 2 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            mix(&mut b, t, &snare(seed | 1), 0.4, false);
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        mix(&mut b, t, &hat(seed | 1, false), 0.1, false);
    }
    mix(&mut b, 0.0, &crash(23, 1.5), 0.3, false);
    // horn call across bar 2, landing on the big ending
    for (m, e, len) in [(71.0, 8.0, 1.0), (76.0, 9.0, 1.0), (79.0, 10.0, 2.0), (78.0, 12.0, 1.0), (79.0, 13.0, 1.0), (83.0, 14.0, 2.0)] {
        mix(&mut b, e * e8, &brass(m, len * e8 * 0.95), 0.38, false);
        mix(&mut b, e * e8, &brass(m - 12.0, len * e8 * 0.95), 0.16, false);
    }
    let end = 16.0 * e8;
    mix(&mut b, end, &kick(), 0.95, false);
    mix(&mut b, end, &crash(29, 1.0), 0.45, false);
    mix(&mut b, end, &power_chord(40.0, 1.0, false), 0.5, false);
    mix(&mut b, end, &bass(28.0, 1.0), 0.4, false);
    mix(&mut b, end, &brass(83.0, 0.95), 0.4, false);
    mix(&mut b, end, &brass(76.0, 0.95), 0.3, false);
    finish(normalize(master(b, 1.3), 0.82))
}

/// Menu select: a quick pick scrape and a bright harmonic ping.
pub fn rock_select() -> Vec<f32> {
    let mut b = buffer(0.14);
    mix(&mut b, 0.0, &power_chord(52.0, 0.07, true), 0.8, false);
    mix(&mut b, 0.03, &lead(95.0, 0.1, |_| 0.0), 0.35, false);
    finish(normalize(master(b, 1.3), 0.6))
}

/// Level clear: a strummed major chord, a soaring lead note and a cymbal.
pub fn rock_clear() -> Vec<f32> {
    let mut b = buffer(1.5);
    for (i, root) in [40.0f32, 47.0, 52.0].iter().enumerate() {
        mix(&mut b, i as f32 * 0.04, &power_chord(*root, 1.4, false), 0.3, false);
    }
    mix(&mut b, 0.0, &kick(), 0.8, false);
    mix(&mut b, 0.0, &crash(31, 1.4), 0.35, false);
    mix(&mut b, 0.0, &bass(28.0, 1.3), 0.4, false);
    mix(&mut b, 0.12, &lead(80.0, 0.18, |_| 0.0), 0.5, false);
    mix(&mut b, 0.3, &lead(83.0, 1.1, |t| (t * 10.0).min(1.0)), 0.55, false);
    finish(normalize(master(b, 1.3), 0.8))
}

/// Story scenes: a slower, warm rock ballad groove (Em - C - G - D) with a
/// horn melody. Seamless loop.
pub fn rock_story() -> Vec<f32> {
    let beat = 60.0 / 92.0;
    let bar = beat * 4.0;
    let mut b = buffer(bar * 4.0);
    let roots = [40.0, 36.0, 43.0, 38.0];
    let mut seed = 71u32;
    for (i, r) in roots.iter().enumerate() {
        let t0 = i as f32 * bar;
        mix(&mut b, t0, &power_chord(*r + 12.0, beat * 2.0, false), 0.22, true);
        mix(&mut b, t0 + beat * 2.0, &power_chord(*r + 12.0, beat * 2.0, false), 0.16, true);
        mix(&mut b, t0, &bass(*r - 12.0 + 12.0, beat * 1.9), 0.3, true);
        mix(&mut b, t0 + beat * 2.0, &bass(*r - 12.0 + 12.0, beat * 1.9), 0.26, true);
        for q in 0..8 {
            let t = t0 + q as f32 * beat / 2.0;
            if q == 0 || q == 5 {
                mix(&mut b, t, &kick(), 0.5, true);
            }
            if q == 2 || q == 6 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                mix(&mut b, t, &snare(seed | 1), 0.25, true);
            }
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            mix(&mut b, t, &hat(seed | 1, false), 0.06, true);
        }
    }
    mix(&mut b, 0.0, &crash(37, 2.0), 0.18, true);
    // (bar, beat, note, beats)
    let mel: [(usize, f32, f32, f32); 9] = [
        (0, 0.0, 71.0, 1.5),
        (0, 1.5, 74.0, 0.5),
        (0, 2.0, 76.0, 2.0),
        (1, 0.0, 72.0, 3.0),
        (2, 0.0, 74.0, 1.0),
        (2, 1.0, 79.0, 1.5),
        (2, 2.5, 78.0, 1.5),
        (3, 0.0, 74.0, 2.0),
        (3, 2.0, 78.0, 2.0),
    ];
    for (br, bt, m, len) in mel {
        let t = br as f32 * bar + bt * beat;
        mix(&mut b, t, &brass(m, len * beat * 0.95), 0.26, true);
    }
    normalize(master(b, 1.15), 0.6)
}

/// Shield up: a rising guitar slide into a ringing chord with a cymbal swell.
pub fn rock_shield_up() -> Vec<f32> {
    let mut b = buffer(0.9);
    mix(&mut b, 0.0, &lead(71.0, 0.22, |t| (t / 0.22) * 12.0), 0.7, false);
    mix(&mut b, 0.2, &kick(), 0.7, false);
    mix(&mut b, 0.2, &crash(23, 0.7), 0.3, false);
    mix(&mut b, 0.2, &power_chord(47.0, 0.68, false), 0.4, false);
    mix(&mut b, 0.2, &lead(83.0, 0.62, |_| 0.0), 0.55, false);
    mix(&mut b, 0.2, &brass(83.0, 0.5), 0.3, false);
    finish(normalize(master(b, 1.3), 0.72))
}

/// The shield blocks a chaser: a muted chord stab and a pick scrape.
pub fn rock_shield_block() -> Vec<f32> {
    let mut b = buffer(0.42);
    mix(&mut b, 0.0, &snare(77), 0.6, false);
    mix(&mut b, 0.0, &power_chord(52.0, 0.16, true), 0.6, false);
    mix(&mut b, 0.0, &lead(91.0, 0.3, |t| -10.0 * (t / 0.3)), 0.4, false);
    finish(normalize(master(b, 1.4), 0.7))
}
