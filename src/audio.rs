//! All sounds are synthesised at start-up into in-memory WAV files.

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use std::f32::consts::TAU;

const SR: f32 = 22050.0;
pub const SR_PUB: f32 = SR;

pub fn wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len() as u32;
    let mut b = Vec::with_capacity(44 + n as usize * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + n * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&(SR as u32).to_le_bytes());
    b.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(n * 2).to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

fn square(ph: f32, duty: f32) -> f32 {
    if ph.fract() < duty {
        1.0
    } else {
        -1.0
    }
}
fn tri(ph: f32) -> f32 {
    let f = ph.fract();
    4.0 * (f - 0.5).abs() - 1.0
}
fn sine(ph: f32) -> f32 {
    (ph * TAU).sin()
}

/// Render `secs` of audio where `f(t)` gives (frequency, amplitude, timbre 0=sine..1=square).
fn render(secs: f32, mut f: impl FnMut(f32) -> (f32, f32, f32)) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let (fr, amp, timbre) = f(t);
        ph += fr / SR;
        let s = sine(ph) * (1.0 - timbre) + square(ph, 0.5) * timbre * 0.6;
        out.push(s * amp);
    }
    // soft edges to avoid clicks
    let fade = (0.004 * SR) as usize;
    for i in 0..fade.min(n / 2) {
        let k = i as f32 / fade as f32;
        out[i] *= k;
        out[n - 1 - i] *= k;
    }
    out
}

/// Seamless loop: the phase is stretched so the waveform closes exactly.
fn render_loop(secs: f32, freq: impl Fn(f32) -> f32, amp: f32, timbre: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    let mut total = 0.0f32;
    for i in 0..n {
        total += freq(i as f32 / SR) / SR;
    }
    let k = total.round().max(1.0) / total;
    let mut ph = 0.0f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        ph += freq(i as f32 / SR) / SR * k;
        let s = sine(ph) * (1.0 - timbre) + tri(ph) * timbre;
        out.push(s * amp);
    }
    out
}

fn note(m: f32) -> f32 {
    440.0 * 2f32.powf((m - 69.0) / 12.0)
}

fn intro() -> Vec<f32> {
    // An original bouncy start-up tune (two voices).
    let step = 0.13;
    let mel: [f32; 32] = [
        76., 79., 83., 88., 86., 83., 79., 83., 74., 78., 81., 86., 84., 81., 78., 81., 76., 79., 83., 88., 91., 88., 86.,
        83., 81., 83., 84., 86., 88., 0., 88., 0.,
    ];
    let bass: [f32; 8] = [40., 47., 38., 45., 40., 47., 45., 40.];
    let n = (step * 32.0 * SR) as usize + (0.3 * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (i, &m) in mel.iter().enumerate() {
        if m == 0.0 {
            continue;
        }
        let len = if i >= 28 { step * 2.0 } else { step };
        let f = note(m);
        let s0 = (i as f32 * step * SR) as usize;
        for j in 0..(len * SR) as usize {
            let t = j as f32 / SR;
            let env = (1.0 - t / len).max(0.0).powf(0.6) * (t * 300.0).min(1.0);
            let v = square(t * f, 0.25) * 0.16 * env + sine(t * f * 2.0) * 0.05 * env;
            if s0 + j < n {
                out[s0 + j] += v;
            }
        }
    }
    for (i, &m) in bass.iter().enumerate() {
        let f = note(m);
        for beat in 0..2 {
            let s0 = ((i * 4 + beat * 2) as f32 * step * SR) as usize;
            let len = step * 1.7;
            for j in 0..(len * SR) as usize {
                let t = j as f32 / SR;
                let env = (1.0 - t / len).max(0.0) * (t * 300.0).min(1.0);
                if s0 + j < n {
                    out[s0 + j] += tri(t * f) * 0.28 * env;
                }
            }
        }
    }
    out
}

fn death() -> Vec<f32> {
    let mut out = Vec::new();
    for i in 0..11 {
        let i = i as f32;
        let seg = render(0.105, |t| {
            let k = t / 0.105;
            let f = (820.0 - 55.0 * i) * (1.0 - 0.45 * k) + 40.0 * (t * 60.0).sin();
            (f, 0.30 * (1.0 - 0.3 * k), 0.35)
        });
        out.extend(seg);
    }
    for _ in 0..2 {
        out.extend(render(0.1, |t| (180.0 - 900.0 * t, 0.35 * (1.0 - t * 8.0).max(0.0), 0.8)));
        out.extend(vec![0.0; (0.05 * SR) as usize]);
    }
    out
}

fn bell(freqs: &[f32], secs: f32, amp: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let env = (-t * 6.0).exp() * (t * 400.0).min(1.0);
            freqs.iter().map(|f| sine(t * f)).sum::<f32>() / freqs.len() as f32 * env * amp
        })
        .collect()
}

/// Calm, original pentatonic theme for the story acts (loops seamlessly).
fn story_tune() -> Vec<f32> {
    let step = 0.2;
    // A minor pentatonic phrase, 32 steps; 0 = rest
    let mel: [f32; 32] = [
        69., 0., 72., 74., 76., 0., 74., 72., 69., 0., 67., 69., 72., 0., 0., 0., 76., 0., 79., 81., 79., 0., 76., 74., 72.,
        0., 74., 76., 69., 0., 0., 0.,
    ];
    let n = (step * 32.0 * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut add = |start: f32, f: f32, len: f32, amp: f32, kind: u8| {
        let s0 = (start * SR) as usize;
        for j in 0..(len * SR) as usize {
            let t = j as f32 / SR;
            let env = (-t * if kind == 0 { 5.0 } else { 2.5 }).exp() * (t * 500.0).min(1.0);
            let v = match kind {
                0 => (tri(t * f) * 0.7 + sine(t * f * 2.0) * 0.3) * env,
                1 => sine(t * f) * env,
                _ => {
                    let noise = ((j as f32 * 12.9898).sin() * 43758.547).fract() * 2.0 - 1.0;
                    (sine(t * (90.0 - 60.0 * t)) * 0.8 + noise * 0.2) * (-t * 18.0).exp()
                }
            };
            let i = (s0 + j) % n;
            out[i] += v * amp;
        }
    };
    for (i, &m) in mel.iter().enumerate() {
        if m > 0.0 {
            add(i as f32 * step, note(m), 0.9, 0.22, 0);
        }
    }
    for (i, &m) in [45.0f32, 43.0, 41.0, 40.0].iter().enumerate() {
        add(i as f32 * step * 8.0, note(m), step * 8.0, 0.25, 1);
    }
    for k in 0..8 {
        add(k as f32 * step * 4.0, 0.0, 0.25, 0.35, 2);
    }
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loop {
    None,
    Siren(usize),
    Fright,
    Eyes,
    Story,
}

/// The sound themes the player can choose in Settings.
pub const THEMES: [&str; 2] = ["ARCADE", "ROCK"];

/// The raw samples of one theme, before loading.
pub struct Raw {
    pub chomp: Vec<Vec<f32>>,
    pub siren: Vec<Vec<f32>>,
    pub fright: Vec<f32>,
    pub eyes: Vec<f32>,
    pub eat_ghost: Vec<f32>,
    pub chaser_hits: Vec<Vec<f32>>,
    pub power_up: Vec<f32>,
    pub award: Vec<f32>,
    pub fruit: Vec<f32>,
    pub death: Vec<f32>,
    pub extra: Vec<f32>,
    pub intro: Vec<f32>,
    pub select: Vec<f32>,
    pub clear: Vec<f32>,
    pub story: Vec<f32>,
}

impl Raw {
    /// Every sound with a file-friendly name (for the developer export).
    pub fn named(&self) -> Vec<(String, &Vec<f32>)> {
        let mut v: Vec<(String, &Vec<f32>)> = Vec::new();
        for (i, s) in self.chomp.iter().enumerate() {
            v.push((format!("chomp_{}", i + 1), s));
        }
        for (i, s) in self.siren.iter().enumerate() {
            v.push((format!("siren_{}", i + 1), s));
        }
        for (i, s) in self.chaser_hits.iter().enumerate() {
            v.push((format!("chaser_hit_{}", i + 1), s));
        }
        for (n, s) in [
            ("power_music", &self.fright),
            ("eyes", &self.eyes),
            ("trap_strike", &self.eat_ghost),
            ("power_pill", &self.power_up),
            ("award_all_four", &self.award),
            ("belt", &self.fruit),
            ("death", &self.death),
            ("extra_life", &self.extra),
            ("game_start", &self.intro),
            ("select", &self.select),
            ("level_clear", &self.clear),
            ("story", &self.story),
        ] {
            v.push((n.to_string(), s));
        }
        v
    }
}

/// The classic arcade theme: square and sine blips, sweeps and bells.
pub fn arcade_raw() -> Raw {
    let c1 = render(0.085, |t| (560.0 - 2600.0 * t, 0.32, 0.55));
    let c2 = render(0.085, |t| (340.0 + 2600.0 * t, 0.32, 0.55));
    let siren = (0..4)
        .map(|k| {
            let kf = k as f32;
            let period = 0.42 - 0.05 * kf;
            let lo = 360.0 + 70.0 * kf;
            let hi = 720.0 + 110.0 * kf;
            render_loop(
                period,
                move |t| {
                    let x = t / period;
                    let tri = 1.0 - (2.0 * x - 1.0).abs();
                    lo + (hi - lo) * tri
                },
                0.14,
                0.25,
            )
        })
        .collect();
    let gulp = |lift: f32| render(0.5, move |t| (140.0 * lift * (1.0 + 18.0 * t * t), 0.3 * (1.0 - t * 1.4).max(0.2), 0.7));
    let mut fruit = Vec::new();
    for f in [784.0, 988.0, 1175.0, 1568.0, 2093.0] {
        fruit.extend(render(0.06, move |_| (f, 0.25, 0.3)));
    }
    let mut ex = Vec::new();
    for _ in 0..3 {
        ex.extend(bell(&[1046.5, 1568.0, 2093.0], 0.16, 0.5));
    }
    let mut clr = Vec::new();
    for m in [72., 76., 79., 84.] {
        clr.extend(bell(&[note(m), note(m + 12.0)], 0.12, 0.45));
    }
    // all four caught: a climbing bell fanfare ending on a long chord
    let mut award = Vec::new();
    for m in [72., 76., 79., 84., 79., 84.] {
        award.extend(bell(&[note(m), note(m + 12.0)], 0.11, 0.5));
    }
    award.extend(bell(&[note(84.), note(88.), note(91.), note(96.)], 0.9, 0.6));
    Raw {
        chomp: vec![c1, c2],
        siren,
        fright: render_loop(0.18, |t| 160.0 + 3200.0 * t, 0.16, 0.9),
        eyes: render_loop(0.11, |t| 1500.0 - 6000.0 * t, 0.12, 0.3),
        eat_ghost: gulp(1.0),
        chaser_hits: vec![gulp(1.0), gulp(1.19), gulp(1.335)],
        power_up: render(0.32, |t| (220.0 + 1800.0 * t + 60.0 * (t * 70.0).sin(), 0.28 * (1.0 - t * 2.2).max(0.15), 0.6)),
        award,
        fruit,
        death: death(),
        extra: ex,
        intro: intro(),
        select: render(0.12, |t| (880.0 + 3000.0 * t, 0.25, 0.4)),
        clear: clr,
        story: story_tune(),
    }
}

/// The rock theme: the same band throughout (see anthem.rs).
pub fn rock_raw() -> Raw {
    use crate::anthem as a;
    Raw {
        chomp: vec![a::rock_chomp(0), a::rock_chomp(1)],
        siren: (0..4).map(a::rock_siren).collect(),
        fright: a::chase_loop(),
        eyes: a::rock_eyes(),
        eat_ghost: a::rock_trap_kill(),
        chaser_hits: (0..3).map(a::chaser_hit).collect(),
        power_up: a::power_up(),
        award: a::award(),
        fruit: a::rock_belt(),
        death: a::rock_death(),
        extra: a::rock_extra(),
        intro: a::rock_intro(),
        select: a::rock_select(),
        clear: a::rock_clear(),
        story: a::rock_story(),
    }
}

/// One theme's loaded sounds.
#[derive(Default)]
struct Set {
    chomp: Vec<Sound>,
    siren: Vec<Sound>,
    fright: Option<Sound>,
    eyes: Option<Sound>,
    /// star trap strikes a chaser
    eat_ghost: Option<Sound>,
    /// the 1st, 2nd and 3rd chaser on one pill
    chaser_hits: Vec<Sound>,
    /// power pill eaten
    power_up: Option<Sound>,
    /// all four chasers caught on one power pill
    award: Option<Sound>,
    fruit: Option<Sound>,
    death: Option<Sound>,
    extra: Option<Sound>,
    intro: Option<Sound>,
    select: Option<Sound>,
    clear: Option<Sound>,
    story: Option<Sound>,
    /// lengths (seconds) of the one-shot cues, for the sound test
    lens: Vec<(&'static str, f32)>,
}

impl Set {
    fn count(&self) -> usize {
        self.chomp.len()
            + self.siren.len()
            + self.chaser_hits.len()
            + [&self.fright, &self.eyes, &self.eat_ghost, &self.fruit, &self.death, &self.extra, &self.intro, &self.select, &self.clear, &self.story, &self.power_up, &self.award]
                .iter()
                .filter(|s| s.is_some())
                .count()
    }
    fn one_shots(&self) -> Vec<&Sound> {
        let mut v: Vec<&Sound> = [&self.intro, &self.death, &self.extra, &self.eat_ghost, &self.fruit, &self.clear, &self.power_up, &self.award, &self.select]
            .into_iter()
            .flatten()
            .collect();
        v.extend(self.chaser_hits.iter());
        v.extend(self.chomp.iter());
        v
    }
}

async fn load(samples: Vec<f32>) -> Option<Sound> {
    load_sound_from_bytes(&wav(&samples)).await.ok()
}

async fn load_set(r: Raw) -> Set {
    let secs = |v: &Vec<f32>| v.len() as f32 / SR;
    let lens = vec![
        ("power", secs(&r.power_up)),
        ("hit", r.chaser_hits.first().map_or(0.5, |v| secs(v))),
        ("award", secs(&r.award)),
        ("chomp", r.chomp.first().map_or(0.1, |v| secs(v))),
        ("fruit", secs(&r.fruit)),
        ("trap", secs(&r.eat_ghost)),
        ("extra", secs(&r.extra)),
        ("clear", secs(&r.clear)),
        ("intro", secs(&r.intro)),
        ("death", secs(&r.death)),
    ];
    let mut s = Set { lens, ..Set::default() };
    for c in r.chomp {
        if let Some(x) = load(c).await {
            s.chomp.push(x);
        }
    }
    for c in r.siren {
        if let Some(x) = load(c).await {
            s.siren.push(x);
        }
    }
    for c in r.chaser_hits {
        if let Some(x) = load(c).await {
            s.chaser_hits.push(x);
        }
    }
    s.fright = load(r.fright).await;
    s.eyes = load(r.eyes).await;
    s.eat_ghost = load(r.eat_ghost).await;
    s.power_up = load(r.power_up).await;
    s.award = load(r.award).await;
    s.fruit = load(r.fruit).await;
    s.death = load(r.death).await;
    s.extra = load(r.extra).await;
    s.intro = load(r.intro).await;
    s.select = load(r.select).await;
    s.clear = load(r.clear).await;
    s.story = load(r.story).await;
    s
}

pub struct Audio {
    sets: Vec<Set>,
    /// the chosen sound theme (index into THEMES)
    pub theme: usize,
    current: Loop,
    /// which theme's sound the current loop belongs to
    current_set: usize,
    chomp_flip: usize,
    pub muted: bool,
    pub enabled: bool,
}

impl Audio {
    pub fn silent() -> Audio {
        Audio { sets: Vec::new(), theme: 0, current: Loop::None, current_set: 0, chomp_flip: 0, muted: true, enabled: false }
    }

    pub async fn new(theme: usize) -> Audio {
        let mut a = Audio::silent();
        a.enabled = true;
        a.muted = false;
        a.theme = theme.min(THEMES.len() - 1);
        a.sets.push(load_set(arcade_raw()).await);
        a.sets.push(load_set(rock_raw()).await);
        a
    }

    fn set(&self) -> Option<&Set> {
        self.sets.get(self.theme)
    }

    /// Switch theme; whatever is playing stops so nothing from the old theme lingers.
    pub fn set_theme(&mut self, t: usize) {
        let t = t.min(THEMES.len() - 1);
        if t != self.theme {
            self.stop_all();
            self.theme = t;
        }
    }

    /// Length in seconds of a one-shot cue in the current theme.
    pub fn cue_secs(&self, key: &str) -> f32 {
        self.set().and_then(|s| s.lens.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)).unwrap_or(0.5)
    }

    fn one(&self, s: &Option<Sound>, vol: f32) {
        if self.muted || !self.enabled {
            return;
        }
        if let Some(s) = s {
            play_sound(s, PlaySoundParams { looped: false, volume: vol });
        }
    }

    pub fn chomp(&mut self) {
        if self.muted {
            return;
        }
        self.chomp_flip ^= 1;
        let Some(set) = self.set() else { return };
        if set.chomp.is_empty() {
            return;
        }
        let s = &set.chomp[self.chomp_flip % set.chomp.len()];
        stop_sound(s);
        play_sound(s, PlaySoundParams { looped: false, volume: 0.6 });
    }
    /// A star trap struck a chaser.
    pub fn eat_ghost(&self) {
        if let Some(s) = self.set() {
            self.one(&s.eat_ghost, 0.7);
        }
    }
    /// Nubby ate a power pill.
    pub fn power_up(&self) {
        if let Some(set) = self.set() {
            if let Some(s) = &set.power_up {
                stop_sound(s);
            }
            self.one(&set.power_up, 0.8);
        }
    }
    /// A chaser was eaten; `count` is how many on this pill so far (1-4).
    /// The fourth plays the victory fanfare instead.
    pub fn eat_chaser(&self, count: usize) {
        let Some(set) = self.set() else { return };
        if count >= 4 {
            self.one(&set.award, 0.9);
        } else if let Some(s) = set.chaser_hits.get(count.saturating_sub(1)) {
            if !self.muted && self.enabled {
                play_sound(s, PlaySoundParams { looped: false, volume: 0.8 });
            }
        } else {
            self.eat_ghost();
        }
    }
    pub fn fruit(&self) {
        if let Some(s) = self.set() {
            self.one(&s.fruit, 0.7);
        }
    }
    pub fn death(&self) {
        if let Some(s) = self.set() {
            self.one(&s.death, 0.8);
        }
    }
    pub fn extra(&self) {
        if let Some(s) = self.set() {
            self.one(&s.extra, 0.7);
        }
    }
    pub fn intro(&self) {
        if let Some(s) = self.set() {
            self.one(&s.intro, 0.75);
        }
    }
    pub fn select(&self) {
        if let Some(s) = self.set() {
            self.one(&s.select, 0.6);
        }
    }
    pub fn clear(&self) {
        if let Some(s) = self.set() {
            self.one(&s.clear, 0.6);
        }
    }

    fn loop_sound(&self, set: usize, l: Loop) -> Option<&Sound> {
        let s = self.sets.get(set)?;
        match l {
            Loop::None => None,
            Loop::Siren(k) => s.siren.get(k),
            Loop::Fright => s.fright.as_ref(),
            Loop::Eyes => s.eyes.as_ref(),
            Loop::Story => s.story.as_ref(),
        }
    }

    /// Keep exactly one background loop playing (siren, power music, eyes or story).
    pub fn set_loop(&mut self, l: Loop) {
        let l = if self.muted || !self.enabled { Loop::None } else { l };
        if l == self.current && self.current_set == self.theme {
            return;
        }
        if let Some(s) = self.loop_sound(self.current_set, self.current) {
            stop_sound(s);
        }
        if let Some(s) = self.loop_sound(self.theme, l) {
            play_sound(s, PlaySoundParams { looped: true, volume: 0.55 });
        }
        self.current = l;
        self.current_set = self.theme;
    }

    pub fn stop_all(&mut self) {
        self.set_loop(Loop::None);
        for set in &self.sets {
            for s in set.one_shots() {
                stop_sound(s);
            }
        }
    }

    /// Sounds loaded across every theme.
    pub fn loaded(&self) -> usize {
        self.sets.iter().map(|s| s.count()).sum()
    }

    /// Sounds loaded in each theme.
    pub fn per_theme(&self) -> Vec<usize> {
        self.sets.iter().map(|s| s.count()).collect()
    }

    pub fn toggle_mute(&mut self) {
        if self.muted {
            self.muted = false;
        } else {
            self.stop_all();
            self.muted = true;
        }
    }
}
