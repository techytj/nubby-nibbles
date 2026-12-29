//! The worlds' tricks, gifts and what the bosses throw, in 3D.

use super::chars::Lib;
use super::mesh::Builder;
use super::world::ease;
use super::*;
use crate::game::{Dir, Game, Phase};
use crate::levels::{Boss, Gift, Spot, Trick};
use crate::tables::*;
use std::f32::consts::{PI, TAU};

pub struct Kit {
    chevron: MeshId,
    pub bamboo: MeshId,
    plate: MeshId,
    grate: MeshId,
    post: MeshId,
    magnet: MeshId,
    bolt: MeshId,
    flake: MeshId,
    twice: Vec<MeshId>,
}

impl Kit {
    pub fn new(add: &mut dyn FnMut(Builder) -> MeshId, words: Vec<Builder>) -> Kit {
        let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
        let sc = |x: f32, y: f32, z: f32| Mat4::from_scale(vec3(x, y, z));
        // an arrowhead lying on the floor, pointing along +X
        let mut b = Builder::new();
        for z in [-1.0f32, 1.0] {
            b.at(Mat4::IDENTITY).tube(&[vec3(-0.15, 0.0, 0.30 * z), vec3(0.03, 0.0, 0.15 * z), vec3(0.17, 0.0, 0.0)], 0.045, 6);
        }
        let chevron = add(b);
        // a tile of bamboo: canes along both walls, a few thin ones between, and leaves
        let mut b = Builder::new();
        let h = |i: usize| {
            let x = (i as f32 * 12.9898).sin() * 43758.547;
            x - x.floor()
        };
        for i in 0..11 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = -0.45 + 0.9 * (i as f32 + h(i)) / 11.0;
            let z = side * if i % 5 == 4 { 0.12 + 0.1 * h(i + 40) } else { 0.36 + 0.10 * h(i + 20) };
            let tall = if i % 5 == 4 { 0.55 } else { 0.95 + 0.55 * h(i + 7) };
            let tip = vec3(x + (h(i + 3) - 0.5) * 0.25, tall, z + side * 0.10);
            b.at(Mat4::IDENTITY).fixed([0.20 + 0.14 * h(i + 1), 0.66 + 0.20 * h(i + 2), 0.12], 0.45);
            b.rod(vec3(x, -0.02, z), tip, 0.060, 0.040, 7);
            for k in 1..3 {
                let q = vec3(x, 0.0, z).lerp(tip, k as f32 * 0.34);
                b.at(Mat4::from_translation(q) * sc(0.074, 0.022, 0.074)).sphere(6, 3);
            }
            b.fixed([0.26, 0.90, 0.20], 0.5);
            for k in 0..3 {
                let a = h(i * 3 + k) * TAU;
                b.at(Mat4::from_translation(tip - Vec3::Y * 0.12 * k as f32) * Mat4::from_rotation_y(a) * Mat4::from_rotation_z(-1.05) * sc(0.085, 0.42, 0.03)).cone(1.0, 1.0, 5);
            }
        }
        let bamboo = add(b);
        // a sheet of ice, one tile long
        let mut b = Builder::new();
        b.rbox(vec3(0.5, 0.035, 0.47), 0.03, 2);
        let plate = add(b);
        // a vent: a ring with bars across
        let mut b = Builder::new();
        b.fixed([0.10, 0.07, 0.065], 0.45).torus(0.36, 0.055, 24, 8);
        for i in 0..4 {
            let z = -0.21 + 0.14 * i as f32;
            let w = (0.36f32 * 0.36 - z * z).sqrt();
            b.rod(vec3(-w, 0.0, z), vec3(w, 0.0, z), 0.026, 0.026, 6);
        }
        let grate = add(b);
        // a gate post: a stubby coil with a cap
        let mut b = Builder::new();
        b.fixed([0.10, 0.10, 0.15], 0.35).lathe(&[(0.0, 0.0), (0.15, 0.0), (0.15, 0.10), (0.09, 0.14), (0.09, 0.62), (0.0, 0.62)], 14, |p, _, _| p);
        for k in 0..4 {
            b.at(tr(0.0, 0.22 + 0.11 * k as f32, 0.0)).fixed([0.75, 0.52, 0.16], 0.25).torus(0.10, 0.028, 16, 6);
        }
        b.at(tr(0.0, 0.72, 0.0) * sc(0.13, 0.13, 0.13)).fixed([1.4, 1.1, 2.6], 0.3).sphere(12, 8);
        let post = add(b);
        // a horseshoe magnet, standing up
        let mut b = Builder::new();
        let arc: Vec<Vec3> = (0..=14).map(|k| PI * k as f32 / 14.0).map(|a| vec3(-a.cos() * 0.42, 0.10 + a.sin() * 0.42, 0.0)).collect();
        b.fixed([0.95, 0.05, 0.09], 0.22).tube(&arc, 0.165, 12);
        for x in [-0.42f32, 0.42] {
            b.at(Mat4::IDENTITY).fixed([0.95, 0.05, 0.09], 0.22).rod(vec3(x, 0.12, 0.0), vec3(x, -0.22, 0.0), 0.165, 0.165, 12);
            b.fixed([0.85, 0.88, 0.95], 0.18).rod(vec3(x, -0.22, 0.0), vec3(x, -0.50, 0.0), 0.168, 0.168, 12);
        }
        let magnet = add(b);
        // a lightning bolt, thick, both faces
        let mut b = Builder::new();
        b.fixed([1.7, 1.0, 0.10], 0.25);
        let up = [vec2(0.18, 0.72), vec2(-0.38, -0.06), vec2(-0.02, -0.06), vec2(-0.02, 0.10), vec2(0.30, 0.10)];
        for turn in [0.0f32, PI] {
            let m = Mat4::from_rotation_z(turn);
            for (z, flip) in [(0.10f32, false), (-0.10, true)] {
                let n = if flip { -Vec3::Z } else { Vec3::Z };
                let v: Vec<u16> = up.iter().map(|p| b.at(m).vert(vec3(p.x, p.y, z), n, 0.0)).collect();
                for t in [[0, 1, 2], [0, 2, 3], [0, 3, 4]] {
                    if flip { b.tri(v[t[0]], v[t[2]], v[t[1]]) } else { b.tri(v[t[0]], v[t[1]], v[t[2]]) }
                }
            }
            for k in 0..up.len() {
                let (p, q) = (up[k], up[(k + 1) % up.len()]);
                let e = q - p;
                let n = vec3(-e.y, e.x, 0.0).normalize() * -1.0;
                let v: Vec<u16> = [(p, 0.10), (p, -0.10), (q, -0.10), (q, 0.10)].iter().map(|(p, z)| b.at(m).vert(vec3(p.x, p.y, *z), n, 0.0)).collect();
                b.quad(v[0], v[1], v[2], v[3]);
            }
        }
        let bolt = add(b);
        // a snowflake
        let mut b = Builder::new();
        b.fixed([0.35, 0.95, 1.7], 0.12);
        for k in 0..6 {
            let m = Mat4::from_rotation_z(k as f32 * PI / 3.0);
            b.at(m).rod(Vec3::ZERO, vec3(0.0, 0.66, 0.0), 0.055, 0.04, 8);
            for s in [-1.0f32, 1.0] {
                b.at(m).rod(vec3(0.0, 0.34, 0.0), vec3(0.17 * s, 0.52, 0.0), 0.04, 0.03, 6);
            }
        }
        b.at(sc(0.12, 0.12, 0.12)).sphere(12, 8);
        let flake = add(b);
        Kit { chevron, bamboo, plate, grate, post, magnet, bolt, flake, twice: words.into_iter().map(|w| add(w)).collect() }
    }
}

fn light(c: [f32; 3], k: f32) -> Mat {
    Mat { tint: c, glow: [c[0] * k, c[1] * k, c[2] * k], soft: 0.4, style: 1.0, ..Default::default() }
}

fn hash(i: usize) -> f32 {
    let x = (i as f32 * 78.233).sin() * 43758.547;
    x - x.floor()
}

/// The trick laid into the corridors. `up` 0..1: how far the level has risen.
pub fn floor(s: &mut Scene, kit: &Kit, g: &Game, t: f32, up: f32, q: Quality) {
    if up <= 0.0 {
        return;
    }
    let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
    let me = vec3(g.player.pos.x, 0.0, g.player.pos.y);
    for sp in &g.tricks.spots {
        let (x, z) = (sp.tile.0 as f32 + 0.5, sp.tile.1 as f32 + 0.5);
        let at = vec3(x, 0.0, z);
        let turn = Mat4::from_rotation_y(if sp.across { 0.0 } else { -PI / 2.0 });
        match g.tricks.kind {
            Trick::Boost => {
                // arrows running away from Nubby: the way he'd be shot along
                let along = if sp.across { x - me.x } else { z - me.z };
                let way = if along >= 0.0 { 1.0 } else { -1.0 };
                let flow = (t * 2.6 - (sp.step as f32) * 0.25 * way).rem_euclid(1.0);
                let k = (1.0 - flow).powi(2);
                let near = 1.0 - ((at - me).length() / 7.0).min(1.0);
                let c = [0.10, 0.95, 1.0];
                let m = tr(x, 0.045, z) * turn * Mat4::from_rotation_y(if way > 0.0 { 0.0 } else { PI }) * Mat4::from_scale(vec3(1.25, 1.0, 1.0) * up);
                s.put(kit.chevron, m, light(c, 0.35 + 1.9 * k + near * 0.7));
                if q != Quality::Lite && sp.step == 1 {
                    s.sprite(GLOW, vec3(x, 0.10, z), 1.3, c, 0.10 + 0.12 * k);
                }
            }
            Trick::Bamboo => {
                let near = (me - at).length();
                let push = if near < 1.3 { (1.3 - near) * 0.5 } else { 0.0 };
                let sway = (t * 1.6 + x * 0.7 + z * 0.9).sin() * 0.05 + (t * 13.0).sin() * push * 0.16;
                let m = tr(x, 0.0, z) * turn * Mat4::from_rotation_z(sway) * Mat4::from_rotation_y(if hash(sp.tile.0 as usize * 31 + sp.tile.1 as usize) > 0.5 { PI } else { 0.0 }) * Mat4::from_scale(vec3(1.0, up * (1.0 - push * 0.35), 1.0));
                s.put(kit.bamboo, m, Mat { rough: 0.5, rim: 0.7, soft: 0.10, glow: [0.12, 0.55, 0.12], ..Default::default() });
                if q != Quality::Lite && sp.step == 1 {
                    s.sprite(GLOW, vec3(x, 0.25, z), 2.4, [0.2, 0.9, 0.25], 0.10);
                }
            }
            Trick::Ice => {
                let m = tr(x, 0.02 * up, z) * turn * Mat4::from_scale(vec3(1.0, up, 1.0));
                s.put(kit.plate, m, Mat { tint: [0.34, 0.70, 0.95], glow: [0.05, 0.22, 0.42], soft: 0.35, rough: 0.05, rim: 1.2, style: 3.0, ..Default::default() });
                let tw = (t * 0.7 + hash(sp.tile.0 as usize * 17 + sp.tile.1 as usize)).fract();
                if tw < 0.16 && q != Quality::Lite {
                    let k = (tw / 0.16 * PI).sin();
                    s.sprite(STAR, vec3(x + 0.25, 0.14, z - 0.2), 0.42 * k, [0.9, 1.5, 2.0], 0.9).turn = t;
                }
            }
            Trick::Gate => gate(s, kit, sp, at, g.tricks.warning(sp), t, up),
            Trick::Vent => {
                let w = g.tricks.warning(sp);
                let hot = if sp.live { 1.0 } else { w * w * (0.7 + 0.3 * (t * 26.0).sin()) };
                s.put(kit.grate, tr(x, 0.05, z) * turn * Mat4::from_scale(Vec3::splat(up)), Mat { rough: 0.4, rim: 0.6, ..Default::default() });
                s.sprite(GLOW, vec3(x, 0.08, z), 1.15 + 0.5 * hot, [1.0, 0.28, 0.03], 0.16 + 0.9 * hot);
                if sp.live {
                    let k = ((sp.clock - crate::levels::VENT_REST - crate::levels::VENT_WARN) / crate::levels::VENT_FIRE).clamp(0.0, 1.0);
                    fire(s, at, 1.0 * (k * 9.0).min(1.0) * ((1.0 - k) * 6.0).min(1.0), t, sp.group as usize);
                    s.light(at + vec3(0.0, 0.9, 0.0), 5.0, [1.0, 0.35, 0.05], 3.0);
                } else if w > 0.0 {
                    for i in 0..2 {
                        let k = (t * 1.7 + i as f32 * 0.5 + hash(sp.group as usize)).fract();
                        s.sprite(SPARK, vec3(x + (hash(i + sp.group as usize) - 0.5) * 0.4, 0.1 + k * 1.1, z), 0.11, [2.4, 0.8, 0.1], (1.0 - k) * w);
                    }
                }
            }
        }
    }
}

fn gate(s: &mut Scene, kit: &Kit, sp: &Spot, at: Vec3, warn: f32, t: f32, up: f32) {
    let c = [0.75, 0.60, 1.0];
    let side = if sp.across { Vec3::Z } else { Vec3::X };
    let hot = if sp.live { 1.6 } else { warn * (0.5 + 0.5 * (t * 34.0).sin()) };
    for k in [-1.0f32, 1.0] {
        let p = at + side * 0.46 * k;
        s.put(kit.post, Mat4::from_translation(p) * Mat4::from_scale(vec3(1.0, up, 1.0)), Mat { rough: 0.35, rim: 0.6, ..Default::default() });
        s.sprite(GLOW, p + Vec3::Y * 0.72 * up, 0.55 + 0.7 * hot, c, 0.35 + 0.5 * hot);
    }
    if sp.live {
        // three bolts, redrawn many times a second
        let frame = (t * 24.0).floor() as usize;
        for bolt in 0..3 {
            let y = 0.24 + bolt as f32 * 0.24;
            for i in 0..7 {
                let j = |n: usize| hash(frame * 7 + bolt * 91 + n * 13 + sp.group as usize * 5) - 0.5;
                let a = -0.46 + 0.92 * (i as f32 + 0.5) / 7.0;
                let p = at + side * a + vec3(0.0, y + j(i) * 0.20, 0.0) + (Vec3::ONE - side - Vec3::Y) * j(i + 50) * 0.14;
                let f = s.sprite(SPARK, p, 0.20, [1.7, 1.3, 3.4], 0.95);
                f.width = 1.7;
                f.turn = j(i + 9) * 1.6 + if sp.across { PI / 2.0 } else { 0.0 };
            }
        }
        s.sprite(GLOW, at + Vec3::Y * 0.45, 1.7, c, 0.55);
        s.light(at + vec3(0.0, 0.8, 0.0), 4.5, [0.6, 0.45, 1.0], 2.4 + 0.8 * hash(frame));
    }
}

/// A column of flame, `k` 0..1 tall.
fn fire(s: &mut Scene, at: Vec3, k: f32, t: f32, seed: usize) {
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0 + seed as f32;
        let r = if i == 0 { 0.0 } else { 0.18 };
        let f = s.sprite(FLAME, at + vec3(a.cos() * r, 0.45 * k + 0.05, a.sin() * r), (0.85 + 0.12 * (t * 17.0 + a * 3.0).sin()) * k, [2.6, 0.62, 0.07], 0.9);
        f.seed = (seed as f32 * 0.37 + i as f32 * 0.21).fract();
        f.width = 0.62;
    }
}

pub fn gift(s: &mut Scene, lib: &Lib, kit: &Kit, kind: Gift, at: Vec3, r: f32, t: f32) {
    let c = kind.rgb();
    let m = Mat4::from_translation(at) * Mat4::from_rotation_x(-0.45) * Mat4::from_rotation_y((t * 1.9).sin() * 0.7) * Mat4::from_scale(Vec3::splat(r));
    let shiny = Mat { rough: 0.2, rim: 0.7, ..Default::default() };
    match kind {
        Gift::Magnet => s.put(kit.magnet, m * Mat4::from_scale(Vec3::splat(0.92)), shiny),
        Gift::Turbo => s.put(kit.bolt, m * Mat4::from_scale(Vec3::splat(0.95)), Mat { glow: [0.9, 0.5, 0.05], soft: 0.3, ..shiny }),
        Gift::Freeze => s.put(kit.flake, m * Mat4::from_rotation_z(t * 0.8), Mat { glow: [0.1, 0.4, 0.7], soft: 0.3, ..shiny }),
        Gift::Double => {
            for id in &kit.twice {
                s.put(*id, m * Mat4::from_rotation_x(PI / 2.0) * Mat4::from_scale(vec3(0.86, 0.9, 0.86)), Mat { tint: [0.14, 0.75, 0.10], glow: [0.35, 1.4, 0.20], style: 6.0, ..Default::default() });
            }
        }
    }
    s.put(lib.ball, Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(r * 1.12)), Mat { glow: [c[0] * 0.8, c[1] * 0.8, c[2] * 0.8], alpha: 0.75, style: 2.0, ..Default::default() });
}

/// Gifts, shots, flames and what's happening to Nubby.
pub fn action(s: &mut Scene, lib: &Lib, kit: &Kit, g: &Game, t: f32) {
    if let Some(p) = &g.present {
        let c = p.kind.rgb();
        let at = vec3(p.tile.0 as f32 + 0.5, 0.0, p.tile.1 as f32 + 0.5);
        let pop = ease(p.t * 3.0) * (1.0 + 0.35 * (1.0 - (p.t * 2.0).min(1.0)));
        let going = GIFT_LIFETIME - p.t;
        if going > 3.0 || (going * 5.0).fract() < 0.65 {
            gift(s, lib, kit, p.kind, at + vec3(0.0, 0.95 + (t * 2.8).sin() * 0.10, 0.0), 0.66 * pop, t);
        }
        s.sprite(GLOW, at + vec3(0.0, 0.9, 0.0), 2.6, c, 0.32);
        let k = (t * 0.8).fract();
        s.sprite(RING, at + vec3(0.0, 0.06, 0.0), 0.5 + k * 1.5, [c[0] * 1.4, c[1] * 1.4, c[2] * 1.4], (1.0 - k) * 0.8);
        s.light(at + vec3(0.0, 1.0, 0.0), 5.0, c, 1.8);
        s.feet.push([at.x, at.z, 0.4, 0.55]);
    }
    for (n, f) in g.flames.iter().enumerate() {
        let k = (f.1 / 0.4).min(1.0) * ((FLAME_TIME - f.1) / 0.3).clamp(0.2, 1.0);
        let at = vec3(f.0 .0 as f32 + 0.5, 0.0, f.0 .1 as f32 + 0.5);
        fire(s, at, k * 0.8, t, n);
        if n % 3 == 0 {
            s.light(at + vec3(0.0, 0.8, 0.0), 4.5, [1.0, 0.35, 0.05], 2.0 * k);
        }
    }
    for b in &g.shots {
        let at = vec3(b.pos.x, 0.62, b.pos.y);
        let back = vec3(b.dir.v().x, 0.0, b.dir.v().y);
        if b.fire {
            s.put(lib.ball, Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.26)), light([1.0, 0.45, 0.08], 3.0));
            for i in 0..6 {
                let f = s.sprite(FLAME, at - back * 0.24 * i as f32 + Vec3::Y * 0.14, 0.62 - 0.07 * i as f32, [2.6, 0.6, 0.06], 0.85);
                f.seed = (i as f32 * 0.17 + t).fract();
            }
            s.light(at, 6.0, [1.0, 0.4, 0.05], 3.0);
        } else {
            s.put(lib.gem, Mat4::from_translation(at) * Mat4::from_rotation_y(t * 9.0) * Mat4::from_rotation_z(PI / 2.0 + t * 6.0) * Mat4::from_scale(vec3(0.24, 0.42, 0.24)), Mat { tint: [0.55, 0.88, 1.0], glow: [0.3, 0.9, 1.6], rough: 0.06, rim: 1.4, style: 3.0, ..Default::default() });
            for i in 1..7 {
                s.sprite(FLAKE, at - back * 0.26 * i as f32 + vec3(0.0, (t * 9.0 + i as f32).sin() * 0.1, 0.0), 0.20, [0.9, 1.5, 2.0], 0.9 - 0.12 * i as f32).turn = t * 3.0 + i as f32;
            }
            s.light(at, 6.0, [0.3, 0.8, 1.2], 2.4);
        }
    }
    if g.boss_warn > 0.0 && g.phase == Phase::Playing {
        let i = g.boss_slot();
        let p = g.ghosts[i].pos;
        let c = match g.boss() {
            Boss::Sunny => [1.8, 1.0, 0.1],
            Boss::Violet => [1.1, 0.5, 2.0],
            Boss::Frost => [0.5, 1.3, 2.0],
            Boss::Shadow => [0.5, 0.2, 0.9],
            Boss::Blaze => [2.2, 0.6, 0.06],
        };
        // light gathering into the boss
        for k in 0..10 {
            let q = (t * 1.9 + k as f32 * 0.1).fract();
            let a = k as f32 * 2.4 + t;
            let r = (1.0 - q) * 2.6;
            s.sprite(SPARK, vec3(p.x + a.cos() * r, 0.5 + q, p.y + a.sin() * r), 0.16, c, q);
        }
        s.sprite(GLOW, vec3(p.x, 0.9, p.y), 3.2 + (t * 20.0).sin() * 0.3, c, 0.5);
        if g.boss() == Boss::Violet {
            // where Violet is about to land
            let at = vec3(g.boss_spot.0 as f32 + 0.5, 0.07, g.boss_spot.1 as f32 + 0.5);
            for k in 0..2 {
                let q = (t * 1.6 + k as f32 * 0.5).fract();
                s.sprite(RING, at, 2.3 - q * 1.7, c, q);
            }
            s.sprite(STAR, at + Vec3::Y * 0.3, 1.3, c, 0.9).turn = t * 4.0;
            s.light(at + Vec3::Y, 5.0, [0.7, 0.3, 1.4], 2.2);
        }
    }
    if g.boss_act > 0.0 && g.boss() == Boss::Sunny && g.boss_hp > 0 {
        let gh = &g.ghosts[g.boss_slot()];
        for i in 1..7 {
            let p = gh.pos - gh.dir.v() * 0.34 * i as f32;
            s.sprite(GLOW, vec3(p.x, 0.8, p.y), 1.7 - 0.18 * i as f32, [1.8, 1.0, 0.1], 0.34 - 0.04 * i as f32);
        }
    }
    let me = vec3(g.player.pos.x, 0.0, g.player.pos.y);
    let live = matches!(g.phase, Phase::Playing | Phase::EatPause);
    if !live {
        return;
    }
    let back = if g.player.dir == Dir::None { Vec3::ZERO } else { vec3(g.player.dir.v().x, 0.0, g.player.dir.v().y) };
    if (g.boost_t > 0.0 || g.gift(Gift::Turbo) > 0.0) && g.player.moving {
        let c = if g.gift(Gift::Turbo) > 0.0 { [1.8, 1.1, 0.15] } else { [0.15, 1.4, 1.7] };
        for i in 0..9 {
            let k = (t * 5.0 + hash(i)).fract();
            let side = vec3(-back.z, 0.0, back.x) * (hash(i + 30) - 0.5) * 1.1;
            let f = s.sprite(SPARK, me - back * (0.6 + k * 1.8) + side + Vec3::Y * (0.3 + hash(i + 60)), 0.13, c, 1.0 - k);
            f.width = 3.4;
            f.turn = -back.z.atan2(back.x);
        }
    }
    if g.gift(Gift::Magnet) > 0.0 {
        let fade = g.gift(Gift::Magnet).min(1.0);
        for i in 0..3 {
            let k = (t * 1.1 + i as f32 / 3.0).fract();
            s.sprite(RING, me + Vec3::Y * 0.10, MAGNET_REACH * (1.0 - k) + 0.4, [1.5, 0.3, 0.5], k * 0.55 * fade);
        }
    }
    if g.gift(Gift::Double) > 0.0 {
        for i in 0..5 {
            let a = t * 2.2 + i as f32 * TAU / 5.0;
            s.sprite(STAR, me + vec3(a.cos() * 1.1, 1.0 + (a * 2.0).sin() * 0.2, a.sin() * 1.1), 0.38, [0.8, 1.9, 0.5], g.gift(Gift::Double).min(1.0)).turn = a;
        }
    }
    if g.gift(Gift::Freeze) > 0.0 {
        for gh in &g.ghosts {
            if matches!(gh.state, crate::game::GState::Active) {
                ice_block(s, lib, vec3(gh.pos.x, 0.0, gh.pos.y), 1.0, g.gift(Gift::Freeze).min(0.5) * 2.0);
            }
        }
    }
    if g.frozen_t > 0.0 {
        ice_block(s, lib, me, 1.05, (g.frozen_t * 4.0).min(1.0));
        s.light(me + Vec3::Y * 1.5, 5.0, [0.3, 0.8, 1.2], 2.0);
    }
    if g.hidden {
        // a hush of leaves round him
        for i in 0..4 {
            let a = t * 1.1 + i as f32 * TAU / 4.0;
            s.sprite(FLAKE, me + vec3(a.cos() * 0.9, 1.5 + (a * 1.7).sin() * 0.2, a.sin() * 0.9), 0.24, [0.2, 0.9, 0.3], 0.8).turn = a * 2.0;
        }
    }
}

fn ice_block(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, k: f32) {
    s.put(lib.box_, Mat4::from_translation(at + vec3(0.0, 0.82 * r, 0.0)) * Mat4::from_rotation_y(0.4) * Mat4::from_scale(vec3(0.86, 0.86, 0.86) * r), Mat { tint: [0.6, 0.9, 1.0], glow: [0.25, 0.8, 1.3], alpha: 0.55 * k, style: 2.0, ..Default::default() });
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0 + 0.7;
        s.put(lib.gem, Mat4::from_translation(at + vec3(a.cos() * 0.78, 0.22, a.sin() * 0.78) * r) * Mat4::from_rotation_z(a.cos() * 0.5) * Mat4::from_scale(vec3(0.17, 0.42, 0.17) * k.max(0.05)), Mat { tint: [0.55, 0.85, 1.0], glow: [0.1, 0.4, 0.7], rough: 0.06, rim: 1.3, style: 3.0, ..Default::default() });
    }
}
