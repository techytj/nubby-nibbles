//! Characters on flat art (menus, lives), and the title scene.

use super::chars::{self, Mood, Pose, Regalia};
use super::world::{ease, look};
use super::*;
use crate::game::Dir;
use std::f32::consts::{PI, TAU};

/// Even studio light for a character on its own.
fn studio() -> Look {
    let mut k = look(0);
    k.top = [0.10, 0.12, 0.20];
    k.horizon = [0.11, 0.08, 0.18];
    k.ground = [0.05, 0.04, 0.09];
    k.neon = [0.30, 0.35, 0.75];
    k.key_dir = vec3(-0.45, 0.85, 0.75);
    k.key_i = 1.35;
    k
}

fn sitter(height: f32) -> Scene {
    let at = vec3(0.0, height, 0.0);
    // (how much of the picture one unit takes up is fixed: 3.6 units across)
    let fov = 0.24f32;
    let d = 1.8 / (fov * 0.5).tan();
    let cam = Camera { eye: at + vec3(0.0, d * 0.13, d * 0.99), at, up: Vec3::Y, fov, shift: Vec2::ZERO };
    let mut s = Scene::new(now(), studio(), cam);
    s.expo = 1.05;
    s
}

const SPAN: f32 = 3.6;

pub fn hero(e: &mut Engine, c: Vec2, r: f32, face: Dir, mouth: f32, spin: f32) {
    let mut s = sitter(1.0);
    let mut p = Pose::new(Vec3::ZERO, 1.0, chars::yaw_for(face));
    p.lean = -0.10;
    let lib = &e.lib as *const chars::Lib;
    let belt = crate::render::HERO_BELT.load(std::sync::atomic::Ordering::Relaxed);
    // the library is only read; the borrow is split by hand from the sheet it's drawn on
    chars::hero(&mut s, unsafe { &*lib }, &p, mouth, belt, now());
    if spin != 0.0 {
        let turn = Mat4::from_translation(vec3(0.0, 1.0, 0.0)) * Mat4::from_rotation_z(-spin) * Mat4::from_translation(vec3(0.0, -1.0, 0.0));
        s.solid.iter_mut().for_each(|i| i.w = turn * i.w);
    }
    e.portrait(&s, c, r * SPAN, 1.0);
}

pub fn chaser(e: &mut Engine, c: Vec2, r: f32, who: usize, mood: Mood, dir: Dir, reg: Regalia, t: f32) {
    let mut s = sitter(1.02);
    let mut p = Pose::new(Vec3::ZERO, 1.0, if matches!(dir, Dir::Down | Dir::None) { -PI / 2.0 } else { chars::yaw_for(dir) - if dir == Dir::Right { 0.35 } else if dir == Dir::Left { -0.35 } else { 0.0 } });
    p.lean = -0.06;
    let look = match dir {
        Dir::Up => vec2(0.0, -1.0),
        Dir::Left => vec2(-1.0, 0.0),
        Dir::Right => vec2(1.0, 0.0),
        _ => vec2(0.0, 1.0),
    };
    let lib = &e.lib as *const chars::Lib;
    chars::chaser(&mut s, unsafe { &*lib }, &p, who, mood, look, reg, t);
    e.portrait(&s, c, r * SPAN, 1.0);
}

pub fn shield(e: &mut Engine, c: Vec2, r: f32, k: f32, hit: bool, t: f32) {
    let mut s = sitter(1.0);
    let lib = &e.lib as *const chars::Lib;
    chars::shield(&mut s, unsafe { &*lib }, vec3(0.0, 1.0, 0.0), 1.0, k, hit, t);
    e.portrait(&s, c, r * SPAN, 1.0);
}

pub fn belt(e: &mut Engine, c: Vec2, r: f32, kind: usize, t: f32) {
    let mut s = sitter(1.0);
    let lib = &e.lib as *const chars::Lib;
    chars::belt(&mut s, unsafe { &*lib }, Vec3::ZERO, 1.25, kind, t);
    e.portrait(&s, c, r * SPAN, 1.0);
}

pub fn star(e: &mut Engine, c: Vec2, r: f32, t: f32, dim: f32) {
    let mut s = sitter(0.0);
    s.put(e.lib.star, Mat4::from_rotation_y(0.35) * Mat4::from_rotation_z(t * 2.5) * Mat4::from_scale(Vec3::splat(1.35)), Mat { metal: 0.9, rough: 0.25, rim: 0.8, ..Default::default() });
    e.portrait(&s, c, r * SPAN, dim);
}

pub fn gift(e: &mut Engine, c: Vec2, r: f32, k: crate::levels::Gift, t: f32) {
    let mut s = sitter(0.0);
    let (lib, kit) = (&e.lib as *const chars::Lib, &e.kit as *const tricks::Kit);
    tricks::gift(&mut s, unsafe { &*lib }, unsafe { &*kit }, k, Vec3::ZERO, 1.0, t);
    e.portrait(&s, c, r * SPAN, 1.0);
}

pub fn master(e: &mut Engine, c: Vec2, r: f32, left: bool) {
    let mut s = sitter(0.9);
    let lib = &e.lib as *const chars::Lib;
    chars::master(&mut s, unsafe { &*lib }, &Pose::new(Vec3::ZERO, 1.0, if left { PI + 0.45 } else { -0.45 }), true, now());
    e.portrait(&s, c, r * SPAN, 1.0);
}

/// Where the title's pieces go on this screen.
pub fn title_wide() -> bool {
    macroquad::prelude::screen_width() > macroquad::prelude::screen_height() * 1.2
}

/// Developer aid (`--art icon`): Nubby on a dark stage, about to eat, for the app icon.
/// `--art banner` is the title's stage with nothing on it but the name.
pub fn portrait(e: &mut Engine) {
    let mut lk = look(0);
    lk.key_dir = vec3(-0.35, 0.80, 0.75);
    lk.key_i = 1.55;
    lk.horizon = [0.075, 0.022, 0.150];
    lk.top = [0.010, 0.010, 0.045];
    lk.depth = 40.0;
    let o = vec3(14.0, 0.0, 15.5);
    let cam = Camera { eye: o + vec3(0.06, 4.3, 9.0), at: o + vec3(0.06, 1.18, 0.0), up: Vec3::Y, fov: 0.405, shift: Vec2::ZERO };
    let mut s = Scene::new(1.0, lk, cam);
    s.floor = true;
    s.bloom = 0.9;
    let lib = &e.lib as *const chars::Lib;
    let lib = unsafe { &*lib };
    let p = Pose::new(o + vec3(-0.02, 0.10, 0.0), 1.16, -0.42);
    chars::hero(&mut s, lib, &p, 0.56, 2, 1.0);
    s.light(o + vec3(-1.8, 2.6, -1.6), 7.0, [0.85, 0.25, 1.0], 3.2);
    s.light(o + vec3(2.2, 1.0, 1.6), 6.0, [1.0, 0.75, 0.40], 1.6);
    s.feet.push([p.at.x, p.at.z, p.at.y, 1.4]);
    s.dots.push([o.x + 1.50, 0.80, o.z + 0.78, 1.0]);
    s.dot_size = 0.19;
    e.render(&s);
}

/// Where the title's menu starts on a tall screen: at the foot, within reach of a thumb.
pub fn tall_menu(ts: f32) -> f32 {
    macroquad::prelude::screen_height() - 30.0 * ts
}

/// The title: Nubby in front, the gang waiting in the wings, the city beyond, and the
/// game's name in neon. `blur` puts it out of focus behind other menus; `sweep` 1..0
/// flies the camera in as the game opens.
pub fn title(e: &mut Engine, t: f32, blur: f32, logo: bool, sweep: f32) {
    let (banner, sweep) = (sweep < 0.0, sweep.max(0.0));
    let (sw, sh) = (macroquad::prelude::screen_width(), macroquad::prelude::screen_height().max(1.0));
    let aspect = sw / sh;
    let wide = title_wide();
    let mut lk = look(0);
    lk.key_dir = vec3(-0.5, 0.75, 0.62);
    lk.key_i = 1.25;
    lk.horizon = [0.115, 0.030, 0.150];
    lk.top = [0.012, 0.014, 0.050];
    lk.depth = 30.0;
    // the floor is centred on the maze's middle
    let o = vec3(14.0, 0.0, 15.5);
    let drift = vec3((t * 0.17).sin() * 0.55, (t * 0.23).sin() * 0.12, 0.0);
    let (eye, at, fov) = if wide { (vec3(0.0, 2.7, 15.0), vec3(0.0, 3.0, 0.0), 0.50) } else { (vec3(0.0, 3.6, 21.0), vec3(0.0, 1.5, 0.0), (0.50 / aspect.min(1.0)).min(0.95)) };
    let sw3 = sweep * sweep;
    let fly = vec3(-13.0 * sw3, 9.0 * sw3 + 1.0 * (sweep * PI).sin(), 10.0 * sw3);
    let mut cam = Camera { eye: o + eye + drift + fly, at: o + at + drift * 0.3, up: Vec3::Y, fov, shift: Vec2::ZERO };
    // tall screens: the name on top, then Nubby and the gang, then the menu, each with its
    // own share of the height whatever the shape
    let (mut hr, mut hz, mut spread) = if wide { (1.42, 2.6, 1.0) } else { (1.30, 8.4, 1.0) };
    let mut sign = if wide { (-3.30, 5.45, 0.88) } else { (0.0, 8.7, 1.4) };
    if !wide && logo {
        let ts = (sw / crate::render::COLS).min(sh / crate::render::ROWS);
        let still = Camera { eye: o + eye, at: o + at, ..cam };
        let see = |c: &Camera, p: Vec3| {
            let q = c.vp(aspect) * p.extend(1.0);
            (q.y / q.w, 1.0 / (q.w * (fov * 0.5).tan()))
        };
        let (top, menu) = (sh * 0.075, tall_menu(ts) + 12.6 * ts);
        let cap = (sw * 0.86 / e.logo_w).min((menu - top) * 0.40 / 2.24);
        let under = top + cap * 2.24;
        let (mid, big) = ((under + menu) * 0.5 + (menu - under) * 0.03, ((menu - under) * 0.36).min(sw * 0.19));
        hz = 8.4;
        for _ in 0..3 {
            hr = big * 2.0 / sh / see(&still, o + vec3(0.0, hr, hz)).1;
        }
        spread = hr / 1.30;
        cam.shift.y = 1.0 - 2.0 * mid / sh - see(&still, o + vec3(0.0, hr, hz)).0;
        let at = |y: f32| see(&still, o + vec3(0.0, y, 0.0)).0 + cam.shift.y;
        let want = 1.0 - 2.0 * (top + cap * 1.12) / sh;
        let mut y = 6.0;
        for _ in 0..8 {
            y += (want - at(y)) / (at(y + 0.5) - at(y)) * 0.5;
        }
        sign = (0.0, y, cap * 2.0 / sh / see(&still, o + vec3(0.0, y, 0.0)).1);
    }
    if banner {
        // the TV banner: the name has to read from across the room
        sign = (-2.62, 4.02, 1.22);
    }
    let cam = cam;
    let mut s = Scene::new(t, lk, cam);
    s.floor = true;
    s.blur = blur;
    s.fade = 1.0 - 0.45 * blur;
    s.bloom = 0.85;
    let lib = &e.lib as *const chars::Lib;
    let lib = unsafe { &*lib };

    // Nubby, chomping and hopping on the spot
    let hx = if wide { 3.15 } else { 0.0 };
    let r = hr;
    let beat = (t * 2.0).rem_euclid(4.0);
    let hop = if beat < 1.0 { (beat * PI).sin() } else { 0.0 };
    let mut p = Pose::new(o + vec3(hx, hop * 0.55, hz), r, -0.95 + (t * 0.5).sin() * 0.16);
    if wide {
        p.yaw = PI + 0.95 + (t * 0.5).sin() * 0.16;
    }
    p.squash = if beat < 1.0 { -0.05 * hop } else { 0.05 * (1.0 - (beat - 1.0) * 4.0).max(0.0) };
    chars::hero(&mut s, lib, &p, 0.35 + 0.35 * (t * 5.0).sin().max(-0.4), 5, t);
    s.light(p.at + vec3(-0.6, 3.0, 1.5), 9.0, chars::MINT, 1.3);
    s.feet.push([p.at.x, p.at.z, p.at.y, r * 1.15]);

    // the gang, sneaking back and forth behind him
    for i in 0..4 {
        let (x, z) = if wide { ([0.35, 1.75, 5.35, 6.75][i], [-1.2, -3.6, -3.8, -1.0][i]) } else { ([-3.3, -1.45, 1.45, 3.3][i] * spread, 3.4 - (i as f32 - 1.5).abs() * -0.6) };
        let sway = (t * 0.6 + i as f32 * 1.7).sin();
        let mut q = Pose::new(o + vec3(x + sway * 0.35, 0.0, z), if wide { 1.18 } else { spread }, -PI / 2.0 + sway * 0.4 + if x > hx { -0.35 } else { 0.35 });
        q.lean = 0.0;
        chars::chaser(&mut s, lib, &q, i, Mood::Hunting, vec2((hx - x).signum() * 0.5, 0.8), Regalia::None, t);
        s.light(q.at + vec3(0.0, 1.6, 1.2), 5.5, chars::gang_rgb(i), 1.5);
        s.feet.push([q.at.x, q.at.z, 0.1, 1.4]);
    }
    // pills and pearls rolling by
    for i in 0..9 {
        let q = (i as f32 / 9.0 + t * 0.018).fract();
        s.dots.push([o.x - 13.0 + q * 26.0, 0.42, o.z + if wide { 5.4 } else { 11.6 }, 1.0]);
    }
    s.dot_size = 0.15;

    if logo {
        // two words, hung in the air and tilted like a sign
        let k = if sweep > 0.0 { ease((0.75 - sweep) * 2.2) } else { 1.0 };
        let ((lx, ly, size), lz) = (sign, 0.0);
        for (w, c, g) in [(0usize, [0.03, 0.16, 0.13], [0.16, 1.05, 0.72]), (1, [0.20, 0.11, 0.01], [1.25, 0.66, 0.05])] {
            let dy = if w == 0 { 0.62 } else { -0.62 };
            let m = Mat4::from_translation(o + vec3(lx, ly + dy * size + (t * 0.9 + w as f32).sin() * 0.05 + (1.0 - k) * 8.0, lz))
                * Mat4::from_rotation_y(if wide { 0.17 } else { 0.0 } + (t * 0.35).sin() * 0.05)
                * Mat4::from_rotation_x(PI / 2.0 - 0.06)
                * Mat4::from_scale(vec3(size, size, size));
            for id in &e.logo[w] {
                s.put(*id, m, Mat { tint: c, glow: g, style: 6.0, ..Default::default() });
            }
        }
        s.light(o + vec3(lx, ly - 1.0, 2.4), 9.0, [0.5, 1.0, 0.6], 0.8);
    }

    // the skyline: the same towers, stood up behind the stage
    let land = e.land(0);
    let base = s.solid.len();
    let m = Mat4::from_translation(vec3(0.0, 21.0, -46.0)) * Mat4::from_scale(vec3(1.0, 1.0, 0.7));
    s.solid.push(Item { mesh: land, w: m, mat: Mat { shape: [0.0, 0.0, 0.0, 0.012], style: 5.0, ..Default::default() } });
    s.outside = (base, s.solid.len());
    for i in 0..46 {
        let h = |k: usize| {
            let x = ((i * 7 + k) as f32 * 12.9898).sin() * 43758.547;
            x - x.floor()
        };
        let q = vec3(o.x + (h(1) - 0.5) * 26.0 + (t * 0.3 + h(2) * TAU).sin(), (h(3) * 9.0 + t * 0.16).rem_euclid(9.0), o.z + (h(4) - 0.4) * 16.0);
        s.sprite(GLOW, q, 0.05 + h(5) * 0.07, if i % 2 == 0 { lk.neon } else { lk.accent }, 0.8);
    }
    e.render(&s);
}
