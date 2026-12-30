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
    pub grove: Vec<MeshId>,
    moss: MeshId,
    rime: MeshId,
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
        // bamboo keeps to the sides of its corridor, so the lane, its pellets and whoever
        // walks there stay in plain sight: a tall grove along the far wall and low shoots
        // along the near one (corridors running across), or a hedge down each side leaning
        // away from the middle (corridors running up and down). Two of each.
        let h = |i: usize| {
            let x = (i as f32 * 12.9898).sin() * 43758.547;
            x - x.floor()
        };
        let mut grove = vec![];
        for kind in 0..4usize {
            let (across, seed) = (kind < 2, kind * 57 + 5);
            let mut b = Builder::new();
            for i in 0..12usize {
                let n = seed + i * 11;
                let u = -0.46 + 0.92 * (i as f32 + h(n)) / 12.0;
                // root, tip, thickness
                let (root, tip, w) = if across && i % 3 != 2 {
                    let z = -0.40 - 0.13 * h(n + 1);
                    (vec3(u, -0.02, z), vec3(u + (h(n + 2) - 0.5) * 0.22, 1.05 + 0.75 * h(n + 3), z - 0.16), 0.052 + 0.016 * h(n + 4))
                } else if across {
                    (vec3(u, -0.02, 0.47), vec3(u + (h(n + 2) - 0.5) * 0.12, 0.16 + 0.10 * h(n + 3), 0.55), 0.030)
                } else {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let x = side * (0.43 + 0.08 * h(n + 1));
                    (vec3(x, -0.02, u), vec3(x + side * (0.16 + 0.16 * h(n + 2)), 0.65 + 0.55 * h(n + 3), u - 0.06), 0.046 + 0.014 * h(n + 4))
                };
                let shade = 0.75 + 0.45 * h(n + 5);
                let cane = [0.20 * shade + 0.05, 0.56 * shade, 0.10 * shade];
                let knots = if tip.y > 0.5 { 5 } else { 2 };
                for k in 0..knots {
                    // each joint a little narrower than the last, with a pale collar
                    let (a, c) = (root.lerp(tip, k as f32 / knots as f32), root.lerp(tip, (k + 1) as f32 / knots as f32));
                    let (r0, r1) = (w * (1.0 - 0.09 * k as f32), w * (0.94 - 0.09 * k as f32));
                    b.at(Mat4::IDENTITY).fixed(cane, 0.28).rod(a, c, r0, r1, 8);
                    b.at(Mat4::from_translation(c) * sc(r1 * 1.28, r1 * 0.42, r1 * 1.28)).fixed([0.62, 0.80, 0.34], 0.35).sphere(8, 4);
                }
                // sprays of long leaves off the upper joints
                let leaves = if tip.y > 0.5 { 6 } else { 3 };
                for k in 0..leaves {
                    let a = h(n + 20 + k) * TAU;
                    let q = root.lerp(tip, 1.0 - 0.13 * (k / 2) as f32);
                    let len = if tip.y > 0.5 { 0.30 + 0.16 * h(n + 30 + k) } else { 0.15 };
                    let g = 0.7 + 0.5 * h(n + 40 + k);
                    // (none reach out over the lane)
                    let mut out = vec3(a.cos(), 0.0, a.sin());
                    if across { out.z = -out.z.abs() * if root.z > 0.0 { -1.0 } else { 1.0 } } else { out.x = out.x.abs() * root.x.signum() }
                    let yaw = (-out.z).atan2(out.x);
                    b.at(Mat4::from_translation(q) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_z(-1.05 - 0.5 * h(n + 50 + k)) * sc(0.016, len, 0.060)).fixed([0.16 * g, 0.74 * g, 0.13 * g], 0.40).cone(1.0, 1.0, 6);
                }
            }
            grove.push(add(b));
        }
        // the grove's floor: moss, with fallen leaves on it
        let mut b = Builder::new();
        b.fixed([0.030, 0.115, 0.040], 0.85).rbox(vec3(0.5, 0.020, 0.48), 0.018, 2);
        for i in 0..9usize {
            let a = h(i + 90) * TAU;
            b.at(tr(h(i + 70) * 0.84 - 0.42, 0.026, h(i + 80) * 0.80 - 0.40) * Mat4::from_rotation_y(a) * Mat4::from_rotation_z(-PI / 2.0) * sc(0.008, 0.17, 0.034)).fixed([0.10, 0.34 + 0.2 * h(i + 60), 0.07], 0.5).cone(1.0, 1.0, 5);
        }
        let moss = add(b);
        // ice grown up round somebody's feet: shards leaning out, low at the front so the
        // face stays clear
        let mut b = Builder::new();
        for i in 0..19usize {
            let a = i as f32 / 19.0 * TAU + (h(i + 200) - 0.5) * 0.25;
            let front = (a.sin() * 0.5 + 0.5).powf(0.8);
            let tall = (0.34 + 0.62 * h(i + 210)) * (1.0 - 0.62 * front);
            let ring = 0.62 + 0.26 * h(i + 220);
            let w = 0.10 + 0.07 * h(i + 230);
            b.at(tr(a.cos() * ring, -0.03, a.sin() * ring) * Mat4::from_rotation_y(-a) * Mat4::from_rotation_z(-0.20 - 0.50 * h(i + 240)) * sc(w, tall, w * 0.8)).tinted(0.9, 1.0).cone(1.0, 1.0, 5);
        }
        let rime = add(b);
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
        Kit { chevron, grove, moss, rime, plate, grate, post, magnet, bolt, flake, twice: words.into_iter().map(|w| add(w)).collect() }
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
                // it parts for Nubby, and closes in a little once he's hidden
                let near = (1.0 - (me - at).length() / 1.7).max(0.0);
                let tall = g.tricks.grown(sp);
                let ready = sp.clock <= 0.0;
                let sway = (t * 1.3 + x * 0.7 + z * 0.9).sin() * 0.035 + (t * 11.0 + x * 3.0).sin() * near * if g.player.moving { 0.07 } else { 0.015 };
                let id = hash(sp.tile.0 as usize * 31 + sp.tile.1 as usize) > 0.5;
                let lean = if sp.across { Mat4::from_rotation_z(sway) } else { Mat4::from_rotation_x(sway) };
                s.put(kit.moss, tr(x, 0.012 * up, z) * turn, Mat { rough: 0.8, rim: 0.25, ..Default::default() });
                if sp.clock > 0.0 && sp.clock < 0.5 && q != Quality::Lite {
                    // ready again
                    s.sprite(GLOW, vec3(x, 0.5, z), 2.0, [0.4, 1.5, 0.45], (sp.clock * TAU).sin().max(0.0) * 0.6);
                }
                s.put(kit.grove[if sp.across { 0 } else { 2 } + id as usize], tr(x, 0.0, z) * lean * Mat4::from_scale(vec3(1.0, up * tall, 1.0)), Mat { rough: 0.45, rim: 0.85, ..Default::default() });
                if q != Quality::Lite && sp.step == 1 {
                    s.sprite(GLOW, vec3(x, 0.10, z), 2.2, [0.15, 0.75, 0.22], if ready { 0.14 } else { 0.03 });
                }
                // a leaf comes down now and then
                let fall = (t * 0.22 + hash(sp.tile.0 as usize * 13 + sp.tile.1 as usize * 5)).fract();
                if ready && q != Quality::Lite && fall < 0.5 {
                    let k = fall * 2.0;
                    s.sprite(FLAKE, vec3(x + (t * 2.0 + z).sin() * 0.22, 1.5 * (1.0 - k), z - 0.35 * (1.0 - k)), 0.10, [0.35, 1.0, 0.30], (k * PI).sin() * 0.8).turn = t * 2.0;
                }
            }
            Trick::Ice => {
                let m = tr(x, 0.02 * up, z) * turn * Mat4::from_scale(vec3(1.0, up, 1.0));
                s.put(kit.plate, m, Mat { tint: [0.10, 0.36, 0.62], glow: [0.015, 0.085, 0.17], soft: 0.25, rough: 0.04, rim: 0.55, style: 3.0, ..Default::default() });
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
}

/// How far somebody has turned to ice, 0..1: Nubby (4) or one of the gang.
pub fn iced(g: &Game, who: usize) -> f32 {
    if !matches!(g.phase, Phase::Playing | Phase::EatPause) {
        return 0.0;
    }
    let (left, whole) = match who {
        4 => (g.frozen_t, FROZEN),
        _ if matches!(g.ghosts[who].state, crate::game::GState::Active) => (g.gift(Gift::Freeze), Gift::Freeze.secs()),
        _ => return 0.0,
    };
    if left <= 0.0 {
        0.0
    } else if left > whole {
        1.0
    } else {
        ((whole - left) * 7.0).clamp(0.12, 1.0)
    }
}

/// Turn a figure just drawn to ice: its own shape and face, frosted over, with a trace of
/// its colour left so you can tell who it is. Edible ones stay a deep electric blue.
pub fn frost(items: &mut [Item], k: f32, edible: bool) {
    let keep = if edible { 0.80 } else { 0.36 };
    for it in items {
        let m = &mut it.mat;
        if m.style > 0.5 && m.style < 2.5 {
            continue;
        }
        let lum = (m.tint[0] * 0.3 + m.tint[1] * 0.55 + m.tint[2] * 0.15).clamp(0.12, 1.0);
        let ice = [0.34 + 0.30 * lum, 0.62 + 0.30 * lum, 0.86 + 0.14 * lum];
        for c in 0..3 {
            m.tint[c] += (ice[c] * (1.0 - keep) + m.tint[c] * keep - m.tint[c]) * k;
            m.glow[c] += (if edible { [0.02, 0.07, 0.42][c] } else { [0.03, 0.13, 0.22][c] } - m.glow[c]) * k;
        }
        m.soft += (0.5 - m.soft) * k;
        m.rough += (0.07 - m.rough) * k;
        m.rim += (1.5 - m.rim) * k;
        if k > 0.5 {
            m.style = 3.0;
        }
    }
}

/// Nubby out of sight: glassy, the maze showing through him, lit round the edge.
pub fn veil(s: &mut Scene, first: usize, k: f32) {
    let a = 1.0 - 0.66 * k;
    for mut it in s.solid.split_off(first) {
        it.mat.alpha = a;
        it.mat.rim += 1.7 * k;
        s.ghost.push(it);
    }
}

/// What grows round somebody frozen: shards at the feet, cold mist, glints. `left` is the
/// time to the thaw.
pub fn rime(s: &mut Scene, kit: &Kit, at: Vec3, r: f32, k: f32, left: f32, t: f32, seed: usize) {
    let grow = ease(k) * (1.0 + 0.25 * (k * PI).sin());
    let crystal = Mat { tint: [0.60, 0.88, 1.0], glow: [0.06, 0.26, 0.44], rough: 0.05, rim: 1.5, style: 3.0, ..Default::default() };
    s.put(kit.rime, Mat4::from_translation(at) * Mat4::from_scale(vec3(r, r * grow, r)), crystal);
    s.sprite(GLOW, at + Vec3::Y * 0.10, r * 2.7, [0.25, 0.75, 1.25], 0.32 * k);
    for i in 0..5 {
        let q = (t * 0.45 + i as f32 * 0.2 + hash(seed + i)).fract();
        let a = i as f32 * 2.4 + seed as f32;
        s.sprite(SMOKE, at + vec3(a.cos() * r * (0.7 + q * 0.6), 0.12 + q * 0.35, a.sin() * r * (0.7 + q * 0.6)), r * (0.5 + q * 0.6), [0.55, 0.82, 1.0], (q * PI).sin() * 0.16 * k).seed = hash(seed * 7 + i);
    }
    for i in 0..4 {
        let q = (t * 0.9 + hash(seed * 3 + i * 5)).fract();
        let a = hash(seed + i * 9 + (t * 0.9 + hash(seed * 3 + i * 5)) as usize * 3) * TAU;
        s.sprite(STAR, at + vec3(a.cos() * r * 0.75, r * (0.5 + 1.1 * hash(i + seed * 5)), a.sin() * r * 0.5 + r * 0.55), 0.42 * (q * PI).sin(), [1.1, 1.7, 2.1], 0.95 * k).turn = 0.3 + t * 0.4;
    }
    // light gets in at the cracks just before it breaks
    if left < 0.6 {
        s.sprite(GLOW, at + Vec3::Y * r, r * 2.4, [0.9, 1.5, 2.0], (1.0 - left / 0.6) * (0.4 + 0.3 * (t * 40.0).sin()));
    }
    s.light(at + Vec3::Y * 1.4, 4.5, [0.3, 0.8, 1.2], 1.6 * k);
}
