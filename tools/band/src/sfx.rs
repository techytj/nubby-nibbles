//! Sound effects, built from the same players as the music.

use crate::dsp::*;
use crate::inst::*;
use crate::mix::*;
use std::f32::consts::TAU;

type F = fn(&Desk) -> St;

pub const SFX: [(&str, F); 58] = [
    ("chomp1", |_| chomp(0.0)),
    ("chomp2", |_| chomp(2.0)),
    ("chomp3", |_| chomp(4.0)),
    ("chomp4", |_| chomp(7.0)),
    ("power", power),
    ("catch1", |d| catch(d, 0.0)),
    ("catch2", |d| catch(d, 3.0)),
    ("catch3", |d| catch(d, 7.0)),
    ("catch4", catch4),
    ("belt", belt),
    ("trapready", trap_ready),
    ("trapset", trap_set),
    ("traphit", trap_hit),
    ("shieldgot", shield_got),
    ("shieldup", shield_up),
    ("shieldblock", shield_block),
    ("extra", extra),
    ("move", |_| Fx::new(0.3).ping(0.0, 76.0, 0.05, 0.8).ping(0.0, 88.0, 0.03, 0.3).done(-24.0, 0.10)),
    ("ok", ok),
    ("back", |_| Fx::new(0.4).ping(0.0, 76.0, 0.07, 0.9).ping(0.06, 69.0, 0.10, 0.9).done(-21.0, 0.15)),
    ("deny", |_| Fx::new(0.5).buzz(0.0, 46.0, 0.09, 0.8).buzz(0.12, 45.0, 0.14, 0.9).done(-20.0, 0.10)),
    ("boost", boost),
    ("slide", slide),
    ("hide", hide),
    ("gatewarn", gate_warn),
    ("gateshut", gate_shut),
    ("ventwarn", vent_warn),
    ("ventfire", vent_fire),
    ("gift", gift),
    ("magnet", magnet),
    ("turbo", turbo),
    ("freeze", freeze),
    ("double", double),
    ("giftover", |_| Fx::new(0.6).ping(0.0, 79.0, 0.08, 0.7).ping(0.08, 74.0, 0.08, 0.7).ping(0.16, 67.0, 0.16, 0.7).done(-22.0, 0.2)),
    ("frozen", frozen),
    ("sunnywarn", |_| Fx::new(1.2).riser(0.0, 0.85, 220.0, 1500.0, 0.9).ping(0.0, 83.0, 0.8, 0.3).done(-18.0, 0.25)),
    ("sunnygo", |_| Fx::new(1.0).whoosh(0.0, 0.7, 600.0, 4200.0, 1.0).sweep(0.0, 0.45, 180.0, 900.0, 0.5).done(-16.0, 0.25)),
    ("violetwarn", |_| Fx::new(1.5).shimmer(0.0, &[74.0, 77.0, 80.0, 83.0, 86.0], 0.11, 0.7).riser(0.0, 1.2, 300.0, 1200.0, 0.4).done(-19.0, 0.4)),
    ("violetgo", |_| Fx::new(1.0).zap(0.0, 0.30, 1800.0, 140.0, 0.8).boom(0.05, 90.0, 0.35, 0.9).done(-15.0, 0.35)),
    ("frostwarn", |_| Fx::new(1.1).shimmer(0.0, &[95.0, 92.0, 96.0, 90.0], 0.09, 0.8).noise(0.0, 0.7, 7000.0, 5000.0, 1.0, 0.25).done(-20.0, 0.35)),
    ("frostgo", |_| Fx::new(1.1).whoosh(0.0, 0.5, 3000.0, 900.0, 0.8).shimmer(0.02, &[98.0, 91.0, 86.0], 0.04, 0.8).done(-16.0, 0.3)),
    ("shadowwarn", |_| Fx::new(1.6).growl(0.0, 1.1, 38.0, 0.9).riser(0.0, 1.0, 90.0, 300.0, 0.5).done(-17.0, 0.4)),
    ("shadowgo", |_| Fx::new(1.8).boom(0.0, 58.0, 1.1, 1.0).sweep(0.0, 0.9, 900.0, 60.0, 0.4).noise(0.0, 0.9, 1800.0, 200.0, 0.8, 0.4).done(-15.0, 0.5)),
    ("blazewarn", |_| Fx::new(1.1).noise(0.0, 0.8, 300.0, 1700.0, 0.7, 0.8).growl(0.0, 0.7, 43.0, 0.7).done(-17.0, 0.25)),
    ("blazego", |_| Fx::new(1.6).noise(0.0, 1.0, 1900.0, 260.0, 0.6, 1.0).boom(0.0, 70.0, 0.6, 0.9).growl(0.0, 0.5, 36.0, 0.5).done(-15.0, 0.3)),
    ("bossland", boss_land),
    ("bosshit", boss_hit),
    ("death", death),
    ("eyes", eyes),
    ("tick", |_| Fx::new(0.2).ping(0.0, 91.0, 0.03, 0.8).done(-24.0, 0.05)),
    ("award", award),
    ("ready", ready),
    ("bossin", boss_in),
    ("clear", clear),
    ("bosswin", boss_win),
    ("over", over),
    ("world", world),
    ("hiscore", hiscore),
];

/// A little pile of noises.
struct Fx {
    s: St,
    r: Rng,
}

impl Fx {
    fn new(secs: f32) -> Fx {
        Fx { s: St::new(((secs + 1.4) * SR) as usize), r: Rng(0xBEEF + (secs * 1000.0) as u64) }
    }
    fn each(mut self, at: f32, secs: f32, mut f: impl FnMut(f32, &mut Rng) -> (f32, f32)) -> Fx {
        let a = (at * SR) as usize;
        for i in 0..(secs * SR) as usize {
            if a + i >= self.s.len() {
                break;
            }
            let t = i as f32 / SR;
            // no clicks at either end
            let e = (t / 0.0012).min(1.0) * ((secs - t) / 0.004).clamp(0.0, 1.0);
            let (l, r) = f(t, &mut self.r);
            self.s.l[a + i] += l * e;
            self.s.r[a + i] += r * e;
        }
        self
    }
    /// a soft plucked blip
    fn ping(self, at: f32, p: f32, secs: f32, v: f32) -> Fx {
        let f = hz(p);
        self.each(at, secs * 5.0, move |t, _| {
            let e = (-t / secs * 2.4).exp() * v * 0.6;
            let y = ((t * f * TAU).sin() + 0.35 * (t * f * 2.0 * TAU + 0.8 * (t * f * 3.0 * TAU).sin()).sin() * (-t / secs * 5.0).exp()) * e;
            (y, y)
        })
    }
    fn buzz(self, at: f32, p: f32, secs: f32, v: f32) -> Fx {
        let f = hz(p);
        let mut lp = 0.0f32;
        self.each(at, secs, move |t, _| {
            let x = if (t * f).fract() < 0.5 { 1.0 } else { -1.0 };
            lp += (x - lp) * 0.16;
            let y = lp * v * 0.6 * (1.0 - t / secs * 0.4);
            (y, y)
        })
    }
    fn sweep(self, at: f32, secs: f32, f0: f32, f1: f32, v: f32) -> Fx {
        let mut ph = 0.0f32;
        self.each(at, secs, move |t, _| {
            let k = t / secs;
            ph += f0 * (f1 / f0).powf(k) / SR;
            let y = ((ph * TAU).sin() + 0.4 * (ph * 2.0 * TAU).sin()) * v * 0.5 * (1.0 - k).powf(0.7);
            (y, y)
        })
    }
    /// electricity: a buzzing sweep torn up by noise
    fn zap(self, at: f32, secs: f32, f0: f32, f1: f32, v: f32) -> Fx {
        let (mut ph, mut j) = (0.0f32, 0.0f32);
        self.each(at, secs, move |t, r| {
            let k = t / secs;
            j += (r.bi() - j) * 0.02;
            ph += f0 * (f1 / f0).powf(k) * (1.0 + j * 4.0).max(0.1) / SR;
            let y = ((ph.fract() * 2.0 - 1.0) * 1.8 + (ph * 3.01 * TAU).sin()).tanh() * v * 0.5 * (1.0 - k).powf(1.2);
            (y * 0.9, y)
        })
    }
    /// filtered noise moving from one pitch to another; `q` narrows it
    fn noise(self, at: f32, secs: f32, f0: f32, f1: f32, q: f32, v: f32) -> Fx {
        let mut z = [[0.0f32; 2]; 2];
        self.each(at, secs, move |t, r| {
            let k = t / secs;
            let f = (std::f32::consts::PI * (f0 * (f1 / f0).powf(k)).min(17000.0) / SR).tan();
            let g = 1.0 / q;
            let mut go = |x: f32, z: &mut [f32; 2]| {
                let hp = (x - (g + f) * z[0] - z[1]) / (1.0 + g * f + f * f);
                let bp = f * hp + z[0];
                let lp = f * bp + z[1];
                *z = [f * hp + bp, f * bp + lp];
                bp * g
            };
            let e = v * (1.0 - k).powf(1.3) * (t / 0.01).min(1.0);
            (go(r.bi(), &mut z[0]) * e, go(r.bi(), &mut z[1]) * e)
        })
    }
    /// air rushing past, from one side to the other
    fn whoosh(self, at: f32, secs: f32, f0: f32, f1: f32, v: f32) -> Fx {
        let mut z = [0.0f32; 2];
        self.each(at, secs, move |t, r| {
            let k = t / secs;
            let f = (std::f32::consts::PI * f0 * (f1 / f0).powf(k) / SR).tan();
            let x = r.bi();
            let hp = (x - (0.9 + f) * z[0] - z[1]) / (1.0 + 0.9 * f + f * f);
            let bp = f * hp + z[0];
            let lp = f * bp + z[1];
            z = [f * hp + bp, f * bp + lp];
            let e = v * (k * std::f32::consts::PI).sin().powf(1.4) * 1.3;
            (bp * e * (1.2 - k * 0.8), bp * e * (0.4 + k * 0.8))
        })
    }
    fn riser(self, at: f32, secs: f32, f0: f32, f1: f32, v: f32) -> Fx {
        let mut ph = [0.0f32; 3];
        let mut lp = [0.0f32; 2];
        self.each(at, secs, move |t, _| {
            let k = t / secs;
            let mut y = 0.0;
            for (i, p) in ph.iter_mut().enumerate() {
                *p = (*p + f0 * (f1 / f0).powf(k) * (1.0 + 0.006 * i as f32) / SR).fract();
                y += *p * 2.0 - 1.0;
            }
            lp[0] += (y / 3.0 - lp[0]) * (0.05 + 0.4 * k);
            lp[1] += (lp[0] - lp[1]) * (0.05 + 0.4 * k);
            let trem = 0.7 + 0.3 * (t * TAU * (8.0 + 14.0 * k)).sin();
            let y = lp[1] * v * k.powf(1.3) * trem;
            (y, y)
        })
    }
    fn boom(self, at: f32, f: f32, secs: f32, v: f32) -> Fx {
        let mut ph = 0.0f32;
        self.each(at, secs, move |t, r| {
            ph += (f * 0.55 + f * 2.2 * (-t * 38.0).exp()) / SR;
            let y = ((ph * TAU).sin() * 1.6 + r.bi() * (-t * 90.0).exp() * 0.8).tanh() * (-t / secs * 3.4).exp() * v;
            (y, y)
        })
    }
    fn growl(self, at: f32, secs: f32, p: f32, v: f32) -> Fx {
        let mut ph = [0.0f32; 2];
        let mut lp = 0.0f32;
        self.each(at, secs, move |t, _| {
            let f = hz(p) * (1.0 + 0.02 * (t * TAU * 5.0).sin());
            ph[0] = (ph[0] + f / SR).fract();
            ph[1] = (ph[1] + f * 1.013 / SR).fract();
            let x = ((ph[0] + ph[1]) * 2.0 - 2.0 + (ph[0] * TAU * 2.5).sin()) * (0.65 + 0.35 * (t * TAU * 27.0).sin());
            lp += ((x * 2.2).tanh() - lp) * (0.04 + 0.10 * (t / secs));
            let k = t / secs;
            let y = lp * v * (k * 7.0).min(1.0) * (1.0 - k).powf(0.5);
            (y, y)
        })
    }
    fn shimmer(mut self, at: f32, notes: &[f32], step: f32, v: f32) -> Fx {
        let n: Vec<Note> = notes.iter().enumerate().map(|(i, p)| Note { t: at + i as f32 * step, d: 0.2, p: *p, v, mute: false }).collect();
        let b = bell(&n, self.s.len(), 2.76, 1.6, 0.5);
        self.s.add(&b, 1.0, 0.0);
        self
    }
    /// metal struck: many clashing overtones
    fn clang(self, at: f32, f: f32, secs: f32, v: f32) -> Fx {
        let parts = [1.0f32, 1.41, 1.93, 2.57, 3.11, 4.23, 5.37, 6.71];
        self.each(at, secs * 2.0, move |t, r| {
            let mut y = r.bi() * (-t * 220.0).exp() * 0.9;
            for (i, k) in parts.iter().enumerate() {
                y += (t * f * k * TAU + i as f32).sin() * (-t / secs * (2.2 + i as f32 * 0.9)).exp() * 0.24;
            }
            (y * v, y * v * 0.92)
        })
    }
    fn with(mut self, s: &St, g: f32) -> Fx {
        let mut s = s.clone();
        let k = s.l.iter().chain(&s.r).fold(0.0f32, |a, b| a.max(b.abs())).max(1e-6);
        s.gain(g / k);
        self.s.add(&s, 1.0, 0.0);
        self
    }
    /// Room, loudness, and the silence cut off the end.
    fn done(self, lufs: f32, room: f32) -> St {
        let mut s = self.s;
        if room > 0.0 {
            let w = hall(&s, 0.9 + room, 0.35, 0.006);
            s.add(&w, room, 0.0);
        }
        s.each(|v| {
            Bq::hp(36.0, 0.7).run(v);
            Bq::high(7000.0, 1.5).run(v);
        });
        finish(s, lufs)
    }
}

/// As loud as its loudest tenth of a second should be.
fn finish(mut s: St, lufs: f32) -> St {
    let w = (0.1 * SR) as usize;
    for _ in 0..2 {
        let mut top = -99.0f32;
        let mut i = 0;
        while i < s.len() {
            let e = (i + w).min(s.len());
            let p: f32 = (i..e).map(|k| s.l[k] * s.l[k] + s.r[k] * s.r[k]).sum::<f32>() / w as f32;
            top = top.max(10.0 * p.max(1e-12).log10());
            i += w / 2;
        }
        s.gain(db(lufs + 6.0 - top));
        limit(&mut s, 0.93, false);
    }
    let end = (0..s.len()).rev().find(|i| s.l[*i].abs().max(s.r[*i].abs()) > 0.0012).unwrap_or(0);
    let n = (end + 200).min(s.len());
    s.l.truncate(n);
    s.r.truncate(n);
    let f = (0.03 * SR) as usize;
    for i in 0..f.min(n) {
        let k = i as f32 / f as f32;
        s.l[n - 1 - i] *= k;
        s.r[n - 1 - i] *= k;
    }
    s
}

fn chomp(p: f32) -> St {
    // a wet little bite: lips, a pluck, and a tick of teeth
    let f = hz(57.0 + p);
    let mut fx = Fx::new(0.12).each(0.0, 0.075, move |t, _| {
        let k = t / 0.075;
        let w = f * (1.0 + 1.1 * (1.0 - (2.0 * k - 1.0).powi(2)));
        let y = ((t * w * TAU).sin() * 1.9 + 0.4 * (t * w * 2.0 * TAU).sin()).tanh() * (1.0 - k).powf(0.8) * 0.8;
        (y, y)
    });
    fx = fx.noise(0.0, 0.022, 2600.0, 1400.0, 1.4, 0.55).ping(0.004, 69.0 + p, 0.025, 0.35);
    fx.done(-22.0, 0.03)
}

fn guitar_hit(d: &Desk, ps: &[f32], secs: f32, gain: f32) -> St {
    let _ = d;
    let n: Vec<Note> = ps.iter().map(|p| Note { t: 0.0, d: secs, p: *p, v: 0.95, mute: false }).collect();
    guitars(&n, ((secs + 1.4) * SR) as usize, gain, 0.8, 5)
}

fn power(d: &Desk) -> St {
    let g = guitar_hit(d, &[40.0, 47.0, 52.0, 56.0], 0.9, 9.0);
    Fx::new(1.1).with(&g, 0.55).boom(0.0, 62.0, 0.7, 0.9).whoosh(0.0, 0.5, 500.0, 5000.0, 0.7).sweep(0.0, 0.35, 220.0, 1760.0, 0.35).shimmer(0.04, &[76.0, 80.0, 83.0, 88.0, 92.0], 0.05, 0.6).done(-13.5, 0.3)
}

fn catch(d: &Desk, up: f32) -> St {
    let g = guitar_hit(d, &[52.0 + up, 59.0 + up, 64.0 + up], 0.28, 9.0);
    Fx::new(0.7).with(&g, 0.5).boom(0.0, 85.0, 0.22, 1.0).noise(0.0, 0.07, 3500.0, 1200.0, 0.8, 0.8).sweep(0.02, 0.20, hz(64.0 + up), hz(83.0 + up), 0.45).shimmer(0.06, &[76.0 + up, 83.0 + up, 88.0 + up], 0.05, 0.5).done(-15.0, 0.22)
}

fn tune(d: &Desk, bpm: f32, bars: usize, f: impl FnOnce(&mut Mix)) -> St {
    let mut m = Mix::new(d, bpm, bars, 77);
    m.hall = 1.9;
    f(&mut m);
    m.finish(-14.0, false)
}

/// Trim a jingle to `secs`, fading what's still ringing.
fn cut(mut s: St, secs: f32) -> St {
    let n = ((secs * SR) as usize).min(s.len());
    s.l.truncate(n);
    s.r.truncate(n);
    let f = (0.45 * SR) as usize;
    for i in 0..f.min(n) {
        let k = i as f32 / f as f32;
        s.l[n - 1 - i] *= k;
        s.r[n - 1 - i] *= k;
    }
    s
}

fn band(m: &mut Mix, chords: &str, brass: &str, top: &str, kick: &str, snare: &str, crash: &str) {
    let g = m.line(0.0, chords, 0.95, 0.0, 0.96);
    m.guitars(&g, 9.0, 0.8, put(-9.5).room(0.15));
    let low: Vec<Note> = {
        let mut seen = vec![];
        g.iter().filter(|n| { let k = (n.t * 50.0) as i64; let first = !seen.contains(&k); seen.push(k); first }).map(|n| Note { p: if n.p > 45.0 { n.p - 12.0 } else { n.p }, ..*n }).collect()
    };
    m.bass_guitar(&low, put(-7.0).room(0.0));
    let b = m.line(0.0, brass, 0.95, 0.0, 0.95);
    m.play(61, &b, put(-5.0).room(0.35));
    let t = m.line(0.0, top, 0.95, 0.0, 0.95);
    m.synth(&LEAD, &t, put(-10.5).room(0.3).echo(0.2));
    let bars = m.bars;
    let (k, s, c) = (m.hits(0, bars, 36, kick, 0.98), m.hits(0, bars, 38, snare, 0.95), m.hits(0, bars, 49, crash, 0.9));
    m.drums(144, &k, &s, &c, -4.0, 0.3);
}

fn catch4(d: &Desk) -> St {
    cut(tune(d, 176.0, 2, |m| band(m, "E2+B2+E3/.5 G2+D3+G3/.5 A2+E3+A3/.5 B2+F#3+B3/.5 E3+B3+E4/3", "E4+B4/.5 G4+D5/.5 A4+E5/.5 B4+F#5/.5 E5+G#5+B5/3", "E5/.5 G5/.5 A5/.5 B5/.5 E6/3", "X.X.X.X.X.......|................", "x.x.x.x.X.......|................", "........X.......|................")), 2.3)
}

fn belt(d: &Desk) -> St {
    let n: Vec<Note> = [74.0, 76.0, 79.0, 81.0, 86.0, 91.0].iter().enumerate().map(|(i, p)| Note { t: i as f32 * 0.055, d: 0.5, p: *p, v: 0.95, mute: false }).collect();
    let s = sampled(&d.font, 107, &n, (2.2 * SR) as usize);
    Fx::new(0.9).with(&s, 0.8).shimmer(0.22, &[91.0, 98.0], 0.06, 0.6).done(-16.0, 0.3)
}

fn trap_ready(_: &Desk) -> St {
    Fx::new(0.9).clang(0.0, 1750.0, 0.25, 0.5).clang(0.09, 2330.0, 0.30, 0.6).shimmer(0.16, &[83.0, 90.0], 0.07, 0.6).done(-18.0, 0.3)
}

fn trap_set(_: &Desk) -> St {
    Fx::new(0.6).whoosh(0.0, 0.22, 1800.0, 5000.0, 0.9).clang(0.16, 1250.0, 0.13, 0.9).boom(0.16, 120.0, 0.12, 0.5).done(-18.0, 0.15)
}

fn trap_hit(d: &Desk) -> St {
    let g = guitar_hit(d, &[45.0, 52.0], 0.18, 11.0);
    Fx::new(0.8).with(&g, 0.4).clang(0.0, 980.0, 0.30, 0.8).boom(0.0, 95.0, 0.25, 1.0).noise(0.0, 0.16, 6000.0, 900.0, 0.7, 0.8).whoosh(0.05, 0.35, 4200.0, 700.0, 0.4).done(-14.5, 0.25)
}

fn shield_got(_: &Desk) -> St {
    Fx::new(0.9).shimmer(0.0, &[71.0, 78.0, 83.0, 90.0], 0.07, 0.8).sweep(0.0, 0.3, 400.0, 900.0, 0.2).done(-18.0, 0.35)
}

fn shield_up(_: &Desk) -> St {
    Fx::new(1.0).riser(0.0, 0.32, 160.0, 900.0, 0.8).boom(0.30, 100.0, 0.35, 0.7).shimmer(0.30, &[83.0, 90.0, 95.0], 0.03, 0.8).whoosh(0.05, 0.5, 700.0, 3800.0, 0.6).done(-16.0, 0.35)
}

fn shield_block(_: &Desk) -> St {
    Fx::new(0.9).clang(0.0, 620.0, 0.45, 0.9).boom(0.0, 130.0, 0.20, 0.9).shimmer(0.0, &[95.0], 0.05, 0.7).noise(0.0, 0.05, 5200.0, 2500.0, 0.8, 0.9).done(-14.5, 0.35)
}

fn extra(d: &Desk) -> St {
    cut(tune(d, 168.0, 2, |m| band(m, "G2+D3+G3/.5 r/.5 C3+G3+C4/.5 r/.5 G2+D3+G3/2", "D5/.5 G5/.5 B5/.5 C6/.5 D6+B5+G5/2", "D5/.5 G5/.5 B5/.5 C6/.5 D6/2", "X...X...X.......|................", "....X.X.X.......|................", "........X.......|................")), 1.9)
}

fn ok(d: &Desk) -> St {
    let g = guitar_hit(d, &[52.0, 59.0, 64.0], 0.10, 7.0);
    Fx::new(0.5).with(&g, 0.35).ping(0.0, 76.0, 0.06, 0.8).ping(0.055, 83.0, 0.14, 0.9).noise(0.0, 0.02, 4000.0, 2500.0, 1.0, 0.3).done(-19.0, 0.2)
}

fn boost(_: &Desk) -> St {
    Fx::new(0.7).whoosh(0.0, 0.5, 500.0, 5200.0, 1.0).zap(0.0, 0.18, 300.0, 1300.0, 0.4).boom(0.0, 110.0, 0.16, 0.7).sweep(0.0, 0.3, 330.0, 1320.0, 0.35).done(-17.0, 0.2)
}

fn slide(_: &Desk) -> St {
    Fx::new(0.7).noise(0.0, 0.50, 5200.0, 8200.0, 2.2, 0.8).whoosh(0.0, 0.45, 2500.0, 4200.0, 0.5).shimmer(0.0, &[93.0, 97.0], 0.08, 0.4).done(-22.0, 0.2)
}

fn hide(_: &Desk) -> St {
    // leaves closing behind him
    let mut f = Fx::new(0.7);
    for i in 0..9 {
        let t = i as f32 * 0.045 + (i * i % 5) as f32 * 0.008;
        f = f.noise(t, 0.07, 3200.0 + (i * 731 % 1900) as f32, 5200.0, 1.6, 0.6 - i as f32 * 0.04);
    }
    f.ping(0.05, 62.0, 0.08, 0.3).ping(0.13, 67.0, 0.10, 0.25).done(-22.0, 0.25)
}

fn gate_warn(_: &Desk) -> St {
    let mut f = Fx::new(1.0);
    for i in 0..6 {
        f = f.zap(i as f32 * 0.15, 0.07, 1500.0 + i as f32 * 240.0, 900.0, 0.35 + i as f32 * 0.08);
    }
    f.done(-22.0, 0.15)
}

fn gate_shut(_: &Desk) -> St {
    Fx::new(1.0).zap(0.0, 0.5, 2600.0, 110.0, 0.9).noise(0.0, 0.35, 8000.0, 2200.0, 0.6, 0.7).boom(0.0, 80.0, 0.3, 0.8).done(-17.0, 0.35)
}

fn vent_warn(_: &Desk) -> St {
    Fx::new(1.1).noise(0.0, 0.9, 420.0, 1500.0, 2.0, 0.5).riser(0.0, 0.9, 70.0, 180.0, 0.6).done(-22.0, 0.15)
}

fn vent_fire(_: &Desk) -> St {
    Fx::new(1.1).noise(0.0, 0.85, 1500.0, 320.0, 0.7, 1.0).boom(0.0, 70.0, 0.35, 0.8).done(-19.0, 0.2)
}

fn gift(_: &Desk) -> St {
    Fx::new(1.2).shimmer(0.0, &[76.0, 83.0, 80.0, 88.0, 95.0], 0.09, 0.8).whoosh(0.0, 0.5, 2000.0, 6000.0, 0.3).done(-19.0, 0.45)
}

fn magnet(_: &Desk) -> St {
    Fx::new(1.0).riser(0.0, 0.5, 110.0, 440.0, 0.9).clang(0.42, 740.0, 0.25, 0.6).boom(0.42, 90.0, 0.25, 0.7).each(0.0, 0.6, |t, _| { let y = (t * 60.0 * TAU).sin() * 0.3 * (t * 9.0 * TAU).sin().max(0.0); (y, y) }).done(-16.0, 0.25)
}

fn turbo(d: &Desk) -> St {
    let g = guitar_hit(d, &[45.0, 52.0, 57.0], 0.55, 11.0);
    Fx::new(1.0).with(&g, 0.5).riser(0.0, 0.5, 90.0, 520.0, 0.8).whoosh(0.2, 0.6, 700.0, 6000.0, 0.9).done(-15.0, 0.2)
}

fn freeze(_: &Desk) -> St {
    Fx::new(1.6).shimmer(0.0, &[100.0, 95.0, 91.0, 88.0, 83.0, 79.0], 0.06, 0.9).noise(0.0, 0.9, 9000.0, 2500.0, 1.2, 0.5).boom(0.02, 75.0, 0.6, 0.8).sweep(0.0, 0.8, 1400.0, 180.0, 0.35).done(-15.5, 0.5)
}

fn double(_: &Desk) -> St {
    Fx::new(1.0).ping(0.0, 76.0, 0.10, 0.9).ping(0.0, 83.0, 0.10, 0.6).ping(0.12, 80.0, 0.12, 0.9).ping(0.12, 88.0, 0.22, 0.8).shimmer(0.12, &[88.0, 92.0, 95.0], 0.05, 0.7).boom(0.12, 110.0, 0.15, 0.5).done(-16.0, 0.3)
}

fn frozen(_: &Desk) -> St {
    Fx::new(1.0).clang(0.0, 2100.0, 0.22, 0.6).noise(0.0, 0.20, 8500.0, 4000.0, 0.8, 0.9).shimmer(0.05, &[95.0, 90.0, 86.0], 0.05, 0.8).boom(0.0, 140.0, 0.14, 0.7).done(-15.5, 0.4)
}

fn boss_land(d: &Desk) -> St {
    let g = guitar_hit(d, &[28.0, 35.0, 40.0], 0.9, 12.0);
    Fx::new(1.6).with(&g, 0.5).boom(0.0, 48.0, 1.1, 1.0).noise(0.0, 0.6, 2200.0, 160.0, 0.6, 0.8).clang(0.0, 210.0, 0.5, 0.35).done(-12.5, 0.45)
}

fn boss_hit(d: &Desk) -> St {
    let g = guitar_hit(d, &[40.0, 47.0, 52.0], 0.45, 11.0);
    Fx::new(1.2).with(&g, 0.5).boom(0.0, 70.0, 0.5, 1.0).noise(0.0, 0.14, 4800.0, 800.0, 0.6, 0.9).clang(0.0, 520.0, 0.3, 0.4).sweep(0.05, 0.6, 760.0, 90.0, 0.5).done(-13.0, 0.35)
}

fn death(d: &Desk) -> St {
    // the band falls down the stairs
    let s = tune(d, 132.0, 2, |m| {
        let g = m.line(0.0, "E3+B3+E4/.5 D#3+A#3+D#4/.5 D3+A3+D4/.5 C#3+G#3+C#4/.5 C3+G3+C4/1 B2/1", 0.95, 0.0, 0.9);
        m.guitars(&g, 9.0, 0.3, put(-9.5).room(0.2));
        let l = m.line(0.0, "E5/.25 D#5/.25 D5/.25 C#5/.25 C5/.25 B4/.25 A#4/.25 A4/.25 G#4/.5 G4/.5 E4/1", 0.95, 0.0, 1.0);
        m.lead(&l, put(-10.0).room(0.3).echo(0.2));
        let (k, sn, o) = (m.hits(0, 1, 36, "X...x...X...X...", 1.0), m.hits(0, 1, 38, "..x...x...x.X...", 0.9), m.hits(0, 1, 47, "x...x...x.......", 0.9));
        m.drums(144, &k, &sn, &o, -4.0, 0.3);
    });
    cut(s, 2.4)
}

fn eyes(_: &Desk) -> St {
    // a little whirr that loops: a whole number of turns in exactly half a second
    let n = (0.5 * SR) as usize;
    let mut s = St::new(n);
    for i in 0..n {
        let t = i as f32 / SR;
        let w = (t * 4.0 * TAU).sin();
        let y = ((t * 880.0 * TAU + 26.0 * w).sin() * 0.5 + (t * 1320.0 * TAU + 26.0 * w).sin() * 0.2) * (0.75 + 0.25 * (t * 8.0 * TAU).cos());
        s.l[i] = y * 0.22 * (1.0 + 0.4 * w);
        s.r[i] = y * 0.22 * (1.0 - 0.4 * w);
    }
    s
}

fn award(d: &Desk) -> St {
    let n: Vec<Note> = [(0.0, 79.0), (0.09, 83.0), (0.18, 86.0), (0.30, 91.0)].iter().map(|(t, p)| Note { t: *t, d: 0.4, p: *p, v: 0.95, mute: false }).collect();
    let g = guitar_hit(d, &[43.0, 50.0, 55.0, 59.0], 0.9, 7.0);
    let b = bell(&n, (2.6 * SR) as usize, 3.0, 1.1, 0.8);
    Fx::new(1.3).with(&g, 0.4).with(&b, 0.6).boom(0.0, 90.0, 0.2, 0.5).done(-15.5, 0.4)
}

fn ready(d: &Desk) -> St {
    cut(tune(d, 144.0, 2, |m| {
        band(m, "E2+B2+E3/1 E2+B2+E3/.5 G2+D3+G3/1 A2+E3+A3/.5 B2+F#3+B3/1 E2+B2+E3/2", "E4+B4/1 E4+B4/.5 G4+D5/1 A4+E5/.5 B4+D#5+F#5/1 E5+G5+B5/2", "B4/.5 E5/1 G5/.5 F#5/.5 E5/.5 D#5/.5 F#5/.5 E5/2", "X...X.X...X.X...|X...............", "....X.......XxxX|X...............", "X...............|X...............");
    }), 2.9)
}

fn boss_in(d: &Desk) -> St {
    cut(tune(d, 120.0, 2, |m| {
        band(m, "E2+B2+E3/1.5 F2+C3+F3/.5 E2+B2+E3/2 Bb2+F3+Bb3/1 E2+B2+E3/3", "E3+B3+E4/1.5 F3+C4+F4/.5 E3+B3+E4/2 Bb3+F4+Bb4/1 E3+B3+E4/3", "E5/1.5 F5/.5 E5/2 Bb5/1 E5/3", "X.....X.X.......|X...X...........", "................|....X...........", "X.......X.......|....X...........");
        let t = m.hits(0, 2, 41, "X..x..X.X..x.xxx|X...X...........", 1.0);
        m.play(116, &t, put(-4.0).room(0.4));
        let c = m.line(0.0, "E4+G4+B4/4 Bb4+D5+E5/1 E4+B4+E5/3", 1.0, 0.0, 1.0);
        m.play(52, &c, put(-5.0).room(0.5));
    }), 3.6)
}

fn clear(d: &Desk) -> St {
    cut(tune(d, 152.0, 2, |m| band(m, "G2+D3+G3/1 G2+D3+G3/.5 C3+G3+C4/1 D3+A3+D4/1.5 G2+D3+G3/3", "D5/.5 G5/.5 B5/.5 C6+E5/1 D6+F#5/1.5 B5+D6+G5/3", "D5/.5 G5/.5 B5/.5 E6/1 D6/.5 C6/.5 A5/.5 G5/.5 B5/.5 D6/.5 G6/1.5", "X...X.X...X...x.|X...............", "....X.......XxXx|X...............", "X...............|X...............")), 2.9)
}

fn boss_win(d: &Desk) -> St {
    cut(tune(d, 164.0, 3, |m| band(m, "C3+G3+C4/1.5 D3+A3+D4/1.5 E3+B3+E4/1 C3+G3+C4/1 D3+A3+D4/1 E2+B2+E3/6", "E5+G5/1.5 F#5+A5/1.5 G5+B5/1 E5+G5+C6/1 F#5+A5+D6/1 E5+G#5+B5+E6/6", "G5/.5 C6/1 D6/.5 A5/.5 F#5/.5 B5/1 E6/1 F#6/1 G#6/6", "X.....X.....X...|X...X...X.......|................", "....X.......X.x.|X.xxXxxxX.......|................", "X.....X.....X...|X...X...X.......|................")), 4.0)
}

fn over(d: &Desk) -> St {
    cut(tune(d, 96.0, 2, |m| band(m, "E3+B3+E4/1 D3+A3+D4/1 C3+G3+C4/1 B2+F#3+B3/1 E2+B2+E3/3", "G4+B4/1 F#4+A4/1 E4+G4/1 D#4+F#4/1 E4+G4+B4/3", "B4/.5 E5/.5 D5/.5 F#5/.5 E5/.5 C5/.5 D#5/.5 B4/.5 E5/3", "X...X...X...X...|X...............", "................|................", "X...............|X...............")), 4.4)
}

fn world(d: &Desk) -> St {
    cut(tune(d, 138.0, 2, |m| {
        band(m, "A2+E3+A3/1.5 B2+F#3+B3/1.5 C3+G3+C4/1 D3+A3+D4/1 E2+B2+E3/3", "C5+E5+A5/1.5 D#5+F#5+B5/1.5 E5+G5+C6/1 F#5+A5+D6/1 G#5+B5+E6/3", "A5/.5 C6/.5 E6/.5 B5/.5 D#6/.5 F#6/.5 G6/1 A6/1 G#6/3", "X.....X.....X.x.|X...X...........", "....X.......X...|X.x.X...........", "X.....X.........|....X...........");
        let n = m.line(0.0, "E6/.25 B5/.25 G5/.25 E5/.25 r/3 r/1 B6/.25 G#6/.25 E6/.25 B5/.25", 0.8, 0.0, 2.0);
        m.bells(&n, 3.5, 1.2, 0.9, put(-15.0).room(0.6));
    }), 3.7)
}

fn hiscore(d: &Desk) -> St {
    cut(tune(d, 150.0, 3, |m| band(m, "G2+D3+G3/2 D3+A3+D4/2 E3+B3+E4/2 C3+G3+C4/1 D3+A3+D4/1 G2+D3+G3/4", "B4+D5+G5/2 A4+D5+F#5/2 B4+E5+G5/2 C5+E5+G5/1 D5+F#5+A5/1 D5+G5+B5/4", "D5/.5 G5/1 B5/.5 A5/1.5 F#5/.5 G5/.5 B5/1 D6/.5 E6/1 F#6/1 G6/4", "X.....X.X..x..x.|X.....X.X.x.X.x.|X...............", "....X.......X...|....X...X.X.XxXx|X...............", "X...............|X...............|X...............")), 4.6)
}
