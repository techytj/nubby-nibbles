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
pub const READY_FIRST: f32 = 4.3;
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

pub fn spec(level: u32) -> LevelSpec {
    let (hero, chaser, tunnel, fh, fc) = match level {
        1 => (0.80, 0.75, 0.40, 0.90, 0.50),
        2..=4 => (0.90, 0.85, 0.45, 0.95, 0.55),
        5..=20 => (1.00, 0.95, 0.50, 1.00, 0.60),
        _ => (0.90, 0.95, 0.50, 0.90, 0.60),
    };
    const FT: [f32; 19] = [6., 5., 4., 3., 2., 5., 2., 2., 1., 5., 2., 1., 1., 3., 1., 1., 0., 1., 0.];
    let idx = (level as usize).saturating_sub(1);
    let fright_time = if idx < FT.len() { FT[idx] } else { 0.0 };
    let flashes = if fright_time <= 1.0 { 3 } else { 5 };
    let (e1, e2) = match level {
        1 => (20, 10),
        2 => (30, 15),
        3..=5 => (40, 20),
        6..=8 => (50, 25),
        9..=11 => (60, 30),
        12..=14 => (80, 40),
        15..=18 => (100, 50),
        _ => (120, 60),
    };
    let (s1, s2) = match level {
        1 => (0.80, 0.85),
        2..=4 => (0.90, 0.95),
        _ => (1.00, 1.05),
    };
    LevelSpec {
        hero,
        chaser,
        tunnel,
        fright_hero: fh,
        fright_chaser: fc,
        fright_time,
        flashes,
        elroy1_dots: e1,
        elroy1: s1,
        elroy2_dots: e2,
        elroy2: s2,
    }
}

/// Scatter / chase schedule in seconds. Even entries are scatter.
pub fn schedule(level: u32) -> [f32; 7] {
    match level {
        1 => [7., 20., 7., 20., 5., 20., 5.],
        2..=4 => [7., 20., 7., 20., 5., 1033., 1. / 60.],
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

/// Classic mode ends after FINAL_LEVEL: the next stage is the final boss
/// (shown as FINAL BOSS, not a level number), then the ending. (design values, estimated)
pub const FINAL_LEVEL: u32 = 20;
pub const BOSS_LEVEL: u32 = FINAL_LEVEL + 1;
/// catches (or star-trap knockouts) of the frightened boss needed to win; kept through lost lives
pub const BOSS_HITS: u32 = 3;
/// power-pill time on the boss stage (the level tables give 0 s this late)
pub const BOSS_FRIGHT: f32 = 5.0;
/// the four power pills come back this long after the last one is eaten
pub const BOSS_PILL_RESPAWN: f32 = 6.0;
pub const BOSS_HIT_POINTS: u32 = 3000;
pub const BOSS_BEATEN_POINTS: u32 = 20000;
/// speed table level the boss stage borrows (hero 100%, chasers 95%)
pub const BOSS_SPEED_LEVEL: u32 = 16;
