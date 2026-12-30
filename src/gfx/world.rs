//! The level as a place: five worlds with their own light, stone and scenery, the
//! camera, and the pieces of a game in play set out as a scene.

use super::chars::{self, Mood, Pose, Regalia};
use super::mesh::{Builder, RIM};
use super::*;
use macroquad::prelude::Quat;
use crate::game::{Dir, GState, Game, Phase};
use crate::maze::{self, H, W};
use crate::tables::*;
use std::f32::consts::{PI, TAU};

pub const NAMES: [&str; 5] = ["NEON CITY", "JADE GARDEN", "FROST TEMPLE", "THUNDER PEAK", "EMBER DOJO"];

/// Sizes in tiles.
const HERO_R: f32 = 0.94;

pub fn look(style: usize) -> Look {
    let base = Look {
        style: style as f32,
        neon: [0.95, 0.16, 1.0],
        fill: [0.026, 0.010, 0.060],
        accent: [0.10, 0.85, 1.0],
        dot: [1.0, 0.74, 0.42],
        top: [0.030, 0.030, 0.085],
        horizon: [0.060, 0.022, 0.100],
        ground: [0.016, 0.012, 0.040],
        key_dir: vec3(-0.42, 1.0, 0.36),
        key: [0.80, 0.86, 1.0],
        key_i: 0.95,
        fog: 0.35,
        depth: 34.0,
        sky: 1.0,
    };
    match style {
        0 => base,
        1 => Look {
            neon: [0.16, 1.0, 0.52],
            fill: [0.020, 0.085, 0.060],
            accent: [1.0, 0.45, 0.62],
            dot: [1.0, 0.86, 0.52],
            top: [0.030, 0.085, 0.080],
            horizon: [0.030, 0.085, 0.070],
            ground: [0.008, 0.030, 0.026],
            key_dir: vec3(0.48, 1.0, 0.30),
            key: [1.0, 0.92, 0.72],
            key_i: 1.15,
            depth: 20.0,
            ..base
        },
        2 => Look {
            neon: [0.22, 0.72, 1.0],
            fill: [0.055, 0.145, 0.235],
            accent: [0.42, 1.0, 0.78],
            dot: [0.86, 0.95, 1.0],
            top: [0.050, 0.110, 0.180],
            horizon: [0.045, 0.110, 0.170],
            ground: [0.016, 0.040, 0.075],
            key_dir: vec3(-0.35, 1.0, -0.25),
            key: [0.78, 0.90, 1.0],
            key_i: 1.25,
            depth: 30.0,
            ..base
        },
        3 => Look {
            neon: [0.52, 0.42, 1.0],
            fill: [0.075, 0.080, 0.115],
            accent: [1.0, 0.86, 0.30],
            dot: [1.0, 0.90, 0.50],
            top: [0.060, 0.062, 0.120],
            horizon: [0.050, 0.052, 0.095],
            ground: [0.018, 0.018, 0.040],
            key_dir: vec3(0.55, 0.9, 0.15),
            key: [0.76, 0.80, 1.0],
            key_i: 1.05,
            depth: 26.0,
            ..base
        },
        _ => Look {
            neon: [1.0, 0.33, 0.055],
            fill: [0.050, 0.026, 0.024],
            accent: [1.0, 0.70, 0.18],
            dot: [1.0, 0.80, 0.40],
            top: [0.075, 0.030, 0.022],
            horizon: [0.110, 0.030, 0.012],
            ground: [0.055, 0.014, 0.006],
            key_dir: vec3(-0.30, 1.0, 0.42),
            key: [1.0, 0.80, 0.62],
            key_i: 0.95,
            depth: 24.0,
            ..base
        },
    }
}

/// The floor: a slab with rounded corners, lit round its edge.
pub fn slab() -> Builder {
    let mut b = Builder::new();
    let c = vec2(W as f32 / 2.0, H as f32 / 2.0);
    let h = c + RIM;
    let r = 1.3;
    let mut ring = vec![];
    for q in 0..4 {
        let sx = if q == 0 || q == 3 { 1.0 } else { -1.0 };
        let sy = if q < 2 { 1.0 } else { -1.0 };
        for k in 0..=8 {
            let a = (q as f32 + k as f32 / 8.0) * PI / 2.0;
            ring.push((c + vec2(sx * (h.x - r), sy * (h.y - r)) + vec2(a.cos(), a.sin()) * r, vec2(a.cos(), a.sin())));
        }
    }
    let n = ring.len();
    let mid = b.vert(vec3(c.x, 0.0, c.y), Vec3::Y, 0.0);
    let t: Vec<u16> = ring.iter().map(|(p, _)| b.vert(vec3(p.x, 0.0, p.y), Vec3::Y, 0.0)).collect();
    for k in 0..n {
        b.tri(mid, t[k], t[(k + 1) % n]);
    }
    let side: Vec<(u16, u16)> = ring
        .iter()
        .map(|(p, d)| {
            let nn = vec3(d.x, 0.0, d.y);
            (b.vert(vec3(p.x, 0.0, p.y), nn, 0.0), b.vert(vec3(p.x - d.x * 0.7, -2.2, p.y - d.y * 0.7), nn, 0.0))
        })
        .collect();
    for k in 0..n {
        let (a, d) = (side[k], side[(k + 1) % n]);
        b.quad(a.0, d.0, d.1, a.1);
    }
    b
}

/// The part of the screen the maze may use (-1..1 each way, y up).
#[derive(Clone, Copy, PartialEq)]
pub struct Area {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// A camera at this pitch, as close as it can be with the whole maze inside `a`.
pub fn fit(a: Area, aspect: f32, pitch: f32, fov: f32) -> Camera {
    let at = vec3(W as f32 / 2.0, 0.0, H as f32 / 2.0);
    let dir = vec3(0.0, pitch.sin(), pitch.cos());
    let (m, top) = (RIM + 0.25, 1.1);
    let mut pts = vec![];
    for x in [-m, W as f32 + m] {
        for z in [-m, H as f32 + m] {
            pts.push(vec3(x, 0.0, z));
            pts.push(vec3(x, top, z));
        }
    }
    let boxed = |d: f32| {
        let cam = Camera { eye: at + dir * d, at, up: Vec3::Y, fov, shift: Vec2::ZERO };
        let vp = cam.vp(aspect);
        let (mut lo, mut hi) = (vec2(9.0, 9.0), vec2(-9.0, -9.0));
        for p in &pts {
            let q = vp.project_point3(*p);
            lo = lo.min(vec2(q.x, q.y));
            hi = hi.max(vec2(q.x, q.y));
        }
        (cam, lo, hi)
    };
    let (mut near, mut far) = (20.0f32, 400.0f32);
    for _ in 0..24 {
        let mid = (near + far) * 0.5;
        let (_, lo, hi) = boxed(mid);
        if hi.x - lo.x <= a.x1 - a.x0 && hi.y - lo.y <= a.y1 - a.y0 {
            far = mid;
        } else {
            near = mid;
        }
    }
    let (mut cam, lo, hi) = boxed(far);
    cam.shift = vec2((a.x0 + a.x1) / 2.0 - (lo.x + hi.x) / 2.0, (a.y0 + a.y1) / 2.0 - (lo.y + hi.y) / 2.0);
    cam
}

/// What the picture remembers from frame to frame; the game itself knows none of it.
pub struct Stage {
    yaws: [f32; 5],
    last: f32,
    clock: f32,
    maze: u64,
    /// seconds since this level's walls began to rise
    pub born: f32,
    phase: Phase,
    fright: f32,
    dots: usize,
    popups: usize,
    shield: f32,
    rings: Vec<(Vec3, f32, f32, [f32; 3])>,
    motes: Vec<(Vec3, Vec3, f32)>,
    /// who's frozen (Nubby last), and the ice flying off them when it breaks
    ice: [bool; 5],
    shards: Vec<(Vec3, Vec3, f32, f32)>,
    shock: Option<(Vec3, f32)>,
    pulse: f32,
    eye: Vec3,
    /// each runner's heading, and how long since it changed (Nubby last)
    heads: [(Dir, f32); 5],
    /// since the power pill
    power: f32,
    /// the boss has landed
    landed: bool,
    jolt: f32,
    pub cam: Camera,
    pub vp: Mat4,
}

impl Stage {
    pub fn new() -> Self {
        let cam = Camera { eye: vec3(14.0, 50.0, 40.0), at: vec3(14.0, 0.0, 15.5), up: Vec3::Y, fov: 0.45, shift: Vec2::ZERO };
        Stage {
            yaws: [0.0; 5],
            last: now(),
            clock: 0.0,
            maze: 0,
            born: 9.0,
            phase: Phase::Ready,
            fright: 0.0,
            dots: 0,
            popups: 0,
            shield: 0.0,
            rings: vec![],
            motes: vec![],
            ice: [false; 5],
            shards: vec![],
            shock: None,
            pulse: 0.0,
            eye: Vec3::ZERO,
            heads: [(Dir::None, 9.0); 5],
            power: 9.0,
            landed: true,
            jolt: 0.0,
            cam,
            vp: Mat4::IDENTITY,
        }
    }

    /// Where a point of the maze lands on screen (macroquad units).
    pub fn on_screen(&self, p: Vec2, y: f32) -> Vec2 {
        let q = self.vp.project_point3(vec3(p.x, y, p.y));
        vec2((q.x * 0.5 + 0.5) * macroquad::prelude::screen_width(), (0.5 - q.y * 0.5) * macroquad::prelude::screen_height())
    }

    /// How many screen units one maze tile covers near the middle.
    pub fn tile(&self) -> f32 {
        (self.on_screen(vec2(15.0, 15.0), 0.0) - self.on_screen(vec2(14.0, 15.0), 0.0)).length()
    }

    /// Draw the game. `area` is the room the maze has; `calm` holds back the show for
    /// the title's backdrop.
    pub fn show(&mut self, e: &mut Engine, g: &Game, area: Area, calm: bool) {
        let t = now();
        let dt = (t - self.last).clamp(0.0, 0.1);
        self.last = t;
        self.clock += dt;
        let style = g.world().min(4);
        let mut lk = look(style);
        // a new level: raise its walls
        let mut key = g.level as u64;
        for x in &g.maze.tiles {
            key = (key ^ *x as u64).wrapping_mul(0x100000001b3);
        }
        if key != self.maze {
            self.maze = key;
            self.born = if calm { 9.0 } else { 0.0 };
            self.rings.clear();
            self.dots = g.maze.dots_left();
            self.fright = 0.0;
            self.landed = !(g.boss_stage() && g.boss_hp > 0) || calm;
            for y in self.yaws.iter_mut() {
                *y = PI + 0.42;
            }
        }
        // (the walls take a moment to sculpt; they start to rise when they're ready)
        let ready = e.set_maze(&g.maze);
        if ready {
            self.born += dt;
        }

        let aspect = macroquad::prelude::screen_width() / macroquad::prelude::screen_height().max(1.0);
        // steep on tall screens (there's height to spare), lower on wide ones
        let pitch = if aspect > 1.15 { 0.98 } else if aspect > 0.7 { 1.08 } else { 1.18 };
        let mut cam = fit(area, aspect, pitch, 0.42);
        let hero = vec3(g.player.pos.x, 0.8, g.player.pos.y);
        self.react(g, hero, &lk, dt, calm);

        // the camera breathes with the hero, and sweeps in as a level opens
        let lean = vec3((hero.x - 14.0) * 0.16, 0.0, (hero.z - 15.5) * 0.10);
        self.eye = self.eye.lerp(lean, 1.0 - (-dt * 2.2).exp());
        let back = cam.eye - cam.at;
        cam.eye += self.eye;
        if self.born < 2.2 && !calm {
            let k = 1.0 - ease(self.born / 2.2);
            let d = back.length();
            let a = -0.55 * k;
            let p2 = pitch - 0.42 * k;
            cam.eye = cam.at + vec3(a.sin() * p2.cos(), p2.sin(), a.cos() * p2.cos()) * d * (1.0 + 0.10 * k) + self.eye;
        }
        if let (Phase::Dying, true) = (g.phase, g.phase_t >= DEATH_FREEZE) {
            let k = ease(((g.phase_t - DEATH_FREEZE) / 1.2).min(1.0)) * 0.16;
            cam.eye = cam.eye.lerp(hero + back.normalize() * back.length() * 0.45, k);
            cam.at = cam.at.lerp(hero, k);
        }
        if g.phase == Phase::LevelDone {
            let k = ease((g.phase_t / LEVEL_DONE_TIME).min(1.0));
            cam.eye = cam.at + Quat::from_rotation_y(k * 0.16) * (cam.eye - cam.at) * (1.0 - 0.05 * k);
        }
        self.jolt = (self.jolt - dt * 1.8).max(0.0);
        let shake = g.shake.max(self.jolt);
        if shake > 0.0 {
            let q = vec3((self.clock * 90.0).sin(), (self.clock * 61.0).sin(), (self.clock * 77.0).cos()) * shake * 0.13;
            cam.eye += q;
            cam.at += q * 0.6;
        }
        self.cam = cam;
        self.vp = cam.vp(aspect);

        let flash = g.phase == Phase::LevelDone && g.phase_t >= 1.0;
        let flashing = if flash { (0.5 + 0.5 * ((g.phase_t - 1.0) / 0.2 * PI).cos()).powi(2) } else { 0.0 };
        if g.fright_t > 0.0 {
            lk.key_i *= 0.8;
        }
        // Shadow puts the lights out: only what glows by itself is left
        let dim = |c: &mut [f32; 3], k: f32| c.iter_mut().for_each(|v| *v *= 1.0 - k);
        if g.dark > 0.0 {
            let k = ease(g.dark);
            lk.key_i *= 1.0 - 0.96 * k;
            for c in [&mut lk.neon, &mut lk.top, &mut lk.horizon, &mut lk.ground, &mut lk.accent, &mut lk.dot] {
                dim(c, 0.93 * k);
            }
            dim(&mut lk.fill, 0.75 * k);
        }
        if g.gift(crate::levels::Gift::Freeze) > 0.0 {
            // the air turns cold and still
            lk.key = [0.45, 0.80, 1.2];
            lk.neon = [lk.neon[0] * 0.35 + 0.12, lk.neon[1] * 0.35 + 0.42, lk.neon[2] * 0.35 + 0.70];
        }
        let mut s = Scene::new(self.clock, lk, cam);
        s.maze = ready.then_some((self.born / 1.5).min(1.0));
        s.floor = true;
        s.flash = flashing;
        s.pulse = self.pulse;
        s.panic = if g.fright_t > 0.0 && matches!(g.phase, Phase::Playing | Phase::EatPause) { (g.fright_t * 2.0).min(1.0) } else { 0.0 };
        s.clip = (-RIM - 0.12, W as f32 + RIM + 0.12);
        if let Some((p, a)) = self.shock {
            let q = self.on_screen(vec2(p.x, p.z), p.y);
            s.shock = [q.x / macroquad::prelude::screen_width(), 1.0 - q.y / macroquad::prelude::screen_height(), a * 0.75, (1.0 - a / 0.7).max(0.0)];
        }
        self.actors(e, &mut s, g, dt);
        self.pieces(e, &mut s, g);
        let land = e.land(style);
        scenery(&mut s, &e.lib, style, self.clock, e.quality);
        {
            // (style 5 has windows; shape holds where any glow at the foot ends, and the haze)
            let glow = if style == 4 { [1.6, 0.30, 0.03] } else { [0.0; 3] };
            let haze = [0.045, 0.050, 0.055, 0.075, 0.050][style];
            s.solid.push(Item { mesh: land, w: Mat4::IDENTITY, mat: Mat { glow, shape: [0.0, -20.5, -25.0, haze], style: if style == 0 { 5.0 } else { 4.0 }, ..Default::default() } });
            s.outside.1 = s.solid.len();
        }
        weather(&mut s, style, self.clock, e.quality);
        if calm {
            s.shock[3] = 0.0;
        }
        if e.quality == Quality::Lite {
            s.fx.truncate(160);
        }
        e.render(&s);
    }

    /// Notice what just happened in the game and start the light show for it.
    fn react(&mut self, g: &Game, hero: Vec3, lk: &Look, dt: f32, calm: bool) {
        self.pulse = (self.pulse - dt * 1.8).max(0.0);
        for r in &mut self.rings {
            r.1 += dt;
        }
        self.rings.retain(|r| r.1 < r.2);
        for m in &mut self.motes {
            m.0 += m.1 * dt;
            m.1.y -= dt * 5.0;
            m.2 -= dt;
        }
        self.motes.retain(|m| m.2 > 0.0);
        if let Some(s) = &mut self.shock {
            s.1 += dt;
            if s.1 > 0.7 {
                self.shock = None;
            }
        }
        for m in &mut self.shards {
            m.0 += m.1 * dt;
            m.1.y -= dt * 13.0;
            if m.0.y < 0.06 && m.1.y < 0.0 {
                m.0.y = 0.06;
                m.1 *= vec3(0.55, -0.32, 0.55);
            }
            m.2 -= dt;
        }
        self.shards.retain(|m| m.2 > 0.0);
        for i in 0..5usize {
            let now = tricks::iced(g, i) > 0.0;
            if self.ice[i] && !now && g.phase == Phase::Playing && !calm {
                let p = if i == 4 { g.player.pos } else { g.ghosts[i].pos };
                for n in 0..11 {
                    let a = n as f32 * 2.399 + i as f32;
                    let v = 1.8 + 2.4 * ((n * 7 + i) % 5) as f32 / 4.0;
                    self.shards.push((vec3(p.x + a.cos() * 0.5, 0.4 + 0.1 * (n % 7) as f32, p.y + a.sin() * 0.5), vec3(a.cos() * v, 3.0 + (n % 4) as f32, a.sin() * v), 0.75 + 0.05 * (n % 5) as f32, 0.09 + 0.03 * (n % 4) as f32));
                }
                self.rings.push((vec3(p.x, 0.1, p.y), 0.0, 0.45, [0.5, 1.2, 1.7]));
            }
            self.ice[i] = now;
        }
        let left = g.maze.dots_left();
        if left + 1 == self.dots && self.motes.len() < 40 {
            for i in 0..3 {
                let a = self.clock * 13.0 + i as f32 * 2.1;
                self.motes.push((hero + vec3(0.0, -0.4, 0.0), vec3(a.cos() * 1.3, 2.0 + a.sin() * 0.5, a.sin() * 1.3), 0.42));
            }
        }
        self.dots = left;
        if g.fright_t > self.fright + 0.5 {
            // a power pill
            self.rings.push((hero * vec3(1.0, 0.0, 1.0), 0.0, 0.9, [0.30, 0.55, 1.6]));
            self.shock = Some((hero, 0.0));
            self.pulse = 1.0;
            self.power = 0.0;
        }
        self.power += dt;
        self.fright = g.fright_t;
        let n = g.popups.iter().filter(|p| p.ghost).count();
        if n > self.popups {
            let p = g.popups.iter().rev().find(|p| p.ghost).unwrap().pos;
            let p = vec3(p.x, 0.6, p.y);
            self.rings.push((p * vec3(1.0, 0.0, 1.0), 0.0, 0.7, [0.6, 1.5, 1.8]));
            self.shock = Some((p, 0.0));
            self.pulse = 0.8;
        }
        self.popups = n;
        if g.shield_t > 0.0 && self.shield <= 0.0 {
            self.rings.push((hero * vec3(1.0, 0.0, 1.0), 0.0, 0.6, [0.2, 1.2, 1.6]));
        }
        self.shield = g.shield_t;
        if g.phase != self.phase {
            if g.phase == Phase::LevelDone && !calm {
                self.pulse = 1.0;
                for k in 0..3 {
                    self.rings.push((vec3(hero.x, 0.0, hero.z), -0.16 * k as f32, 1.5, lk.neon));
                }
            }
            if g.phase == Phase::Dying {
                self.shock = Some((hero, 0.0));
            }
            self.phase = g.phase;
        }
    }

    fn actors(&mut self, e: &Engine, s: &mut Scene, g: &Game, dt: f32) {
        let lib = &e.lib;
        let hide = (g.phase == Phase::Dying && g.phase_t >= DEATH_FREEZE) || (g.phase == Phase::LevelDone && g.phase_t >= 0.9) || g.phase == Phase::GameOver;
        let k = 1.0 - (-dt * 16.0).exp();
        // Nubby
        let pl = &g.player;
        self.yaws[4] = chars::turn_towards(self.yaws[4], chars::yaw_for(pl.face), k);
        let at = vec3(pl.pos.x, 0.0, pl.pos.y);
        let mouth = if pl.moving || g.phase != Phase::Playing { (0.5 - 0.5 * (pl.mouth * TAU).cos()).powf(0.6) } else { 0.55 };
        let belt = crate::render::HERO_BELT.load(std::sync::atomic::Ordering::Relaxed);
        let mut p = Pose::new(at, HERO_R, self.yaws[4]);
        p.lean = -0.62;
        for (h, d) in self.heads.iter_mut().zip(g.ghosts.iter().map(|x| x.dir).chain([pl.face])) {
            h.1 += dt;
            if h.0 != d {
                *h = (d, 0.0);
            }
        }
        // he swells as a power pill goes down, and stays a little bigger while it lasts
        let swell = if self.power < 0.6 { (self.power / 0.6 * PI).sin() * 0.22 } else { 0.0 };
        p.r *= 1.0 + swell + if g.fright_t > 0.0 { 0.06 * g.fright_t.min(1.0) } else { 0.0 };
        match g.phase {
            Phase::GameOver => {}
            Phase::Dying if g.phase_t >= DEATH_FREEZE => {
                let k = ((g.phase_t - DEATH_FREEZE) / (DEATH_ANIM * 0.75)).min(1.0);
                if k < 1.0 {
                    p.r = HERO_R * (1.0 - k * k);
                    p.at.y = (k * PI).sin() * 1.6;
                    p.yaw += k * k * TAU * 2.5;
                    chars::hero(s, lib, &p, 0.3 + 0.7 * k, belt, 0.0);
                    s.light(at + vec3(0.0, 1.2, 0.0), 6.0, chars::MINT, 2.6 * (1.0 - k));
                }
                if k > 0.85 {
                    let q = (k - 0.85) / 0.15;
                    s.sprite(STAR, at + vec3(0.0, 0.9, 0.0), 2.6 * (1.0 - q) + 0.1, [1.0, 1.8, 1.5], 1.0);
                }
            }
            ph => {
                let m = if matches!(ph, Phase::LevelDone | Phase::Ready) { 0.4 } else { mouth };
                if ph == Phase::LevelDone && g.phase_t > 0.9 {
                    // a victory hop and spin
                    let h = (g.phase_t - 0.9) / (LEVEL_DONE_TIME - 0.9);
                    p.at.y = (h * PI * 3.0).sin().abs() * 1.1;
                    p.yaw += ease(h.min(1.0)) * TAU * 2.0;
                } else if pl.moving && ph == Phase::Playing {
                    let q = (pl.mouth * TAU).sin();
                    p.at.y = 0.05 + 0.05 * q;
                    p.squash = 0.045 * q;
                    // a squeeze as he takes a corner, and he leans into it
                    let c = self.heads[4].1;
                    if c < 0.24 {
                        let k = (c / 0.24 * PI).sin();
                        p.squash += 0.15 * k;
                        p.lean -= 0.10 * k;
                    }
                    if g.boost_t > 0.0 || g.gift(crate::levels::Gift::Turbo) > 0.0 {
                        p.squash += 0.08;
                    }
                } else if ph == Phase::Ready && self.born < 1.7 {
                    // he drops in once the walls are up, and bounces
                    let k = ((self.born - 0.75) / 0.42).clamp(0.0, 1.0);
                    if k <= 0.0 {
                        p.r = 0.0;
                    }
                    p.at.y = (1.0 - k * k) * 9.0;
                    let b = (self.born - 1.17).max(0.0);
                    if b > 0.0 {
                        p.squash = 0.34 * (b * 17.0).cos() * (-b * 8.0).exp();
                        p.at.y = (b * 11.0).sin().abs() * 0.42 * (-b * 5.0).exp();
                    }
                } else if ph == Phase::Ready || !pl.moving {
                    // waiting: a breath, and now and then a hop
                    p.squash = 0.022 * (self.clock * 3.4).sin();
                    let k = (self.clock * 0.45).fract();
                    if ph == Phase::Ready && k < 0.12 {
                        p.at.y = (k / 0.12 * PI).sin() * 0.45;
                    }
                }
                if p.r <= 0.01 {
                    return;
                }
                if g.frozen_t > 0.0 {
                    p.at.x += (self.clock * 60.0).sin() * 0.02;
                }
                let first = s.solid.len();
                chars::hero(s, lib, &p, m, belt, g.time);
                let ice = tricks::iced(g, 4);
                if ice > 0.0 {
                    tricks::frost(&mut s.solid[first..], ice, false);
                    tricks::rime(s, &e.kit, vec3(p.at.x, 0.0, p.at.z), HERO_R, ice, g.frozen_t, self.clock, 4);
                }
                if g.veil > 0.01 {
                    tricks::veil(s, first, g.veil);
                }
                s.light(p.at + vec3(0.0, 1.0, 0.0), 6.5, chars::MINT, 2.1 - 1.2 * g.veil);
                s.feet.push([pl.pos.x, pl.pos.y, p.at.y, 0.95 - 0.45 * g.veil]);
                if g.shield_t > 0.0 && matches!(ph, Phase::Playing | Phase::EatPause) {
                    chars::shield(s, lib, p.at + vec3(0.0, HERO_R, 0.0), HERO_R, (g.shield_t * 2.0).min(1.0), g.shield_hit, self.clock);
                    s.light(p.at + vec3(0.0, 1.6, 0.0), 7.0, [0.15, 0.8, 1.1], 1.6);
                }
            }
        }
        if hide {
            return;
        }
        let sp = g.spec();
        for (i, gh) in g.ghosts.iter().enumerate() {
            self.yaws[i.min(3)] = chars::turn_towards(self.yaws[i.min(3)], chars::yaw_for(gh.dir), k);
            if g.phase == Phase::EatPause && gh.state == GState::Eyes && g.popups.iter().any(|p| p.ghost && p.pos.distance(gh.pos) < 0.3) {
                continue; // the score shows where the caught chaser was
            }
            let mood = match gh.state {
                GState::Eyes | GState::Entering => Mood::Eyes,
                _ if gh.fright => {
                    let left = sp.flashes as f32 * FLASH_PERIOD;
                    Mood::Scared(g.fright_t < left && ((g.fright_t / FLASH_PERIOD * 2.0).floor() as i32) % 2 == 0)
                }
                _ => Mood::Hunting,
            };
            let boss = g.boss_hp > 0 && i == g.boss_slot();
            let mut at = vec3(gh.pos.x, 0.0, gh.pos.y);
            // the boss comes down out of the sky once the walls are up
            let fall = self.born - 1.35;
            if boss && !self.landed && fall < 0.0 {
                at.y = (-fall * 3.4).powi(2) * 3.0 + 0.01;
                if at.y > 26.0 {
                    continue;
                }
            }
            if boss && !self.landed && fall >= 0.0 && self.maze != 0 {
                self.landed = true;
                super::LANDED.store(true, std::sync::atomic::Ordering::Relaxed);
                self.jolt = 1.0;
                self.shock = Some((at + Vec3::Y * 0.5, 0.0));
                self.pulse = 1.0;
                for k in 0..3 {
                    self.rings.push((at, -0.09 * k as f32, 0.9, chars::gang_rgb(g.wears(i))));
                }
            }
            let mut p = Pose::new(at, if boss { 1.20 } else { 0.90 }, self.yaws[i.min(3)]);
            p.lean = -0.70;
            if boss && self.landed && (0.0..0.7).contains(&fall) {
                p.squash = 0.42 * (fall * 15.0).cos() * (-fall * 6.0).exp();
            } else if gh.state == GState::Active && g.phase == Phase::Playing && g.gift(crate::levels::Gift::Freeze) <= 0.0 {
                // a run in the step, a skid at corners, and a panicky waddle
                let w = g.time * if gh.fright { 15.0 } else { 11.0 } + i as f32 * 1.3;
                p.at.y += w.sin().abs() * if gh.fright { 0.05 } else { 0.10 };
                p.squash = 0.05 * (w * 2.0).cos();
                if gh.fright {
                    p.roll = 0.13 * w.sin();
                }
                let c = self.heads[i.min(3)].1;
                if c < 0.22 {
                    p.squash += 0.12 * (c / 0.22 * PI).sin();
                }
            } else if matches!(gh.state, GState::Pen) {
                p.squash = 0.04 * (self.clock * 5.0 + i as f32).sin();
            }
            let look = match gh.dir {
                Dir::Up => vec2(0.0, -1.0),
                Dir::Down => vec2(0.0, 1.0),
                Dir::Left => vec2(-1.0, 0.0),
                _ => vec2(1.0, 0.0),
            };
            // (somebody frozen stops in mid-stride, cloth and all, and rattles as it thaws)
            let ice = tricks::iced(g, i);
            let thaw = g.gift(crate::levels::Gift::Freeze);
            if ice > 0.0 && thaw < 0.7 {
                p.at.x += (self.clock * 70.0 + i as f32).sin() * 0.035 * (1.0 - thaw / 0.7);
            }
            let t = if ice > 0.0 { i as f32 * 1.7 } else if g.phase == Phase::Playing || g.demo { g.time } else { self.clock * 0.6 };
            let reg = if boss { g.boss_regalia() } else { Regalia::None };
            let who = g.wears(i);
            let first = s.solid.len();
            chars::chaser(s, lib, &p, who, mood, look, reg, t);
            if ice > 0.0 {
                tricks::frost(&mut s.solid[first..], ice, gh.fright);
                tricks::rime(s, &e.kit, vec3(p.at.x, 0.0, p.at.z), p.r, ice, thaw, self.clock, i);
            }
            let c = match mood {
                Mood::Scared(false) => [0.12, 0.28, 1.3],
                Mood::Scared(true) => [0.9, 0.95, 1.1],
                Mood::Eyes => [0.25, 0.28, 0.4],
                _ => chars::gang_rgb(who),
            };
            if g.dark > 0.0 && gh.state == GState::Active {
                // eyes in the dark
                let (r, d) = (p.r, vec3(look.x, 0.0, look.y));
                let side = vec3(-look.y, 0.0, look.x);
                for k in [-1.0f32, 1.0] {
                    let q = p.at + vec3(0.0, r * 1.15, 0.0) + d * r * 0.62 + side * r * 0.30 * k + vec3(0.0, 0.25, 0.35);
                    s.sprite(GLOW, q, r * 0.85, [1.6, 0.9, 0.5], 0.95 * g.dark);
                }
            }
            s.light(at + vec3(0.0, 1.1, 0.0), if boss { 8.5 } else { 5.5 }, c, if boss { 3.2 } else { 1.7 });
            s.feet.push([gh.pos.x, gh.pos.y, 0.08, if boss { 1.05 } else { 0.82 }]);
        }
    }

    fn pieces(&mut self, e: &Engine, s: &mut Scene, g: &Game) {
        let lib = &e.lib;
        tricks::floor(s, &e.kit, g, self.clock, ease((self.born - 0.9) * 1.6), e.quality);
        tricks::action(s, lib, &e.kit, g, self.clock);
        let c = s.look.dot;
        let blink = (g.time * 5.0).floor() as i32 % 2 == 0 || g.phase != Phase::Playing;
        for y in 0..H {
            for x in 0..W {
                let (fx, fz) = (x as f32 + 0.5, y as f32 + 0.5);
                match g.maze.dots[(y * W + x) as usize] {
                    0 => {}
                    1 => {
                        // they drop into place behind the rising walls
                        let d = vec2(fx - 14.0, fz - 14.5).length();
                        let k = ((self.born - 0.35 - d * 0.045) * 2.6).clamp(0.0, 1.0);
                        if k > 0.0 {
                            let drop = (1.0 - k) * (1.0 - k) * 3.0;
                            // (in the bamboo they float a little higher and larger)
                            let up = if g.tricks.is(crate::levels::Trick::Bamboo, (x, y)) { 1.0 } else { 0.0 };
                            s.dots.push([fx, 0.30 + 0.14 * up + drop, fz, k * (1.0 + 0.30 * up)]);
                        }
                    }
                    _ => {
                        // one the boss is putting out shrinks and stutters in the boss's colour
                        let out = g.guttering((x, y));
                        let (mut c, mut r) = (c, if blink { 0.44 } else { 0.36 });
                        if out > 0.0 {
                            let b = crate::tricks_flat::boss_color(g.boss());
                            let q = (out * 2.0).min(1.0);
                            let stutter = 0.55 + 0.45 * (self.clock * (14.0 + 22.0 * out)).sin();
                            for (c, b) in c.iter_mut().zip([b.r, b.g, b.b]) {
                                *c = (*c + (b - *c) * q) * (1.0 - 0.6 * out * stutter);
                            }
                            r *= 1.0 - 0.45 * out;
                            for k in 0..8 {
                                let a = k as f32 * std::f32::consts::TAU / 8.0 + self.clock * 2.0;
                                let d = 1.5 - 1.05 * out;
                                s.sprite(GLOW, vec3(fx + a.cos() * d, 0.5, fz + a.sin() * d), 0.55, [b.r * 1.6, b.g * 1.6, b.b * 1.6], 0.9);
                            }
                        }
                        chars::pill(s, lib, vec3(fx, 0.0, fz), r, c, self.clock)
                    }
                }
            }
        }
        if let Some(b) = &g.bonus {
            let hop = if b.moving { (g.time * 8.0).sin().abs() * 0.3 } else { 0.0 };
            chars::belt(s, lib, vec3(b.pos.x, hop, b.pos.y), 0.72, b.kind, g.time);
            let bc = chars::belt_rgb(b.kind);
            s.sprite(GLOW, vec3(b.pos.x, 0.6 + hop, b.pos.y), 1.9, [bc[0] + 0.15, bc[1] + 0.12, bc[2] + 0.10], 0.30);
            s.feet.push([b.pos.x, b.pos.y, hop, 0.7]);
        }
        if !(g.phase == Phase::Dying && g.phase_t >= DEATH_FREEZE) && g.phase != Phase::GameOver {
            for tr in &g.traps {
                chars::star_trap(s, lib, vec3(tr.tile.0 as f32 + 0.5, 0.0, tr.tile.1 as f32 + 0.5), 0.62, tr.t);
            }
        }
        for p in &g.particles {
            let k = (p.life / p.max).clamp(0.0, 1.0);
            let c = [p.color[0] * 1.8, p.color[1] * 1.8, p.color[2] * 1.8];
            let v = p.vel.length();
            let f = s.sprite(SPARK, vec3(p.pos.x, 0.55 + (1.0 - k) * k * 3.2, p.pos.y), (p.size * 1.7).max(0.09) * (0.5 + 0.5 * k), c, k);
            f.width = 1.0 + (v * 0.12).min(1.6);
            f.turn = -p.vel.y.atan2(p.vel.x);
        }
        for (p, _, l) in &self.motes {
            s.sprite(SPARK, *p, 0.10 + 0.10 * l, [c[0] * 1.6, c[1] * 1.6, c[2] * 1.6], (l * 3.0).min(1.0));
        }
        for (n, (p, _, l, r)) in self.shards.iter().enumerate() {
            let k = (l * 4.0).min(1.0);
            let spin = l * (7.0 + n as f32 % 5.0);
            s.put(lib.gem, Mat4::from_translation(*p) * Mat4::from_rotation_y(spin) * Mat4::from_rotation_z(spin * 1.3) * Mat4::from_scale(vec3(*r, r * 2.0, *r) * k), Mat { tint: [0.60, 0.88, 1.0], glow: [0.10, 0.40, 0.65], rough: 0.05, rim: 1.4, style: 3.0, ..Default::default() });
        }
        for (p, a, life, col) in &self.rings {
            if *a > 0.0 {
                let k = a / life;
                s.sprite(RING, *p + vec3(0.0, 0.10, 0.0), 0.6 + ease(k) * 7.5, [col[0] * 1.4, col[1] * 1.4, col[2] * 1.4], (1.0 - k).powi(2));
            }
        }
        // the pen's laser gate
        let (dx, dz) = (maze::DOOR_X0 as f32, maze::DOOR_Y as f32 + 0.5);
        let gate = Mat { tint: [1.0, 0.45, 0.75], glow: [2.2, 0.55, 1.35], soft: 0.4, style: 1.0, ..Default::default() };
        for (i, y) in [0.16f32, 0.34, 0.52].iter().enumerate() {
            let w = 1.0 + 0.25 * (self.clock * 9.0 + i as f32 * 2.0).sin();
            s.put(lib.slim, Mat4::from_translation(vec3(dx + 1.0, *y, dz)) * Mat4::from_scale(vec3(1.02, 0.022 * w, 0.022 * w)), gate);
        }
        s.sprite(GLOW, vec3(dx + 1.0, 0.4, dz), 1.5, [1.0, 0.25, 0.6], 0.20).width = 1.3;
        // the tunnels' ends: rings of light the runners step through
        let a = s.look.accent;
        for r in &g.maze.tunnel_rows {
            for (x, d) in [(-RIM, 1.0f32), (W as f32 + RIM, -1.0)] {
                let at = vec3(x, 0.35, *r as f32 + 0.5);
                let m = Mat4::from_translation(at) * Mat4::from_rotation_z(PI / 2.0) * Mat4::from_scale(vec3(1.18, 1.7, 1.02));
                s.put(lib.ring, m, Mat { tint: a, glow: [a[0] * 2.0, a[1] * 2.0, a[2] * 2.0], soft: 0.5, style: 1.0, ..Default::default() });
                for i in 0..3 {
                    let q = (self.clock * 0.9 + i as f32 / 3.0).fract();
                    let m = Mat4::from_translation(at - vec3(d * q * 0.9, 0.0, 0.0)) * Mat4::from_rotation_z(PI / 2.0) * Mat4::from_scale(vec3(1.12 - q * 0.5, 0.8, 0.96 - q * 0.45));
                    s.put(lib.ring, m, Mat { tint: a, glow: [a[0] * 1.3 * (1.0 - q), a[1] * 1.3 * (1.0 - q), a[2] * 1.3 * (1.0 - q)], style: 1.0, soft: 0.0, ..Default::default() });
                }
                s.sprite(GLOW, at + vec3(-d * 0.3, 0.2, 0.0), 1.9, a, 0.34);
            }
        }
    }
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(i: usize) -> f32 {
    let x = (i as f32 * 12.9898).sin() * 43758.547;
    x - x.floor()
}

/// Props standing on little floating rocks round the maze.
fn scenery(s: &mut Scene, lib: &chars::Lib, style: usize, t: f32, q: Quality) {
    let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
    let sc = |x: f32, y: f32, z: f32| Mat4::from_scale(vec3(x, y, z));
    let nk = s.look.neon;
    let ak = s.look.accent;
    let light = |c: [f32; 3], k: f32| Mat { tint: c, glow: [c[0] * k, c[1] * k, c[2] * k], soft: 0.4, style: 1.0, ..Default::default() };
    let spots: [(f32, f32); 6] = [(-3.3, 3.0), (-3.6, 13.0), (-3.2, 26.5), (31.3, 3.0), (31.6, 13.0), (31.2, 26.5)];
    let base = s.solid.len();
    for (i, (x, z)) in spots.iter().enumerate() {
        if q == Quality::Lite && i % 3 != 1 {
            continue;
        }
        let y = -0.9 + (t * 0.7 + i as f32 * 1.9).sin() * 0.16;
        let m = tr(*x, y, *z) * Mat4::from_rotation_y(hash(i) * 6.0);
        // the rock underneath
        let stone = Mat { tint: [s.look.fill[0] * 1.5 + 0.02, s.look.fill[1] * 1.5 + 0.02, s.look.fill[2] * 1.5 + 0.02], rough: 0.8, rim: 0.6, ..Default::default() };
        s.put(lib.gem, m * tr(0.0, -0.62, 0.0) * sc(1.9, 1.5, 1.9), stone);
        s.put(lib.cyl, m * tr(0.0, -0.36, 0.0) * sc(1.12, 0.36, 1.12), stone);
        match style {
            0 => {
                // hologram pylons
                s.put(lib.box_, m * tr(0.0, 1.1, 0.0) * sc(0.30, 1.1, 0.30), Mat { tint: [0.05, 0.05, 0.10], metal: 0.8, rough: 0.25, ..Default::default() });
                for k in 0..3 {
                    s.put(lib.slim, m * tr(0.0, 0.5 + k as f32 * 0.6, 0.0) * sc(0.32, 0.035, 0.32), light(if k == 1 { ak } else { nk }, 2.2));
                }
                let h = 2.75 + (t * 1.3 + i as f32).sin() * 0.10;
                s.put(lib.gem, m * tr(0.0, h, 0.0) * Mat4::from_rotation_y(t * 1.2) * sc(0.42, 0.52, 0.42), Mat { tint: ak, glow: [ak[0] * 1.2, ak[1] * 1.2, ak[2] * 1.2], style: 3.0, rough: 0.1, ..Default::default() });
                s.put(lib.ring, m * tr(0.0, h, 0.0) * Mat4::from_rotation_x(0.5) * Mat4::from_rotation_y(t) * sc(0.72, 0.6, 0.72), light(nk, 1.8));
                s.sprite(GLOW, vec3(*x, y + h, *z), 1.8, ak, 0.30);
            }
            1 => {
                // a stone lantern, with bamboo beside it
                let st = Mat { tint: [0.16, 0.19, 0.17], rough: 0.9, ..Default::default() };
                s.put(lib.cyl, m * sc(0.46, 0.22, 0.46), st);
                s.put(lib.cyl, m * tr(0.0, 0.2, 0.0) * sc(0.19, 0.85, 0.19), st);
                s.put(lib.cyl, m * tr(0.0, 1.0, 0.0) * sc(0.50, 0.16, 0.50), st);
                s.put(lib.box_, m * tr(0.0, 1.38, 0.0) * sc(0.27, 0.24, 0.27), light([1.0, 0.62, 0.22], 2.6));
                for k in 0..4 {
                    let a = PI / 4.0 + k as f32 * PI / 2.0;
                    s.put(lib.box_, m * tr(a.cos() * 0.40, 1.38, a.sin() * 0.40) * sc(0.05, 0.26, 0.05), st);
                }
                s.put(lib.cone, m * tr(0.0, 1.62, 0.0) * sc(0.78, 0.48, 0.78), st);
                s.sprite(GLOW, vec3(*x, y + 1.4, *z), 1.9, [1.0, 0.55, 0.20], 0.34);
                for k in 0..3 {
                    let (bx, bz) = (0.55 + hash(i * 7 + k) * 0.35, (hash(i * 5 + k) - 0.5) * 1.1);
                    let h = 2.6 + hash(i + k * 3) * 1.4;
                    let sway = (t * 0.9 + k as f32 + i as f32).sin() * 0.03;
                    s.put(lib.cyl, m * tr(bx, 0.0, bz) * Mat4::from_rotation_z(sway) * sc(0.07, h, 0.07), Mat { tint: [0.10, 0.34, 0.08], rough: 0.4, rim: 0.8, ..Default::default() });
                    s.put(lib.cone, m * tr(bx - sway * h, h * 0.92, bz) * Mat4::from_rotation_z(0.7 + sway) * sc(0.09, 0.75, 0.22), Mat { tint: [0.10, 0.42, 0.10], rough: 0.6, ..Default::default() });
                }
            }
            2 => {
                for k in 0..5 {
                    let a = k as f32 * 1.26 + hash(i) * 3.0;
                    let r = if k == 0 { 0.0 } else { 0.62 };
                    let h = if k == 0 { 1.9 } else { 0.75 + hash(i * 3 + k) * 0.7 };
                    s.put(lib.gem, m * tr(a.cos() * r, h * 0.42, a.sin() * r) * Mat4::from_rotation_y(a) * Mat4::from_rotation_z(-r * 0.45) * sc(0.52, h, 0.52), Mat { tint: [0.42, 0.72, 0.95], glow: [0.10, 0.34, 0.55], rough: 0.07, rim: 1.3, style: 3.0, ..Default::default() });
                }
                s.sprite(GLOW, vec3(*x, y + 0.9, *z), 2.2, [0.25, 0.7, 1.0], 0.22);
            }
            3 => {
                // lightning rods with a live orb
                s.put(lib.cyl, m * sc(0.16, 2.3, 0.16), Mat { tint: [0.30, 0.31, 0.38], metal: 1.0, rough: 0.3, ..Default::default() });
                for k in 0..4 {
                    s.put(lib.ring, m * tr(0.0, 0.7 + k as f32 * 0.42, 0.0) * sc(0.34, 1.6, 0.34), Mat { tint: [0.85, 0.45, 0.16], metal: 1.0, rough: 0.25, ..Default::default() });
                }
                let zap = 0.6 + 0.4 * (t * 23.0 + i as f32 * 3.0).sin() * (t * 7.0 + i as f32).sin();
                s.put(lib.ball, m * tr(0.0, 2.55, 0.0) * sc(0.34, 0.34, 0.34), light([0.75, 0.62, 1.0], 2.4 + zap));
                s.sprite(STAR, vec3(*x, y + 2.55, *z), 1.7 + zap * 0.6, [0.8, 0.65, 1.5], 0.8).turn = t * 2.0 + (t * 9.0 + i as f32).floor() * 1.3;
                s.sprite(GLOW, vec3(*x, y + 2.55, *z), 2.0, [0.5, 0.4, 1.0], 0.38);
            }
            _ => {
                // bronze braziers
                s.put(lib.cyl, m * sc(0.24, 1.15, 0.24), Mat { tint: [0.10, 0.06, 0.05], metal: 0.6, rough: 0.45, ..Default::default() });
                s.put(lib.cone, m * tr(0.0, 1.62, 0.0) * Mat4::from_rotation_x(PI) * sc(0.72, 0.62, 0.72), Mat { tint: [0.55, 0.27, 0.10], metal: 1.0, rough: 0.35, ..Default::default() });
                s.put(lib.ring, m * tr(0.0, 1.62, 0.0) * sc(0.70, 1.4, 0.70), Mat { tint: [0.95, 0.52, 0.15], metal: 1.0, rough: 0.25, ..Default::default() });
                for k in 0..3 {
                    let f = s.sprite(FLAME, vec3(*x + (k as f32 - 1.0) * 0.26, y + 2.25 + 0.15 * (k % 2) as f32, *z + 0.1), 0.95 + 0.12 * (t * 8.0 + k as f32 * 2.0 + i as f32).sin(), [2.4, 0.62, 0.08], 0.95);
                    f.width = 0.62;
                    f.seed = hash(i * 4 + k);
                }
                s.sprite(GLOW, vec3(*x, y + 2.0, *z), 2.8, [1.0, 0.32, 0.06], 0.36);
            }
        }
    }
    // the maze's own cut-off is for its runners; scenery stands outside it
    s.outside = (base, s.solid.len());
}

/// What drifts through the air.
fn weather(s: &mut Scene, style: usize, t: f32, q: Quality) {
    let n = [10, 40, 40, 80][q as usize];
    for i in 0..n {
        let (a, b, c) = (hash(i * 3 + 1), hash(i * 3 + 2), hash(i * 3 + 3));
        let wrap = |v: f32, lo: f32, hi: f32| lo + (v - lo).rem_euclid(hi - lo);
        match style {
            0 => {
                // dust in the neon
                let p = vec3(wrap(a * 40.0 + t * 0.35, -6.0, 34.0), 0.8 + c * 5.0 + (t * 0.5 + a * 9.0).sin() * 0.4, wrap(b * 40.0 + t * 0.2, -5.0, 35.0));
                let k = if i % 2 == 0 { s.look.neon } else { s.look.accent };
                s.sprite(GLOW, p, 0.10 + c * 0.08, k, 0.55 + 0.35 * (t * 2.0 + a * 20.0).sin());
            }
            1 => {
                if i % 3 == 0 {
                    // fireflies
                    let p = vec3(a * 36.0 - 4.0 + (t * 0.6 + b * 20.0).sin() * 1.4, 1.0 + c * 2.6 + (t * 0.8 + a * 11.0).sin() * 0.5, b * 38.0 - 4.0 + (t * 0.5 + c * 17.0).cos() * 1.4);
                    s.sprite(GLOW, p, 0.24, [1.2, 1.1, 0.30], (0.5 + 0.5 * (t * 1.8 + a * 30.0).sin()).powi(2));
                } else {
                    // blossom petals
                    let p = vec3(wrap(a * 44.0 + t * (0.8 + c * 0.5), -7.0, 35.0), wrap(8.0 * c - t * 0.55, -1.0, 7.0), wrap(b * 40.0 + (t * 0.7 + a * 7.0).sin(), -5.0, 35.0));
                    let f = s.sprite(FLAKE, p, 0.13, [1.0, 0.42, 0.56], 0.75);
                    f.turn = t * (0.6 + c) + a * 6.0;
                    f.width = 0.35 + 0.6 * (t * 1.7 + b * 9.0).sin().abs();
                }
            }
            2 => {
                let p = vec3(wrap(a * 44.0 + t * 0.7 + (t * 0.9 + c * 9.0).sin() * 0.7, -7.0, 35.0), wrap(9.0 * c - t * (0.9 + b * 0.7), -1.5, 8.0), wrap(b * 42.0 + t * 0.25, -6.0, 36.0));
                s.sprite(FLAKE, p, 0.055 + c * 0.055, [0.85, 0.95, 1.1], 0.75);
            }
            3 => {
                // driving rain
                let p = vec3(wrap(a * 46.0 + t * 6.0, -8.0, 38.0), wrap(9.0 * c - t * (15.0 + b * 5.0), -1.0, 9.0), wrap(b * 42.0, -6.0, 36.0));
                let f = s.sprite(SPARK, p, 0.50, [0.35, 0.40, 0.62], 0.30);
                f.width = 0.045;
                f.turn = -0.30;
            }
            _ => {
                // embers riding the heat
                let p = vec3(wrap(a * 44.0 + (t * 0.8 + c * 9.0).sin() * 0.9 + t * 0.4, -7.0, 35.0), wrap(9.0 * c + t * (0.8 + b), -1.5, 8.0), wrap(b * 42.0, -6.0, 36.0));
                s.sprite(SPARK, p, 0.06 + b * 0.06, [2.2, 0.62, 0.10], 0.5 + 0.5 * (t * 5.0 + a * 30.0).sin());
            }
        }
    }
}

