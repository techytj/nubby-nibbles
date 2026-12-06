//! Sound test: every sound in the game, playable from the title screen.

use crate::audio::{Audio, Loop};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    PowerHit,
    Anthem,
    Hit(usize),
    Award,
    Chomp,
    Siren,
    Eyes,
    Fruit,
    TrapKill,
    Extra,
    Clear,
    Intro,
    Death,
    Story,
    ShieldUp,
    ShieldBlock,
}

pub struct Cue {
    pub name: &'static str,
    pub note: &'static str,
    pub kind: Kind,
}

/// The first six are the power-pill sounds; the rest are the other game sounds.
pub const ANTHEM_COUNT: usize = 6;

pub const CUES: [Cue; 18] = [
    Cue { name: "POWER PILL", note: "NUBBY POWERS UP", kind: Kind::PowerHit },
    Cue { name: "POWER MUSIC", note: "PLAYS WHILE POWERED UP", kind: Kind::Anthem },
    Cue { name: "1ST CHASER", note: "FIRST CATCH", kind: Kind::Hit(1) },
    Cue { name: "2ND CHASER", note: "CLIMBS HIGHER", kind: Kind::Hit(2) },
    Cue { name: "3RD CHASER", note: "HIGHER STILL", kind: Kind::Hit(3) },
    Cue { name: "ALL FOUR!", note: "ALL FOUR ON ONE PILL", kind: Kind::Award },
    Cue { name: "DOT CHOMP", note: "", kind: Kind::Chomp },
    Cue { name: "BACKGROUND", note: "", kind: Kind::Siren },
    Cue { name: "EYES HOME", note: "", kind: Kind::Eyes },
    Cue { name: "BONUS BELT", note: "", kind: Kind::Fruit },
    Cue { name: "TRAP STRIKE", note: "", kind: Kind::TrapKill },
    Cue { name: "EXTRA LIFE", note: "", kind: Kind::Extra },
    Cue { name: "LEVEL CLEAR", note: "", kind: Kind::Clear },
    Cue { name: "GAME START", note: "", kind: Kind::Intro },
    Cue { name: "LOSE A LIFE", note: "", kind: Kind::Death },
    Cue { name: "STORY THEME", note: "", kind: Kind::Story },
    Cue { name: "SHIELD UP", note: "", kind: Kind::ShieldUp },
    Cue { name: "SHIELD BLOCK", note: "", kind: Kind::ShieldBlock },
];

/// How often the chomp repeats in the sound test, so it reads as eating a row of dots.
pub const CHOMP_STEP: f32 = 0.14;
pub const CHOMP_COUNT: usize = 10;

impl Kind {
    /// The background loop this cue plays, if it is a loop.
    pub fn looped(self) -> Option<Loop> {
        match self {
            Kind::Anthem => Some(Loop::Fright),
            Kind::Siren => Some(Loop::Siren(0)),
            Kind::Eyes => Some(Loop::Eyes),
            Kind::Story => Some(Loop::Story),
            _ => None,
        }
    }

    /// Length in seconds in the current theme (one-shots only; loops run until stopped).
    pub fn secs(self, a: &Audio) -> f32 {
        match self {
            Kind::PowerHit => a.cue_secs("power"),
            Kind::Hit(_) => a.cue_secs("hit"),
            Kind::Award => a.cue_secs("award"),
            Kind::Chomp => CHOMP_STEP * CHOMP_COUNT as f32,
            Kind::Fruit => a.cue_secs("fruit"),
            Kind::TrapKill => a.cue_secs("trap"),
            Kind::Extra => a.cue_secs("extra"),
            Kind::Clear => a.cue_secs("clear"),
            Kind::Intro => a.cue_secs("intro"),
            Kind::Death => a.cue_secs("death"),
            Kind::ShieldUp => a.cue_secs("shield"),
            Kind::ShieldBlock => a.cue_secs("block"),
            _ => f32::INFINITY,
        }
    }
}

/// Start a one-shot cue (loops are started through the background loop).
pub fn play(a: &mut Audio, k: Kind) {
    match k {
        Kind::PowerHit => a.power_up(),
        Kind::Hit(n) => a.eat_chaser(n),
        Kind::Award => a.eat_chaser(4),
        Kind::Chomp => a.chomp(),
        Kind::Fruit => a.fruit(),
        Kind::TrapKill => a.eat_ghost(),
        Kind::Extra => a.extra(),
        Kind::Clear => a.clear(),
        Kind::Intro => a.intro(),
        Kind::Death => a.death(),
        Kind::ShieldUp => a.shield_up(),
        Kind::ShieldBlock => a.shield_block(),
        _ => {}
    }
}
