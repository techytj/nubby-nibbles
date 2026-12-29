//! Songs and sound effects. They're made ahead of time by tools/band and packed as Ogg Vorbis;
//! here they're unpacked on worker threads, so the game never waits for them, and the right
//! song is kept playing at the right level for whatever is going on.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use std::thread::JoinHandle;

const SR: f32 = 44100.0;
/// How loud the band and the effects are against each other, with both set to 100%.
const MUSIC: f32 = 0.52;
const EFFECTS: f32 = 0.85;
/// The most songs kept unpacked at once (about 10 MB each).
const SHELF: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Song {
    Title,
    World(usize),
    Boss,
    LastBoss,
    Power,
    Story,
    Ending,
    Scores,
    Random,
}

macro_rules! ogg {
    ($n:literal) => {
        include_bytes!(concat!("../assets/audio/", $n, ".ogg")).as_slice()
    };
}

impl Song {
    fn file(self) -> &'static [u8] {
        match self {
            Song::Title => ogg!("title"),
            Song::World(0) => ogg!("world1"),
            Song::World(1) => ogg!("world2"),
            Song::World(2) => ogg!("world3"),
            Song::World(3) => ogg!("world4"),
            Song::World(_) => ogg!("world5"),
            Song::Boss => ogg!("boss"),
            Song::LastBoss => ogg!("lastboss"),
            Song::Power => ogg!("power"),
            Song::Story => ogg!("story"),
            Song::Ending => ogg!("ending"),
            Song::Scores => ogg!("scores"),
            Song::Random => ogg!("random"),
        }
    }
}

macro_rules! effects {
    ($($id:ident $file:literal $vol:literal $duck:literal,)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Fx { $($id),* }
        /// file, volume, and how long the music steps back for it (seconds)
        const FX: &[(&[u8], f32, f32)] = &[$((ogg!($file), $vol, $duck)),*];
        #[cfg(test)]
        const ALL: &[Fx] = &[$(Fx::$id),*];
    };
}

effects! {
    Chomp1 "fx-chomp1" 0.62 0.0,
    Chomp2 "fx-chomp2" 0.62 0.0,
    Chomp3 "fx-chomp3" 0.62 0.0,
    Chomp4 "fx-chomp4" 0.62 0.0,
    Power "fx-power" 1.0 0.0,
    Catch1 "fx-catch1" 1.0 0.0,
    Catch2 "fx-catch2" 1.0 0.0,
    Catch3 "fx-catch3" 1.0 0.0,
    Catch4 "fx-catch4" 1.0 1.6,
    Belt "fx-belt" 0.85 0.6,
    TrapReady "fx-trapready" 0.9 0.5,
    TrapSet "fx-trapset" 0.9 0.0,
    TrapHit "fx-traphit" 1.0 0.0,
    ShieldGot "fx-shieldgot" 0.8 0.0,
    ShieldUp "fx-shieldup" 0.95 0.0,
    ShieldBlock "fx-shieldblock" 1.0 0.0,
    ExtraLife "fx-extra" 0.9 1.5,
    Move "fx-move" 0.8 0.0,
    Ok "fx-ok" 0.9 0.0,
    Back "fx-back" 0.9 0.0,
    Deny "fx-deny" 0.9 0.0,
    Boost "fx-boost" 0.7 0.0,
    Slide "fx-slide" 0.6 0.0,
    Hide "fx-hide" 0.8 0.0,
    GateWarn "fx-gatewarn" 0.55 0.0,
    GateShut "fx-gateshut" 0.6 0.0,
    VentWarn "fx-ventwarn" 0.6 0.0,
    VentFire "fx-ventfire" 0.65 0.0,
    Gift "fx-gift" 0.9 0.4,
    Magnet "fx-magnet" 1.0 0.4,
    Turbo "fx-turbo" 0.95 0.4,
    Freeze "fx-freeze" 1.0 0.6,
    Double "fx-double" 1.0 0.4,
    GiftOver "fx-giftover" 0.8 0.0,
    Frozen "fx-frozen" 1.0 0.4,
    SunnyWarn "fx-sunnywarn" 0.8 0.0,
    SunnyGo "fx-sunnygo" 0.85 0.0,
    VioletWarn "fx-violetwarn" 0.85 0.0,
    VioletGo "fx-violetgo" 0.95 0.0,
    FrostWarn "fx-frostwarn" 0.85 0.0,
    FrostGo "fx-frostgo" 0.85 0.0,
    ShadowWarn "fx-shadowwarn" 0.9 0.0,
    ShadowGo "fx-shadowgo" 1.0 0.0,
    BlazeWarn "fx-blazewarn" 0.9 0.0,
    BlazeGo "fx-blazego" 1.0 0.0,
    BossLand "fx-bossland" 0.9 0.0,
    BossHit "fx-bosshit" 1.0 0.6,
    Death "fx-death" 0.75 2.0,
    Tick "fx-tick" 0.75 0.0,
    Award "fx-award" 0.85 0.9,
    Ready "fx-ready" 0.65 0.0,
    BossIn "fx-bossin" 0.7 0.0,
    Clear "fx-clear" 0.7 2.0,
    BossWin "fx-bosswin" 0.75 3.0,
    Over "fx-over" 0.7 3.0,
    World "fx-world" 0.7 2.2,
    HighScore "fx-hiscore" 0.7 3.0,
}

/// What should be heard right now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scene {
    pub song: Option<Song>,
    /// 0 keeps the song ready without a sound
    pub level: f32,
    /// a power pill is working: its music takes over, and the song waits its turn
    pub power: bool,
    /// someone's eyes are on their way home
    pub eyes: bool,
}

impl Scene {
    pub const QUIET: Scene = Scene { song: None, level: 0.0, power: false, eyes: false };
    pub fn song(s: Song, level: f32) -> Scene {
        Scene { song: Some(s), level, ..Scene::QUIET }
    }
}

struct Track {
    song: Song,
    sound: Sound,
    /// how loud it is now, before the volume settings
    now: f32,
    playing: bool,
    /// how long it's been silent
    silent: f32,
    used: u64,
}

pub struct Audio {
    fx: Vec<Option<(Sound, f32)>>,
    eyes: Option<Sound>,
    eyes_now: f32,
    tracks: Vec<Track>,
    song_jobs: Vec<(Song, JoinHandle<Vec<u8>>)>,
    fx_jobs: Vec<JoinHandle<Vec<(usize, Vec<u8>, f32)>>>,
    /// unpacked and waiting for the mixer: a few a frame
    fx_ready: Vec<(usize, Vec<u8>, f32)>,
    clock: u64,
    time: f64,
    /// the music is stepping back for a jingle until then
    duck_until: f64,
    duck: f32,
    chomp_i: usize,
    chomp_at: f64,
    last: Vec<f64>,
    pub muted: bool,
    pub enabled: bool,
    /// 0 to 4 (OFF, 25, 50, 75 and 100%)
    pub music: u8,
    pub effects: u8,
}

/// Unpack an Ogg into left-right-left-right samples. Damage gives silence, not a crash.
fn decode(ogg: &[u8]) -> Vec<i16> {
    let mut out = Vec::new();
    let mut end = None;
    if let Ok(mut rd) = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(ogg)) {
        out.reserve(ogg.len() * 10);
        while let Ok(Some(p)) = rd.read_dec_packet_generic::<Vec<Vec<i16>>>() {
            if p.len() == 2 {
                for (l, r) in p[0].iter().zip(&p[1]) {
                    out.push(*l);
                    out.push(*r);
                }
            }
        }
        end = rd.get_last_absgp();
    }
    // the last packet can run a few samples past the end
    if let Some(frames) = end {
        out.truncate(frames as usize * 2);
    }
    if out.is_empty() {
        out = vec![0; 8820];
    }
    out
}

/// (ready for the mixer, seconds)
fn unpack(ogg: &[u8]) -> (Vec<u8>, f32) {
    let s = decode(ogg);
    let secs = s.len() as f32 / 2.0 / SR;
    (quad_snd::prepared(s), secs)
}

impl Audio {
    /// Starts unpacking the effects and the title song; `frame` picks them up as they're done.
    pub fn new() -> Audio {
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 4);
        let fx_jobs = (0..hands)
            .map(|h| std::thread::spawn(move || (h..FX.len()).step_by(hands).map(|i| { let (b, s) = unpack(FX[i].0); (i, b, s) }).collect()))
            .collect();
        let mut a = Audio {
            fx: (0..FX.len()).map(|_| None).collect(),
            eyes: None,
            eyes_now: 0.0,
            tracks: vec![],
            song_jobs: vec![],
            fx_jobs,
            fx_ready: vec![],
            clock: 0,
            time: 0.0,
            duck_until: 0.0,
            duck: 1.0,
            chomp_i: 0,
            chomp_at: -9.0,
            last: vec![-9.0; FX.len()],
            muted: false,
            enabled: true,
            music: 4,
            effects: 4,
        };
        a.fetch(Song::Title);
        a
    }

    fn fetch(&mut self, s: Song) {
        if self.tracks.iter().all(|t| t.song != s) && self.song_jobs.iter().all(|j| j.0 != s) {
            self.song_jobs.push((s, std::thread::spawn(move || unpack(s.file()).0)));
        }
    }

    /// Everything's unpacked (the checks wait for this).
    pub fn settled(&self) -> bool {
        self.fx_jobs.is_empty() && self.fx_ready.is_empty() && self.song_jobs.is_empty()
    }

    pub fn loaded(&self) -> usize {
        self.fx.iter().flatten().count()
    }

    /// Once a frame: take in what's been unpacked, then move everything towards `scene`.
    pub async fn frame(&mut self, scene: Scene, dt: f32) {
        self.clock += 1;
        self.time += dt as f64;
        if self.eyes.is_none() {
            self.eyes = load_sound_from_bytes(include_bytes!("../assets/audio/fx-eyes.wav")).await.ok();
        }
        while let Some(i) = self.fx_jobs.iter().position(|j| j.is_finished()) {
            self.fx_ready.extend(self.fx_jobs.swap_remove(i).join().unwrap_or_default());
        }
        for _ in 0..8 {
            let Some((i, b, secs)) = self.fx_ready.pop() else { break };
            self.fx[i] = load_sound_from_bytes(&b).await.ok().map(|s| (s, secs));
        }
        while let Some(i) = self.song_jobs.iter().position(|j| j.1.is_finished()) {
            let (song, job) = self.song_jobs.swap_remove(i);
            if let Ok(b) = job.join() {
                if let Ok(sound) = load_sound_from_bytes(&b).await {
                    self.tracks.push(Track { song, sound, now: 0.0, playing: false, silent: 0.0, used: self.clock });
                }
            }
        }
        if let Some(s) = scene.song {
            self.fetch(s);
            if !matches!(s, Song::Title | Song::Story | Song::Scores | Song::Ending) {
                self.fetch(Song::Power);
            }
        }

        // the music makes room for jingles, and comes back gently
        let back = if self.time < self.duck_until { 0.38 } else { 1.0 };
        self.duck += (back - self.duck) * (1.0 - (-dt * if back < self.duck { 14.0 } else { 3.0 }).exp());
        let on = if self.muted || !self.enabled { 0.0 } else { self.music as f32 / 4.0 * MUSIC * self.duck };
        let mut drop = None;
        for (i, t) in self.tracks.iter_mut().enumerate() {
            let mine = scene.song == Some(t.song);
            let want = match t.song {
                Song::Power if mine || scene.power => 1.0,
                Song::Power => 0.0,
                _ if mine && !scene.power => scene.level,
                _ => 0.0,
            };
            if want > 0.0 && !t.playing {
                // from the top, at full strength
                t.now = want;
                t.playing = true;
                play_sound(&t.sound, PlaySoundParams { looped: true, volume: want * on });
            } else if t.playing {
                // quick to give way to the power music, slower everywhere else
                let rate = if want > t.now { 2.6 } else if scene.power && mine { 9.0 } else if t.song == Song::Power { 4.0 } else { 1.9 };
                t.now += (want - t.now).clamp(-rate * dt, rate * dt);
                set_sound_volume(&t.sound, t.now * on);
                t.silent = if t.now > 0.0 { 0.0 } else { t.silent + dt };
                // a song that's only waiting for the power pill to run out keeps its place
                if t.silent > 0.6 && !(mine && scene.power) {
                    stop_sound(&t.sound);
                    t.playing = false;
                    t.silent = 0.0;
                }
            }
            if mine || t.playing || t.song == Song::Power {
                t.used = self.clock;
            } else if drop.map_or(true, |(_, u)| t.used < u) {
                drop = Some((i, t.used));
            }
        }
        if self.tracks.len() > SHELF {
            if let Some((i, _)) = drop {
                self.tracks.swap_remove(i);
            }
        }

        let fx_on = if self.muted || !self.enabled { 0.0 } else { self.effects as f32 / 4.0 * EFFECTS };
        let want = if scene.eyes { 1.0 } else { 0.0 };
        if let Some(s) = &self.eyes {
            if want > 0.0 && self.eyes_now == 0.0 {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
            }
            let was = self.eyes_now;
            self.eyes_now += (want - self.eyes_now).clamp(-6.0 * dt, 6.0 * dt);
            if self.eyes_now > 0.0 {
                set_sound_volume(s, self.eyes_now * 0.8 * fx_on);
            } else if was > 0.0 {
                stop_sound(s);
            }
        }
    }

    pub fn fx(&mut self, f: Fx) {
        let i = f as usize;
        // the same thing twice in a blink is one sound
        if self.muted || !self.enabled || self.effects == 0 || self.time - self.last[i] < 0.035 {
            return;
        }
        self.last[i] = self.time;
        if let Some((s, _)) = &self.fx[i] {
            play_sound(s, PlaySoundParams { looped: false, volume: FX[i].1 * EFFECTS * self.effects as f32 / 4.0 });
            if FX[i].2 > 0.0 {
                self.duck_until = self.duck_until.max(self.time + FX[i].2 as f64);
            }
        }
    }

    pub fn secs(&self, f: Fx) -> f32 {
        self.fx[f as usize].as_ref().map_or(0.5, |s| s.1)
    }

    /// Dots in a row ripple up and down a little tune.
    pub fn chomp(&mut self) {
        const WAVE: [Fx; 6] = [Fx::Chomp1, Fx::Chomp2, Fx::Chomp3, Fx::Chomp4, Fx::Chomp3, Fx::Chomp2];
        if self.time - self.chomp_at > 0.45 {
            self.chomp_i = 0;
        }
        self.chomp_at = self.time;
        self.fx(WAVE[self.chomp_i % WAVE.len()]);
        self.chomp_i += 1;
    }

    /// A chaser was eaten; `count` is how many on this pill so far (1-4).
    pub fn catch(&mut self, count: usize) {
        self.fx([Fx::Catch1, Fx::Catch2, Fx::Catch3, Fx::Catch4][count.clamp(1, 4) - 1]);
    }

    /// Cut off every effect still ringing (the songs fade by themselves).
    pub fn hush(&mut self) {
        for (s, _) in self.fx.iter().flatten() {
            stop_sound(s);
        }
        self.duck_until = 0.0;
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.hush();
        }
    }

    /// What's playing, for the checks.
    #[allow(dead_code)]
    pub fn playing(&self) -> Vec<Song> {
        self.tracks.iter().filter(|t| t.playing && t.now > 0.0).map(|t| t.song).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SONGS: [(Song, f64, u32); 13] = [
        (Song::Title, 126.0, 32),
        (Song::World(0), 132.0, 32),
        (Song::World(1), 112.0, 32),
        (Song::World(2), 98.0, 24),
        (Song::World(3), 158.0, 40),
        (Song::World(4), 138.0, 32),
        (Song::Boss, 166.0, 32),
        (Song::LastBoss, 172.0, 40),
        (Song::Power, 150.0, 8),
        (Song::Story, 84.0, 16),
        (Song::Ending, 128.0, 32),
        (Song::Scores, 104.0, 16),
        (Song::Random, 142.0, 32),
    ];

    /// Every song unpacks to a whole number of bars, so it repeats without a stumble, and the
    /// jump from its end to its start is no bigger than the jumps inside it.
    #[test]
    fn songs_loop_exactly() {
        let jobs = SONGS.map(|(s, bpm, bars)| {
            std::thread::spawn(move || {
                let v = decode(s.file());
                let frames = (bars as f64 * 4.0 * 60.0 / bpm * 44100.0).round() as i64;
                assert!((v.len() as i64 / 2 - frames).abs() <= 1, "{s:?}: {} frames, wanted {frames}", v.len() / 2);
                let n = v.len();
                let seam = (v[0] as i32 - v[n - 2] as i32).abs();
                let biggest = v.windows(3).step_by(2).map(|w| (w[2] as i32 - w[0] as i32).abs()).max().unwrap();
                assert!(seam < biggest, "{s:?}: a click at the join");
                let loudest = v.iter().map(|x| (*x as i32).abs()).max().unwrap();
                assert!(loudest > 12000 && loudest < 32767, "{s:?}: peak {loudest}");
            })
        });
        for j in jobs {
            j.join().unwrap();
        }
    }

    #[test]
    fn effects_are_all_there() {
        assert_eq!(ALL.len(), FX.len());
        for (i, f) in FX.iter().enumerate() {
            let v = decode(f.0);
            let secs = v.len() as f32 / 2.0 / SR;
            let loudest = v.iter().map(|x| (*x as i32).abs()).max().unwrap();
            assert!((0.05..5.5).contains(&secs), "{:?} lasts {secs}", ALL[i]);
            assert!(loudest > 3000, "{:?} can't be heard ({loudest})", ALL[i]);
            // it ends quietly
            assert!(v[v.len() - 40..].iter().all(|x| x.abs() < 400), "{:?} is cut off", ALL[i]);
        }
    }

    #[test]
    fn damaged_files_are_silent_not_fatal() {
        assert!(decode(b"not a song").iter().all(|x| *x == 0));
    }
}
