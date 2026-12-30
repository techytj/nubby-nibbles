//! Story Mode's shape: five worlds of five levels. Every level has a maze of its own,
//! every world has a trick built into its corridors, and each world's fifth level is
//! its boss. Random mazes borrow a world's looks and trick too.

use crate::tables::REGROW;
use crate::game::Dir;
use crate::maze::{Maze, Rng, Tile, H, W};

pub const WORLDS: usize = 5;
pub const STAGES: u32 = 5;
pub const PER_WORLD: u32 = 5;

/// Which world (0-4) and stage (1-5) a level is. After the story they come round again.
pub fn place(level: u32) -> (usize, u32) {
    let k = level.max(1) - 1;
    ((k / PER_WORLD) as usize % WORLDS, k % PER_WORLD + 1)
}

/// "3-2", or "3-2+" once the story has been won and the worlds come round again.
pub fn name(level: u32) -> String {
    let (w, s) = place(level);
    format!("{}-{s}{}", w + 1, if level > crate::tables::BOSS_LEVEL { "+" } else { "" })
}

/// The mazes of the story's levels: picked (see `pick`) to be as unlike each other as
/// possible. They never change, so players can learn them.
#[rustfmt::skip]
pub const SEEDS: [u64; 25] = [
    0x51DE_13B4, 0x51DE_13E7, 0x51DE_0001, 0x51DE_06DA, 0x51DE_083A,
    0x51DE_0854, 0x51DE_0407, 0x51DE_171B, 0x51DE_04A1, 0x51DE_0BF3,
    0x51DE_0BD0, 0x51DE_049F, 0x51DE_166A, 0x51DE_08B5, 0x51DE_104E,
    0x51DE_10B0, 0x51DE_05CF, 0x51DE_0F65, 0x51DE_152A, 0x51DE_10AB,
    0x51DE_0F33, 0x51DE_0DD2, 0x51DE_1729, 0x51DE_0307, 0x51DE_01FB,
];

pub fn seed(level: u32) -> u64 {
    match SEEDS.get(level.max(1) as usize - 1) {
        Some(s) => *s,
        // after the story: new mazes, the same ones for everybody
        None => 0x51DE_1000 + level as u64 * 7919,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boss {
    Sunny,
    Violet,
    Frost,
    Shadow,
    Blaze,
}

pub const BOSSES: [Boss; WORLDS] = [Boss::Sunny, Boss::Violet, Boss::Frost, Boss::Shadow, Boss::Blaze];

impl Boss {
    pub fn name(self) -> &'static str {
        ["SUNNY", "VIOLET", "FROST", "SHADOW", "BLAZE"][self as usize]
    }
    /// which of the four chasers steps up (Shadow, the outsider, takes Blaze's place)
    pub fn slot(self) -> usize {
        [3, 1, 2, 0, 0][self as usize]
    }
    pub fn hits(self) -> u32 {
        [2, 3, 3, 3, 4][self as usize]
    }
    pub fn reward(self) -> u32 {
        [5000, 7500, 10000, 15000, 20000][self as usize]
    }
    /// said at the start of the fight
    pub fn trick(self) -> &'static str {
        ["GLOWS, THEN SPRINTS: STEP ASIDE", "LEAPS AHEAD OF YOU: WATCH THE FLOOR", "THROWS ICE: DON'T STAND IN LINE", "PUTS OUT THE LIGHTS: LOOK FOR EYES", "LEAVES FIRE BEHIND: DON'T FOLLOW"][self as usize]
    }
}

/// What a world's corridors do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trick {
    /// Neon City: strips that shoot Nubby along
    Boost,
    /// Jade Garden: bamboo to hide in
    Bamboo,
    /// Frost Temple: fast, and no turning back; the chasers lose their footing
    Ice,
    /// Thunder Peak: gates of lightning that shut and open
    Gate,
    /// Ember Dojo: vents that glow, then blaze
    Vent,
}

pub const TRICKS: [Trick; WORLDS] = [Trick::Boost, Trick::Bamboo, Trick::Ice, Trick::Gate, Trick::Vent];

impl Trick {
    /// (name, what to know), shown as a world opens and in How to Play
    pub fn words(self) -> (&'static str, &'static str) {
        [
            ("BOOST STRIPS", "THEY SHOOT NUBBY ALONG"),
            ("BAMBOO", "IT HIDES YOU, THEN HAS TO GROW BACK"),
            ("ICE", "FAST, BUT NO TURNING BACK"),
            ("LIGHTNING GATES", "NOBODY GETS THROUGH WHILE LIT"),
            ("FIRE VENTS", "THEY GLOW BEFORE THEY BLAZE"),
        ][self as usize]
    }
}

pub const GATE_OPEN: f32 = 5.0;
pub const GATE_WARN: f32 = 1.0;
pub const GATE_LIT: f32 = 3.2;
pub const VENT_REST: f32 = 4.2;
pub const VENT_WARN: f32 = 1.2;
pub const VENT_FIRE: f32 = 1.3;

/// One tile of a world's trick.
#[derive(Clone, Debug)]
pub struct Spot {
    pub tile: (i32, i32),
    /// the corridor runs left and right here
    pub across: bool,
    /// strips, bamboo and ice come in patches: which one, and how far along
    pub group: u8,
    pub step: u8,
    /// gates and vents: where in the cycle. Bamboo: seconds until it has grown back
    pub clock: f32,
    /// gates: shut now. Vents: burning now
    pub live: bool,
}

pub struct Tricks {
    pub kind: Trick,
    pub spots: Vec<Spot>,
    /// spot number + 1 for every tile, 0 for none
    at: Vec<u8>,
}

fn straight(m: &Maze, x: i32, y: i32) -> Option<bool> {
    if m.tile(x, y) != Tile::Path || !(1..W - 1).contains(&x) {
        return None;
    }
    let o = |dx: i32, dy: i32| m.open(x + dx, y + dy);
    match (o(-1, 0), o(1, 0), o(0, -1), o(0, 1)) {
        (true, true, false, false) => Some(true),
        (false, false, true, true) => Some(false),
        _ => None,
    }
}

impl Tricks {
    /// Lay a world's trick into a maze: always the same places for the same maze.
    /// `stage` 1-5 brings more of them; both halves of the maze get their share.
    pub fn lay(kind: Trick, m: &Maze, stage: u32) -> Tricks {
        let mut rng = Rng::new(m.seed ^ 0x7121_C450);
        let (len, patches) = match kind {
            Trick::Boost => (4usize, 4 + stage as usize),
            Trick::Bamboo => (4, 4 + stage as usize / 2),
            Trick::Ice => (5, 4 + stage as usize),
            Trick::Gate => (1, 3 + stage as usize),
            Trick::Vent => (1, 4 + stage as usize * 3 / 2),
        };
        // every straight run long enough, kept clear of the start and the pen's mouth
        let calm = |x: i32, y: i32| {
            let (dx, dy) = ((x as f32 + 0.5 - 14.0).abs(), (y - m.player_row).abs());
            !(dy <= 1 && dx < 5.0) && !((9..=12).contains(&y) && dx < 4.0)
        };
        let mut runs: Vec<(i32, i32, bool)> = vec![];
        for y in 1..H - 1 {
            for x in 1..W - 1 {
                for across in [true, false] {
                    let at = |k: i32| if across { (x + k, y) } else { (x, y + k) };
                    let whole = (0..len as i32).all(|k| {
                        let (a, b) = at(k);
                        straight(m, a, b) == Some(across) && calm(a, b) && m.dot(a, b) != 2
                    });
                    // gates and vents keep away from corners, so they can be seen in time
                    let roomy = len > 1 || [-1, 1].iter().all(|k| straight(m, at(*k).0, at(*k).1) == Some(across));
                    if whole && roomy {
                        runs.push((x, y, across));
                    }
                }
            }
        }
        let mut spots: Vec<Spot> = vec![];
        let mut chosen: Vec<(i32, i32)> = vec![];
        let apart = if len > 1 { 6 } else { 5 };
        for want in 0..patches {
            // alternate the sides, and take the roomiest of a few tries
            let mut best: Option<((i32, i32, bool), i32)> = None;
            for _ in 0..60 {
                if runs.is_empty() {
                    break;
                }
                let r = runs[rng.range(runs.len())];
                if (r.0 < W / 2) != (want % 2 == 0) {
                    continue;
                }
                let gap = chosen.iter().map(|c| (c.0 - r.0).abs() + (c.1 - r.1).abs()).min().unwrap_or(40);
                if gap >= apart && best.is_none_or(|b| gap > b.1) {
                    best = Some((r, gap));
                }
            }
            let Some(((x, y, across), _)) = best else { continue };
            chosen.push((x, y));
            let cycle = if kind == Trick::Gate { GATE_OPEN + GATE_WARN + GATE_LIT } else { VENT_REST + VENT_WARN + VENT_FIRE };
            for k in 0..len as i32 {
                let tile = if across { (x + k, y) } else { (x, y + k) };
                if spots.iter().any(|s| s.tile == tile) || spots.len() >= 250 {
                    continue;
                }
                spots.push(Spot { tile, across, group: want as u8, step: k as u8, clock: if kind == Trick::Bamboo { 0.0 } else { (want as f32 * 0.37).fract() * cycle * 0.55 }, live: false });
            }
        }
        let mut at = vec![0u8; (W * H) as usize];
        for (i, s) in spots.iter().enumerate() {
            at[(s.tile.1 * W + s.tile.0) as usize] = i as u8 + 1;
        }
        Tricks { kind, spots, at }
    }

    pub fn spot(&self, t: (i32, i32)) -> Option<&Spot> {
        if !(0..W).contains(&t.0) || !(0..H).contains(&t.1) {
            return None;
        }
        match self.at[(t.1 * W + t.0) as usize] {
            0 => None,
            i => self.spots.get(i as usize - 1),
        }
    }

    pub fn is(&self, k: Trick, t: (i32, i32)) -> bool {
        self.kind == k && self.spot(t).is_some()
    }

    /// A lightning gate that's shut: a wall to everyone but a pair of eyes.
    pub fn shut(&self, t: (i32, i32)) -> bool {
        self.kind == Trick::Gate && self.spot(t).is_some_and(|s| s.live)
    }

    /// 0 at rest, rising to 1 just before a gate shuts or a vent blazes.
    pub fn warning(&self, s: &Spot) -> f32 {
        let (rest, warn) = match self.kind {
            Trick::Gate => (GATE_OPEN, GATE_WARN),
            Trick::Vent => (VENT_REST, VENT_WARN),
            _ => return 0.0,
        };
        if s.live { 1.0 } else { ((s.clock - rest) / warn).clamp(0.0, 1.0) }
    }

    /// Run the gates and vents. `busy` says whether somebody is in the way of a gate.
    /// Returns (something shut or lit, something is about to).
    pub fn step(&mut self, dt: f32, busy: impl Fn((i32, i32)) -> bool) -> (bool, bool) {
        let (rest, warn, on) = match self.kind {
            Trick::Gate => (GATE_OPEN, GATE_WARN, GATE_LIT),
            Trick::Vent => (VENT_REST, VENT_WARN, VENT_FIRE),
            Trick::Bamboo => {
                self.spots.iter_mut().for_each(|s| s.clock = (s.clock - dt).max(0.0));
                return (false, false);
            }
            _ => return (false, false),
        };
        let gate = self.kind == Trick::Gate;
        let (mut lit, mut soon) = (false, false);
        for s in &mut self.spots {
            let before = s.clock;
            s.clock += dt;
            if before < rest && s.clock >= rest {
                soon = true;
            }
            if !s.live && s.clock >= rest + warn {
                if gate && busy(s.tile) {
                    s.clock = before;
                } else {
                    s.live = true;
                    lit = true;
                }
            }
            if s.clock >= rest + warn + on {
                s.live = false;
                s.clock = 0.0;
            }
        }
        (lit, soon)
    }

    /// Take cover at `t`: true if there's bamboo there, full grown. The whole patch is
    /// cut down by it.
    pub fn take_cover(&mut self, t: (i32, i32)) -> bool {
        let Some(group) = self.spot(t).filter(|s| self.kind == Trick::Bamboo && s.clock <= 0.0).map(|s| s.group) else { return false };
        self.spots.iter_mut().filter(|s| s.group == group).for_each(|s| s.clock = REGROW);
        true
    }

    /// How tall the bamboo stands, 0..1: it drops at once, creeps back to half its height,
    /// and shoots up the rest of the way when it's ready.
    pub fn grown(&self, s: &Spot) -> f32 {
        if s.clock <= 0.0 {
            return 1.0;
        }
        let gone = REGROW - s.clock;
        let drop = 1.0 - (gone / 0.35).min(1.0);
        let creep = 0.10 + 0.40 * (gone / REGROW).powf(1.4);
        let last = (1.0 - s.clock / 0.5).max(0.0);
        drop.max(creep + (1.0 - creep) * last * last)
    }

    /// Back to rest, for a new life.
    pub fn rest(&mut self) {
        for s in &mut self.spots {
            s.live = false;
            s.clock = if self.kind == Trick::Bamboo { 0.0 } else { (s.group as f32 * 0.37).fract() * 3.0 };
        }
    }
}

/// Things that turn up in the maze and work the moment they're picked up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gift {
    Magnet,
    Turbo,
    Freeze,
    Double,
}

pub const GIFTS: [Gift; 4] = [Gift::Magnet, Gift::Turbo, Gift::Freeze, Gift::Double];

impl Gift {
    pub fn name(self) -> &'static str {
        ["MAGNET", "TURBO", "TIME FREEZE", "DOUBLE POINTS"][self as usize]
    }
    pub fn about(self) -> &'static str {
        ["DOTS FLY TO NUBBY", "NUBBY OUTRUNS EVERYONE", "THE WHOLE GANG STOPS DEAD", "EVERYTHING COUNTS TWICE"][self as usize]
    }
    pub fn secs(self) -> f32 {
        [8.0, 6.0, 4.0, 12.0][self as usize]
    }
    pub fn rgb(self) -> [f32; 3] {
        [[1.0, 0.25, 0.40], [1.0, 0.80, 0.15], [0.45, 0.85, 1.0], [0.55, 1.0, 0.40]][self as usize]
    }
}

pub fn heading(across: bool) -> Dir {
    if across { Dir::Right } else { Dir::Down }
}

/// Developer aid (--pick-mazes): choose 25 mazes that differ as much as they can.
pub fn pick() -> Vec<u64> {
    use crate::maze;
    let jobs: Vec<_> = (0..12u64)
        .map(|j| {
            std::thread::spawn(move || {
                let mut pool = vec![];
                for k in (0..6000u64).filter(|k| k % 12 == j) {
                    let m = maze::generate(0x51DE_0001 + k);
                    let (h, v, run) = maze::quality(&m);
                    // a trick has to fit wherever it might be needed
                    let fits = TRICKS.iter().all(|t| Tricks::lay(*t, &m, 5).spots.iter().map(|s| s.group).collect::<std::collections::HashSet<_>>().len() >= 5);
                    if m.carved && h >= maze::MIN_CROSSINGS && v >= 4 && run <= 34 && fits {
                        pool.push(m);
                    }
                }
                pool
            })
        })
        .collect();
    let pool: Vec<Maze> = jobs.into_iter().flat_map(|j| j.join().unwrap()).collect();
    if pool.is_empty() {
        println!("nothing suitable");
        return vec![];
    }
    let far = |a: &Maze, b: &Maze| a.tiles.iter().zip(&b.tiles).filter(|(x, y)| (**x == Tile::Wall) != (**y == Tile::Wall)).count();
    let mut out: Vec<usize> = vec![0];
    while out.len() < 25 && out.len() < pool.len() {
        let next = (0..pool.len()).filter(|i| !out.contains(i)).max_by_key(|&i| out.iter().map(|&j| far(&pool[i], &pool[j])).min().unwrap()).unwrap();
        out.push(next);
    }
    let least = out.iter().enumerate().flat_map(|(i, &a)| out[..i].iter().map(move |&b| (a, b))).map(|(a, b)| far(&pool[a], &pool[b])).min().unwrap_or(0);
    println!("{} suitable, the closest two picked differ in {least} tiles", pool.len());
    // the gentlest (most ways out) come first
    let mut picked: Vec<&Maze> = out.iter().map(|&i| &pool[i]).collect();
    picked.sort_by_key(|m| std::cmp::Reverse(maze::junctions(m)));
    picked.iter().map(|m| m.seed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_five_mazes_all_different() {
        let m: Vec<Maze> = (1..=25).map(|l| crate::maze::generate(seed(l))).collect();
        for a in 0..25 {
            for b in 0..a {
                let d = m[a].tiles.iter().zip(&m[b].tiles).filter(|(x, y)| x != y).count();
                assert!(d >= 120, "levels {} and {} are too alike: {d} tiles differ", b + 1, a + 1);
            }
        }
    }

    #[test]
    fn places_and_names() {
        assert_eq!(place(1), (0, 1));
        assert_eq!(place(5), (0, 5));
        assert_eq!(place(6), (1, 1));
        assert_eq!(place(25), (4, 5));
        assert_eq!(name(13), "3-3");
        assert_eq!(name(26), "1-1+");
    }
}
