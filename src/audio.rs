//! All sounds are synthesised at start-up into in-memory WAV files.

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loop {
    None,
    Siren(usize),
    Fright,
    Eyes,
    Story,
}

/// The game's sound set (one rock band throughout).
pub const THEMES: [&str; 1] = ["ROCK"];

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
    pub shield_up: Vec<f32>,
    pub shield_block: Vec<f32>,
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
            ("shield_up", &self.shield_up),
            ("shield_block", &self.shield_block),
        ] {
            v.push((n.to_string(), s));
        }
        v
    }
}

/// The game's sounds: the same rock band throughout (see anthem.rs).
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
        shield_up: a::rock_shield_up(),
        shield_block: a::rock_shield_block(),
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
    /// shield switched on / shield blocks a chaser
    shield_up: Option<Sound>,
    shield_block: Option<Sound>,
    /// lengths (seconds) of the one-shot cues, for the sound test
    lens: Vec<(&'static str, f32)>,
}

impl Set {
    fn count(&self) -> usize {
        self.chomp.len()
            + self.siren.len()
            + self.chaser_hits.len()
            + [&self.fright, &self.eyes, &self.eat_ghost, &self.fruit, &self.death, &self.extra, &self.intro, &self.select, &self.clear, &self.story, &self.power_up, &self.award, &self.shield_up, &self.shield_block]
                .iter()
                .filter(|s| s.is_some())
                .count()
    }
    fn one_shots(&self) -> Vec<&Sound> {
        let mut v: Vec<&Sound> = [&self.intro, &self.death, &self.extra, &self.eat_ghost, &self.fruit, &self.clear, &self.power_up, &self.award, &self.select, &self.shield_up, &self.shield_block]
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
        ("shield", secs(&r.shield_up)),
        ("block", secs(&r.shield_block)),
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
    s.shield_up = load(r.shield_up).await;
    s.shield_block = load(r.shield_block).await;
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

    pub async fn new() -> Audio {
        let mut a = Audio::silent();
        a.enabled = true;
        a.muted = false;
        a.sets.push(load_set(rock_raw()).await);
        a
    }

    fn set(&self) -> Option<&Set> {
        self.sets.get(self.theme)
    }

    /// Length of a one-shot cue in seconds (for the sound test).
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
    pub fn shield_up(&self) {
        if let Some(s) = self.set() {
            self.one(&s.shield_up, 0.75);
        }
    }
    pub fn shield_block(&self) {
        if let Some(s) = self.set() {
            self.one(&s.shield_block, 0.8);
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
