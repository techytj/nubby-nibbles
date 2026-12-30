//! Per-level numbers. All values are estimates of classic maze-chase arcade
//! behaviour (see MECHANICS.md); speeds are fractions of BASE_SPEED.

/// 100% speed in tiles per second.
pub const BASE_SPEED: f32 = 9.47;
pub const EYES_SPEED: f32 = 1.6; // fraction of base
pub const PEN_SPEED: f32 = 0.45;
pub const BONUS_SPEED: f32 = 0.40;
pub const DOT_STALL: f32 = 1.0 / 60.0;
pub const POWER_STALL: f32 = 3.0 / 60.0;
pub const EAT_PAUSE: f32 = 1.0;
/// Seconds added to the power-pill timer each time a chaser is caught, so a
/// quick run of catches near the end of the pill isn't cut short.
pub const CATCH_BONUS: f32 = 0.5;

/// What a catch adds on `level`: half a second at first, a tenth by the end.
pub fn catch_bonus(level: u32) -> f32 {
    CATCH_BONUS - 0.4 * ((level.max(1) - 1) as f32 / 24.0).min(1.0)
}
pub const READY_FIRST: f32 = 3.0;
pub const READY_GRAND: f32 = 3.4;
pub const READY_TIME: f32 = 2.0;
pub const DEATH_FREEZE: f32 = 1.0;
pub const DEATH_ANIM: f32 = 1.6;
pub const LEVEL_DONE_TIME: f32 = 2.8;
pub const GAME_OVER_TIME: f32 = 3.5;
pub const EXTRA_LIFE_AT: u32 = 10_000;
pub const START_LIVES: u32 = 3;
/// Lives the player can start with (picked in Settings; 3 every time the game opens).
pub const LIVES_CHOICES: [u32; 3] = [3, 5, 7];
pub const BONUS_AT: [usize; 2] = [70, 170];
pub const BONUS_LIFETIME: f32 = 10.0;
/// After passing through a tunnel, a belt roams this long on the far side, then pops away.
pub const BONUS_AFTER_TUNNEL: f32 = 5.0;
pub const FLASH_PERIOD: f32 = 14.0 / 60.0;
pub const DOT_POINTS: u32 = 10;
pub const POWER_POINTS: u32 = 50;
pub const GHOST_POINTS: [u32; 4] = [200, 400, 800, 1600];

pub struct LevelSpec {
    pub hero: f32,
    pub chaser: f32,
    pub tunnel: f32,
    pub fright_hero: f32,
    pub fright_chaser: f32,
    pub fright_time: f32,
    pub flashes: u32,
    pub elroy1_dots: usize,
    pub elroy1: f32,
    pub elroy2_dots: usize,
    pub elroy2: f32,
}

/// Speeds and times for a level: one smooth climb over the story's 25 levels, then level.
pub fn spec(level: u32) -> LevelSpec {
    let k = ((level.max(1) - 1) as f32 / 24.0).min(1.0);
    // Nubby reaches full speed around level 12; the gang closes in all the way
    let hero = (0.82 + 0.40 * k).min(1.0);
    let chaser = 0.755 + 0.20 * k.powf(0.62);
    // power time falls from 7 seconds to 2, fastest early on, and a little more after the story
    let fright_time = if level <= 25 { 7.0 - 5.0 * k.powf(0.75) } else { (2.0 - (level - 25) as f32 * 0.1).max(1.2) };
    let elroy = 20.0 + 70.0 * k;
    LevelSpec {
        hero,
        chaser,
        tunnel: 0.40 + 0.10 * k,
        fright_hero: (hero + 0.06).min(1.0),
        fright_chaser: 0.50 + 0.10 * k,
        fright_time,
        flashes: if fright_time <= 2.0 { 3 } else { 5 },
        elroy1_dots: elroy as usize,
        elroy1: chaser + 0.045,
        elroy2_dots: elroy as usize / 2,
        elroy2: chaser + 0.09,
    }
}

/// Scatter / chase schedule in seconds. Even entries are scatter.
pub fn schedule(level: u32) -> [f32; 7] {
    match level {
        0..=2 => [7., 20., 7., 20., 5., 20., 5.],
        3..=10 => [7., 20., 7., 20., 5., 1033., 1. / 60.],
        _ => [5., 20., 5., 20., 5., 1037., 1. / 60.],
    }
}

/// Dots a chaser waits for in the pen before leaving (Blaze, Violet, Frost, Sunny).
pub fn dot_limits(level: u32) -> [u32; 4] {
    match level {
        1 => [0, 0, 30, 60],
        2 => [0, 0, 0, 50],
        _ => [0, 0, 0, 0],
    }
}

pub fn idle_release(level: u32) -> f32 {
    if level < 5 {
        4.0
    } else {
        3.0
    }
}

/// Star traps: earned by eating this many bonus fruits in one level.
pub const FRUITS_PER_TRAP: u32 = 2;
/// Most star traps the hero can carry at once.
pub const MAX_TRAPS: u32 = 4;
/// Points for a chaser caught in a star trap.
pub const TRAP_POINTS: u32 = 500;

/// Shield: earned by catching all four chasers on one power pill.
/// Most shields the hero can carry at once.
pub const MAX_SHIELDS: u32 = 3;
/// Seconds a shield lasts once switched on.
pub const SHIELD_TIME: f32 = 5.0;
/// After the shield first blocks a chaser it fades out this many seconds later.
pub const SHIELD_AFTER_HIT: f32 = 1.0;

pub const BONUS_POINTS: [u32; 7] = [100, 200, 500, 700, 1000, 2000, 5000];

/// Story Mode: 25 levels, a boss every fifth. The last of them ends the story.
pub const BOSS_LEVEL: u32 = 25;
pub const FINAL_LEVEL: u32 = BOSS_LEVEL - 1;
/// catches (or star-trap knockouts) the last boss takes; kept through lost lives
#[allow(dead_code)]
pub const BOSS_HITS: u32 = 4;
/// power-pill time in a boss fight
pub const BOSS_FRIGHT: f32 = 5.0;
/// the four power pills come back this long after the last one is eaten
pub const BOSS_PILL_RESPAWN: f32 = 6.0;
/// Waiting beside a power pill: how near counts (steps), when the boss starts to keep
/// away, when the pill starts to gutter, and when it goes out.
pub const CAMP_NEAR: u16 = 5;
pub const CAMP_WARY: f32 = 0.8;
pub const CAMP_WARN: f32 = 1.8;
pub const CAMP_OUT: f32 = 3.8;
/// How fast a frightened boss runs, and how much faster after each hit.
pub const BOSS_FLEE: f32 = 0.70;
pub const BOSS_FLEE_HIT: f32 = 0.03;
pub const BOSS_HIT_POINTS: u32 = 3000;

/// Boost strips: how much faster, and how long it lasts after leaving one.
pub const BOOST: f32 = 1.45;
pub const BOOST_AFTER: f32 = 0.30;
/// Ice: Nubby slides faster, the gang slips.
pub const ICE_HERO: f32 = 1.22;
pub const ICE_CHASER: f32 = 0.78;
/// Gifts: one turns up after every GIFT_EVERY dots (first after GIFT_FIRST) and stays this long.
pub const GIFT_FIRST: usize = 40;
pub const GIFT_EVERY: usize = 90;
pub const GIFT_LIFETIME: f32 = 12.0;
pub const TURBO: f32 = 1.30;
pub const MAGNET_REACH: f32 = 3.4;
/// Bosses: speed of what they throw, how long ice holds Nubby, how long fire burns behind Blaze.
pub const SHOT_SPEED: f32 = 8.0;
/// Bamboo: Nubby never stands still, so running through it hides him for a while after he
/// comes out (seconds), unless a chaser is this close (tiles).
pub const HIDE_TIME: f32 = 4.0;
/// (and this long on top, to get through the patch)
pub const HIDE_RUN: f32 = 0.5;
/// A patch that has hidden him is cut down, and takes this long to grow back.
pub const REGROW: f32 = 15.0;
pub const HIDE_SIGHT: f32 = 1.5;
pub const FROZEN: f32 = 1.0;
pub const FLAME_TIME: f32 = 2.4;
