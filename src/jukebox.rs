//! Sound test: every song and most of the effects, playable from Settings.

use crate::audio::{Audio, Fx, Song};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Song(Song),
    Fx(Fx),
    /// a row of dots
    Chomp,
    Eyes,
}

pub struct Cue {
    pub name: &'static str,
    pub kind: Kind,
}

const fn song(name: &'static str, s: Song) -> Cue {
    Cue { name, kind: Kind::Song(s) }
}
const fn fx(name: &'static str, f: Fx) -> Cue {
    Cue { name, kind: Kind::Fx(f) }
}

/// The first ones are the music (two columns); the rest are the effects (three columns).
pub const SONGS: usize = 14;

pub const CUES: [Cue; 41] = [
    song("TITLE THEME", Song::Title),
    song("NEON CITY", Song::World(0)),
    song("JADE GARDEN", Song::World(1)),
    song("FROST TEMPLE", Song::World(2)),
    song("THUNDER PEAK", Song::World(3)),
    song("EMBER DOJO", Song::World(4)),
    song("BOSS BATTLE", Song::Boss),
    song("THE LAST BOSS", Song::LastBoss),
    song("POWER PILL", Song::Power),
    song("RANDOM MAZES", Song::Random),
    song("STORY TIME", Song::Story),
    song("VICTORY", Song::Ending),
    song("HIGH SCORES", Song::Scores),
    fx("GET READY", Fx::Ready),
    Cue { name: "CHOMP", kind: Kind::Chomp },
    fx("POWER UP", Fx::Power),
    fx("1ST CATCH", Fx::Catch1),
    fx("2ND CATCH", Fx::Catch2),
    fx("3RD CATCH", Fx::Catch3),
    fx("ALL FOUR", Fx::Catch4),
    Cue { name: "EYES", kind: Kind::Eyes },
    fx("BELT", Fx::Belt),
    fx("STAR TRAP", Fx::TrapHit),
    fx("SHIELD", Fx::ShieldUp),
    fx("BLOCK", Fx::ShieldBlock),
    fx("GIFT", Fx::Gift),
    fx("MAGNET", Fx::Magnet),
    fx("TURBO", Fx::Turbo),
    fx("FREEZE", Fx::Freeze),
    fx("DOUBLE", Fx::Double),
    fx("BOOST", Fx::Boost),
    fx("GATE", Fx::GateShut),
    fx("FIRE VENT", Fx::VentFire),
    fx("BOSS IN", Fx::BossIn),
    fx("BOSS HIT", Fx::BossHit),
    fx("BOSS WON", Fx::BossWin),
    fx("EXTRA LIFE", Fx::ExtraLife),
    fx("CLEAR", Fx::Clear),
    fx("LOSE A LIFE", Fx::Death),
    fx("GAME OVER", Fx::Over),
    fx("NEW WORLD", Fx::World),
];

/// How often the chomp repeats in the sound test, so it reads as eating a row of dots.
pub const CHOMP_STEP: f32 = 0.14;
pub const CHOMP_COUNT: usize = 12;

impl Kind {
    pub fn looped(self) -> bool {
        matches!(self, Kind::Song(_) | Kind::Eyes)
    }

    /// Length in seconds (one-shots only; loops run until stopped).
    pub fn secs(self, a: &Audio) -> f32 {
        match self {
            Kind::Fx(f) => a.secs(f),
            Kind::Chomp => CHOMP_STEP * CHOMP_COUNT as f32,
            _ => f32::INFINITY,
        }
    }
}

/// Start a one-shot cue (loops are started through the scene).
pub fn play(a: &mut Audio, k: Kind) {
    match k {
        Kind::Fx(f) => a.fx(f),
        Kind::Chomp => a.chomp(),
        _ => {}
    }
}
