//! The story's stage in 3D: the same acts as the flat version, on real sets, with a
//! camera that moves in on whatever matters.
//!
//! Acts are written in stage units: x runs 0..28 across, y runs down with the ground at 24.

use super::chars::{self, Lib, Mood, Pose, Regalia};
use super::mesh::Builder;
use super::tricks::Kit;
use super::world::{ease, look};
use super::*;
use crate::game::Dir;
use std::f32::consts::{PI, TAU};

/// How near the camera the players stand.
const Z: f32 = 19.0;
const R: f32 = 1.25;

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    City,
    Alley,
    Garden,
    Arena,
    Dojo,
}

pub struct Props {
    bricks: MeshId,
    lamp: MeshId,
    cup: Vec<MeshId>,
    dojo: Vec<MeshId>,
    leaf: MeshId,
    fan: MeshId,
}

impl Props {
    pub fn new(add: &mut dyn FnMut(Builder) -> MeshId, cup: Vec<Builder>, dojo: Vec<Builder>) -> Props {
        let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
        let sc = |x: f32, y: f32, z: f32| Mat4::from_scale(vec3(x, y, z));
        let h = |i: usize| {
            let x = (i as f32 * 12.9898).sin() * 43758.547;
            x - x.floor()
        };
        // a stretch of old brick wall, 8 wide and 6 high
        let mut b = Builder::new();
        for j in 0..10 {
            for i in 0..7 {
                let k = 0.55 + 0.45 * h(j * 31 + i);
                let x = -4.0 + (i as f32 + if j % 2 == 0 { 0.25 } else { 0.75 }) * 8.0 / 7.0;
                b.at(tr(x, 0.3 + j as f32 * 0.6, 0.10 * h(j * 17 + i * 3))).fixed([0.17 * k, 0.075 * k, 0.10 * k], 0.75);
                b.rbox(vec3(0.54, 0.27, 0.2), 0.05, 1);
            }
        }
        b.at(tr(0.0, 3.0, -0.12)).fixed([0.025, 0.018, 0.030], 0.9).rbox(vec3(4.6, 3.1, 0.1), 0.01, 1);
        let bricks = add(b);
        // a paper lantern
        let mut b = Builder::new();
        b.at(sc(1.0, 1.15, 1.0)).tinted(1.0, 0.7).lathe(&(0..=16).map(|i| {
            let a = -PI / 2.0 + PI * i as f32 / 16.0;
            (a.cos().max(0.0).powf(0.6) * (1.0 - 0.04 * (i % 2) as f32), a.sin())
        }).rev().collect::<Vec<_>>(), 24, |p, _, _| p);
        for y in [-1.12f32, 1.12] {
            b.at(tr(0.0, y - 0.09, 0.0)).fixed([0.05, 0.025, 0.02], 0.5).lathe(&[(0.0, 0.18), (0.42, 0.18), (0.42, 0.0), (0.0, 0.0)], 20, |p, _, _| p);
        }
        let lamp = add(b);
        // one tier of a pagoda roof, turned up at the corners
        let mut b = Builder::new();
        b.tinted(1.0, 0.6).lathe(&[(0.0, 0.55), (0.42, 0.40), (0.75, 0.16), (1.0, 0.06), (1.0, 0.0), (0.0, 0.0)], 4, |p, _, _| {
            let r = vec2(p.x, p.z).length();
            vec3(p.x, p.y + 0.10 * r.powi(4), p.z)
        });
        let leaf = add(b);
        // somebody in the crowd: round, wide-eyed, with a headband
        let mut b = Builder::new();
        b.at(sc(1.0, 1.08, 1.0)).tinted(1.0, 0.7).sphere(16, 11);
        for x in [-0.36f32, 0.36] {
            b.at(tr(x, 0.26, 0.84) * sc(0.25, 0.30, 0.16)).fixed([0.95, 0.96, 1.0], 0.3).sphere(10, 7);
            b.at(tr(x * 0.92, 0.24, 0.98) * sc(0.12, 0.15, 0.07)).fixed([0.01, 0.01, 0.02], 0.2).sphere(8, 5);
            // arms in the air
            b.at(Mat4::IDENTITY).tinted(0.85, 0.7).rod(vec3(x * 2.4, 0.25, 0.1), vec3(x * 3.3, 1.05, 0.25), 0.15, 0.19, 7);
        }
        b.at(tr(0.0, -0.22, 0.90) * sc(0.24, 0.17, 0.10)).fixed([0.10, 0.01, 0.02], 0.5).sphere(10, 6);
        b.at(tr(0.0, 0.62, 0.0)).fixed([0.85, 0.86, 0.92], 0.6).lathe(&[(0.0, 0.12), (0.86, 0.12), (0.93, -0.02), (0.0, -0.02)], 16, |p, _, _| p);
        let fan = add(b);
        Props { bricks, lamp, cup: cup.into_iter().map(|w| add(w)).collect(), dojo: dojo.into_iter().map(|w| add(w)).collect(), leaf, fan }
    }
}

pub struct Show {
    pub s: Scene,
    lib: *const Lib,
    kit: *const Kit,
    props: *const Props,
    t: f32,
    quality: Quality,
}

fn hash(i: usize) -> f32 {
    let x = (i as f32 * 78.233).sin() * 43758.547;
    x - x.floor()
}

fn tr(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(vec3(x, y, z))
}

fn sc(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(vec3(x, y, z))
}

fn at(x: f32, y: f32) -> Vec3 {
    vec3(x, 24.0 - y, Z)
}

/// The camera at time `t`, from marks of (time, x, height, width of the picture).
fn follow(marks: &[(f32, f32, f32, f32)], t: f32) -> (f32, f32, f32) {
    let mut m = marks[0];
    for w in marks.windows(2) {
        if t >= w[0].0 {
            let k = ease(((t - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0));
            let f = |a: f32, b: f32| a + (b - a) * k;
            m = (t, f(w[0].1, w[1].1), f(w[0].2, w[1].2), f(w[0].3, w[1].3));
        }
    }
    (m.1, m.2, m.3)
}

impl Show {
    pub fn open(e: &mut Engine, place: Place, t: f32, marks: &[(f32, f32, f32, f32)], jolt: f32) -> Show {
        let mut lk = look(match place {
            Place::City | Place::Alley => 0,
            Place::Garden => 1,
            Place::Arena => 3,
            Place::Dojo => 4,
        });
        lk.key_dir = vec3(-0.45, 0.8, 0.7);
        lk.depth = 30.0;
        match place {
            Place::City => {
                lk.key_i = 1.2;
                lk.horizon = [0.12, 0.03, 0.15];
                lk.top = [0.012, 0.014, 0.05];
            }
            Place::Alley => {
                lk.key_i = 0.55;
                lk.neon = [0.30, 0.16, 0.55];
                lk.horizon = [0.03, 0.02, 0.05];
                lk.top = [0.010, 0.010, 0.024];
            }
            Place::Garden => {
                lk.key = [0.72, 0.84, 1.0];
                lk.key_i = 1.0;
                lk.neon = [0.12, 0.42, 0.40];
                lk.horizon = [0.045, 0.085, 0.13];
                lk.top = [0.010, 0.022, 0.060];
            }
            Place::Arena => {
                lk.key_i = 1.1;
                lk.neon = [0.75, 0.22, 0.95];
                lk.horizon = [0.07, 0.022, 0.09];
                lk.top = [0.016, 0.010, 0.032];
            }
            Place::Dojo => {
                lk.key = [1.0, 0.80, 0.58];
                lk.key_i = 0.95;
                lk.neon = [0.95, 0.30, 0.06];
                lk.horizon = [0.10, 0.030, 0.020];
                lk.top = [0.035, 0.012, 0.012];
            }
        }
        let aspect = macroquad::prelude::screen_width() / macroquad::prelude::screen_height().max(1.0);
        let (x, h, w) = follow(marks, t);
        let fov = 0.46f32;
        // tall screens keep everyone in, with the stage in the upper half
        let w = if aspect < 1.0 { w * 0.96 } else { w };
        let d = (w * 0.5 / (aspect * (fov * 0.5).tan())).min(74.0);
        let (fov, d) = if aspect < 1.0 { let d2 = d.min(34.0); (2.0 * ((fov * 0.5).tan() * d / d2).atan(), d2) } else { (fov, d) };
        let shake = vec3((t * 71.0).sin(), (t * 93.0).cos(), 0.0) * 0.22 * jolt;
        let sway = vec3((t * 0.31).sin() * 0.35, (t * 0.23).cos() * 0.12, 0.0);
        let look_at = vec3(x, h, Z) + shake;
        let cam = Camera { eye: look_at + vec3(0.0, 1.1 + d * 0.045, d) + sway, at: look_at, up: Vec3::Y, fov, shift: Vec2::ZERO };
        let mut s = Scene::new(t, lk, cam);
        s.floor = true;
        s.bloom = 0.85;
        s.vignette = 1.1;
        let mut me = Show { s, lib: &e.lib, kit: &e.kit, props: &e.props, t, quality: e.quality };
        me.set(e, place);
        me
    }

    fn lib(&self) -> &'static Lib {
        // the library outlives the frame and is only read
        unsafe { &*self.lib }
    }
    fn kit(&self) -> &'static Kit {
        unsafe { &*self.kit }
    }
    fn props(&self) -> &'static Props {
        unsafe { &*self.props }
    }

    fn set(&mut self, e: &mut Engine, place: Place) {
        let (t, lib, props) = (self.t, self.lib(), self.props());
        let full = self.quality != Quality::Lite;
        let base = self.s.solid.len();
        match place {
            Place::City => {
                let land = e.land(0);
                self.s.solid.push(Item { mesh: land, w: tr(0.0, 21.0, -50.0) * sc(1.0, 1.0, 0.7), mat: Mat { shape: [0.0, 0.0, 0.0, 0.012], style: 5.0, ..Default::default() } });
                for (i, x) in [2.0f32, 11.0, 20.0, 29.0].into_iter().enumerate() {
                    self.s.put(lib.cyl, tr(x, 0.0, 9.5) * sc(0.13, 6.0, 0.13), Mat { tint: [0.05, 0.05, 0.09], rough: 0.4, metal: 0.6, ..Default::default() });
                    let c = if i % 2 == 0 { [1.0, 0.3, 0.9] } else { [0.2, 0.9, 1.0] };
                    self.s.put(lib.ball, tr(x, 6.2, 9.5) * sc(0.38, 0.38, 0.38), Mat { tint: c, glow: [c[0] * 2.2, c[1] * 2.2, c[2] * 2.2], style: 1.0, ..Default::default() });
                    self.s.sprite(GLOW, vec3(x, 6.2, 9.9), 4.2, c, 0.55);
                    if i % 2 == 0 {
                        self.s.light(vec3(x, 5.6, 11.0), 12.0, c, 1.3);
                    }
                }
                self.dust([0.9, 0.3, 1.0], 30);
            }
            Place::Alley => {
                for i in 0..5 {
                    for k in 0..2 {
                        self.s.put(props.bricks, tr(-3.0 + i as f32 * 8.0, k as f32 * 6.0, 8.5), Mat { rim: 0.35, ..Default::default() });
                    }
                }
                // crates, a bin and a pipe
                for (x, y, z, r, a) in [(1.4f32, 0.0f32, 10.6f32, 0.95f32, 0.2f32), (3.4, 0.0, 10.9, 0.85, -0.25), (2.3, 1.9, 10.7, 0.75, 0.5), (24.6, 0.0, 10.8, 1.0, -0.3), (26.9, 0.0, 10.6, 0.85, 0.3)] {
                    self.s.put(lib.box_, tr(x, y + r, z) * Mat4::from_rotation_y(a) * sc(r, r, r), Mat { tint: [0.26, 0.15, 0.07], rough: 0.8, rim: 0.4, ..Default::default() });
                }
                self.s.put(lib.cyl, tr(21.4, 0.0, 10.4) * sc(0.75, 2.0, 0.75), Mat { tint: [0.14, 0.18, 0.20], metal: 0.7, rough: 0.45, ..Default::default() });
                self.s.put(lib.cyl, tr(9.0, 0.0, 9.1) * sc(0.16, 12.0, 0.16), Mat { tint: [0.16, 0.12, 0.10], metal: 0.6, rough: 0.5, ..Default::default() });
                // one tired lamp, flickering now and then
                let on = if (t * 0.9).fract() < 0.06 && (t * 23.0).sin() > 0.0 { 0.35 } else { 1.0 };
                self.s.put(lib.cone, tr(14.0, 7.6, 10.4) * sc(0.95, 0.75, 0.95), Mat { tint: [0.08, 0.09, 0.10], metal: 0.6, ..Default::default() });
                self.s.put(lib.ball, tr(14.0, 7.55, 10.4) * sc(0.34, 0.34, 0.34), Mat { tint: [1.0, 0.8, 0.45], glow: [2.6 * on, 1.8 * on, 0.8 * on], style: 1.0, ..Default::default() });
                self.s.sprite(GLOW, vec3(14.0, 7.3, 11.0), 6.5, [1.0, 0.7, 0.35], 0.55 * on);
                self.s.light(vec3(14.0, 7.0, 14.5), 17.0, [1.0, 0.74, 0.42], 3.4 * on);
                // steam from a grating
                for i in 0..if full { 7 } else { 3 } {
                    let k = (t * 0.16 + i as f32 / 7.0).fract();
                    self.s.sprite(SMOKE, vec3(22.5 + (k * 5.0 + i as f32).sin() * 0.5, 0.3 + k * 5.5, 13.0), 1.0 + k * 2.4, [0.09, 0.08, 0.13], 0.35 * (1.0 - k) * (k * 6.0).min(1.0)).seed = hash(i);
                }
            }
            Place::Garden => {
                // the moon
                self.s.put(lib.ball, tr(33.0, 21.0, -40.0) * sc(4.2, 4.2, 4.2), Mat { tint: [1.0, 0.95, 0.82], glow: [1.5, 1.4, 1.1], style: 1.0, ..Default::default() });
                self.s.sprite(GLOW, vec3(33.0, 21.0, -38.0), 30.0, [0.55, 0.62, 0.75], 0.55);
                // a pagoda across the garden
                let wood = Mat { tint: [0.17, 0.045, 0.030], rough: 0.7, rim: 0.4, ..Default::default() };
                let roof = Mat { tint: [0.030, 0.075, 0.085], rough: 0.5, rim: 0.8, ..Default::default() };
                for k in 0..3 {
                    let r = 4.6 - k as f32 * 1.05;
                    let y = k as f32 * 3.5;
                    self.s.put(lib.box_, tr(4.0, y + 1.35, 0.5) * sc(r * 0.62, 1.35, r * 0.62), wood);
                    self.s.put(props.leaf, tr(4.0, y + 2.55, 0.5) * Mat4::from_rotation_y(PI / 4.0) * sc(r * 1.35, 2.0, r * 1.35), roof);
                    for x in [-0.33f32, 0.33] {
                        self.s.put(lib.slim, tr(4.0 + x * r, y + 1.3, 0.5 + r * 0.625) * sc(r * 0.16, 0.72, 0.03), Mat { tint: [1.0, 0.62, 0.25], glow: [1.5, 0.85, 0.30], style: 1.0, ..Default::default() });
                    }
                    self.s.sprite(GLOW, vec3(4.0, y + 1.4, 4.0), 5.0, [1.0, 0.5, 0.16], 0.24);
                }
                self.s.put(lib.cone, tr(4.0, 11.0, 0.5) * sc(0.22, 2.2, 0.22), Mat { tint: [1.0, 0.6, 0.12], metal: 1.0, rough: 0.25, ..Default::default() });
                // bamboo either side, and rocks in the sand
                for i in 0..if full { 13 } else { 7 } {
                    let x = if i % 2 == 0 { -1.5 + hash(i) * 5.0 } else { 23.5 + hash(i) * 7.0 };
                    let z = 7.5 + hash(i + 9) * 5.0;
                    let m = tr(x, 0.0, z) * Mat4::from_rotation_z((t * 0.9 + i as f32).sin() * 0.03) * Mat4::from_rotation_y(hash(i + 3) * PI) * Mat4::from_scale(Vec3::splat(3.0 + 1.6 * hash(i + 5)));
                    self.s.put(self.kit().grove[2], m, Mat { rough: 0.5, rim: 0.7, soft: 0.1, glow: [0.03, 0.18, 0.06], ..Default::default() });
                }
                for (x, z, r) in [(21.0f32, 11.5f32, 1.2f32), (23.0, 12.4, 0.75), (10.4, 9.0, 0.9)] {
                    self.s.put(lib.ball, tr(x, r * 0.25, z) * Mat4::from_rotation_y(x) * sc(r * 1.3, r * 0.8, r), Mat { tint: [0.10, 0.12, 0.13], rough: 0.85, rim: 0.7, ..Default::default() });
                }
                self.dust([0.9, 1.0, 0.35], 16);
                for i in 0..if full { 26 } else { 8 } {
                    let k = (t * 0.07 + hash(i)).fract();
                    let f = self.s.sprite(FLAKE, vec3(-2.0 + hash(i + 40) * 32.0 + (t * 0.8 + i as f32).sin(), 11.0 * (1.0 - k), 12.0 + hash(i + 70) * 9.0), 0.24, [0.95, 0.42, 0.58], 0.85);
                    f.turn = t * 1.4 + i as f32;
                }
            }
            Place::Arena => {
                // rows of fans, on their feet
                let (rows, n) = if full { (4, 17) } else { (2, 13) };
                for r in 0..rows {
                    for i in 0..n {
                        let id = r * 40 + i;
                        let x = -7.0 + (i as f32 + if r % 2 == 0 { 0.0 } else { 0.5 }) * 42.0 / n as f32;
                        let y = 0.6 + r as f32 * 1.35 + ((t * (4.0 + 2.0 * hash(id)) + id as f32).sin().max(0.0)) * 0.45;
                        let c = [[0.55, 0.10, 0.32], [0.12, 0.28, 0.60], [0.55, 0.34, 0.06], [0.22, 0.42, 0.20]][(id * 7 + r) % 4];
                        self.s.put(props.fan, tr(x, y + 0.6, 6.0 - r as f32 * 1.9) * Mat4::from_rotation_z((t * 3.0 + id as f32).sin() * 0.10) * sc(0.78, 0.78, 0.78), Mat { tint: c, glow: c, soft: 0.16, rough: 0.8, rim: 0.7, ..Default::default() });
                    }
                    self.s.put(lib.slim, tr(14.0, r as f32 * 1.35 - 0.7, 6.0 - r as f32 * 1.9) * sc(24.0, 1.0, 0.95), Mat { tint: [0.035, 0.025, 0.055], rough: 0.8, ..Default::default() });
                }
                // camera flashes in the crowd
                for i in 0..3 {
                    let id = (t * 5.0) as usize * 3 + i;
                    if hash(id) > 0.6 {
                        self.s.sprite(STAR, vec3(-2.0 + hash(id + 1) * 32.0, 1.5 + hash(id + 2) * 5.0, 6.8), 1.6 * (1.0 - (t * 5.0).fract()), [1.6, 1.6, 2.0], 1.0);
                    }
                }
                // the ring
                self.s.put(lib.slim, tr(14.0, 0.02, Z) * sc(12.6, 0.05, 3.4), Mat { tint: [0.07, 0.30, 0.46], glow: [0.02, 0.10, 0.16], soft: 0.3, rough: 0.7, ..Default::default() });
                for x in [1.2f32, 26.8] {
                    self.s.put(lib.cyl, tr(x, 0.0, 15.4) * sc(0.24, 3.6, 0.24), Mat { tint: [0.8, 0.10, 0.12], rough: 0.35, ..Default::default() });
                    self.s.put(lib.ball, tr(x, 3.7, 15.4) * sc(0.36, 0.36, 0.36), Mat { tint: [1.0, 0.62, 0.14], metal: 1.0, rough: 0.2, ..Default::default() });
                }
                for (k, y) in [1.25f32, 2.2, 3.15].into_iter().enumerate() {
                    let c = [[1.0, 0.2, 0.35], [0.95, 0.95, 1.0], [0.2, 0.6, 1.0]][k];
                    self.s.put(lib.slim, tr(14.0, y, 15.4) * sc(12.8, 0.055, 0.055), Mat { tint: c, glow: [c[0] * 0.8, c[1] * 0.8, c[2] * 0.8], soft: 0.5, ..Default::default() });
                }
                // the sign, and lights sweeping over it all
                self.sign(props.cup.clone(), vec3(17.0, 9.0, 5.0), 1.9, [0.30, 0.17, 0.02], [1.7, 0.95, 0.12]);
                for i in 0..5 {
                    let x = 14.0 + (i as f32 - 2.0) * 7.0;
                    let a = (t * 0.7 + i as f32 * 1.3).sin();
                    let c = [[1.0, 0.35, 0.85], [0.35, 0.75, 1.0], [1.0, 0.85, 0.45]][i % 3];
                    self.s.sprite(GLOW, vec3(x, 12.4, 5.0), 2.6, c, 0.95);
                    let f = self.s.sprite(GLOW, vec3(x + a * 2.6, 7.6, 5.4), 11.0, c, 0.16);
                    f.width = 0.30;
                    f.turn = a * 0.5;
                    if i % 2 == 0 {
                        self.s.light(vec3(x + a * 4.0, 6.5, Z + 1.0), 13.0, c, 1.5);
                    }
                }
            }
            Place::Dojo => {
                let red = Mat { tint: [0.40, 0.035, 0.022], rough: 0.32, rim: 0.6, ..Default::default() };
                let dark = Mat { tint: [0.085, 0.036, 0.020], rough: 0.6, rim: 0.4, ..Default::default() };
                // paper walls glowing from behind, between lacquered pillars
                for i in 0..6 {
                    let x = -3.5 + i as f32 * 7.0;
                    self.s.put(lib.cyl, tr(x, 0.0, 8.6) * sc(0.48, 13.0, 0.48), red);
                    self.s.put(lib.cyl, tr(x, 0.0, 8.6) * sc(0.66, 0.6, 0.66), Mat { tint: [0.9, 0.55, 0.14], metal: 1.0, rough: 0.3, ..Default::default() });
                    let c = x + 3.5;
                    self.s.put(lib.slim, tr(c, 4.2, 7.6) * sc(3.0, 3.6, 0.05), Mat { tint: [0.85, 0.42, 0.18], glow: [0.34, 0.13, 0.045], soft: 1.0, rough: 0.9, ..Default::default() });
                    for k in 0..4 {
                        self.s.put(lib.slim, tr(c - 3.0 + 2.0 * k as f32, 4.2, 7.72) * sc(0.07, 3.6, 0.07), dark);
                    }
                    for k in 0..4 {
                        self.s.put(lib.slim, tr(c, 0.6 + 2.4 * k as f32, 7.72) * sc(3.0, 0.07, 0.07), dark);
                    }
                }
                self.s.put(lib.slim, tr(14.0, 8.4, 8.4) * sc(22.0, 0.45, 0.5), red);
                self.sign(props.dojo.clone(), vec3(14.0, 10.1, 9.6), 1.35, [0.24, 0.08, 0.01], [1.9, 0.62, 0.08]);
                for i in 0..5 {
                    let x = 2.0 + i as f32 * 6.0;
                    let a = (t * 1.1 + i as f32).sin() * 0.05;
                    let m = tr(x, 13.5, 12.0) * Mat4::from_rotation_z(a) * tr(0.0, -5.4, 0.0);
                    self.s.put(props.lamp, m * sc(0.85, 0.85, 0.85), Mat { tint: [1.0, 0.20, 0.06], glow: [1.8, 0.44, 0.10], soft: 0.9, rough: 0.8, ..Default::default() });
                    self.s.put(lib.cyl, m * tr(0.0, 0.9, 0.0) * sc(0.03, 5.0, 0.03), dark);
                    let c = m.transform_point3(Vec3::ZERO);
                    self.s.sprite(GLOW, c + Vec3::Z, 4.6, [1.0, 0.36, 0.09], 0.42);
                    if i % 2 == 0 {
                        self.s.light(c + vec3(0.0, -1.4, 3.0), 13.0, [1.0, 0.46, 0.16], 1.9);
                    }
                }
                self.dust([1.0, 0.45, 0.12], 26);
            }
        }
        self.s.outside = (base, self.s.solid.len());
    }

    fn sign(&mut self, ids: Vec<MeshId>, p: Vec3, size: f32, tint: [f32; 3], glow: [f32; 3]) {
        for id in ids {
            self.s.put(id, Mat4::from_translation(p) * Mat4::from_rotation_x(PI / 2.0 - 0.04) * Mat4::from_scale(Vec3::splat(size)), Mat { tint, glow, style: 6.0, ..Default::default() });
        }
    }

    fn dust(&mut self, c: [f32; 3], n: usize) {
        let n = if self.quality == Quality::Lite { n / 3 } else { n };
        for i in 0..n {
            let q = vec3(-4.0 + hash(i) * 36.0 + (self.t * 0.3 + hash(i + 50) * TAU).sin(), (hash(i + 100) * 9.0 + self.t * 0.16).rem_euclid(9.0), 9.0 + hash(i + 150) * 13.0);
            self.s.sprite(GLOW, q, 0.08 + hash(i + 200) * 0.10, c, 0.8 * (0.5 + 0.5 * (self.t * 2.0 + i as f32).sin()));
        }
    }

    pub fn hero(&mut self, x: f32, y: f32, face: Dir, mouth: f32, spin: f32, belt: usize) {
        let mut p = Pose::new(at(x, y + R) + Vec3::Y * 0.02, R, chars::yaw_for(face));
        p.lean = -0.08;
        // a turn in the plane of the picture goes round the middle, not the feet
        let base = self.s.solid.len();
        let lib = self.lib();
        chars::hero(&mut self.s, lib, &p, mouth, belt, self.t);
        if spin != 0.0 {
            let c = p.at + Vec3::Y * R;
            let turn = Mat4::from_translation(c) * Mat4::from_rotation_z(-spin) * Mat4::from_translation(-c);
            self.s.solid[base..].iter_mut().for_each(|i| i.w = turn * i.w);
        }
        self.s.light(p.at + vec3(0.0, 2.6, 2.0), 7.0, chars::MINT, 1.0);
        self.s.feet.push([p.at.x, Z, p.at.y.max(0.0), R * 1.1]);
    }

    pub fn gang(&mut self, i: usize, x: f32, y: f32, face: Dir, k: f32, reg: Regalia) {
        let r = R * 0.98 * k;
        let mut p = Pose::new(at(x, y + R), r, chars::yaw_for(face));
        p.at.y = p.at.y.max(0.0);
        p.lean = -0.05;
        p.squash = 0.03 * (self.t * 5.0 + i as f32 * 1.7).sin();
        let look = if face == Dir::Left { vec2(-1.0, 0.0) } else { vec2(1.0, 0.0) };
        let lib = self.lib();
        chars::chaser(&mut self.s, lib, &p, i, Mood::Hunting, look, reg, self.t);
        self.s.light(p.at + vec3(0.0, 2.0, 1.8), 6.0, chars::gang_rgb(i), 1.2);
        self.s.feet.push([p.at.x, Z, p.at.y, r * 1.15]);
    }

    pub fn master(&mut self, x: f32, y: f32, left: bool, staff: f32) {
        let mut p = Pose::new(at(x, y + 1.0), 1.12, if left { PI + 0.42 } else { -0.42 });
        p.at.y = p.at.y.max(0.0);
        let spinning = staff > 0.6;
        let lib = self.lib();
        chars::master(&mut self.s, lib, &p, !spinning, self.t);
        if spinning {
            // the staff, whirling in front
            let f = if left { -1.0 } else { 1.0 };
            let c = p.at + vec3(f * 1.7, 1.35, 1.0);
            self.s.put(self.lib().staff, Mat4::from_translation(c) * Mat4::from_rotation_z(-staff * f) * tr(0.0, -1.35, 0.0) * sc(1.12, 1.12, 1.12), Mat { rough: 0.8, rim: 0.4, ..Default::default() });
            self.s.sprite(RING, c, 3.2, [0.4, 1.4, 0.6], 0.35);
        }
        self.s.light(p.at + vec3(0.0, 2.6, 2.0), 6.5, [0.45, 1.0, 0.45], 0.9);
        self.s.feet.push([p.at.x, Z, p.at.y, 1.4]);
    }

    pub fn stars(&mut self, x: f32, y: f32) {
        for k in 0..4 {
            let a = self.t * 4.4 + k as f32 * TAU / 4.0;
            self.s.put(self.lib().star5, Mat4::from_translation(at(x, y - 1.75) + vec3(a.cos() * 1.05, (a * 2.0).sin() * 0.08, a.sin() * 0.75)) * Mat4::from_rotation_y(-a) * Mat4::from_scale(Vec3::splat(0.24)), Mat { tint: [1.0, 0.78, 0.12], glow: [1.0, 0.65, 0.08], soft: 0.5, metal: 0.4, ..Default::default() });
        }
    }

    pub fn puff(&mut self, x: f32, y: f32, k: f32) {
        if k <= 0.0 || k >= 1.0 {
            return;
        }
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let q = at(x, y) + vec3(a.cos() * k.sqrt() * 2.6, a.sin().abs() * k * 1.5, a.sin() * 1.2 + 0.6);
            self.s.sprite(SMOKE, q, 1.0 + k * 1.3, [0.34, 0.34, 0.42], 0.75 * (1.0 - k)).seed = hash(i);
        }
        self.s.sprite(RING, at(x, 23.9), 1.0 + k * 6.0, [0.7, 0.75, 1.0], (1.0 - k) * 0.7);
    }

    pub fn burst(&mut self, x: f32, y: f32, k: f32, c: [f32; 3]) {
        if k <= 0.0 || k >= 1.0 {
            return;
        }
        let p = at(x, y) + Vec3::Z * 1.2;
        let hot = [c[0] * 2.4 + 0.4, c[1] * 2.4 + 0.4, c[2] * 2.4 + 0.4];
        self.s.sprite(GLOW, p, 3.0 + 6.0 * k, c, (1.0 - k) * 1.1);
        self.s.sprite(RING, p, 1.0 + 7.0 * k.sqrt(), hot, 1.0 - k);
        self.s.sprite(STAR, p, 5.0 * (1.0 - k), hot, 1.0 - k).turn = 0.4;
        for i in 0..22 {
            let a = i as f32 / 22.0 * TAU + hash(i);
            let r = (1.0 + 4.4 * hash(i + 9)) * k.sqrt();
            let f = self.s.sprite(SPARK, p + vec3(a.cos() * r, a.sin() * r - k * k * 1.5, hash(i + 5) * 0.8), 0.26 * (1.0 - k * 0.6), hot, 1.0 - k);
            f.width = 2.4;
            f.turn = a;
        }
        self.s.light(p + Vec3::Z, 14.0, c, 6.0 * (1.0 - k));
        self.s.flash = self.s.flash.max((1.0 - k * 4.0).max(0.0) * 0.35);
        self.s.pulse = self.s.pulse.max(1.0 - k);
    }

    pub fn aura(&mut self, x: f32, y: f32, c: [f32; 3], k: f32) {
        if k <= 0.0 {
            return;
        }
        let p = at(x, y);
        self.s.sprite(GLOW, p - Vec3::Z, 7.0 + (self.t * 6.0).sin() * 0.5, c, 0.75 * k);
        for i in 0..14 {
            let q = (self.t * 0.8 + hash(i)).fract();
            let a = hash(i + 20) * TAU;
            self.s.sprite(SPARK, p + vec3(a.cos() * 1.7, -1.2 + q * 4.0, a.sin()), 0.16, [c[0] * 2.0, c[1] * 2.0, c[2] * 2.0], k * (1.0 - q));
        }
        let q = (self.t * 1.4).fract();
        self.s.sprite(RING, vec3(p.x, 0.12, Z), 1.5 + q * 5.0, c, k * (1.0 - q));
        self.s.light(p + vec3(0.0, 1.5, 2.0), 10.0, c, 2.6 * k);
    }

    /// Fire dying away (or burning) round a character.
    pub fn blaze(&mut self, x: f32, y: f32, k: f32) {
        if k <= 0.0 {
            return;
        }
        let p = at(x, y);
        for i in 0..7 {
            let a = i as f32 * TAU / 7.0 + 0.4;
            let f = self.s.sprite(FLAME, p + vec3(a.cos() * 1.35, -0.35 + 0.5 * k, a.sin() * 1.1), 2.1 * k, [2.4, 0.6, 0.07], 0.85 * k);
            f.seed = hash(i);
            f.width = 0.6;
        }
        self.s.light(p + vec3(0.0, 1.5, 2.0), 10.0, [1.0, 0.36, 0.06], 3.4 * k);
    }

    pub fn trophy(&mut self, x: f32, y: f32) {
        let p = at(x, y) - Vec3::Y * 0.9;
        let lib = self.lib();
        chars::trophy(&mut self.s, lib, p, 1.05, self.t * 0.9);
        self.s.sprite(GLOW, p + Vec3::Y, 6.0, [1.0, 0.72, 0.22], 0.45);
        for i in 0..5 {
            let k = (self.t * 0.8 + i as f32 * 0.2).fract();
            self.s.sprite(STAR, p + vec3((hash(i) - 0.5) * 2.4, hash(i + 9) * 2.2, 0.9), 0.9 * (k * PI).sin(), [2.0, 1.6, 0.7], 1.0);
        }
        self.s.light(p + vec3(0.0, 1.5, 2.0), 8.0, [1.0, 0.75, 0.3], 1.8);
    }

    pub fn confetti(&mut self, since: f32) {
        if since < 0.0 {
            return;
        }
        for i in 0..if self.quality == Quality::Lite { 50 } else { 130 } {
            let y = 14.0 + hash(i) * 14.0 - since * (2.2 + 2.6 * hash(i + 300));
            if y < 0.05 && since > 7.0 {
                continue;
            }
            let c = [[1.0, 0.25, 0.40], [0.2, 1.0, 0.7], [1.0, 0.80, 0.15], [0.45, 0.50, 1.0]][i % 4];
            let q = vec3(-2.0 + hash(i + 100) * 32.0 + (since * 2.0 + i as f32).sin() * 0.5, y.max(0.06), 11.0 + hash(i + 200) * 13.0);
            let f = self.s.sprite(FLAKE, q, 0.30, c, 1.0);
            f.turn = since * (3.0 + hash(i) * 4.0) + i as f32;
            f.width = 0.4 + 0.6 * (since * 6.0 + i as f32).sin().abs();
        }
    }

    pub fn lantern(&mut self, x: f32, y: f32, polish: f32) {
        let lib = self.lib();
        let p = at(x, y);
        let wood = Mat { tint: [0.13, 0.05, 0.025], rough: 0.6, ..Default::default() };
        self.s.put(lib.cyl, tr(p.x, 0.0, Z) * sc(0.24, p.y - 1.0, 0.24), wood);
        self.s.put(self.props().lamp, Mat4::from_translation(p) * sc(0.98, 0.98, 0.98), Mat { tint: [1.0, 0.36, 0.08], glow: [1.7, 0.62, 0.14], soft: 0.9, rough: 0.35, ..Default::default() });
        self.s.sprite(GLOW, p + Vec3::Z, 6.0 + (self.t * 3.0).sin(), [1.0, 0.48, 0.14], 0.5);
        self.s.light(p + vec3(-0.6, 0.6, 2.2), 10.0, [1.0, 0.55, 0.2], 2.6);
        // the cloth, going round and round
        let c = p + vec3(-0.35 + polish.cos() * 0.7, polish.sin() * 0.7, 1.0);
        self.s.put(lib.box_, Mat4::from_translation(c) * Mat4::from_rotation_z(polish) * sc(0.34, 0.27, 0.10), Mat { tint: [0.95, 0.97, 1.0], rough: 0.9, rim: 0.8, ..Default::default() });
        let k = (self.t * 2.0).fract();
        self.s.sprite(STAR, p + vec3(0.7, 0.8, 1.1), 1.5 * (k * PI).sin(), [2.0, 1.9, 1.5], 0.9).turn = k;
    }

    pub fn rake(&mut self, x: f32, fx: f32) {
        let lib = self.lib();
        for row in 0..4 {
            for i in 0..if self.quality == Quality::Lite { 22 } else { 44 } {
                let q = i as f32 * 28.0 / 44.0;
                let z = Z + 1.5 + row as f32 * 0.75 + (q * 1.6 + row as f32).sin() * 0.2;
                self.s.put(lib.slim, tr(q, 0.05, z) * Mat4::from_rotation_y(-(q * 1.6 + row as f32).cos() * 0.3) * sc(0.34, 0.05, 0.07), Mat { tint: [0.62, 0.54, 0.36], glow: [0.10, 0.09, 0.06], soft: 0.4, rough: 0.95, ..Default::default() });
            }
        }
        let wood = Mat { tint: [0.36, 0.18, 0.07], rough: 0.7, ..Default::default() };
        let (a, b) = (vec3(x + fx * 0.9, 1.5, Z + 0.8), vec3(x + fx * 2.7, 0.18, Z + 2.2));
        self.beam(a, b, 0.09, wood);
        self.s.put(lib.box_, Mat4::from_translation(b) * sc(0.14, 0.12, 0.75), wood);
        for i in 0..4 {
            let k = (self.t * 2.4 + i as f32 * 0.25).fract();
            self.s.sprite(SMOKE, b + vec3(-fx * k * 1.2, 0.15 + k * 0.5, 0.0), 0.5 + k * 0.6, [0.5, 0.45, 0.32], 0.35 * (1.0 - k)).seed = hash(i);
        }
    }

    fn beam(&mut self, a: Vec3, b: Vec3, r: f32, m: Mat) {
        let d = b - a;
        let q = macroquad::prelude::Quat::from_rotation_arc(Vec3::Y, d.normalize());
        self.s.put(self.lib().cyl, Mat4::from_translation(a) * Mat4::from_quat(q) * sc(r, d.length(), r), m);
    }

    pub fn post(&mut self, x: f32, top: f32) {
        let h = 24.0 - top;
        self.s.put(self.lib().cyl, tr(x, 0.0, Z) * sc(0.42, h, 0.42), Mat { tint: [0.30, 0.15, 0.06], rough: 0.75, ..Default::default() });
        self.s.put(self.lib().cyl, tr(x, h - 0.16, Z) * sc(0.52, 0.16, 0.52), Mat { tint: [0.55, 0.32, 0.14], rough: 0.7, ..Default::default() });
    }

    pub fn block(&mut self, x: f32, y: f32, k: f32) {
        if k <= 0.0 || k >= 1.0 {
            return;
        }
        let p = at(x, y) + Vec3::Z * 0.9;
        self.s.sprite(RING, p, 1.4 + k * 3.4, [0.5, 1.9, 1.4], 1.0 - k);
        self.s.sprite(STAR, p, 3.4 * (1.0 - k), [1.2, 2.2, 1.8], 1.0);
        self.s.light(p + Vec3::Z, 8.0, [0.4, 1.0, 0.8], 3.0 * (1.0 - k));
    }

    pub fn close(self, e: &mut Engine) {
        e.render(&self.s);
    }
}
