//! Game rules: the hero, the four chasers, dots, bonus fruit, levels and lives.

use crate::levels::{self, Boss, Gift, Trick, Tricks};
use crate::maze::{self, Maze, Rng, Tile, PEN_EXIT_X, PEN_EXIT_Y, PEN_MID_Y, H, W};
use crate::tables::*;
use macroquad::prelude::{vec2, Vec2};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Up,
    Left,
    Down,
    Right,
    None,
}

pub const ORDER: [Dir; 4] = [Dir::Up, Dir::Left, Dir::Down, Dir::Right];

impl Dir {
    pub fn d(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Down => (0, 1),
            Dir::Right => (1, 0),
            Dir::None => (0, 0),
        }
    }
    pub fn v(self) -> Vec2 {
        let (x, y) = self.d();
        vec2(x as f32, y as f32)
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
            Dir::None => Dir::None,
        }
    }
    pub fn horizontal(self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Classic,
    Random,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GState {
    Pen,
    Leaving,
    Active,
    Eyes,
    Entering,
}

pub const NAMES: [&str; 4] = ["BLAZE", "VIOLET", "FROST", "SUNNY"];
pub const ROLES: [&str; 4] = ["THE HUNTER", "THE AMBUSHER", "THE TRICKSTER", "THE WANDERER"];

#[derive(Clone)]
pub struct Ghost {
    pub pos: Vec2,
    pub dir: Dir,
    pub decided: (i32, i32),
    pub state: GState,
    pub fright: bool,
    pub reverse: bool,
    pub home_x: f32,
    pub dots: u32,
}

#[derive(Clone)]
pub struct Player {
    pub pos: Vec2,
    pub dir: Dir,
    pub face: Dir,
    pub want: Dir,
    pub stall: f32,
    pub mouth: f32,
    pub moving: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Playing,
    EatPause,
    Dying,
    LevelDone,
    GameOver,
    /// story act between Classic levels
    Intermission(u8),
    /// the final boss is beaten: the game is won (the app shows the ending)
    Victory,
}

#[derive(Clone)]
pub struct Bonus {
    pub kind: usize,
    pub pos: Vec2,
    pub dir: Dir,
    pub decided: (i32, i32),
    pub target: (i32, i32),
    pub leaving: bool,
    pub moving: bool,
    pub t: f32,
    /// time on the current leg of its wander
    pub leg: f32,
    /// it has been through a tunnel and come out the other side
    pub crossed: bool,
}

/// A star trap dropped behind the hero. It destroys the first chaser that
/// touches it, and also the hero if he runs into it.
#[derive(Clone)]
pub struct Trap {
    pub tile: (i32, i32),
    pub player_safe: bool,
    pub t: f32,
}

#[derive(Clone)]
pub struct Popup {
    pub pos: Vec2,
    pub value: u32,
    pub t: f32,
    pub ghost: bool,
}

#[derive(Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max: f32,
    pub color: [f32; 3],
    pub size: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Intro,
    Chomp,
    Power,
    GhostEaten,
    Fruit,
    Death,
    ExtraLife,
    LevelClear,
    Story,
    TrapEarned,
    TrapDeployed,
    TrapKill,
    ShieldEarned,
    ShieldUp,
    ShieldBlock,
    /// the final boss was caught (not the last hit)
    BossHit,
    /// the final boss is beaten and the game is won
    Victory,
    /// something helpful turned up in the maze / was picked up / ran out
    GiftShown,
    GiftTaken(Gift),
    GiftOver,
    /// the worlds' tricks
    Boost,
    Slide,
    Hidden,
    GateSoon,
    GateShut,
    VentSoon,
    VentFire,
    /// a boss is about to do something / does it
    BossWarn(Boss),
    BossTrick(Boss),
    /// frightened, it used its trick to get away
    BossEscape(Boss),
    /// he waited too long beside a power pill, and the boss put it out
    PillOut,
    /// caught by Frost's ice
    Frozen,
}

/// A gift lying in the maze.
#[derive(Clone, Copy)]
pub struct Present {
    pub kind: Gift,
    pub tile: (i32, i32),
    pub t: f32,
}

/// Something a boss threw: ice (holds Nubby still) or fire (costs a life).
#[derive(Clone, Copy)]
pub struct Shot {
    pub pos: Vec2,
    pub dir: Dir,
    pub fire: bool,
    pub t: f32,
}

pub struct Game {
    pub mode: Mode,
    pub maze: Maze,
    pub level: u32,
    pub score: u32,
    pub lives: u32,
    pub extras_given: u32,
    pub player: Player,
    pub ghosts: Vec<Ghost>,
    pub phase: Phase,
    pub phase_t: f32,
    pub mode_idx: usize,
    pub mode_t: f32,
    pub fright_t: f32,
    pub combo: usize,
    pub dots_eaten: usize,
    pub idle_t: f32,
    pub global_counter: Option<u32>,
    pub bonus: Option<Bonus>,
    pub bonus_spawned: usize,
    pub popups: Vec<Popup>,
    pub particles: Vec<Particle>,
    pub events: Vec<Event>,
    pub rng: Rng,
    pub time: f32,
    pub demo: bool,
    pub history: Vec<usize>,
    pub first_ready: bool,
    pub total_dots_eaten: u32,
    pub distance: f32,
    pub shake: f32,
    pub traps_held: u32,
    pub traps: Vec<Trap>,
    pub fruit_level: u32,
    pub notice: Option<(String, f32)>,
    pub trap_kills: u32,
    /// shields carried (earned by catching all four chasers on one pill)
    pub shields_held: u32,
    /// seconds of shield left (0 = off)
    pub shield_t: f32,
    /// the shield has already blocked a chaser and is fading out
    pub shield_hit: bool,
    /// hits the final boss can still take (0 = no boss)
    pub boss_hp: u32,
    /// the boss stage's full set of dots and pills, for refills
    pub boss_dots: Vec<u8>,
    /// time since the last power pill was eaten on the boss stage
    pub pill_t: f32,
    /// the final boss was beaten
    pub won: bool,
    /// the world's trick, laid out in this maze
    pub tricks: Tricks,
    pub boost_t: f32,
    /// been through the bamboo, and the gang has lost him: the gang has lost him
    pub hidden: bool,
    /// how much longer the bamboo hides him
    pub hide_t: f32,
    /// how see-through he is, 0..1: solid again as the time runs out
    pub veil: f32,
    /// held by ice
    pub frozen_t: f32,
    pub present: Option<Present>,
    pub last_gift: Option<Gift>,
    /// seconds left of each gift, in the order of levels::GIFTS
    pub gift_t: [f32; 4],
    /// the boss: until its next trick, the warning before it, and how long it goes on
    pub boss_t: f32,
    pub boss_warn: f32,
    pub boss_act: f32,
    /// how long he's hung about by a power pill, and which
    pub camp: f32,
    pub camp_pill: (i32, i32),
    /// how long the boss has been running from him, and when it last used its trick to get away
    pub flee_t: f32,
    pub flee_trick: f32,
    /// where Violet will land
    pub boss_spot: (i32, i32),
    pub shots: Vec<Shot>,
    /// burning tiles and how long they've left
    pub flames: Vec<((i32, i32), f32)>,
    /// how dark it is (Shadow's trick), 0..1
    pub dark: f32,
}

/// Seconds for an eaten chaser's eyes to fly home, revive in the pen and step
/// back into the maze, measured from every corridor tile of a level's maze.
/// Returns (fastest, average, slowest).
pub fn eyes_return_times(mode: Mode, level: u32) -> (f32, f32, f32) {
    let mut base = Game::new(mode, 3, false);
    while base.level < level {
        base.next_level();
    }
    let dt = 1.0 / 120.0;
    let (mut lo, mut hi, mut sum, mut n) = (f32::MAX, 0.0f32, 0.0f32, 0u32);
    for y in 0..H {
        for x in 0..W {
            if base.maze.tile(x, y) != Tile::Path {
                continue;
            }
            let g = &mut base;
            g.ghosts[0].state = GState::Eyes;
            g.ghosts[0].fright = false;
            g.ghosts[0].pos = vec2(x as f32 + 0.5, y as f32 + 0.5);
            g.ghosts[0].decided = (-99, -99);
            let mut t = 0.0;
            while g.ghosts[0].state != GState::Active && t < 30.0 {
                g.move_ghost(0, dt);
                t += dt;
            }
            lo = lo.min(t);
            hi = hi.max(t);
            sum += t;
            n += 1;
        }
    }
    (lo, sum / n.max(1) as f32, hi)
}

pub fn tile_of(p: Vec2) -> (i32, i32) {
    (p.x.floor() as i32, p.y.floor() as i32)
}
fn center(t: (i32, i32)) -> Vec2 {
    vec2(t.0 as f32 + 0.5, t.1 as f32 + 0.5)
}
fn wrap(p: &mut Vec2) {
    if p.x < -1.0 {
        p.x += (W + 2) as f32;
    } else if p.x >= (W + 1) as f32 {
        p.x -= (W + 2) as f32;
    }
}
fn approach(v: f32, target: f32, step: f32) -> f32 {
    if (target - v).abs() <= step {
        target
    } else {
        v + step * (target - v).signum()
    }
}

/// Moves along the maze, choosing a direction each time a tile centre is reached.
fn advance(
    pos: &mut Vec2,
    dir: &mut Dir,
    decided: &mut (i32, i32),
    dist: f32,
    mut choose: impl FnMut((i32, i32), Dir) -> Dir,
) {
    let t = tile_of(*pos);
    let c = center(t);
    let to_c = (c - *pos).dot(dir.v());
    if *dir == Dir::None || (to_c >= -1e-4 && to_c <= dist && *decided != t) {
        let rem = (dist - to_c.max(0.0)).max(0.0);
        if *dir != Dir::None {
            *pos = c;
        }
        *decided = t;
        *dir = choose(t, *dir);
        *pos += dir.v() * rem;
    } else {
        *pos += dir.v() * dist;
    }
    wrap(pos);
}

/// First step of the shortest path from `from` to `goal` inside the maze
/// (no wrapping), or None when there is no way through.
fn path_dir(m: &Maze, from: (i32, i32), goal: (i32, i32)) -> Option<Dir> {
    let n = (W * maze::H) as usize;
    let mut first: Vec<Option<Dir>> = vec![None; n];
    let mut seen = vec![false; n];
    let mut q = VecDeque::new();
    seen[(from.1 * W + from.0) as usize] = true;
    q.push_back(from);
    while let Some((x, y)) = q.pop_front() {
        let i = (y * W + x) as usize;
        if (x, y) == goal {
            return first[i];
        }
        for d in ORDER {
            let (dx, dy) = d.d();
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || nx >= W || ny < 0 || ny >= maze::H || !m.open(nx, ny) {
                continue;
            }
            let j = (ny * W + nx) as usize;
            if !seen[j] {
                seen[j] = true;
                first[j] = if (x, y) == from { Some(d) } else { first[i] };
                q.push_back((nx, ny));
            }
        }
    }
    None
}

fn choose_dir(open: &dyn Fn(i32, i32) -> bool, t: (i32, i32), dir: Dir, target: (i32, i32), random: Option<&mut Rng>) -> Dir {
    let mut opts: [Dir; 4] = [Dir::None; 4];
    let mut n = 0;
    for d in ORDER {
        if d == dir.opposite() && dir != Dir::None {
            continue;
        }
        let (dx, dy) = d.d();
        if open(t.0 + dx, t.1 + dy) {
            opts[n] = d;
            n += 1;
        }
    }
    if n == 0 {
        return dir.opposite();
    }
    if let Some(r) = random {
        return opts[r.range(n)];
    }
    let mut best = opts[0];
    let mut bd = f32::MAX;
    for &d in &opts[..n] {
        let (dx, dy) = d.d();
        let nx = (t.0 + dx - target.0) as f32;
        let ny = (t.1 + dy - target.1) as f32;
        let dd = nx * nx + ny * ny;
        if dd < bd {
            bd = dd;
            best = d;
        }
    }
    best
}

impl Game {
    pub fn new(mode: Mode, seed: u64, demo: bool) -> Game {
        let mut rng = Rng::new(seed);
        let maze = Self::make_maze(mode, 1, &mut rng);
        let tricks = Tricks::lay(Trick::Boost, &maze, 1);
        let mut g = Game {
            mode,
            maze,
            level: 1,
            score: 0,
            lives: START_LIVES,
            extras_given: 0,
            player: Player { pos: Vec2::ZERO, dir: Dir::Left, face: Dir::Left, want: Dir::None, stall: 0.0, mouth: 0.0, moving: false },
            ghosts: Vec::new(),
            phase: Phase::Ready,
            phase_t: READY_FIRST,
            mode_idx: 0,
            mode_t: 0.0,
            fright_t: 0.0,
            combo: 0,
            dots_eaten: 0,
            idle_t: 0.0,
            global_counter: None,
            bonus: None,
            bonus_spawned: 0,
            popups: Vec::new(),
            particles: Vec::new(),
            events: Vec::new(),
            rng,
            time: 0.0,
            demo,
            history: vec![0],
            first_ready: true,
            total_dots_eaten: 0,
            distance: 0.0,
            shake: 0.0,
            traps_held: 0,
            traps: Vec::new(),
            fruit_level: 0,
            notice: None,
            trap_kills: 0,
            shields_held: 0,
            shield_t: 0.0,
            shield_hit: false,
            boss_hp: 0,
            boss_dots: Vec::new(),
            pill_t: 0.0,
            won: false,
            tricks,
            boost_t: 0.0,
            hidden: false,
            hide_t: 0.0,
            veil: 0.0,
            frozen_t: 0.0,
            present: None,
            last_gift: None,
            gift_t: [0.0; 4],
            boss_t: 0.0,
            boss_warn: 0.0,
            camp: 0.0,
            camp_pill: (-1, -1),
            flee_t: 0.0,
            flee_trick: 0.0,
            boss_act: 0.0,
            boss_spot: (0, 0),
            shots: Vec::new(),
            flames: Vec::new(),
            dark: 0.0,
        };
        g.lay_tricks();
        g.reset_actors();
        if demo {
            g.phase = Phase::Playing;
        } else {
            g.events.push(Event::Intro);
        }
        g
    }

    fn make_maze(mode: Mode, level: u32, rng: &mut Rng) -> Maze {
        match mode {
            Mode::Classic => maze::generate(levels::seed(level)),
            Mode::Random => maze::generate(rng.next()),
        }
    }

    /// Which of the five worlds this level is set in (looks only).
    pub fn world(&self) -> usize {
        match self.mode {
            Mode::Classic => levels::place(self.level).0,
            Mode::Random => (self.maze.seed % 5) as usize,
        }
    }

    /// Which chaser is the boss, on a boss stage.
    pub fn boss_slot(&self) -> usize {
        self.boss().slot()
    }

    /// The level's number as shown to the player.
    pub fn level_name(&self) -> String {
        match self.mode {
            Mode::Classic => levels::name(self.level),
            Mode::Random => self.level.to_string(),
        }
    }

    /// This world's boss.
    pub fn boss(&self) -> Boss {
        levels::BOSSES[levels::place(self.level).0]
    }

    pub fn boss_name(&self) -> &'static str {
        self.boss().name()
    }

    /// How many hits the boss takes in all.
    pub fn boss_full(&self) -> u32 {
        self.boss().hits()
    }

    /// Is this chaser the boss?
    pub fn is_boss(&self, i: usize) -> bool {
        self.boss_hp > 0 && i == self.boss_slot()
    }

    /// Which of the gang's colours a chaser wears (4 is Shadow's).
    pub fn wears(&self, i: usize) -> usize {
        if self.is_boss(i) && self.boss() == Boss::Shadow { 4 } else { i }
    }

    pub fn gift(&self, k: Gift) -> f32 {
        self.gift_t[k as usize]
    }

    /// Start a new game somewhere other than the first level.
    pub fn start_at(&mut self, level: u32) {
        if level > 1 {
            self.level = level - 1;
            self.next_level();
            self.history = vec![0];
        }
    }

    fn lay_tricks(&mut self) {
        let stage = match self.mode {
            Mode::Classic => levels::place(self.level).1,
            Mode::Random => 1 + (self.level / 2).min(4),
        };
        // the boss needs room to work: only a few on its level
        let stage = if self.boss_stage() { 1 } else { stage };
        self.tricks = Tricks::lay(levels::TRICKS[self.world() % levels::WORLDS], &self.maze, stage);
        if self.demo {
            return;
        }
        if self.mode == Mode::Classic && stage == 1 && !self.boss_stage() {
            let (name, about) = self.tricks.kind.words();
            self.notice = Some((format!("{name}: {about}"), READY_TIME + 5.0));
        }
    }

    pub fn boss_hint(&self) -> String {
        match self.boss_hp {
            1 => format!("ONE MORE HIT ON {}", self.boss_name()),
            n if n == self.boss_full() => format!("CATCH {} {} TIMES", self.boss_name(), n),
            n => format!("{} MORE HITS ON {}", n, self.boss_name()),
        }
    }

    pub fn boss_regalia(&self) -> crate::gfx::chars::Regalia {
        use crate::gfx::chars::Regalia;
        match self.boss() {
            Boss::Sunny => Regalia::Sunny,
            Boss::Violet => Regalia::Violet,
            Boss::Frost => Regalia::Frost,
            Boss::Shadow => Regalia::Shadow,
            Boss::Blaze => Regalia::Blaze,
        }
    }

    pub fn palette_index(&self) -> usize {
        match self.mode {
            Mode::Classic => levels::place(self.level).0,
            Mode::Random => (self.maze.seed % 6) as usize,
        }
    }

    fn reset_actors(&mut self) {
        self.traps.clear();
        self.shield_t = 0.0;
        self.shield_hit = false;
        let py = self.maze.player_row as f32 + 0.5;
        self.player = Player { pos: vec2(14.0, py), dir: Dir::Left, face: Dir::Left, want: Dir::None, stall: 0.0, mouth: 0.0, moving: false };
        let mk = |pos: Vec2, dir: Dir, state: GState, home_x: f32| Ghost {
            pos,
            dir,
            decided: (-99, -99),
            state,
            fright: false,
            reverse: false,
            home_x,
            dots: 0,
        };
        let keep: Vec<u32> = self.ghosts.iter().map(|g| g.dots).collect();
        self.ghosts = vec![
            mk(vec2(PEN_EXIT_X, PEN_EXIT_Y), Dir::Left, GState::Active, 14.0),
            mk(vec2(14.0, PEN_MID_Y), Dir::Down, GState::Pen, 14.0),
            mk(vec2(12.0, PEN_MID_Y), Dir::Up, GState::Pen, 12.0),
            mk(vec2(16.0, PEN_MID_Y), Dir::Up, GState::Pen, 16.0),
        ];
        for (g, d) in self.ghosts.iter_mut().zip(keep) {
            g.dots = d;
        }
        let slot = self.boss_slot();
        if self.boss_stage() && slot != 0 {
            // the boss waits outside; Blaze takes its place in the pen
            self.ghosts.swap(0, slot);
        }
        self.tricks.rest();
        self.boost_t = 0.0;
        self.hidden = false;
        self.veil = 0.0;
        self.hide_t = 0.0;
        self.frozen_t = 0.0;
        self.present = None;
        self.gift_t = [0.0; 4];
        self.shots.clear();
        self.flames.clear();
        self.dark = 0.0;
        self.boss_t = 5.0;
        self.boss_warn = 0.0;
        self.boss_act = 0.0;
        self.mode_idx = 0;
        self.mode_t = 0.0;
        self.fright_t = 0.0;
        self.camp = 0.0;
        self.flee_t = 0.0;
        self.flee_trick = 0.0;
        self.idle_t = 0.0;
        self.bonus = None;
        self.combo = 0;
    }

    pub fn spec(&self) -> LevelSpec {
        if self.boss_stage() {
            let mut s = spec(self.level);
            s.fright_time = BOSS_FRIGHT;
            s.flashes = 5;
            return s;
        }
        spec(self.level)
    }

    /// Story Mode: every world's last level is its boss.
    pub fn boss_stage(&self) -> bool {
        self.mode == Mode::Classic && !self.demo && self.level % levels::PER_WORLD == 0
    }

    /// The fight that ends the story.
    pub fn last_stage(&self) -> bool {
        self.boss_stage() && self.level == BOSS_LEVEL
    }

    /// The boss was caught or trapped. Returns true when
    /// that was the final hit and the stage is over.
    fn boss_hit(&mut self, pos: Vec2) -> bool {
        self.boss_hp -= 1;
        self.add_score(BOSS_HIT_POINTS);
        self.popups.push(Popup { pos: pos + vec2(0.0, -1.0), value: BOSS_HIT_POINTS, t: 2.0, ghost: false });
        self.shake = self.shake.max(0.7);
        for (k, c) in [[1.0, 0.45, 0.1], [1.0, 0.85, 0.3], [1.0, 0.2, 0.15]].iter().enumerate() {
            self.burst(pos, *c, 24, 6.0 + k as f32 * 2.5);
        }
        if self.boss_hp > 0 {
            let left = if self.boss_hp == 1 { "ONE MORE HIT!".to_string() } else { format!("{} HITS TO GO", self.boss_hp) };
            self.notice = Some((format!("{} IS HIT! {}", self.boss_name(), left), 2.4));
            // stung: the next trick comes sooner
            self.boss_t = self.boss_t.min(3.0);
            self.boss_warn = 0.0;
            self.boss_act = 0.0;
            self.events.push(Event::BossHit);
            return false;
        }
        let reward = self.boss().reward();
        self.add_score(reward);
        self.shots.clear();
        self.flames.clear();
        self.boss_warn = 0.0;
        self.boss_act = 0.0;
        self.popups.push(Popup { pos: pos + vec2(0.0, 1.0), value: reward, t: LEVEL_DONE_TIME, ghost: false });
        self.notice = Some((format!("{} IS BEATEN!", self.boss_name()), LEVEL_DONE_TIME + 0.5));
        for i in 0..4 {
            let p = self.ghosts[i].pos;
            self.burst(p, ghost_rgb(i), 30, 8.0);
        }
        self.shake = 1.0;
        self.fright_t = 0.0;
        self.phase = Phase::LevelDone;
        self.phase_t = 0.0;
        self.bonus = None;
        self.events.push(Event::LevelClear);
        true
    }

    fn start_boss_stage(&mut self) {
        self.boss_hp = self.boss_full();
        self.boss_dots = self.maze.dots.clone();
        self.pill_t = 0.0;
        self.notice = Some((format!("{} {}", self.boss_name(), self.boss().trick()), READY_TIME + 5.0));
    }

    pub fn scatter(&self) -> bool {
        self.mode_idx < 7 && self.mode_idx % 2 == 0
    }

    pub fn add_score(&mut self, n: u32) {
        if self.demo {
            return;
        }
        self.score += self.worth(n);
        // a free life every EXTRA_LIFE_AT points (10,000, 20,000, 30,000 ...)
        while self.score >= EXTRA_LIFE_AT * (self.extras_given + 1) {
            self.extras_given += 1;
            self.lives += 1;
            self.events.push(Event::ExtraLife);
        }
    }

    /// What something is worth now (twice as much with Double Points).
    pub fn worth(&self, n: u32) -> u32 {
        if self.gift(Gift::Double) > 0.0 { n * 2 } else { n }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.shake = (self.shake - dt * 2.5).max(0.0);
        if let Some((_, t)) = self.notice.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.notice = None;
            }
        }
        for tr in &mut self.traps {
            tr.t += dt;
        }
        for p in &mut self.particles {
            p.life -= dt;
            p.pos += p.vel * dt;
            p.vel *= 1.0 - (dt * 2.5).min(0.9);
        }
        self.particles.retain(|p| p.life > 0.0);
        if !matches!(self.phase, Phase::EatPause) {
            for p in &mut self.popups {
                p.t -= dt;
            }
            self.popups.retain(|p| p.t > 0.0);
        }
        match self.phase {
            Phase::Ready => {
                self.phase_t -= dt;
                if self.phase_t <= 0.0 {
                    self.phase = Phase::Playing;
                    self.first_ready = false;
                }
            }
            Phase::Playing => self.step(dt),
            Phase::EatPause => {
                self.phase_t -= dt;
                // returning eyes keep moving while everything else waits
                for i in 0..4 {
                    if matches!(self.ghosts[i].state, GState::Eyes | GState::Entering) && self.ghosts[i].fright == false {
                        self.move_ghost(i, dt);
                    }
                }
                if self.phase_t <= 0.0 {
                    self.popups.retain(|p| !p.ghost);
                    self.phase = Phase::Playing;
                }
            }
            Phase::Dying => {
                let before = self.phase_t;
                self.phase_t += dt;
                if before < DEATH_FREEZE && self.phase_t >= DEATH_FREEZE {
                    self.events.push(Event::Death);
                    self.burst(self.player.pos, [0.4, 1.0, 0.8], 36, 7.0);
                }
                if self.phase_t >= DEATH_FREEZE + DEATH_ANIM {
                    if self.demo {
                        self.reset_actors();
                        self.phase = Phase::Playing;
                        return;
                    }
                    self.lives -= 1;
                    if self.lives == 0 {
                        self.phase = Phase::GameOver;
                        self.phase_t = 0.0;
                    } else {
                        self.global_counter = Some(0);
                        self.reset_actors();
                        self.phase = Phase::Ready;
                        self.phase_t = READY_TIME;
                    }
                }
            }
            Phase::LevelDone => {
                self.phase_t += dt;
                if self.phase_t >= LEVEL_DONE_TIME && self.last_stage() && !self.won && self.boss_hp == 0 {
                    self.won = true;
                    self.phase = Phase::Victory;
                    self.phase_t = 0.0;
                    self.events.push(Event::Victory);
                } else if self.phase_t >= LEVEL_DONE_TIME {
                    match crate::story::act_after(self.level) {
                        Some(act) if self.mode == Mode::Classic && !self.demo => {
                            self.phase = Phase::Intermission(act);
                            self.phase_t = 0.0;
                            self.events.push(Event::Story);
                        }
                        _ => self.next_level(),
                    }
                }
            }
            Phase::Intermission(act) => {
                self.phase_t += dt;
                if self.phase_t >= crate::story::duration(act) {
                    self.next_level();
                }
            }
            Phase::GameOver | Phase::Victory => {
                self.phase_t += dt;
            }
        }
    }

    pub fn next_level(&mut self) {
        self.level += 1;
        let m = Self::make_maze(self.mode, self.level, &mut self.rng);
        self.maze = m;
        self.notice = None;
        self.lay_tricks();
        self.dots_eaten = 0;
        self.bonus_spawned = 0;
        self.fruit_level = 0;
        self.global_counter = None;
        for g in &mut self.ghosts {
            g.dots = 0;
        }
        self.reset_actors();
        self.boss_hp = 0;
        if self.boss_stage() {
            self.start_boss_stage();
        }
        let k = if self.level >= 8 { self.rng.range(7) } else { (self.level - 1) as usize };
        self.history.push(k);
        if self.history.len() > 7 {
            self.history.remove(0);
        }
        if self.demo {
            self.phase = Phase::Playing;
        } else {
            self.phase = Phase::Ready;
            // a new world or a boss gets a longer look (and a longer fanfare)
            let grand = self.mode == Mode::Classic && (self.boss_stage() || self.level % levels::PER_WORLD == 1);
            self.phase_t = if grand { READY_GRAND } else { READY_TIME };
            self.events.push(Event::Intro);
        }
    }

    /// Random mode: swap in a freshly generated maze for the current level,
    /// keeping score, lives and level (handy for exploring maze variety).
    pub fn new_maze(&mut self) -> bool {
        if self.mode != Mode::Random || !matches!(self.phase, Phase::Ready | Phase::Playing) {
            return false;
        }
        self.maze = Self::make_maze(Mode::Random, self.level, &mut self.rng);
        self.lay_tricks();
        self.dots_eaten = 0;
        self.bonus_spawned = 0;
        self.fruit_level = 0;
        self.global_counter = None;
        for g in &mut self.ghosts {
            g.dots = 0;
        }
        self.reset_actors();
        self.phase = Phase::Ready;
        self.phase_t = READY_TIME;
        true
    }

    pub fn bonus_kind(&self) -> usize {
        *self.history.last().unwrap_or(&0)
    }

    fn step(&mut self, dt: f32) {
        let sp = self.spec();
        // boss stage: the power pills come back a while after the last one is eaten
        if self.boss_hp > 0 && self.boss_stage() {
            if self.maze.dots.iter().any(|&d| d == 2) {
                self.pill_t = 0.0;
            } else {
                self.pill_t += dt;
                if self.pill_t >= BOSS_PILL_RESPAWN {
                    self.pill_t = 0.0;
                    for k in 0..self.boss_dots.len().min(self.maze.dots.len()) {
                        if self.boss_dots[k] == 2 {
                            self.maze.dots[k] = 2;
                        }
                    }
                    self.notice = Some(("POWER PILLS ARE BACK!".to_string(), 2.0));
                }
            }
        }
        self.run_tricks(dt);
        if self.shield_t > 0.0 {
            self.shield_t = (self.shield_t - dt).max(0.0);
            if self.shield_t == 0.0 {
                self.shield_hit = false;
            }
        }
        // scatter / chase timer (paused while the chasers are frightened)
        if self.fright_t > 0.0 {
            self.fright_t -= dt;
            if self.fright_t <= 0.0 {
                self.fright_t = 0.0;
                for g in &mut self.ghosts {
                    g.fright = false;
                }
            }
        } else if self.mode_idx < 7 {
            self.mode_t += dt;
            let sched = schedule(self.level);
            if self.mode_t >= sched[self.mode_idx] {
                self.mode_t = 0.0;
                self.mode_idx += 1;
                for g in &mut self.ghosts {
                    if matches!(g.state, GState::Active) {
                        g.reverse = true;
                    }
                }
            }
        }

        if self.demo {
            self.player.want = self.ai_dir();
        }
        self.move_player(dt, &sp);
        if self.phase == Phase::Playing {
            self.pull_dots();
        }
        if self.phase != Phase::Playing {
            return;
        }
        self.check_collisions();
        if self.phase != Phase::Playing {
            return;
        }

        // pen release
        self.idle_t += dt;
        let limits = dot_limits(self.level);
        let someone_leaving = self.ghosts.iter().any(|g| g.state == GState::Leaving);
        if let Some(i) = (0..4).find(|&i| self.ghosts[i].state == GState::Pen && !someone_leaving) {
            let by_dots = self.global_counter.is_none() && self.ghosts[i].dots >= limits[i];
            if by_dots || self.idle_t >= idle_release(self.level) {
                if !by_dots {
                    self.idle_t = 0.0;
                }
                self.ghosts[i].state = GState::Leaving;
            }
        }

        for i in 0..4 {
            self.move_ghost(i, dt);
        }
        self.check_collisions();
        if self.phase != Phase::Playing {
            return;
        }
        self.dangers(dt);
        if self.phase != Phase::Playing {
            return;
        }
        self.update_bonus(dt);
    }

    fn move_player(&mut self, dt: f32, sp: &LevelSpec) {
        if self.player.stall > 0.0 {
            self.player.stall -= dt;
            return;
        }
        if self.frozen_t > 0.0 {
            self.frozen_t -= dt;
            self.player.moving = false;
            return;
        }
        let here = tile_of(self.player.pos);
        let ice = self.tricks.is(Trick::Ice, here);
        if self.tricks.is(Trick::Boost, here) {
            if self.boost_t <= 0.0 {
                self.events.push(Event::Boost);
            }
            self.boost_t = BOOST_AFTER;
        }
        let mut speed = BASE_SPEED * if self.fright_t > 0.0 { sp.fright_hero } else { sp.hero };
        if self.boost_t > 0.0 {
            self.boost_t -= dt;
            speed *= BOOST;
        }
        if self.gift(Gift::Turbo) > 0.0 {
            speed *= TURBO;
        }
        if ice {
            speed *= ICE_HERO;
        }
        let dist = speed * dt;
        let (maze, tricks) = (&self.maze, &self.tricks);
        let open = |x: i32, y: i32| maze.open(x, y) && !tricks.shut((x, y));
        let p = &mut self.player;
        let t = tile_of(p.pos);
        let c = center(t);
        let want = p.want;
        if want != Dir::None && want != p.dir {
            if want == p.dir.opposite() {
                // (no turning back on ice, unless he's stopped against a wall)
                if !ice || !p.moving {
                    p.dir = want;
                }
            } else {
                let (dx, dy) = want.d();
                let off = if p.dir == Dir::None { 0.0 } else { (p.pos - c).dot(p.dir.v()) };
                if open(t.0 + dx, t.1 + dy) && off.abs() <= 0.45 {
                    p.dir = want;
                }
            }
        }
        if p.dir == Dir::None {
            p.moving = false;
            return;
        }
        p.face = p.dir;
        let v = p.dir.v();
        let mut np = p.pos + v * dist;
        let (dx, dy) = p.dir.d();
        if !open(t.0 + dx, t.1 + dy) && (np - c).dot(v) > 0.0 {
            if p.dir.horizontal() {
                np.x = c.x;
            } else {
                np.y = c.y;
            }
        }
        if p.dir.horizontal() {
            np.y = approach(np.y, c.y, dist);
        } else {
            np.x = approach(np.x, c.x, dist);
        }
        let moved = (np - p.pos).length();
        p.moving = moved > 1e-5;
        p.mouth += moved;
        p.pos = np;
        wrap(&mut p.pos);
        self.distance += moved;

        let now = tile_of(self.player.pos);
        if now != here && self.tricks.is(Trick::Ice, now) && !ice {
            self.events.push(Event::Slide);
        }
        self.eat(now, false);
    }

    /// With the magnet, dots nearby fly to Nubby.
    fn pull_dots(&mut self) {
        if self.gift(Gift::Magnet) <= 0.0 {
            return;
        }
        let me = self.player.pos;
        let t = tile_of(me);
        for y in t.1 - 4..=t.1 + 4 {
            for x in t.0 - 4..=t.0 + 4 {
                let at = center((x, y));
                if self.maze.dot(x, y) == 1 && at.distance(me) <= MAGNET_REACH {
                    self.particles.push(Particle { pos: at, vel: (me - at) * 4.6, life: 0.20, max: 0.20, color: [1.0, 0.80, 0.55], size: 0.13 });
                    self.eat((x, y), true);
                    if self.phase != Phase::Playing {
                        return;
                    }
                }
            }
        }
    }

    /// Eat what's on a tile, if anything. `pulled` dots don't slow him down.
    fn eat(&mut self, t: (i32, i32), pulled: bool) {
        let d = self.maze.take_dot(t.0, t.1);
        if d > 0 {
            self.dots_eaten += 1;
            self.total_dots_eaten += 1;
            self.idle_t = 0.0;
            if let Some(gc) = self.global_counter.as_mut() {
                *gc += 1;
                let v = *gc;
                let rel = match v {
                    7 | 17 | 32 => (0..4).find(|&i| self.ghosts[i].state == GState::Pen),
                    _ => None,
                };
                if let Some(i) = rel {
                    if self.ghosts[i].state == GState::Pen {
                        self.ghosts[i].state = GState::Leaving;
                    }
                }
                if v >= 32 {
                    self.global_counter = None;
                }
            } else if let Some(i) = (0..4).find(|&i| self.ghosts[i].state == GState::Pen) {
                self.ghosts[i].dots += 1;
            }
            self.events.push(Event::Chomp);
            if d == 2 {
                self.player.stall = POWER_STALL;
                self.add_score(POWER_POINTS);
                self.energize();
                let pos = center(t);
                self.burst(pos, [1.0, 0.9, 0.7], 14, 4.0);
            } else {
                if !pulled && self.gift(Gift::Turbo) <= 0.0 && self.boost_t <= 0.0 {
                    self.player.stall = DOT_STALL;
                }
                self.add_score(DOT_POINTS);
            }
            if BONUS_AT.contains(&self.dots_eaten) && self.bonus_spawned < 2 {
                self.bonus_spawned += 1;
                self.spawn_bonus();
            }
            if self.dots_eaten % GIFT_EVERY == GIFT_FIRST && self.present.is_none() && !self.demo {
                self.show_gift();
            }
            if self.maze.dots_left() == 0 && self.boss_hp > 0 {
                // the boss stage only ends when the boss is beaten: the dots come back
                self.maze.dots = self.boss_dots.clone();
                self.notice = Some((format!("THE DOTS ARE BACK! BEAT {}!", self.boss_name()), 2.2));
            } else if self.maze.dots_left() == 0 {
                self.phase = Phase::LevelDone;
                self.phase_t = 0.0;
                self.bonus = None;
                self.events.push(Event::LevelClear);
            }
        }
    }

    fn energize(&mut self) {
        let sp = self.spec();
        self.events.push(Event::Power);
        self.combo = 0;
        self.fright_t = sp.fright_time;
        for g in &mut self.ghosts {
            if matches!(g.state, GState::Active) {
                g.reverse = true;
            }
            if sp.fright_time > 0.0 && !matches!(g.state, GState::Eyes | GState::Entering) {
                g.fright = true;
            }
        }
    }

    /// How many steps every tile is from `from` (through the tunnel too).
    fn steps(&self, from: (i32, i32)) -> Vec<u16> {
        let mut far = vec![u16::MAX; (W * maze::H) as usize];
        if !(0..W).contains(&from.0) {
            return far;
        }
        let mut q = VecDeque::from([from]);
        far[(from.1 * W + from.0) as usize] = 0;
        while let Some((x, y)) = q.pop_front() {
            let n = far[(y * W + x) as usize] + 1;
            for d in ORDER {
                let (dx, dy) = d.d();
                let (nx, ny) = ((x + dx).rem_euclid(W), y + dy);
                if (0..maze::H).contains(&ny) && self.maze.open(nx, ny) && far[(ny * W + nx) as usize] > n {
                    far[(ny * W + nx) as usize] = n;
                    q.push_back((nx, ny));
                }
            }
        }
        far
    }

    /// The boss has seen what he's up to, waiting by that pill.
    pub fn wary(&self) -> bool {
        self.boss_hp > 0 && self.camp >= CAMP_WARY
    }

    /// How close the pill at `t` is to being put out, 0..1.
    pub fn guttering(&self, t: (i32, i32)) -> f32 {
        if self.boss_hp > 0 && t == self.camp_pill { ((self.camp - CAMP_WARN) / (CAMP_OUT - CAMP_WARN)).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// Boss stage: hanging about beside a power pill makes the boss keep its distance,
    /// and in the end put the pill out.
    fn watch_pills(&mut self, dt: f32) {
        let i = self.boss_slot();
        let fit = self.boss_hp > 0 && self.boss_stage() && self.ghosts[i].state == GState::Active && self.fright_t <= 0.0 && self.gift(Gift::Freeze) <= 0.0;
        if !fit {
            self.camp = 0.0;
            return;
        }
        let far = self.steps(tile_of(self.player.pos));
        let near = (0..far.len()).filter(|&k| self.maze.dots[k] == 2 && far[k] <= CAMP_NEAR).min_by_key(|&k| far[k]);
        let Some(k) = near else {
            self.camp = (self.camp - dt * 2.0).max(0.0);
            return;
        };
        let was = self.camp;
        self.camp += dt;
        self.camp_pill = (k as i32 % W, k as i32 / W);
        if was < CAMP_WARY && self.camp >= CAMP_WARY {
            self.ghosts[i].reverse = true;
        }
        if self.camp >= CAMP_OUT {
            self.camp = 0.0;
            self.maze.dots[k] = 0;
            if self.maze.dots_left() == 0 {
                self.maze.dots = self.boss_dots.clone();
            }
            let col = ghost_rgb(self.wears(i));
            self.burst(center(self.camp_pill), col, 30, 6.0);
            self.burst(center(self.camp_pill), [1.0, 1.0, 0.95], 14, 3.0);
            self.notice = Some((format!("{} PUT THE PILL OUT! KEEP MOVING", self.boss_name()), 2.4));
            self.events.push(Event::PillOut);
        }
    }

    /// A frightened boss gets away in its own fashion.
    fn boss_flee(&mut self, dt: f32) {
        let kind = self.boss();
        let i = kind.slot();
        let was = self.flee_t;
        self.flee_t += dt;
        self.flee_trick -= dt;
        let pos = self.ghosts[i].pos;
        let here = tile_of(pos);
        let v = pos - self.player.pos;
        let first = was == 0.0;
        match kind {
            // a sprint, and out of breath after it
            Boss::Sunny => {
                if first {
                    self.events.push(Event::BossEscape(kind));
                }
            }
            // over the walls, once, when he's nearly got it
            Boss::Violet => {
                if self.flee_trick <= 0.0 && self.flee_t > 0.35 && v.length() < 2.6 && self.pick_landing() {
                    self.flee_trick = 99.0;
                    self.leap(i);
                    self.events.push(Event::BossEscape(kind));
                }
            }
            // ice thrown back over its shoulder
            Boss::Frost => {
                if self.flee_trick <= 0.0 && self.flee_t > 0.5 && (v.x.abs() < 0.7 || v.y.abs() < 0.7) && (2.0..9.0).contains(&v.length()) {
                    self.flee_trick = 2.2;
                    self.throw_shot(i, false);
                    self.events.push(Event::BossEscape(kind));
                }
            }
            // (out go the lights: see boss_step)
            Boss::Shadow => {
                if first {
                    self.events.push(Event::BossEscape(kind));
                }
            }
            // one burst of burning ground behind it
            Boss::Blaze => {
                if self.flee_t < 0.5 && self.maze.tile(here.0, here.1) == Tile::Path && !self.flames.iter().any(|f| f.0 == here) {
                    self.flames.push((here, FLAME_TIME));
                }
                if first {
                    self.events.push(Event::BossEscape(kind));
                }
            }
        }
    }

    /// Violet comes down at `boss_spot`.
    fn leap(&mut self, i: usize) {
        let to = center(self.boss_spot);
        self.burst(self.ghosts[i].pos, [0.7, 0.4, 1.0], 26, 6.0);
        self.burst(to, [0.8, 0.5, 1.0], 26, 6.0);
        let g = &mut self.ghosts[i];
        g.pos = to;
        g.decided = (-99, -99);
        g.reverse = false;
    }

    /// Ice or fire down the corridor at Nubby if he's in line, else straight ahead.
    fn throw_shot(&mut self, i: usize, fire: bool) {
        let pos = self.ghosts[i].pos;
        let v = self.player.pos - pos;
        let mut dir = self.ghosts[i].dir;
        if v.x.abs() < 0.7 || v.y.abs() < 0.7 {
            dir = if v.x.abs() > v.y.abs() {
                if v.x > 0.0 { Dir::Right } else { Dir::Left }
            } else if v.y > 0.0 {
                Dir::Down
            } else {
                Dir::Up
            };
        }
        self.shots.push(Shot { pos: center(tile_of(pos)), dir, fire, t: 0.0 });
    }

    fn target(&self, i: usize) -> (i32, i32) {
        let pt = tile_of(self.player.pos);
        let pd = self.player.face.d();
        let elroy = i == 0 && self.boss_hp == 0 && self.maze.dots_left() <= self.spec().elroy1_dots;
        let corner = [(25, -3), (2, -3), (27, 31), (0, 31)][i];
        // out of sight in the bamboo: they give up and drift home
        if self.hidden || (self.scatter() && !elroy) {
            return corner;
        }
        if self.is_boss(i) && self.boss() != Boss::Violet {
            return pt;
        }
        match i {
            0 => pt,
            1 => (pt.0 + 4 * pd.0, pt.1 + 4 * pd.1),
            2 => {
                let p2 = (pt.0 + 2 * pd.0, pt.1 + 2 * pd.1);
                let r = tile_of(self.ghosts[0].pos);
                (2 * p2.0 - r.0, 2 * p2.1 - r.1)
            }
            _ => {
                let me = tile_of(self.ghosts[3].pos);
                let d2 = (me.0 - pt.0).pow(2) + (me.1 - pt.1).pow(2);
                if d2 > 64 {
                    pt
                } else {
                    (0, 31)
                }
            }
        }
    }

    fn ghost_speed(&self, i: usize) -> f32 {
        let sp = self.spec();
        let g = &self.ghosts[i];
        let f = match g.state {
            GState::Eyes | GState::Entering => EYES_SPEED,
            GState::Pen | GState::Leaving => PEN_SPEED,
            GState::Active => {
                let t = tile_of(g.pos);
                if self.maze.tile(t.0, t.1) == Tile::Tunnel {
                    sp.tunnel
                } else if g.fright && self.is_boss(i) {
                    let hits = (self.boss_full() - self.boss_hp) as f32;
                    let sprint = match self.boss() {
                        Boss::Sunny if self.flee_t < 1.3 => 1.45,
                        Boss::Sunny => 0.92,
                        // (four hits is a lot, and the fire makes it a long way round)
                        Boss::Blaze => 0.86,
                        _ => 1.0,
                    };
                    (BOSS_FLEE + BOSS_FLEE_HIT * hits) * sprint
                } else if g.fright {
                    sp.fright_chaser
                } else if self.is_boss(i) {
                    // each hit makes the boss a little quicker
                    let angry = 1.0 + 0.03 * (self.boss_full() - self.boss_hp) as f32;
                    let rush = if self.boss() == Boss::Sunny && self.boss_act > 0.0 { 1.45 } else if self.boss_warn > 0.0 { 0.45 } else { 1.0 };
                    sp.chaser * angry * rush
                } else if i == 0 && self.maze.dots_left() <= sp.elroy2_dots {
                    sp.elroy2
                } else if i == 0 && self.maze.dots_left() <= sp.elroy1_dots {
                    sp.elroy1
                } else {
                    sp.chaser
                }
            }
        };
        // slipping on the ice (Frost, who made it, doesn't)
        let f = if g.state == GState::Active && !g.fright && !(self.is_boss(i) && self.boss() == Boss::Frost) && self.tricks.is(Trick::Ice, tile_of(g.pos)) { f * ICE_CHASER } else { f };
        BASE_SPEED * f
    }

    fn move_ghost(&mut self, i: usize, dt: f32) {
        let state = self.ghosts[i].state;
        if self.gift(Gift::Freeze) > 0.0 && !matches!(state, GState::Eyes | GState::Entering) {
            return;
        }
        let dist = self.ghost_speed(i) * dt;
        match state {
            GState::Pen => {
                let g = &mut self.ghosts[i];
                let dy = if g.dir == Dir::Up { -dist } else { dist };
                g.pos.y += dy;
                if g.pos.y < PEN_MID_Y - 0.5 {
                    g.pos.y = PEN_MID_Y - 0.5;
                    g.dir = Dir::Down;
                } else if g.pos.y > PEN_MID_Y + 0.5 {
                    g.pos.y = PEN_MID_Y + 0.5;
                    g.dir = Dir::Up;
                }
            }
            GState::Leaving => {
                let g = &mut self.ghosts[i];
                if (g.pos.x - PEN_EXIT_X).abs() > 1e-3 {
                    g.dir = if g.pos.x < PEN_EXIT_X { Dir::Right } else { Dir::Left };
                    g.pos.x = approach(g.pos.x, PEN_EXIT_X, dist);
                } else if (g.pos.y - PEN_MID_Y).abs() > 1e-3 && g.pos.y > PEN_MID_Y {
                    g.dir = Dir::Up;
                    g.pos.y = approach(g.pos.y, PEN_MID_Y, dist);
                } else {
                    g.dir = Dir::Up;
                    g.pos.y = approach(g.pos.y, PEN_EXIT_Y, dist);
                    if g.pos.y <= PEN_EXIT_Y + 1e-3 {
                        g.state = GState::Active;
                        g.dir = if self.rng.float() < 0.5 || !matches!(self.mode, Mode::Random) { Dir::Left } else { Dir::Right };
                        g.decided = (-99, -99);
                        g.reverse = false;
                    }
                }
            }
            GState::Entering => {
                let g = &mut self.ghosts[i];
                if g.pos.y < PEN_MID_Y - 1e-3 {
                    g.dir = Dir::Down;
                    g.pos.y = approach(g.pos.y, PEN_MID_Y, dist);
                } else if (g.pos.x - g.home_x).abs() > 1e-3 {
                    g.dir = if g.pos.x < g.home_x { Dir::Right } else { Dir::Left };
                    g.pos.x = approach(g.pos.x, g.home_x, dist);
                } else {
                    g.state = GState::Leaving;
                    g.fright = false;
                }
            }
            GState::Eyes => {
                let pos = self.ghosts[i].pos;
                let t = tile_of(pos);
                if t.1 == 11 && (pos.x - PEN_EXIT_X).abs() <= dist + 1e-3 && (12..=15).contains(&t.0) {
                    let g = &mut self.ghosts[i];
                    g.pos = vec2(PEN_EXIT_X, PEN_EXIT_Y);
                    g.state = GState::Entering;
                    return;
                }
                let m = &self.maze;
                let g = &mut self.ghosts[i];
                advance(&mut g.pos, &mut g.dir, &mut g.decided, dist, |t, d| {
                    if t.1 == 11 && (12..=15).contains(&t.0) {
                        return if (t.0 as f32 + 0.5) < PEN_EXIT_X { Dir::Right } else { Dir::Left };
                    }
                    // follow the shortest path home (reversing allowed)
                    let mut best = d;
                    let mut bd = u16::MAX;
                    for dd in ORDER {
                        let (dx, dy) = dd.d();
                        if !m.open(t.0 + dx, t.1 + dy) {
                            continue;
                        }
                        let v = m.home_dist(t.0 + dx, t.1 + dy);
                        if v < bd {
                            bd = v;
                            best = dd;
                        }
                    }
                    best
                });
            }
            GState::Active => {
                if self.ghosts[i].reverse {
                    let g = &mut self.ghosts[i];
                    g.reverse = false;
                    g.dir = g.dir.opposite();
                    g.decided = (-99, -99);
                    // never reverse into a wall
                    let t = tile_of(g.pos);
                    let c = center(t);
                    if (c - g.pos).dot(g.dir.v()) < 0.0 {
                        g.decided = t;
                    }
                }
                let target = self.target(i);
                let fright = self.ghosts[i].fright;
                // a boss that's frightened, or that smells a trap, picks the way that leads
                // furthest from him
                let away = if self.is_boss(i) && (fright || self.wary()) { Some(self.steps(tile_of(self.player.pos))) } else { None };
                let (m, tricks) = (&self.maze, &self.tricks);
                let open = |x: i32, y: i32| m.open(x, y) && !tricks.shut((x, y));
                let rng = &mut self.rng;
                let g = &mut self.ghosts[i];
                advance(&mut g.pos, &mut g.dir, &mut g.decided, dist, |t, d| {
                    if t.0 < 0 || t.0 >= W {
                        return d;
                    }
                    if let Some(far) = &away {
                        let step = |t: (i32, i32), d: Dir| (t.0 + d.d().0, t.1 + d.d().1);
                        let at = |t: (i32, i32)| if (0..W).contains(&t.0) { far[(t.1 * W + t.0) as usize] } else { 0 };
                        // (far enough off already: it prowls about as usual)
                        if at(t) < 14 {
                            let best = ORDER.into_iter().filter(|&n| n != d.opposite() && open(step(t, n).0, step(t, n).1)).max_by_key(|&n| {
                                let a = step(t, n);
                                // and where that leads
                                at(a) * 4 + ORDER.into_iter().filter(|&m| m != n.opposite() && open(step(a, m).0, step(a, m).1)).map(|m| at(step(a, m))).max().unwrap_or(0)
                            });
                            return best.unwrap_or(d.opposite());
                        }
                        return choose_dir(&open, t, d, target, Some(rng));
                    }
                    choose_dir(&open, t, d, target, if fright { Some(rng) } else { None })
                });
            }
        }
    }

    fn check_collisions(&mut self) {
        let pt = tile_of(self.player.pos);
        for i in 0..4 {
            let g = &self.ghosts[i];
            if g.state != GState::Active {
                continue;
            }
            let same = tile_of(g.pos) == pt || g.pos.distance(self.player.pos) < 0.55;
            if !same {
                continue;
            }
            if g.fright {
                let pos = g.pos;
                let pts = GHOST_POINTS[self.combo.min(3)];
                self.combo += 1;
                self.add_score(pts);
                let pts = self.worth(pts);
                // a little extra power time for every catch
                self.fright_t += catch_bonus(self.level);
                let col = ghost_rgb(i);
                let g = &mut self.ghosts[i];
                g.state = GState::Eyes;
                g.fright = false;
                g.decided = (-99, -99);
                self.popups.push(Popup { pos, value: pts, t: EAT_PAUSE + 0.1, ghost: true });
                self.burst(pos, col, 22, 6.0);
                if self.combo == 4 {
                    // all four on one power pill: a victory moment and a shield
                    let msg = if self.demo {
                        "ALL FOUR! CHAMPION!"
                    } else if self.shields_held < MAX_SHIELDS {
                        self.shields_held += 1;
                        self.events.push(Event::ShieldEarned);
                        "ALL FOUR! SHIELD EARNED!"
                    } else {
                        "ALL FOUR! SHIELDS FULL"
                    };
                    self.notice = Some((msg.to_string(), 3.2));
                    for (k, c) in [[1.0, 0.85, 0.25], [0.45, 1.0, 0.82], [1.0, 0.5, 0.75]].iter().enumerate() {
                        self.burst(pos, *c, 26, 7.0 + k as f32 * 2.0);
                    }
                }
                self.events.push(Event::GhostEaten);
                if self.is_boss(i) && self.boss_hit(pos) {
                    return;
                }
                self.phase = Phase::EatPause;
                self.phase_t = EAT_PAUSE;
                return;
            } else if self.gift(Gift::Freeze) > 0.0 {
                continue; // stopped dead, and harmless
            } else {
                let from = g.pos;
                if self.hurt(from) {
                    return;
                }
            }
        }
        if let Some(b) = &self.bonus {
            if tile_of(b.pos) == pt || b.pos.distance(self.player.pos) < 0.6 {
                let pts = BONUS_POINTS[b.kind];
                let pos = b.pos;
                let belt = crate::render::BELT_NAMES[b.kind.min(6)];
                self.add_score(pts);
                self.popups.push(Popup { pos, value: self.worth(pts), t: 2.0, ghost: false });
                self.burst(pos, [1.0, 0.4, 0.5], 18, 5.0);
                self.events.push(Event::Fruit);
                self.bonus = None;
                self.fruit_level += 1;
                if !self.demo {
                    self.notice = Some((format!("{} BELT!", belt), 1.6));
                }
                if self.fruit_level == FRUITS_PER_TRAP && !self.demo {
                    if self.traps_held < MAX_TRAPS {
                        self.traps_held += 1;
                        self.notice = Some(("STAR TRAP EARNED!".to_string(), 2.2));
                        self.events.push(Event::TrapEarned);
                    } else {
                        self.notice = Some(("TRAPS FULL (4 MAX)".to_string(), 2.2));
                    }
                }
            }
        }
        self.check_traps();
    }

    /// Something dangerous touched Nubby. The shield takes the first blow (and fades soon
    /// after); without one it costs a life. True if it did.
    fn hurt(&mut self, from: Vec2) -> bool {
        if self.shield_t > 0.0 {
            if !self.shield_hit {
                self.shield_hit = true;
                self.shield_t = self.shield_t.min(SHIELD_AFTER_HIT);
                let pos = (from + self.player.pos) * 0.5;
                self.burst(pos, [0.55, 0.95, 1.0], 24, 7.0);
                self.burst(pos, [1.0, 0.95, 0.6], 10, 4.0);
                self.shake = self.shake.max(0.35);
                self.events.push(Event::ShieldBlock);
            }
            return false;
        }
        self.phase = Phase::Dying;
        self.phase_t = 0.0;
        self.bonus = None;
        self.present = None;
        self.shake = 1.0;
        true
    }

    /// Gates, vents and bamboo, and the gifts running down.
    fn run_tricks(&mut self, dt: f32) {
        let me = self.player.pos;
        let near: Vec<Vec2> = self.ghosts.iter().filter(|g| g.state == GState::Active).map(|g| g.pos).chain([me]).collect();
        let (on, soon) = self.tricks.step(dt, |t| near.iter().any(|p| p.distance(center(t)) < 1.4));
        let gate = self.tricks.kind == Trick::Gate;
        if soon {
            self.events.push(if gate { Event::GateSoon } else { Event::VentSoon });
        }
        if on {
            self.events.push(if gate { Event::GateShut } else { Event::VentFire });
        }
        let hid = self.hidden;
        // he can't stop in the bamboo, so it goes on working for a while once he's through.
        // A patch is only used up if it hides him
        if self.ghosts.iter().any(|g| g.state == GState::Active && !g.fright && g.pos.distance(me) < HIDE_SIGHT) {
            self.hide_t = 0.0;
        } else if self.tricks.take_cover(tile_of(me)) {
            self.hide_t = HIDE_TIME + HIDE_RUN;
            self.burst(me, [0.35, 0.95, 0.30], 14, 4.0);
        }
        self.hidden = self.hide_t > 0.0;
        self.hide_t = (self.hide_t - dt).max(0.0);
        // the last second and a half comes and goes, less each time
        let last = (self.hide_t / 1.5).min(1.0);
        let want = if self.hidden { last.sqrt() * if last < 1.0 { 0.72 + 0.28 * (last * 3.0 * std::f32::consts::TAU).cos() } else { 1.0 } } else { 0.0 };
        self.veil += (want - self.veil) * (dt * 12.0).min(1.0);
        if self.hidden && !hid {
            self.events.push(Event::Hidden);
        }
        for i in 0..4 {
            if self.gift_t[i] > 0.0 {
                self.gift_t[i] -= dt;
                if self.gift_t[i] <= 0.0 {
                    self.gift_t[i] = 0.0;
                    self.events.push(Event::GiftOver);
                }
            }
        }
        if let Some(p) = &mut self.present {
            p.t += dt;
            let p = *p;
            if p.t > GIFT_LIFETIME {
                self.present = None;
                self.burst(center(p.tile), p.kind.rgb(), 10, 3.0);
            } else if tile_of(me) == p.tile {
                self.present = None;
                self.gift_t[p.kind as usize] = p.kind.secs();
                self.notice = Some((format!("{}!", p.kind.name()), 1.8));
                self.burst(center(p.tile), p.kind.rgb(), 26, 6.0);
                self.events.push(Event::GiftTaken(p.kind));
            }
        }
    }

    /// A gift turns up: a corridor a little way off, never the same kind twice running.
    fn show_gift(&mut self) {
        let mut kind = levels::GIFTS[self.rng.range(4)];
        if Some(kind) == self.last_gift {
            kind = levels::GIFTS[(kind as usize + 1 + self.rng.range(3)) % 4];
        }
        let me = self.player.pos;
        for _ in 0..80 {
            let t = (1 + self.rng.range(W as usize - 2) as i32, 1 + self.rng.range(H as usize - 2) as i32);
            let d = center(t).distance(me);
            if self.maze.tile(t.0, t.1) == Tile::Path && self.maze.dot(t.0, t.1) != 2 && (5.0..14.0).contains(&d) && !matches!(self.tricks.kind, Trick::Vent | Trick::Gate if self.tricks.spot(t).is_some()) {
                self.last_gift = Some(kind);
                self.present = Some(Present { kind, tile: t, t: 0.0 });
                self.events.push(Event::GiftShown);
                return;
            }
        }
    }

    /// Everything that can hurt besides the gang: vents, and whatever the boss is up to.
    fn dangers(&mut self, dt: f32) {
        let me = self.player.pos;
        let here = tile_of(me);
        if self.tricks.kind == Trick::Vent && self.tricks.spot(here).is_some_and(|s| s.live) && me.distance(center(here)) < 0.62 && self.hurt(center(here)) {
            return;
        }
        for f in &mut self.flames {
            f.1 -= dt;
        }
        self.flames.retain(|f| f.1 > 0.0);
        // (a flame is harmless for its first moment, so it can't catch him unawares)
        if self.flames.iter().any(|f| f.0 == here && f.1 < FLAME_TIME - 0.3 && f.1 > 0.25) && self.hurt(center(here)) {
            return;
        }
        let mut k = 0;
        while k < self.shots.len() {
            let s = &mut self.shots[k];
            s.t += dt;
            s.pos += s.dir.v() * SHOT_SPEED * dt;
            let (s, t) = (*s, tile_of(s.pos));
            let gone = !self.maze.open(t.0, t.1) || self.tricks.shut(t) || !(0..W).contains(&t.0);
            let hit = s.pos.distance(me) < 0.62;
            if gone || hit {
                self.shots.remove(k);
                self.burst(s.pos, if s.fire { [1.0, 0.5, 0.15] } else { [0.6, 0.9, 1.0] }, 14, 4.5);
            } else {
                k += 1;
            }
            if hit && s.fire {
                if self.hurt(s.pos) {
                    return;
                }
            } else if hit && self.shield_t > 0.0 {
                self.hurt(s.pos);
            } else if hit {
                self.frozen_t = FROZEN;
                self.shake = self.shake.max(0.4);
                self.events.push(Event::Frozen);
            }
        }
        self.boss_step(dt);
    }

    /// The boss's trick: a wait, a warning anyone can see, then the trick itself.
    fn boss_step(&mut self, dt: f32) {
        let kind = self.boss();
        let i = kind.slot();
        let fit = self.boss_hp > 0 && self.boss_stage() && self.ghosts[i].state == GState::Active && !self.ghosts[i].fright && self.gift(Gift::Freeze) <= 0.0;
        let running = self.boss_hp > 0 && self.boss_stage() && self.ghosts[i].state == GState::Active && self.ghosts[i].fright && self.gift(Gift::Freeze) <= 0.0;
        if running {
            self.boss_flee(dt);
        } else if !self.ghosts[i].fright {
            self.flee_t = 0.0;
            self.flee_trick = 0.0;
        }
        self.watch_pills(dt);
        let want = if kind == Boss::Shadow && (fit && self.boss_act > 0.0 || running) { 1.0 } else { 0.0 };
        self.dark = approach(self.dark, want, dt * 2.4);
        if !fit {
            self.boss_warn = 0.0;
            if self.gift(Gift::Freeze) <= 0.0 {
                self.boss_act = 0.0;
            }
            return;
        }
        let (gap, warn, act) = [(5.5, 0.9, 2.2), (6.5, 1.3, 0.0), (4.0, 0.7, 0.0), (7.0, 1.0, 4.5), (4.0, 0.7, 3.4)][kind as usize];
        let pos = self.ghosts[i].pos;
        if self.boss_act > 0.0 {
            self.boss_act -= dt;
            if kind == Boss::Blaze {
                let t = tile_of(pos);
                if self.maze.tile(t.0, t.1) == Tile::Path && !self.flames.iter().any(|f| f.0 == t) {
                    self.flames.push((t, FLAME_TIME));
                }
            }
        } else if self.boss_warn > 0.0 {
            self.boss_warn -= dt;
            if self.boss_warn <= 0.0 {
                self.boss_act = act;
                self.boss_t = gap - 0.6 * (self.boss_full() - self.boss_hp) as f32;
                self.boss_trick(kind, i);
            }
        } else {
            self.boss_t -= dt;
            if self.boss_t <= 0.0 && (kind != Boss::Violet || self.pick_landing()) {
                self.boss_warn = warn;
                self.events.push(Event::BossWarn(kind));
            }
        }
    }

    /// Violet looks for somewhere ahead of Nubby to land: never on top of him.
    fn pick_landing(&mut self) -> bool {
        let me = self.player.pos;
        let ahead = self.player.face.v();
        for k in 0..90 {
            let t = (1 + self.rng.range(W as usize - 2) as i32, 1 + self.rng.range(H as usize - 2) as i32);
            let v = center(t) - me;
            if self.maze.tile(t.0, t.1) == Tile::Path && (6.0..11.0).contains(&v.length()) && (k > 60 || v.normalize().dot(ahead) > 0.5) {
                self.boss_spot = t;
                return true;
            }
        }
        self.boss_t = 1.0;
        false
    }

    fn boss_trick(&mut self, kind: Boss, i: usize) {
        self.events.push(Event::BossTrick(kind));
        let me = self.player.pos;
        match kind {
            Boss::Violet => {
                let to = center(self.boss_spot);
                if to.distance(me) < 3.5 {
                    return; // he's walked right up to it: no pouncing
                }
                self.leap(i);
            }
            Boss::Frost | Boss::Blaze => {
                if kind == Boss::Blaze && self.boss_hp > 1 {
                    return;
                }
                self.throw_shot(i, kind == Boss::Blaze);
            }
            _ => {}
        }
    }

    /// Switch on a carried shield (E / Shift / LB-RB / shield button).
    pub fn activate_shield(&mut self) -> bool {
        if self.phase != Phase::Playing || self.shields_held == 0 || self.shield_t > 0.0 || self.demo {
            return false;
        }
        self.shields_held -= 1;
        self.shield_t = SHIELD_TIME;
        self.shield_hit = false;
        self.burst(self.player.pos, [0.55, 0.95, 1.0], 20, 5.0);
        self.events.push(Event::ShieldUp);
        true
    }

    /// Drop a star trap on the tile behind the hero (Space / trap button).
    pub fn deploy_trap(&mut self) -> bool {
        if self.phase != Phase::Playing || self.traps_held == 0 || self.demo {
            return false;
        }
        let t = tile_of(self.player.pos);
        let (dx, dy) = self.player.face.d();
        let behind = (t.0 - dx, t.1 - dy);
        let taken = |tile: (i32, i32), traps: &Vec<Trap>| traps.iter().any(|tr| tr.tile == tile);
        let ok = |tile: (i32, i32)| (0..W).contains(&tile.0) && self.maze.open(tile.0, tile.1);
        let (tile, safe) = if ok(behind) && !taken(behind, &self.traps) {
            (behind, false)
        } else if ok(t) && !taken(t, &self.traps) {
            (t, true)
        } else {
            return false;
        };
        self.traps_held -= 1;
        self.traps.push(Trap { tile, player_safe: safe, t: 0.0 });
        self.events.push(Event::TrapDeployed);
        true
    }

    fn check_traps(&mut self) {
        if self.phase != Phase::Playing {
            return;
        }
        let pt = tile_of(self.player.pos);
        let mut i = 0;
        while i < self.traps.len() {
            let tile = self.traps[i].tile;
            let centre = center(tile);
            // a chaser runs into it
            let victim = (0..4).find(|&g| {
                let gh = &self.ghosts[g];
                gh.state == GState::Active && (tile_of(gh.pos) == tile || gh.pos.distance(centre) < 0.5)
            });
            if let Some(g) = victim {
                let pos = self.ghosts[g].pos;
                let col = ghost_rgb(g);
                let gh = &mut self.ghosts[g];
                gh.state = GState::Eyes;
                gh.fright = false;
                gh.decided = (-99, -99);
                self.traps.remove(i);
                self.trap_kills += 1;
                self.add_score(TRAP_POINTS);
                self.popups.push(Popup { pos, value: TRAP_POINTS, t: 1.4, ghost: false });
                self.burst(pos, col, 26, 7.0);
                self.burst(centre, [0.85, 0.9, 1.0], 12, 5.0);
                self.events.push(Event::TrapKill);
                if self.is_boss(g) && self.boss_hit(pos) {
                    return;
                }
                continue;
            }
            // the hero runs into his own trap
            if self.traps[i].player_safe && pt != tile {
                self.traps[i].player_safe = false;
            }
            if !self.traps[i].player_safe && pt == tile {
                self.traps.remove(i);
                self.burst(centre, [0.85, 0.9, 1.0], 12, 5.0);
                self.phase = Phase::Dying;
                self.phase_t = 0.0;
                self.bonus = None;
                self.shake = 1.0;
                return;
            }
            i += 1;
        }
    }

    fn spawn_bonus(&mut self) {
        let kind = self.bonus_kind();
        if self.maze.tunnel_rows.is_empty() {
            self.bonus = Some(Bonus { kind, pos: vec2(14.0, 17.5), dir: Dir::None, decided: (0, 0), target: (0, 0), leaving: false, moving: false, t: 0.0, leg: 0.0, crossed: false });
            return;
        }
        let row = self.maze.tunnel_rows[self.rng.range(self.maze.tunnel_rows.len())];
        let left = self.rng.float() < 0.5;
        let pos = vec2(if left { -0.5 } else { W as f32 + 0.5 }, row as f32 + 0.5);
        // wander towards a random corridor tile in the middle band
        let target = self.random_corridor();
        self.bonus = Some(Bonus {
            kind,
            pos,
            dir: if left { Dir::Right } else { Dir::Left },
            decided: (-99, -99),
            target,
            leaving: false,
            moving: true,
            t: 0.0,
            leg: 0.0,
            crossed: false,
        });
    }

    fn update_bonus(&mut self, dt: f32) {
        let Some(mut b) = self.bonus.take() else { return };
        b.t += dt;
        b.leg += dt;
        if !b.moving {
            if b.t < BONUS_LIFETIME - 0.5 {
                self.bonus = Some(b);
            }
            return;
        }
        let t = tile_of(b.pos);
        let inside = b.pos.x > 0.0 && b.pos.x < W as f32;
        let near = (t.0 - b.target.0).abs() + (t.1 - b.target.1).abs() <= 1;
        // after coming out of a tunnel it roams a few seconds, then pops away
        // with a sparkle (never inside a tunnel); safety limits if it gets stuck
        let done = if b.crossed {
            inside && ((near && b.leg > 2.0) || b.leg > BONUS_AFTER_TUNNEL)
        } else {
            inside && ((b.leaving && b.leg > 14.0) || b.t > 30.0)
        };
        if done || b.t > 40.0 {
            self.burst(b.pos, [1.0, 0.85, 0.35], 14, 4.0);
            return;
        }
        if !b.leaving && !b.crossed && (near || b.leg > 9.0) {
            // head for a tunnel; it carries on through to the far side
            b.leaving = true;
            b.leg = 0.0;
            let rows = &self.maze.tunnel_rows;
            let row = rows[self.rng.range(rows.len())];
            b.target = (if self.rng.float() < 0.5 { -3 } else { W + 2 }, row);
        }
        let m = &self.maze;
        let target = b.target;
        let leaving = b.leaving;
        let before = b.pos.x;
        advance(&mut b.pos, &mut b.dir, &mut b.decided, BASE_SPEED * BONUS_SPEED * dt, |t, d| {
            if t.0 < 0 || t.0 >= W {
                return d;
            }
            if leaving {
                // the shortest way to the tunnel mouth, then straight out
                let mouth = (if target.0 < 0 { 0 } else { W - 1 }, target.1);
                if t == mouth {
                    return if target.0 < 0 { Dir::Left } else { Dir::Right };
                }
                if let Some(step) = path_dir(m, t, mouth) {
                    return step;
                }
            }
            choose_dir(&|x, y| m.open(x, y), t, d, target, None)
        });
        wrap(&mut b.pos);
        if (b.pos.x - before).abs() > 2.0 {
            // came out the other side: wander back into the maze
            b.leaving = false;
            b.crossed = true;
            b.leg = 0.0;
            b.decided = (-99, -99);
            b.target = self.random_corridor();
        }
        self.bonus = Some(b);
    }

    /// Run one roaming belt on its own (checks and tuning): returns whether it
    /// stayed in bounds, how many times it wrapped through a tunnel, its
    /// lifetime, the shortest time it spent after coming out of a tunnel,
    /// and whether it was ever removed while inside a tunnel.
    pub fn belt_trial(&mut self) -> (bool, u32, f32, f32, bool) {
        self.spawn_bonus();
        let dt = 1.0 / 60.0;
        let (mut in_bounds, mut wraps, mut life, mut after, mut removed_out) = (true, 0u32, 0.0f32, f32::MAX, false);
        let mut wrapped_at: Option<f32> = None;
        let mut last = self.bonus.as_ref().map(|b| b.pos.x).unwrap_or(0.0);
        for _ in 0..(40 * 60) {
            self.update_bonus(dt);
            match &self.bonus {
                Some(b) => {
                    life = b.t;
                    if b.pos.x < -1.01 || b.pos.x > W as f32 + 1.01 {
                        in_bounds = false;
                    }
                    if (b.pos.x - last).abs() > 2.0 {
                        wraps += 1;
                        wrapped_at = Some(b.t);
                    }
                    last = b.pos.x;
                }
                None => {
                    if !(last > 0.0 && last < W as f32) {
                        removed_out = true;
                    }
                    if let Some(w) = wrapped_at {
                        after = after.min(life - w);
                    }
                    break;
                }
            }
        }
        (in_bounds, wraps, life, after, removed_out)
    }

    /// A random open corridor tile in the middle band of the maze.
    fn random_corridor(&mut self) -> (i32, i32) {
        for _ in 0..50 {
            let x = 4 + self.rng.range(20) as i32;
            let y = 5 + self.rng.range(21) as i32;
            if self.maze.open(x, y) {
                return (x, y);
            }
        }
        (13, 17)
    }

    pub fn burst(&mut self, pos: Vec2, color: [f32; 3], n: usize, speed: f32) {
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU + self.rng.float() * 0.5;
            let s = speed * (0.4 + self.rng.float() * 0.8);
            let life = 0.4 + self.rng.float() * 0.5;
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life,
                max: life,
                color,
                size: 0.06 + self.rng.float() * 0.08,
            });
        }
    }

    /// Attract-mode pilot: head for the nearest dot while steering clear of chasers.
    pub fn ai_dir(&self) -> Dir {
        let start = tile_of(self.player.pos);
        let mut danger = vec![false; (W * maze::H) as usize];
        for g in &self.ghosts {
            if g.state == GState::Active && !g.fright {
                let gt = tile_of(g.pos);
                for dy in -2..=2i32 {
                    for dx in -2..=2i32 {
                        if dx.abs() + dy.abs() <= 3 {
                            let (x, y) = (gt.0 + dx, gt.1 + dy);
                            if (0..W).contains(&x) && (0..maze::H).contains(&y) {
                                danger[(y * W + x) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        for avoid in [true, false] {
            if let Some(d) = self.bfs(start, |x, y| avoid && danger[(y * W + x) as usize]) {
                return d;
            }
        }
        self.player.dir
    }

    fn bfs(&self, start: (i32, i32), blocked: impl Fn(i32, i32) -> bool) -> Option<Dir> {
        if !(0..W).contains(&start.0) {
            return None;
        }
        let n = (W * maze::H) as usize;
        let mut first: Vec<Option<Dir>> = vec![None; n];
        let mut seen = vec![false; n];
        let mut q = VecDeque::new();
        seen[(start.1 * W + start.0) as usize] = true;
        q.push_back(start);
        while let Some((x, y)) = q.pop_front() {
            let i = (y * W + x) as usize;
            if (x, y) != start && self.maze.dot(x, y) > 0 {
                return first[i];
            }
            for d in ORDER {
                let (dx, dy) = d.d();
                let mut nx = x + dx;
                let ny = y + dy;
                if nx < 0 {
                    nx = W - 1;
                }
                if nx >= W {
                    nx = 0;
                }
                if !self.maze.open(nx, ny) || blocked(nx, ny) {
                    continue;
                }
                let j = (ny * W + nx) as usize;
                if !seen[j] {
                    seen[j] = true;
                    first[j] = if (x, y) == start { Some(d) } else { first[i] };
                    q.push_back((nx, ny));
                }
            }
        }
        None
    }
}

pub fn ghost_rgb(i: usize) -> [f32; 3] {
    match i {
        0 => [1.0, 0.42, 0.16],
        1 => [0.72, 0.42, 1.0],
        2 => [0.78, 0.88, 1.0],
        4 => [0.36, 0.33, 0.56],
        _ => [1.0, 0.86, 0.20],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 120.0;

    fn at(level: u32) -> Game {
        let mut g = Game::new(Mode::Classic, 7, false);
        g.start_at(level);
        g.phase = Phase::Playing;
        g.events.clear();
        g
    }

    /// Everybody but the boss (if there is one) stays in the pen.
    fn alone(g: &mut Game) {
        for i in 0..4 {
            if !(g.boss_hp > 0 && i == g.boss_slot()) {
                g.ghosts[i].state = GState::Pen;
                g.ghosts[i].dots = 0;
            }
        }
        g.idle_t = 0.0;
    }

    #[test]
    fn every_level_has_its_worlds_trick() {
        for level in 1..=25 {
            let g = at(level);
            let (w, _) = levels::place(level);
            assert_eq!(g.tricks.kind, levels::TRICKS[w], "level {level}");
            assert!(!g.tricks.spots.is_empty(), "level {level} has nothing special in it");
            let me = tile_of(g.player.pos);
            for s in &g.tricks.spots {
                assert_eq!(g.maze.tile(s.tile.0, s.tile.1), Tile::Path, "level {level}: a trick outside the corridors");
                if matches!(g.tricks.kind, Trick::Vent | Trick::Gate) {
                    let d = (s.tile.0 - me.0).abs() + (s.tile.1 - me.1).abs();
                    assert!(d > 2, "level {level}: a trick on top of Nubby");
                    assert_ne!(g.maze.dot(s.tile.0, s.tile.1), 2, "level {level}: a power pill in a trap");
                }
            }
            assert_eq!(g.boss_stage(), level % 5 == 0);
            assert_eq!(g.boss_hp > 0, level % 5 == 0);
        }
    }

    #[test]
    fn bamboo_goes_on_hiding_him() {
        let mut g = at(6);
        let spot = g.tricks.spots[0].tile;
        let far = g.tricks.spots.iter().map(|s| s.tile).max_by_key(|t| (t.0 - spot.0).abs() + (t.1 - spot.1).abs()).unwrap();
        alone(&mut g);
        g.player.pos = center(spot);
        g.run_tricks(DT);
        assert!(g.hidden, "the bamboo didn't hide him");
        assert_eq!(g.target(0), (25, -3), "the gang still knows where he is");
        // cut down: running back into it does nothing
        assert!(g.tricks.grown(&g.tricks.spots[0].clone()) > 0.9, "it should take a moment to fall");
        for _ in 0..((HIDE_TIME + HIDE_RUN - 0.2) / DT) as usize {
            g.run_tricks(DT);
        }
        assert!(g.hidden, "it stopped too soon");
        for _ in 0..(0.5 / DT) as usize {
            g.run_tricks(DT);
        }
        assert!(!g.hidden, "a cut patch went on hiding him");
        // the others are still standing, and using one leaves the first alone
        g.player.pos = center(far);
        g.run_tricks(DT);
        assert!(g.hidden);
        // back after fifteen seconds, and not before
        g.player.pos = vec2(14.0, 23.5);
        for _ in 0..((REGROW - HIDE_TIME - HIDE_RUN - 0.8) / DT) as usize {
            g.run_tricks(DT);
        }
        assert!(!g.tricks.take_cover(spot), "it grew back too soon");
        for _ in 0..(1.0 / DT) as usize {
            g.run_tricks(DT);
        }
        // spotted going in: no cover, and the patch isn't wasted
        g.hide_t = 0.0;
        g.player.pos = center(spot);
        g.ghosts[0].state = GState::Active;
        g.ghosts[0].pos = g.player.pos + vec2(1.2, 0.0);
        g.run_tricks(DT);
        assert!(!g.hidden, "nobody saw him from a tile away");
        g.ghosts[0].pos = vec2(1.5, 1.5);
        g.run_tricks(DT);
        assert!(g.hidden, "it never grew back");
    }

    #[test]
    fn a_frozen_chaser_can_be_eaten_if_edible() {
        for edible in [true, false] {
            let mut g = at(1);
            alone(&mut g);
            g.gift_t[2] = 3.0;
            g.ghosts[0].state = GState::Active;
            g.ghosts[0].pos = g.player.pos;
            g.ghosts[0].fright = edible;
            g.fright_t = if edible { 3.0 } else { 0.0 };
            g.check_collisions();
            assert_eq!(g.events.contains(&Event::GhostEaten), edible);
            assert_eq!(g.ghosts[0].state == GState::Eyes, edible);
            assert_ne!(g.phase, Phase::Dying, "a frozen chaser hurt him");
        }
    }

    #[test]
    fn vents_burn_and_a_shield_saves() {
        for shield in [false, true] {
            let mut g = at(21);
            let s = g.tricks.spots[0].tile;
            let mut warned = false;
            for _ in 0..(20.0 / DT) as usize {
                alone(&mut g);
                g.player.pos = center(s);
                g.player.want = Dir::None;
                g.player.dir = Dir::None;
                g.shield_t = if shield && !g.shield_hit { 1.0 } else { g.shield_t };
                g.update(DT);
                warned |= g.events.contains(&Event::VentSoon);
                if g.phase == Phase::Dying || g.events.contains(&Event::ShieldBlock) {
                    break;
                }
            }
            assert!(warned, "the vent gave no warning");
            assert_eq!(g.phase == Phase::Dying, !shield);
            assert_eq!(g.events.contains(&Event::ShieldBlock), shield);
        }
    }

    #[test]
    fn gates_shut_and_open_again() {
        let mut g = at(16);
        let (mut shut, mut open) = (0, 0);
        let mut was = vec![false; g.tricks.spots.len()];
        for _ in 0..(30.0 / DT) as usize {
            alone(&mut g);
            g.phase = Phase::Playing;
            g.player.pos = vec2(14.0, 23.5);
            g.update(DT);
            for (k, s) in g.tricks.spots.iter().enumerate() {
                shut += (s.live && !was[k]) as u32;
                open += (!s.live && was[k]) as u32;
                was[k] = s.live;
            }
        }
        assert!(shut >= 6 && open >= 4, "gates shut {shut} times and opened {open}");
    }

    #[test]
    fn gifts_do_what_they_say() {
        for k in levels::GIFTS {
            let mut g = at(6);
            alone(&mut g);
            let here = tile_of(g.player.pos);
            let before = g.maze.dots_left();
            g.present = Some(Present { kind: k, tile: here, t: 0.0 });
            g.update(DT);
            assert!(g.events.contains(&Event::GiftTaken(k)));
            assert!(g.gift(k) > k.secs() - 0.1);
            match k {
                Gift::Double => {
                    let s = g.score;
                    g.add_score(10);
                    assert_eq!(g.score - s, 20);
                }
                Gift::Freeze => {
                    g.ghosts[0].state = GState::Active;
                    g.ghosts[0].pos = vec2(1.5, 1.5);
                    let p = g.ghosts[0].pos;
                    for _ in 0..60 {
                        g.update(DT);
                    }
                    assert_eq!(g.ghosts[0].pos, p, "a frozen chaser moved");
                }
                Gift::Magnet => {
                    for _ in 0..90 {
                        g.update(DT);
                    }
                    assert!(before - g.maze.dots_left() > 8, "the magnet pulled {}", before - g.maze.dots_left());
                }
                Gift::Turbo => {}
            }
            // and they run out
            for _ in 0..(k.secs() / DT) as usize + 60 {
                alone(&mut g);
                g.phase = if g.phase == Phase::LevelDone { break } else { Phase::Playing };
                g.update(DT);
            }
            assert!(g.gift(k) <= 0.0 || g.phase == Phase::LevelDone);
        }
    }

    #[test]
    fn every_boss_warns_then_does_its_trick() {
        for w in 0..5u32 {
            let mut g = at(w * 5 + 5);
            let b = g.boss();
            assert_eq!(b, levels::BOSSES[w as usize]);
            assert_eq!(g.boss_hp, b.hits());
            // (a warning can come to nothing: a power pill scares the boss out of it)
            let (mut warned, mut done) = (false, 0);
            for _ in 0..(40.0 / DT) as usize {
                alone(&mut g);
                g.shield_t = 5.0;
                g.shield_hit = false;
                if g.phase != Phase::Playing {
                    g.phase = Phase::Playing;
                }
                g.player.want = g.ai_dir();
                g.update(DT);
                for e in g.events.drain(..) {
                    match e {
                        Event::BossWarn(x) => {
                            assert_eq!(x, b);
                            warned = true;
                        }
                        Event::BossTrick(x) => {
                            assert_eq!(x, b);
                            done += 1;
                            assert!(std::mem::take(&mut warned), "{b:?} gave no warning");
                        }
                        _ => {}
                    }
                }
            }
            assert!(done >= 2, "{b:?} did its trick {done} times in 40 seconds");
        }
    }

    /// The demo's pilot plays a minute of every level: nobody leaves the maze or gets stuck,
    /// and levels get finished.
    #[test]
    fn a_minute_of_every_level() {
        let jobs: Vec<_> = (1..=26u32)
            .map(|level| {
                std::thread::spawn(move || {
                    let mut g = at(level);
                    g.lives = 99;
                    let (mut eaten, mut cleared) = (0, 0);
                    for _ in 0..(60.0 / DT) as usize {
                        g.player.want = g.ai_dir();
                        g.update(DT);
                        for p in g.ghosts.iter().map(|x| x.pos).chain([g.player.pos]) {
                            assert!(p.is_finite() && (-2.0..=30.0).contains(&p.x) && (0.0..=31.0).contains(&p.y), "level {level}: somebody left the maze at {p}");
                        }
                        for e in g.events.drain(..) {
                            eaten += matches!(e, Event::Chomp) as u32;
                            cleared += matches!(e, Event::LevelClear) as u32;
                        }
                    }
                    (level, eaten, cleared)
                })
            })
            .collect();
        for j in jobs {
            let (level, eaten, cleared) = j.join().unwrap();
            assert!(eaten > 60 || cleared > 0, "level {level}: only {eaten} dots in a minute");
        }
    }

    /// A bot fights a boss. `camp`: wait beside a power pill for the boss to come, eat it,
    /// catch the boss. Otherwise: lead it about, and go for a pill with it on his heels.
    /// Returns (seconds taken, hits landed, times caught).
    fn fight(w: u32, seed: u64, camp: bool) -> (f32, u32, u32) {
        let mut g = Game::new(Mode::Classic, seed, false);
        g.start_at(w * 5 + 5);
        g.phase = Phase::Playing;
        let i = g.boss_slot();
        let full = g.boss_hp;
        let (mut t, mut hurt) = (0.0, 0);
        while t < 150.0 && g.boss_hp > 0 {
            t += DT;
            g.lives = 9;
            let me = tile_of(g.player.pos);
            let boss = g.ghosts[i].pos;
            let near = boss.distance(g.player.pos);
            let out = g.ghosts[i].state == GState::Active;
            let mut pill: Option<((i32, i32), i32)> = None;
            for y in 0..maze::H {
                for x in 0..W {
                    let d = (x - me.0).abs() + (y - me.1).abs();
                    if g.maze.dots[(y * W + x) as usize] == 2 && pill.is_none_or(|p| d < p.1) {
                        pill = Some(((x, y), d));
                    }
                }
            }
            let burning = |t: (i32, i32)| g.flames.iter().any(|f| f.0 == t);
            let want = if out && g.ghosts[i].fright {
                path_dir(&g.maze, me, tile_of(boss))
            } else if let Some((p, d)) = pill {
                let go = path_dir(&g.maze, me, p);
                if camp {
                    // stay two tiles off, to and fro, until the boss is close
                    if out && near < 4.5 || d > 3 { go } else if d < 2 { go.map(|d| d.opposite()) } else { Some(g.player.dir.opposite()) }
                } else if out && near < 7.0 {
                    go
                } else {
                    Some(g.ai_dir())
                }
            } else {
                Some(g.ai_dir())
            };
            let want = want.unwrap_or(g.player.dir);
            let (dx, dy) = want.d();
            g.player.want = if burning((me.0 + dx, me.1 + dy)) { want.opposite() } else { want };
            g.update(DT);
            hurt += g.events.drain(..).filter(|e| matches!(e, Event::Death)).count() as u32;
        }
        (t, full - g.boss_hp, hurt)
    }

    /// Waiting beside a power pill for the boss to walk up used to beat every one of them.
    #[test]
    fn waiting_by_a_pill_doesnt_beat_a_boss() {
        for w in 0..5u32 {
            let go = |camp| (0..12u64).map(move |s| std::thread::spawn(move || fight(w, s * 31 + 5, camp))).collect::<Vec<_>>().into_iter().map(|j| j.join().unwrap().1).filter(|&h| h == levels::BOSSES[w as usize].hits()).count();
            let (camped, hunted) = (go(true), go(false));
            assert!(camped <= 3, "{:?}: waiting by a pill won {camped} of 12", levels::BOSSES[w as usize]);
            assert!(hunted >= 6, "{:?}: a fair fight won only {hunted} of 12", levels::BOSSES[w as usize]);
        }
        // the pill goes out, and nothing else does
        let mut g = at(5);
        let n = (W * maze::H) as usize;
        let k = (0..n).find(|&k| g.maze.dots[k] == 2).unwrap();
        g.ghosts[0].state = GState::Active;
        let i = g.boss_slot();
        g.ghosts[i].state = GState::Active;
        g.player.pos = center((k as i32 % W, k as i32 / W));
        let before = g.maze.dots.iter().filter(|&&d| d == 2).count();
        for _ in 0..((CAMP_OUT + 0.1) / DT) as usize {
            g.watch_pills(DT);
        }
        assert_eq!(g.maze.dots[k], 0);
        assert_eq!(g.maze.dots.iter().filter(|&&d| d == 2).count(), before - 1);
        assert!(g.events.contains(&Event::PillOut));
    }

    /// Prints how the fights go: cargo test --release boss_fights -- --ignored --nocapture
    #[test]
    #[ignore]
    fn boss_fights() {
        for camp in [true, false] {
            for w in 0..5u32 {
                let r: Vec<_> = (0..12u64).map(|s| std::thread::spawn(move || fight(w, s * 31 + 5, camp))).collect::<Vec<_>>().into_iter().map(|j| j.join().unwrap()).collect();
                let n = r.len() as f32;
                let won = r.iter().filter(|x| x.1 == levels::BOSSES[w as usize].hits()).count();
                println!("{} {:?}: won {won}/12, {:.0} s, {:.1} hits, caught {:.1}", if camp { "camper" } else { "hunter" }, levels::BOSSES[w as usize], r.iter().map(|x| x.0).sum::<f32>() / n, r.iter().map(|x| x.1 as f32).sum::<f32>() / n, r.iter().map(|x| x.2 as f32).sum::<f32>() / n);
            }
        }
    }
}
