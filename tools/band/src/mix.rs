//! Writing parts down, and the mixing desk.

use crate::dsp::*;
use crate::inst::{self, Note, Patch};
use rustysynth::SoundFont;
use std::sync::Arc;

pub struct Desk {
    pub font: Arc<SoundFont>,
}

/// "E4", "F#3", "Bb2" -> note number (C4 is 60).
pub fn pitch(s: &str) -> f32 {
    let b = s.as_bytes();
    let base = [9, 11, 0, 2, 4, 5, 7][(b[0].to_ascii_uppercase() - b'A') as usize];
    let (k, acc) = match b.get(1) {
        Some(b'#') => (2, 1),
        Some(b'b') => (2, -1),
        _ => (1, 0),
    };
    let oct: i32 = s[k..].parse().unwrap_or_else(|_| panic!("bad note {s}"));
    ((oct + 1) * 12 + base + acc) as f32
}

/// The notes of a chord name from `low` upwards: "Em", "C", "B7", "Dsus4", "A5".
pub fn chord(name: &str) -> (f32, Vec<f32>) {
    let k = if name.len() > 1 && matches!(name.as_bytes()[1], b'#' | b'b') { 2 } else { 1 };
    let root = pitch(&format!("{}0", &name[..k])) - 12.0;
    let iv: &[f32] = match &name[k..] {
        "" => &[0.0, 4.0, 7.0],
        "m" => &[0.0, 3.0, 7.0],
        "5" => &[0.0, 7.0],
        "7" => &[0.0, 4.0, 7.0, 10.0],
        "m7" => &[0.0, 3.0, 7.0, 10.0],
        "maj7" => &[0.0, 4.0, 7.0, 11.0],
        "sus4" => &[0.0, 5.0, 7.0],
        "sus2" => &[0.0, 2.0, 7.0],
        "add9" => &[0.0, 4.0, 7.0, 14.0],
        "madd9" => &[0.0, 3.0, 7.0, 14.0],
        "dim" => &[0.0, 3.0, 6.0],
        q => panic!("chord {q}"),
    };
    (root, iv.to_vec())
}

/// Nearest octave of pitch class `pc` at or above `low`.
pub fn above(pc: f32, low: f32) -> f32 {
    let mut p = pc.rem_euclid(12.0);
    while p < low {
        p += 12.0;
    }
    p
}

/// A song being put together.
pub struct Mix<'a> {
    pub desk: &'a Desk,
    pub bpm: f32,
    pub bars: usize,
    /// with the ringing past the end
    pub n: usize,
    pub len: usize,
    dry: St,
    room: St,
    echo: St,
    duck: Vec<f32>,
    pub kick: Vec<Note>,
    rng: Rng,
    pub hall: f32,
    /// how loud each part sits, printed with STEMS=1
    pub parts: Vec<(String, f32)>,
}

#[derive(Clone, Copy)]
pub struct Put {
    pub gain: f32,
    pub pan: f32,
    pub room: f32,
    pub echo: f32,
    pub duck: f32,
}

pub fn put(gain: f32) -> Put {
    Put { gain, pan: 0.0, room: 0.12, echo: 0.0, duck: 0.0 }
}
impl Put {
    pub fn pan(self, v: f32) -> Put {
        Put { pan: v, ..self }
    }
    pub fn room(self, v: f32) -> Put {
        Put { room: v, ..self }
    }
    pub fn echo(self, v: f32) -> Put {
        Put { echo: v, ..self }
    }
    pub fn duck(self, v: f32) -> Put {
        Put { duck: v, ..self }
    }
}

impl<'a> Mix<'a> {
    pub fn new(desk: &'a Desk, bpm: f32, bars: usize, seed: u64) -> Mix<'a> {
        let len = (bars as f32 * 4.0 * 60.0 / bpm * SR).round() as usize;
        let n = len + (5.0 * SR) as usize;
        Mix { desk, bpm, bars, n, len, dry: St::new(n), room: St::new(n), echo: St::new(n), duck: vec![1.0; n], kick: vec![], rng: Rng(seed * 6007 + 17), hall: 2.0, parts: vec![] }
    }

    pub fn beat(&self, b: f32) -> f32 {
        b * 60.0 / self.bpm
    }

    /// Notes from text: "E5/1.5 G5/.5 r/1 E4+B4/2". `!` after a note plays it louder,
    /// `*` with the palm on the strings.
    pub fn line(&mut self, bar: f32, text: &str, vel: f32, shift: f32, gate: f32) -> Vec<Note> {
        let mut b = bar * 4.0;
        let mut o = vec![];
        for w in text.split_whitespace() {
            if w == "|" {
                continue;
            }
            let (p, d) = w.split_once('/').unwrap_or((w, "1"));
            let d: f32 = d.parse().unwrap_or_else(|_| panic!("bad length {w}"));
            if p != "r" {
                let late = self.rng.bi() * 0.004;
                for q in p.split('+') {
                    let loud = if q.ends_with('!') { 1.18 } else { 1.0 };
                    let mute = q.ends_with('*');
                    let q = q.trim_end_matches(['!', '*']);
                    o.push(Note { t: (self.beat(b) + late).max(0.0), d: self.beat(d) * gate, p: pitch(q) + shift, v: (vel * loud * (0.96 + 0.08 * self.rng.next())).min(1.0), mute });
                }
            }
            b += d;
        }
        o
    }

    /// A steady pattern over a chord change: `steps` a bar, each character picks a chord
    /// tone (0-9, going up through the octaves), `.` rests, `-` holds the last note.
    pub fn arp(&mut self, bar: usize, chords: &[&str], pat: &str, low: f32, vel: f32, gate: f32) -> Vec<Note> {
        let c: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
        let mut o: Vec<Note> = vec![];
        for (i, name) in chords.iter().enumerate() {
            let (root, iv) = chord(name);
            let mut tones: Vec<f32> = iv.iter().map(|k| above(root + k, low)).collect();
            tones.sort_by(|a, b| a.total_cmp(b));
            let step = 4.0 / c.len() as f32;
            for (k, ch) in c.iter().enumerate() {
                let b = (bar + i) as f32 * 4.0 + k as f32 * step;
                if let Some(d) = ch.to_digit(10) {
                    let d = d as usize;
                    let p = tones[d % tones.len()] + 12.0 * (d / tones.len()) as f32;
                    let acc = if k % 4 == 0 { 1.0 } else { 0.84 };
                    o.push(Note { t: self.beat(b) + self.rng.next() * 0.003, d: self.beat(step) * gate, p, v: vel * acc * (0.94 + 0.12 * self.rng.next()), mute: false });
                } else if *ch == '-' {
                    let more = self.beat(step);
                    if let Some(n) = o.last_mut() {
                        n.d += more;
                    }
                }
            }
        }
        o
    }

    /// Whole chords held for a bar each (or `len` beats).
    pub fn hold(&mut self, bar: usize, chords: &[&str], low: f32, vel: f32, len: f32) -> Vec<Note> {
        let mut o = vec![];
        for (i, name) in chords.iter().enumerate() {
            let (root, iv) = chord(name);
            for k in iv {
                o.push(Note { t: self.beat((bar + i) as f32 * 4.0), d: self.beat(len), p: above(root + k, low), v: vel, mute: false });
            }
        }
        o
    }

    /// Power chords in a rhythm: `X` open, `x` palm-muted chord, `o` palm-muted root,
    /// `-` ring on, `.` stop. `low` is the lowest string.
    pub fn riff(&mut self, bar: usize, chords: &[&str], pat: &str, low: f32, vel: f32) -> Vec<Note> {
        let c: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
        let mut o: Vec<Note> = vec![];
        let mut from = 0;
        for (i, name) in chords.iter().enumerate() {
            let root = above(chord(name).0, low);
            let step = 4.0 / c.len() as f32;
            for (k, ch) in c.iter().enumerate() {
                let t = self.beat((bar + i) as f32 * 4.0 + k as f32 * step) + self.rng.next() * 0.002;
                let d = self.beat(step);
                match ch {
                    'X' | 'x' => {
                        from = o.len();
                        let m = *ch == 'x';
                        for (q, v) in [(0.0, 1.0), (7.0, 0.9), (12.0, 0.7)] {
                            o.push(Note { t, d: d * if m { 0.8 } else { 0.97 }, p: root + q, v: vel * v * if m { 0.85 } else { 1.0 }, mute: m });
                        }
                    }
                    'o' => {
                        from = o.len();
                        o.push(Note { t, d: d * 0.8, p: root, v: vel * (0.85 + 0.15 * self.rng.next()), mute: true });
                    }
                    '-' => {
                        for n in &mut o[from..] {
                            n.d += d;
                        }
                    }
                    _ => {}
                }
            }
        }
        o
    }

    /// Bass following the chords: digits as in `arp` are chord tones, `r` the root,
    /// `R` the root an octave up, `-` holds.
    pub fn bass(&mut self, bar: usize, chords: &[&str], pat: &str, low: f32, vel: f32) -> Vec<Note> {
        let c: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
        let mut o: Vec<Note> = vec![];
        for (i, name) in chords.iter().enumerate() {
            let root = above(chord(name).0, low);
            let step = 4.0 / c.len() as f32;
            for (k, ch) in c.iter().enumerate() {
                let t = self.beat((bar + i) as f32 * 4.0 + k as f32 * step);
                let p = match ch {
                    'r' => root,
                    'R' => root + 12.0,
                    '5' => root + 7.0,
                    '3' => root + if chord(name).1.contains(&3.0) { 3.0 } else { 4.0 },
                    '-' => {
                        let more = self.beat(step);
                        if let Some(n) = o.last_mut() {
                            n.d += more;
                        }
                        continue;
                    }
                    _ => continue,
                };
                o.push(Note { t, d: self.beat(step) * 0.92, p, v: vel * if k % 4 == 0 { 1.0 } else { 0.86 }, mute: false });
            }
        }
        o
    }

    /// Hits on one drum: a character for every step of a bar, repeated over `bars`.
    /// `X` accent, `x` normal, `o` soft ghost note.
    pub fn hits(&mut self, bar: usize, bars: usize, key: i32, pat: &str, vel: f32) -> Vec<Note> {
        let c: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
        let mut o = vec![];
        let per = c.iter().filter(|c| **c == '|').count() + 1;
        let c: Vec<char> = c.into_iter().filter(|c| *c != '|').collect();
        let steps = c.len() / per;
        for b in 0..bars {
            for k in 0..steps {
                let v = match c[(b % per) * steps + k] {
                    'X' => 1.0,
                    'x' => 0.80,
                    'o' => 0.38,
                    _ => continue,
                };
                let t = self.beat((bar + b) as f32 * 4.0 + k as f32 * 4.0 / steps as f32) + self.rng.bi() * 0.0025;
                o.push(Note { t: t.max(0.0), d: 0.3, p: key as f32, v: (vel * v * (0.93 + 0.14 * self.rng.next())).min(1.0), mute: false });
            }
        }
        o
    }

    fn note(&mut self, what: &str, s: &St, gain: f32) {
        if std::env::var("STEMS").is_ok() {
            self.parts.push((what.to_string(), loudness(s) + gain));
        }
    }

    /// Set a part to how loud its job wants it (LUFS while it's playing); what's asked for
    /// in `p.gain` counts from `usual`.
    fn seat(&mut self, what: &str, s: &mut St, p: Put, usual: f32, level: f32) {
        let want = level + p.gain - usual;
        s.gain(db((want - loudness(s)).clamp(-60.0, 60.0)));
        self.note(what, s, 0.0);
        self.track(s, Put { gain: 0.0, ..p });
    }

    pub fn bells(&mut self, notes: &[Note], ratio: f32, depth: f32, ring: f32, p: Put) {
        let mut s = inst::bell(notes, self.n, ratio, depth, ring);
        self.seat("bells", &mut s, p, -15.0, -22.0);
    }

    fn track(&mut self, s: &St, p: Put) {
        let g = db(p.gain);
        if p.duck > 0.0 {
            let mut k = s.clone();
            for i in 0..k.len().min(self.duck.len()) {
                let d = 1.0 - p.duck * (1.0 - self.duck[i]);
                k.l[i] *= d;
                k.r[i] *= d;
            }
            self.dry.add(&k, g, p.pan);
            self.room.add(&k, g * p.room, p.pan);
            self.echo.add(&k, g * p.echo, p.pan);
        } else {
            self.dry.add(s, g, p.pan);
            self.room.add(s, g * p.room, p.pan);
            self.echo.add(s, g * p.echo, p.pan);
        }
    }

    /// A sampled instrument, tidied: rumble off, a little air.
    pub fn play(&mut self, prog: i32, notes: &[Note], p: Put) {
        let mut s = inst::sampled(&self.desk.font, prog, notes, self.n);
        s.each(|v| {
            Bq::hp(if prog < 40 && prog >= 32 { 32.0 } else { 110.0 }, 0.7).run(v);
            Bq::high(6000.0, 2.0).run(v);
        });
        self.seat(&format!("gm{prog}"), &mut s, p, -6.0, -20.0);
    }

    pub fn synth(&mut self, patch: &Patch, notes: &[Note], p: Put) {
        let mut s = inst::synth(notes, self.n, patch, notes.len() as u64 + 1);
        if patch.sub == 0.0 {
            s.each(|v| Bq::hp(150.0, 0.7).run(v));
        }
        let (usual, level) = patch.seat;
        self.seat("synth", &mut s, p, usual, level);
    }

    pub fn guitars(&mut self, notes: &[Note], gain: f32, bright: f32, p: Put) {
        let mut s = inst::guitars(notes, self.n, gain, bright, notes.len() as u64 + 3);
        s.width(1.15);
        self.seat("guitars", &mut s, p, -10.5, -18.5);
    }

    pub fn lead(&mut self, notes: &[Note], p: Put) {
        let mut s = inst::lead_guitar(notes, self.n, notes.len() as u64 + 9);
        self.seat("lead", &mut s, p, -11.0, -17.5);
    }

    /// Bass guitar with some teeth, over a clean low end.
    pub fn bass_guitar(&mut self, notes: &[Note], p: Put) {
        let mut s = inst::sampled(&self.desk.font, 34, notes, self.n);
        for i in 0..s.len() {
            let m = (s.l[i] + s.r[i]) * 0.5;
            s.l[i] = m;
        }
        let mut lo = s.l.clone();
        let mut hi = s.l.clone();
        Bq::lp(210.0, 0.7).run(&mut lo);
        Bq::hp(240.0, 0.7).run(&mut hi);
        drive(&mut hi, 14.0);
        Bq::lp(2700.0, 0.7).run(&mut hi);
        let v = lo.iter().zip(&hi).map(|(a, b)| a * 2.4 + b * 0.20).collect();
        let mut s = St::mono(v);
        squeeze(&mut s, None, -20.0, 5.0, 0.008, 0.10, 6.0);
        self.seat("bass", &mut s, p, -6.5, -16.5);
    }

    /// The kit: kick and snare are layered with synthesised weight and crack, all of it
    /// squashed together and blended back under itself.
    pub fn drums(&mut self, kit: i32, kick: &[Note], snare: &[Note], rest: &[Note], g: f32, room: f32) {
        let f = &self.desk.font;
        let n = self.n;
        let mut k = inst::sampled(f, kit, kick, n);
        k.each(|v| {
            Bq::hp(34.0, 0.7).run(v);
            Bq::peak(320.0, 0.9, -6.0).run(v);
            Bq::peak(3600.0, 0.9, 6.0).run(v);
        });
        let th = inst::thump(kick, n);
        let mut s = inst::sampled(f, kit, snare, n);
        s.each(|v| Bq::hp(120.0, 0.7).run(v));
        let cr = inst::crack(snare, n);
        let mut o = inst::sampled(f, kit, rest, n);
        o.each(|v| {
            Bq::hp(90.0, 0.7).run(v);
            Bq::high(7000.0, 3.0).run(v);
        });
        let mut bus = St::new(n);
        bus.add(&k, 1.0, 0.0);
        bus.add(&th, 0.62, 0.0);
        bus.add(&s, 1.0, 0.0);
        bus.add(&cr, 0.30, 0.0);
        bus.add(&o, 0.85, 0.0);
        let mut fat = bus.clone();
        squeeze(&mut fat, None, -30.0, 10.0, 0.002, 0.12, 14.0);
        bus.add(&fat, 0.32, 0.0);
        let g = -13.5 + (g + 4.0) - loudness(&bus);
        self.note("drums", &bus, g);
        let g = db(g);
        self.dry.add(&bus, g, 0.0);
        let mut wet = St::new(n);
        wet.add(&s, 1.0, 0.0);
        wet.add(&cr, 0.3, 0.0);
        wet.add(&o, 0.35, 0.0);
        self.room.add(&wet, g * room, 0.0);
        // everything marked `duck` dips under the kick
        for h in kick {
            let a = (h.t * SR) as usize;
            for i in 0..(0.20 * SR) as usize {
                if a + i < n {
                    let k = i as f32 / (0.20 * SR);
                    self.duck[a + i] = self.duck[a + i].min(0.25 + 0.75 * k * k);
                }
            }
        }
    }

    /// Cut out the pump map ahead of the drums being played.
    pub fn pump(&mut self, kick: &[Note]) {
        for h in kick {
            let a = (h.t * SR) as usize;
            for i in 0..(0.22 * SR) as usize {
                if a + i < self.n {
                    let k = i as f32 / (0.22 * SR);
                    self.duck[a + i] = self.duck[a + i].min(0.2 + 0.8 * k * k);
                }
            }
        }
    }

    /// Mix down. A loop has its ringing tail folded back over its start.
    pub fn finish(self, lufs: f32, looped: bool) -> St {
        if !self.parts.is_empty() {
            let l: Vec<String> = self.parts.iter().map(|(n, v)| format!("{n} {v:.0}")).collect();
            println!("bpm {} : {} | wet {:.0}", self.bpm, l.join(", "), loudness(&self.room));
        }
        let wet = hall(&self.room, self.hall, 0.32, 0.018);
        let ec = echo(&self.echo, self.beat(0.75), 0.38);
        let mut o = self.dry;
        o.add(&wet, 1.0, 0.0);
        o.add(&ec, 1.0, 0.0);
        let len = self.len;
        if looped {
            for i in len..o.len() {
                let (l, r) = (o.l[i], o.r[i]);
                let k = (i - len) % len;
                o.l[k] += l;
                o.r[k] += r;
            }
            o.l.truncate(len);
            o.r.truncate(len);
        }
        master(o, lufs, looped)
    }
}

pub fn master(mut o: St, lufs: f32, looped: bool) -> St {
    // filters settle over a first trip round the loop
    let n = o.len();
    let warm = if looped { (0.5 * SR) as usize } else { 0 };
    o.each(|v| {
        let mut p: Vec<f32> = v[n - warm.min(n)..].to_vec();
        p.extend_from_slice(v);
        Bq::hp(30.0, 0.7).run(&mut p);
        Bq::low(90.0, 0.8).run(&mut p);
        Bq::peak(320.0, 0.8, -1.5).run(&mut p);
        Bq::peak(5200.0, 0.7, 1.5).run(&mut p);
        Bq::high(8500.0, 4.5).run(&mut p);
        *v = p.split_off(warm.min(n));
    });
    // the bottom stays in the middle
    let (mut a, mut b) = (Bq::lp(110.0, 0.6), Bq::lp(110.0, 0.6));
    for i in 0..n {
        let (l, r) = (a.go(o.l[i]), b.go(o.r[i]));
        let m = (l + r) * 0.5;
        o.l[i] += m - l;
        o.r[i] += m - r;
    }
    o.gain(db(-16.0 - loudness(&o)));
    squeeze(&mut o, None, -14.0, 1.9, 0.018, 0.16, 1.5);
    for _ in 0..3 {
        let g = lufs - loudness(&o);
        o.gain(db(g));
        o.each(|v| v.iter_mut().for_each(|x| {
            // gentle rounding of the very top
            let a = x.abs();
            if a > 0.7 {
                *x = x.signum() * (0.7 + 0.35 * ((a - 0.7) / 0.35).tanh());
            }
        }));
        limit(&mut o, 0.93, looped);
    }
    o
}
