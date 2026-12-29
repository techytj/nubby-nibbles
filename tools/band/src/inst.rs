//! The players: sampled instruments (FluidR3), plucked strings, and synths.

use crate::dsp::*;
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// seconds
    pub t: f32,
    pub d: f32,
    pub p: f32,
    pub v: f32,
    /// palm on the strings
    pub mute: bool,
}

pub fn hz(p: f32) -> f32 {
    440.0 * 2f32.powf((p - 69.0) / 12.0)
}

/// A sampled instrument. `prog` 128 and up are drum kits.
pub fn sampled(font: &Arc<SoundFont>, prog: i32, notes: &[Note], n: usize) -> St {
    let mut set = SynthesizerSettings::new(44100);
    set.enable_reverb_and_chorus = false;
    set.maximum_polyphony = 128;
    let mut s = Synthesizer::new(font, &set).unwrap();
    let ch = if prog >= 128 { 9 } else { 0 };
    s.process_midi_message(ch, 0xC0, prog % 128, 0);
    let mut ev: Vec<(usize, bool, i32, i32)> = vec![];
    for k in notes {
        let a = (k.t.max(0.0) * SR) as usize;
        let b = ((k.t + k.d) * SR) as usize;
        ev.push((a, true, k.p.round() as i32, (k.v * 127.0).clamp(1.0, 127.0) as i32));
        ev.push((b.max(a + 64), false, k.p.round() as i32, 0));
    }
    ev.sort_by_key(|e| (e.0, e.1));
    let mut o = St::new(n);
    let mut at = 0;
    for e in ev {
        let to = e.0.min(n);
        if to > at {
            s.render(&mut o.l[at..to], &mut o.r[at..to]);
            at = to;
        }
        if e.1 {
            s.note_on(ch, e.2, e.3);
        } else {
            s.note_off(ch, e.2);
        }
    }
    if at < n {
        s.render(&mut o.l[at..n], &mut o.r[at..n]);
    }
    o
}

/// One plucked string: a burst of noise going round a delay line that dulls it a little
/// every time. Tuned to a fraction of a sample.
pub fn string(out: &mut [f32], t: f32, d: f32, p: f32, v: f32, mute: bool, ring: f32, rng: &mut Rng) {
    let f = hz(p);
    let period = SR / f;
    let (dull, last) = if mute { (0.50, 0.16 + 6.0 / f) } else { (0.22, ring * (110.0 / f).powf(0.35)) };
    let whole = (period - dull).max(2.0);
    let n = whole as usize;
    let frac = whole - n as f32;
    let mut line = vec![0.0f32; n + 2];
    // the pick: noise with the top taken off, combed by where on the string it lands
    let mut lp = 0.0;
    let soft = if mute { 0.45 } else { 0.30 + 0.3 * (1.0 - v) };
    let raw: Vec<f32> = (0..n).map(|_| { lp += (rng.bi() - lp) * (1.0 - soft); lp }).collect();
    let pick = ((n as f32 * 0.13) as usize).max(1);
    for i in 0..n {
        line[i] = raw[i] - raw[(i + n - pick) % n] * 0.8;
    }
    let mean = line[..n].iter().sum::<f32>() / n as f32;
    line[..n].iter_mut().for_each(|x| *x -= mean);
    let g = 10f32.powf(-3.0 * period / SR / last.max(0.05));
    let from = (t.max(0.0) * SR) as usize;
    let hold = (d * SR) as usize;
    let len = hold + (0.05 * SR) as usize;
    let m = line.len();
    let (mut w, mut prev) = (n % m, 0.0f32);
    let damp = 0.9992f32.powf(period / 40.0);
    let mut fall = 1.0;
    for i in 0..len {
        let k = from + i;
        if k >= out.len() {
            break;
        }
        let a = line[(w + m - n) % m];
        let b = line[(w + 2 * m - n - 1) % m];
        let x = a * (1.0 - frac) + b * frac;
        let y = (x * (1.0 - dull) + prev * dull) * g;
        prev = x;
        line[w] = y;
        w = (w + 1) % m;
        if i > hold {
            fall *= 0.9975 * damp;
        }
        out[k] += x * v * fall;
    }
}

/// Rhythm guitars: the same part played twice, left and right, each through its own amp.
pub fn guitars(notes: &[Note], n: usize, gain: f32, bright: f32, seed: u64) -> St {
    let side = |k: u64| {
        let mut r = Rng(seed * 7919 + k * 104729 + 11);
        let mut v = vec![0.0f32; n];
        let mut late = std::collections::HashMap::new();
        for x in notes {
            // strings of one chord are struck together, a hair apart
            let off = *late.entry((x.t * 1000.0) as i64).or_insert_with(|| r.next() * 0.007);
            string(&mut v, x.t + off + r.next() * 0.0015, x.d, x.p + r.bi() * 0.045, x.v * (0.9 + 0.2 * r.next()), x.mute, 6.0, &mut r);
        }
        amp(&mut v, gain, bright);
        v
    };
    let (l, r) = std::thread::scope(|s| {
        let a = s.spawn(|| side(1));
        let b = s.spawn(|| side(2));
        (a.join().unwrap(), b.join().unwrap())
    });
    St { l, r }
}

/// A singing lead guitar: one string that slides and shakes, into a hot amp.
pub fn lead_guitar(notes: &[Note], n: usize, seed: u64) -> St {
    let mut v = vec![0.0f32; n];
    let mut r = Rng(seed * 31 + 5);
    let mut ph = 0.0f32;
    let mut from = 0.0f32;
    for (i, x) in notes.iter().enumerate() {
        let a = (x.t.max(0.0) * SR) as usize;
        let joined = i > 0 && (notes[i - 1].t + notes[i - 1].d - x.t).abs() < 0.03;
        let len = (x.d * SR) as usize;
        let start = if joined { from } else { x.p - 0.5 };
        let grit = 0.02 + 0.02 * r.next();
        for k in 0..len + 900 {
            if a + k >= n {
                break;
            }
            let s = k as f32 / SR;
            let glide = (1.0 - s / 0.045).max(0.0);
            let shake = ((s - 0.22) * 4.0).clamp(0.0, 1.0) * 0.28 * (s * TAU * 5.6).sin();
            let p = x.p + (start - x.p) * glide * glide + shake;
            ph = (ph + hz(p) / SR).fract();
            // a string's shape: bright at the pick, rounder as it rings
            let b = 0.35 + 0.5 * (-s * 5.0).exp();
            let saw = 1.0 - 2.0 * ph;
            let tri = 1.0 - 4.0 * (ph - 0.5).abs();
            let e = (s / 0.004).min(1.0) * (0.55 + 0.45 * (-s * 2.2).exp()) * if k > len { 1.0 - (k - len) as f32 / 900.0 } else { 1.0 };
            v[a + k] += (saw * b + tri * (1.0 - b) + r.bi() * grit * (-s * 60.0).exp() * 14.0) * e * x.v * 0.5;
        }
        from = x.p;
    }
    Bq::lp(3400.0, 0.7).run(&mut v);
    amp(&mut v, 5.5, 1.0);
    St::mono(v)
}

fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

pub struct Patch {
    pub saws: usize,
    pub spread: f32,
    /// share of square wave
    pub square: f32,
    pub sub: f32,
    /// attack, decay, sustain level, release
    pub env: [f32; 4],
    /// filter: resting cutoff, how far the envelope opens it, how fast it shuts, resonance
    pub filter: [f32; 4],
    pub vibrato: f32,
    /// (gain usually asked for, how loud that should come out)
    pub seat: (f32, f32),
}

pub const PAD: Patch = Patch { saws: 7, spread: 0.16, square: 0.0, sub: 0.0, env: [0.35, 0.5, 0.85, 0.7], filter: [1300.0, 900.0, 0.8, 0.8], vibrato: 0.0, seat: (-17.5, -27.0) };
pub const PLUCK: Patch = Patch { saws: 3, spread: 0.10, square: 0.35, sub: 0.0, env: [0.002, 0.24, 0.0, 0.12], filter: [500.0, 5200.0, 0.11, 1.6], vibrato: 0.0, seat: (-13.5, -24.0) };
pub const STAB: Patch = Patch { saws: 7, spread: 0.18, square: 0.0, sub: 0.2, env: [0.003, 0.3, 0.35, 0.18], filter: [1100.0, 5000.0, 0.20, 1.0], vibrato: 0.0, seat: (-14.5, -23.0) };
pub const LEAD: Patch = Patch { saws: 5, spread: 0.12, square: 0.25, sub: 0.0, env: [0.006, 0.2, 0.75, 0.16], filter: [2600.0, 3400.0, 0.30, 1.0], vibrato: 0.16, seat: (-11.5, -18.5) };
pub const BASS: Patch = Patch { saws: 2, spread: 0.07, square: 0.3, sub: 0.8, env: [0.002, 0.18, 0.55, 0.05], filter: [260.0, 1900.0, 0.12, 1.5], vibrato: 0.0, seat: (-6.0, -16.5) };

pub fn synth(notes: &[Note], n: usize, p: &Patch, seed: u64) -> St {
    let mut o = St::new(n);
    let mut r = Rng(seed * 977 + 3);
    for x in notes {
        let a = (x.t.max(0.0) * SR) as usize;
        let [at, de, su, re] = p.env;
        let len = ((x.d + re) * SR) as usize;
        let mut ph: Vec<f32> = (0..p.saws).map(|_| r.next()).collect();
        let mut sub = 0.0f32;
        let mut z = [[0.0f32; 2]; 2];
        for k in 0..len {
            if a + k >= n {
                break;
            }
            let s = k as f32 / SR;
            let mut e = if s < at { s / at } else { su + (1.0 - su) * (-(s - at) / de * 3.0).exp() };
            if s > x.d {
                let held = if x.d < at { x.d / at } else { su + (1.0 - su) * (-(x.d - at) / de * 3.0).exp() };
                e = held * (1.0 - (s - x.d) / re).max(0.0).powi(2);
            }
            let vib = p.vibrato * ((s - 0.18) * 3.0).clamp(0.0, 1.0) * (s * TAU * 5.4).sin();
            let (mut l, mut rr) = (0.0, 0.0);
            for (i, h) in ph.iter_mut().enumerate() {
                let u = if p.saws > 1 { i as f32 / (p.saws - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
                let dt = hz(x.p + vib + u * p.spread) / SR;
                *h = (*h + dt).fract();
                let saw = 2.0 * *h - 1.0 - blep(*h, dt);
                let h2 = (*h + 0.5).fract();
                let sq = saw - (2.0 * h2 - 1.0 - blep(h2, dt));
                let w = saw * (1.0 - p.square) + sq * p.square;
                l += w * (1.0 - u * 0.8);
                rr += w * (1.0 + u * 0.8);
            }
            let g = 0.8 / (p.saws as f32).sqrt();
            sub = (sub + hz(x.p - 12.0) / SR).fract();
            let sb = (sub * TAU).sin() * p.sub;
            // the filter: a two-pole state-variable, one a side
            let fc = (p.filter[0] + p.filter[1] * (-s / p.filter[2]).exp() * (0.4 + 0.6 * x.v)).min(16000.0);
            let f = (PI * fc / SR).tan();
            let q = 1.0 / p.filter[3];
            let mut go = |x: f32, z: &mut [f32; 2]| {
                let hp = (x - (q + f) * z[0] - z[1]) / (1.0 + q * f + f * f);
                let bp = f * hp + z[0];
                let lp = f * bp + z[1];
                *z = [f * hp + bp, f * bp + lp];
                lp
            };
            let (yl, yr) = (go(l * g, &mut z[0]), go(rr * g, &mut z[1]));
            let v = e * x.v * 0.5;
            o.l[a + k] += (yl + sb) * v;
            o.r[a + k] += (yr + sb) * v;
        }
    }
    o
}

/// Struck glass or metal: two sine waves, one shaking the other.
pub fn bell(notes: &[Note], n: usize, ratio: f32, depth: f32, ring: f32) -> St {
    let mut o = St::new(n);
    for (i, x) in notes.iter().enumerate() {
        let a = (x.t.max(0.0) * SR) as usize;
        let f = hz(x.p);
        let pan = if i % 2 == 0 { 0.7 } else { 1.3 };
        for k in 0..(ring * 2.2 * SR) as usize {
            if a + k >= n {
                break;
            }
            let s = k as f32 / SR;
            let m = (s * TAU * f * ratio).sin() * depth * (-s / ring * 5.0).exp();
            let y = ((s * TAU * f + m).sin() + 0.35 * (s * TAU * f * 2.003 + m * 0.5).sin()) * (-s / ring * 3.0).exp() * (s / 0.001).min(1.0) * x.v * 0.35;
            o.l[a + k] += y * pan;
            o.r[a + k] += y * (2.0 - pan);
        }
    }
    o
}

/// Weight under a sampled kick: a sine that drops.
pub fn thump(notes: &[Note], n: usize) -> St {
    let mut v = vec![0.0f32; n];
    for x in notes {
        let a = (x.t.max(0.0) * SR) as usize;
        let mut ph = 0.0f32;
        for k in 0..(0.26 * SR) as usize {
            if a + k >= n {
                break;
            }
            let s = k as f32 / SR;
            ph += (47.0 + 130.0 * (-s * 48.0).exp() + 420.0 * (-s * 260.0).exp()) / SR;
            v[a + k] += (ph * TAU).sin() * (-s * 15.0).exp() * x.v * (s / 0.0008).min(1.0);
        }
    }
    drive(&mut v, 1.6);
    St::mono(v)
}

/// Crack over a sampled snare.
pub fn crack(notes: &[Note], n: usize) -> St {
    let mut o = St::new(n);
    let mut r = Rng(99);
    for x in notes {
        let a = (x.t.max(0.0) * SR) as usize;
        let mut ph = 0.0f32;
        for k in 0..(0.24 * SR) as usize {
            if a + k >= n {
                break;
            }
            let s = k as f32 / SR;
            ph += (182.0 + 90.0 * (-s * 70.0).exp()) / SR;
            let body = (ph * TAU).sin() * (-s * 24.0).exp() * 0.8;
            let e = (-s * 19.0).exp() * 0.6 * x.v;
            o.l[a + k] += body * x.v + r.bi() * e;
            o.r[a + k] += body * x.v + r.bi() * e;
        }
    }
    o.each(|v| {
        Bq::hp(140.0, 0.7).run(v);
        Bq::peak(3800.0, 0.8, 4.0).run(v);
    });
    o
}
