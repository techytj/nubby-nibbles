//! "The Way of Nubby" — an original underdog martial-arts story told in
//! five short animated acts between Classic-mode levels (after 1-2, then
//! after each of the first four bosses), and a
//! finale after the final boss is beaten.

use crate::font;
use crate::game::{ghost_rgb, Dir};
use crate::render::{self, glow, gradient_rect, GhostLook, View};
use macroquad::prelude::*;
use crate::gfx::chars::Regalia;
use crate::gfx::play::{Place, Show};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

/// (shown after level, title, length in seconds)
pub const ACTS: [(u32, &str, f32); 5] = [
    (2, "THE NEW KID", 12.0),
    (5, "THE OLD MASTER", 13.0),
    (10, "TRAINING", 14.0),
    (15, "THE TOURNAMENT", 13.0),
    (20, "THE FINAL ROUND", 14.0),
];

pub fn act_after(level: u32) -> Option<u8> {
    ACTS.iter().position(|a| a.0 == level).map(|i| i as u8)
}

pub fn duration(act: u8) -> f32 {
    ACTS[act as usize % ACTS.len()].2
}

/// Moments where a hit / whoosh / fanfare sound plays: (time, kind) with
/// kind 0 = hit, 1 = whoosh, 2 = fanfare.
pub fn cues(act: u8) -> &'static [(f32, u8)] {
    match act {
        0 => &[(5.4, 0), (3.0, 1)],
        1 => &[(4.4, 1), (6.6, 0), (6.9, 0)],
        2 => &[(11.6, 1), (12.3, 1), (13.0, 1)],
        3 => &[(1.5, 0), (3.0, 0), (4.5, 0), (6.9, 0)],
        _ => &[(7.0, 1), (7.4, 0), (9.0, 2)],
    }
}

// ---------------------------------------------------------------- helpers

fn seg(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn ease(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}
fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0xFFFF) as f32 / 65535.0
}

const GROUND: f32 = 23.0;
const CHAR_R: f32 = 1.25;

/// How an act is being gone through: drawn flat, set out in 3D, or (after that) just the
/// words over the top.
enum Pass {
    Flat,
    Set(RefCell<Show>),
    Over,
}

struct Stage<'a> {
    v: &'a View,
    t: f32,
    pass: Pass,
}

/// Run an act in whichever look is on.
fn stage(v: &View, t: f32, place: Place, marks: &[(f32, f32, f32, f32)], hits: &[(f32, u8)], act: impl Fn(&Stage)) {
    let Some(e) = crate::gfx::engine() else {
        act(&Stage { v, t, pass: Pass::Flat });
        return;
    };
    let jolt = hits.iter().filter(|h| h.1 == 0 && t >= h.0).map(|h| (1.0 - (t - h.0) * 2.4).max(0.0)).fold(0.0, f32::max);
    let st = Stage { v, t, pass: Pass::Set(RefCell::new(Show::open(e, place, t, marks, jolt))) };
    act(&st);
    if let Pass::Set(s) = st.pass {
        s.into_inner().close(e);
    }
    act(&Stage { v, t, pass: Pass::Over });
}

impl Stage<'_> {
    /// Hand this to the 3D stage; false when it's to be drawn flat instead.
    fn set(&self, f: impl FnOnce(&mut Show)) -> bool {
        match &self.pass {
            Pass::Flat => false,
            Pass::Set(s) => {
                f(&mut s.borrow_mut());
                true
            }
            Pass::Over => true,
        }
    }
    fn words(&self) -> bool {
        !matches!(self.pass, Pass::Set(_))
    }
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.v.row(x, y)
    }
    fn ts(&self) -> f32 {
        self.v.ts
    }
    fn chomp(&self, x: f32, y: f32, face: Dir, mouth: f32, spin: f32) {
        let belt = render::HERO_BELT.load(std::sync::atomic::Ordering::Relaxed);
        if self.set(|s| s.hero(x, y, face, mouth, spin, belt)) {
            return;
        }
        render::draw_hero(self.p(x, y), self.ts() * CHAR_R, face, mouth, 1.0, spin);
    }
    fn walk_mouth(&self) -> f32 {
        (0.5 - 0.5 * (self.t * 9.0).cos()).powf(0.6)
    }
    fn gang(&self, i: usize, x: f32, y: f32, face: Dir) {
        if self.set(|s| s.gang(i, x, y, face, 1.0, Regalia::None)) {
            return;
        }
        render::draw_ghost(self.p(x, y), self.ts() * CHAR_R, ghost_rgb(i), GhostLook::Normal, face, self.t + i as f32);
    }
    fn stars(&self, x: f32, y: f32) {
        if self.set(|s| s.stars(x, y)) {
            return;
        }
        for k in 0..3 {
            let a = self.t * 5.0 + k as f32 * TAU / 3.0;
            let p = self.p(x + a.cos() * 1.0, y - 1.6 + a.sin() * 0.35);
            star(p, self.ts() * 0.28, Color::new(1.0, 0.9, 0.3, 1.0));
        }
    }
    fn puff(&self, x: f32, y: f32, k: f32) {
        if self.set(|s| s.puff(x, y, k)) {
            return;
        }
        if k <= 0.0 || k >= 1.0 {
            return;
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let p = self.p(x + a.cos() * k * 2.0, y + a.sin() * k * 1.5);
            draw_circle(p.x, p.y, self.ts() * 0.5 * (1.0 - k), Color::new(0.75, 0.78, 0.85, 0.7 * (1.0 - k)));
        }
    }
    fn burst(&self, x: f32, y: f32, k: f32, col: Color) {
        if self.set(|s| s.burst(x, y, k, [col.r, col.g, col.b])) {
            return;
        }
        if k <= 0.0 || k >= 1.0 {
            return;
        }
        let c = self.p(x, y);
        glow(c.x, c.y, self.ts() * 4.0 * k, Color::new(col.r, col.g, col.b, 0.6 * (1.0 - k)));
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let r0 = self.ts() * (0.5 + 3.0 * k);
            let r1 = self.ts() * (1.2 + 3.6 * k);
            draw_line(c.x + a.cos() * r0, c.y + a.sin() * r0, c.x + a.cos() * r1, c.y + a.sin() * r1, self.ts() * 0.15, Color::new(1.0, 1.0, 0.8, 1.0 - k));
        }
    }
    fn caption(&self, a: f32, b: f32, lines: &[&str]) {
        let t = self.t;
        if t < a || t > b {
            return;
        }
        if !self.words() {
            return;
        }
        let alpha = seg(t, a, a + 0.3).min(1.0 - seg(t, b - 0.3, b));
        let px = self.ts() / 7.5;
        if crate::hud::on() {
            // like a film: words on a dark band that fades out at both ends
            let (sw, sh) = (screen_width(), screen_height());
            let wide = sw > sh;
            let p = if wide { px * 1.75 } else { px * 1.35 };
            let text = if wide { vec![lines.join(" ")] } else { lines.iter().map(|l| l.to_string()).collect() };
            let step = p * 11.5;
            let h = step * text.len() as f32 + p * 6.0;
            let y = if wide { sh - h - p * 9.0 } else { self.p(0.0, 27.0).y };
            let v = |x: f32, y: f32, a: f32| Vertex::new(x, y, 0.0, 0.0, 0.0, Color::new(0.0, 0.0, 0.02, a));
            let k = 0.72 * alpha;
            for (x0, x1, a0, a1) in [(0.0, sw * 0.25, 0.0, k), (sw * 0.25, sw * 0.75, k, k), (sw * 0.75, sw, k, 0.0)] {
                draw_mesh(&Mesh { vertices: vec![v(x0, y, a0), v(x1, y, a1), v(x1, y + h, a1), v(x0, y + h, a0)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
            }
            let rise = (1.0 - ease(seg(t, a, a + 0.45))) * p * 5.0;
            for (i, l) in text.iter().enumerate() {
                let q = p.min(p * sw * 0.92 / font::text_w(l, p).max(1.0));
                font::centered(l, sw / 2.0, y + p * 4.2 + i as f32 * step + rise, q, Color::new(1.0, 1.0, 1.0, alpha), 0.35);
            }
            return;
        }
        let top = self.p(1.0, 26.6);
        let h = self.ts() * (1.2 + 1.6 * lines.len() as f32);
        draw_rectangle(top.x, top.y, self.ts() * 26.0, h, Color::new(0.02, 0.02, 0.08, 0.75 * alpha));
        draw_rectangle_lines(top.x, top.y, self.ts() * 26.0, h, self.ts() * 0.06, Color::new(0.4, 0.95, 0.8, 0.6 * alpha));
        for (i, l) in lines.iter().enumerate() {
            let c = self.p(14.0, 27.3 + i as f32 * 1.6);
            font::centered(l, c.x, c.y, px, Color::new(1.0, 1.0, 1.0, alpha), 0.4);
        }
    }
}

fn star(c: Vec2, r: f32, col: Color) {
    for k in 0..5 {
        let a0 = -PI / 2.0 + k as f32 * TAU / 5.0;
        let a1 = a0 + TAU / 10.0;
        let a2 = a0 - TAU / 10.0;
        let tip = c + vec2(a0.cos(), a0.sin()) * r;
        let s1 = c + vec2(a1.cos(), a1.sin()) * r * 0.45;
        let s2 = c + vec2(a2.cos(), a2.sin()) * r * 0.45;
        draw_triangle(tip, s1, c, col);
        draw_triangle(tip, s2, c, col);
    }
}

/// Master Moss: an old tortoise sage with a staff and a long white beard.
fn master(st: &Stage, x: f32, y: f32, face_left: bool, staff_angle: f32) {
    if st.set(|s| s.master(x, y, face_left, staff_angle)) {
        return;
    }
    let ts = st.ts();
    let c = st.p(x, y);
    let f = if face_left { -1.0 } else { 1.0 };
    glow(c.x, c.y, ts * 3.0, Color::new(0.5, 1.0, 0.6, 0.12));
    // staff
    let base = c + vec2(f * ts * 1.3, ts * 0.2);
    let dir = vec2((staff_angle).sin() * f, -(staff_angle).cos());
    let a = base - dir * ts * 1.6;
    let b = base + dir * ts * 2.0;
    draw_line(a.x, a.y, b.x, b.y, ts * 0.18, Color::new(0.55, 0.36, 0.18, 1.0));
    // shell
    render::ellipse(c + vec2(-f * ts * 0.2, 0.0), vec2(ts * 1.2, 0.0), vec2(0.0, ts * 1.0), Color::new(0.18, 0.40, 0.22, 1.0), Color::new(0.35, 0.62, 0.35, 1.0));
    for k in 0..3 {
        let hx = c.x - f * ts * 0.2 + (k as f32 - 1.0) * ts * 0.62;
        draw_poly_lines(hx, c.y - ts * 0.25, 6, ts * 0.3, 0.0, ts * 0.06, Color::new(0.62, 0.85, 0.5, 0.8));
    }
    // belt
    draw_rectangle(c.x - ts * 1.3, c.y + ts * 0.45, ts * 2.4, ts * 0.22, Color::new(0.85, 0.25, 0.2, 1.0));
    // feet
    for s in [-0.7f32, 0.5] {
        render::ellipse(c + vec2(s * ts, ts * 0.95), vec2(ts * 0.35, 0.0), vec2(0.0, ts * 0.18), Color::new(0.55, 0.78, 0.45, 1.0), Color::new(0.6, 0.85, 0.5, 1.0));
    }
    // head
    let h = c + vec2(f * ts * 1.15, -ts * 0.55);
    draw_circle(h.x, h.y, ts * 0.55, Color::new(0.62, 0.85, 0.5, 1.0));
    // closed, wise eyes and big eyebrows
    let e = h + vec2(f * ts * 0.18, -ts * 0.08);
    draw_line(e.x - ts * 0.15, e.y, e.x + ts * 0.15, e.y, ts * 0.07, Color::new(0.1, 0.15, 0.1, 1.0));
    draw_line(e.x - ts * 0.25, e.y - ts * 0.18, e.x + ts * 0.25, e.y - ts * 0.24, ts * 0.12, WHITE);
    // beard
    let sway = (st.t * 2.0).sin() * ts * 0.1;
    draw_triangle(h + vec2(-ts * 0.3, ts * 0.25), h + vec2(ts * 0.3, ts * 0.25), h + vec2(f * ts * 0.1 + sway, ts * 1.3), WHITE);
}

fn trophy(st: &Stage, x: f32, y: f32) {
    if st.set(|s| s.trophy(x, y)) {
        return;
    }
    let ts = st.ts();
    let c = st.p(x, y);
    let gold = Color::new(1.0, 0.82, 0.2, 1.0);
    glow(c.x, c.y, ts * 3.0, Color::new(1.0, 0.85, 0.3, 0.35));
    render::ellipse(c, vec2(ts * 0.9, 0.0), vec2(0.0, ts * 0.8), gold, Color::new(1.0, 0.95, 0.6, 1.0));
    draw_rectangle(c.x - ts * 0.15, c.y + ts * 0.6, ts * 0.3, ts * 0.7, gold);
    draw_rectangle(c.x - ts * 0.6, c.y + ts * 1.2, ts * 1.2, ts * 0.3, gold);
    for s in [-1.0f32, 1.0] {
        draw_circle_lines(c.x + s * ts * 0.95, c.y - ts * 0.1, ts * 0.35, ts * 0.12, gold);
    }
}

fn confetti(st: &Stage, start: f32) {
    let t = st.t - start;
    if t < 0.0 || st.set(|s| s.confetti(t)) {
        return;
    }
    for i in 0..60u32 {
        let x = hash(i) * 28.0;
        let speed = 3.0 + hash(i + 100) * 4.0;
        let y = (hash(i + 200) * -12.0 + t * speed) % 30.0;
        if y < 0.0 {
            continue;
        }
        let p = st.p(x + (t * 3.0 + i as f32).sin() * 0.4, y + 2.0);
        let cols = [Color::new(1.0, 0.4, 0.5, 1.0), Color::new(0.4, 1.0, 0.8, 1.0), Color::new(1.0, 0.85, 0.3, 1.0), Color::new(0.6, 0.6, 1.0, 1.0)];
        let ang = t * 5.0 + i as f32;
        let d = vec2(ang.cos(), ang.sin()) * st.ts() * 0.22;
        draw_line(p.x - d.x, p.y - d.y, p.x + d.x, p.y + d.y, st.ts() * 0.14, cols[i as usize % 4]);
    }
}

// ------------------------------------------------------------ backgrounds

fn sky(st: &Stage, top: Color, bottom: Color) {
    let a = st.p(0.0, 2.6);
    let b = st.p(28.0, GROUND + 1.0);
    gradient_rect(a.x, a.y, b.x - a.x, b.y - a.y, top, bottom);
    let g = st.p(0.0, GROUND + 1.0);
    let e = st.p(28.0, 34.0);
    gradient_rect(g.x, g.y, e.x - g.x, e.y - g.y, Color::new(0.08, 0.06, 0.16, 1.0), Color::new(0.03, 0.02, 0.07, 1.0));
    draw_line(g.x, g.y, e.x, g.y, st.ts() * 0.12, Color::new(0.4, 0.95, 0.8, 0.8));
}

fn city(st: &Stage) {
    if st.set(|_| {}) {
        return;
    }
    sky(st, Color::new(0.05, 0.03, 0.18, 1.0), Color::new(0.30, 0.08, 0.35, 1.0));
    for i in 0..9u32 {
        let x = i as f32 * 3.2 - 0.5;
        let h = 5.0 + hash(i) * 8.0;
        let a = st.p(x, GROUND + 1.0 - h);
        let w = st.ts() * (2.4 + hash(i + 9) * 0.6);
        draw_rectangle(a.x, a.y, w, h * st.ts(), Color::new(0.06, 0.05, 0.14, 1.0));
        for wy in 0..(h as i32 - 1) {
            for wx in 0..2 {
                if hash(i * 31 + wy as u32 * 7 + wx) > 0.45 {
                    let p = st.p(x + 0.5 + wx as f32 * 1.0, GROUND + 1.0 - h + 0.8 + wy as f32);
                    draw_rectangle(p.x, p.y, st.ts() * 0.45, st.ts() * 0.45, Color::new(1.0, 0.85, 0.45, 0.65));
                }
            }
        }
    }
}

fn alley(st: &Stage) {
    if st.set(|_| {}) {
        return;
    }
    sky(st, Color::new(0.02, 0.02, 0.07, 1.0), Color::new(0.06, 0.04, 0.12, 1.0));
    for i in 0..14 {
        for j in 0..9 {
            let off = if j % 2 == 0 { 0.0 } else { 1.0 };
            let p = st.p(i as f32 * 2.0 + off, 6.0 + j as f32 * 1.9);
            draw_rectangle_lines(p.x, p.y, st.ts() * 2.0, st.ts() * 1.9, 1.0, Color::new(0.25, 0.18, 0.35, 0.5));
        }
    }
    let l = st.p(14.0, 8.0);
    glow(l.x, l.y, st.ts() * 5.0, Color::new(1.0, 0.8, 0.4, 0.25));
    draw_circle(l.x, l.y, st.ts() * 0.4, Color::new(1.0, 0.9, 0.6, 1.0));
}

fn garden(st: &Stage) {
    if st.set(|_| {}) {
        return;
    }
    sky(st, Color::new(0.03, 0.05, 0.16, 1.0), Color::new(0.10, 0.18, 0.30, 1.0));
    let m = st.p(22.0, 7.0);
    glow(m.x, m.y, st.ts() * 5.0, Color::new(1.0, 1.0, 0.85, 0.25));
    draw_circle(m.x, m.y, st.ts() * 1.6, Color::new(1.0, 0.97, 0.85, 1.0));
    // distant dojo roof
    let a = st.p(2.0, 15.0);
    let b = st.p(12.0, 15.0);
    let top = st.p(7.0, 12.5);
    draw_triangle(a, b, top, Color::new(0.08, 0.06, 0.16, 1.0));
    let w = st.p(3.0, 15.0);
    draw_rectangle(w.x, w.y, st.ts() * 8.0, st.ts() * (GROUND + 1.0 - 15.0), Color::new(0.07, 0.05, 0.13, 1.0));
}

fn arena(st: &Stage) {
    if st.set(|_| {}) {
        return;
    }
    sky(st, Color::new(0.04, 0.02, 0.10, 1.0), Color::new(0.12, 0.04, 0.16, 1.0));
    // crowd
    for i in 0..56u32 {
        let x = (i % 28) as f32 + 0.5;
        let y = 14.5 + (i / 28) as f32 * 1.4 + ((st.t * 6.0 + i as f32).sin() * 0.15);
        let p = st.p(x, y);
        let c = [0.5, 0.35, 0.65][i as usize % 3];
        draw_circle(p.x, p.y, st.ts() * 0.45, Color::new(c, 0.25, 0.55, 1.0));
    }
    // banner
    let b = st.p(6.0, 9.5);
    draw_rectangle(b.x, b.y, st.ts() * 16.0, st.ts() * 2.6, Color::new(0.5, 0.06, 0.12, 1.0));
    draw_rectangle_lines(b.x, b.y, st.ts() * 16.0, st.ts() * 2.6, st.ts() * 0.12, Color::new(1.0, 0.8, 0.3, 1.0));
    let c = st.p(14.0, 10.25);
    font::centered("NEON CUP", c.x, c.y, st.ts() / 7.5 * 1.4, Color::new(1.0, 0.85, 0.3, 1.0), 1.0);
    // ring mat
    let m = st.p(1.0, GROUND + 0.9);
    draw_rectangle(m.x, m.y, st.ts() * 26.0, st.ts() * 0.5, Color::new(0.2, 0.55, 0.75, 1.0));
}

// ------------------------------------------------------------------ acts

pub fn draw(v: &View, act: u8, t: f32) {
    render::HERO_BELT.store([0, 0, 1, 3, 4][act.min(4) as usize], std::sync::atomic::Ordering::Relaxed);
    // (time, x, height, width) marks for the camera
    let hits = cues(act);
    match act {
        0 => stage(v, t, Place::City, &[(0.0, 9.0, 3.6, 24.0), (2.6, 11.0, 3.2, 19.0), (4.6, 15.5, 3.7, 27.0), (5.4, 11.0, 2.6, 15.0), (6.6, 9.5, 2.8, 16.0), (7.6, 15.0, 3.7, 27.0), (9.6, 7.5, 2.4, 13.0), (12.0, 6.5, 2.2, 10.5)], hits, act1),
        1 => stage(v, t, Place::Alley, &[(0.0, 9.0, 3.4, 23.0), (3.0, 13.0, 3.9, 26.0), (4.4, 8.5, 2.9, 15.0), (6.2, 10.5, 3.0, 17.0), (6.8, 13.0, 4.0, 27.0), (8.8, 6.5, 2.5, 13.0), (13.0, 6.0, 2.2, 10.5)], hits, act2),
        2 => stage(v, t, Place::Garden, &[(0.0, 13.5, 3.2, 19.0), (4.4, 13.6, 2.5, 12.0), (4.5, 14.0, 3.6, 26.0), (8.4, 14.0, 3.3, 22.0), (8.5, 14.0, 4.6, 20.0), (10.9, 14.0, 4.4, 13.0), (11.0, 15.0, 2.9, 19.0), (14.0, 14.5, 2.4, 13.5)], hits, act3),
        3 => stage(v, t, Place::Arena, &[(0.0, 14.0, 4.8, 30.0), (1.5, 13.0, 3.0, 21.0), (5.2, 13.5, 3.2, 23.0), (6.4, 14.0, 3.0, 19.0), (6.9, 9.5, 2.7, 14.0), (8.0, 11.0, 3.2, 21.0), (9.4, 7.5, 2.4, 14.0), (13.0, 7.0, 2.3, 11.5)], hits, act4),
        _ => stage(v, t, Place::Arena, &[(0.0, 14.0, 4.0, 26.0), (3.0, 11.5, 3.0, 17.0), (5.8, 9.5, 3.0, 12.0), (7.0, 12.0, 3.6, 18.0), (7.6, 14.5, 4.6, 24.0), (9.2, 12.6, 3.2, 20.0), (11.3, 12.6, 3.3, 17.0), (12.0, 15.0, 3.6, 27.0), (14.0, 16.0, 3.0, 20.0)], hits, act5),
    }
    // title card
    let px = v.ts / 7.5;
    let (_, name, len) = ACTS[act as usize % ACTS.len()];
    let fade = seg(t, 0.0, 0.4).min(1.0 - seg(t, len - 0.4, len));
    heading(v, &format!("ACT {}  {}", act + 1, name), fade);
    if (t * 2.0) as i32 % 2 == 0 {
        let c = v.row(14.0, 33.2);
        font::centered("ENTER OR TAP TO SKIP", c.x, c.y, px * 0.75, Color::new(0.7, 0.75, 0.9, 0.7), 0.0);
    }
    // fade in / out
    let k = (1.0 - seg(t, 0.0, 0.5)).max(seg(t, len - 0.5, len));
    if k > 0.0 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.02, k));
    }
}

/// The story's name and the act's, up in the corner on wide screens.
fn heading(v: &View, act: &str, k: f32) {
    let px = v.ts / 7.5;
    let (mint, gold) = (Color::new(0.4, 0.95, 0.8, k), Color::new(1.0, 0.85, 0.3, k));
    if crate::hud::on() && screen_width() > screen_height() * 1.2 {
        let (x, y) = (v.ts * 1.4, v.ts * 1.1);
        font::glow_text("THE WAY OF NUBBY", x, y, px * 0.95, mint, 0.6);
        font::glow_text(act, x, y + px * 11.0, px * 1.5, gold, 0.8);
        return;
    }
    let c = v.row(14.0, 0.3);
    font::centered("THE WAY OF NUBBY", c.x, c.y, px * 0.9, mint, 0.6);
    let c = v.row(14.0, 1.5);
    font::centered(act, c.x, c.y, px * 1.2, gold, 1.0);
}

fn act1(st: &Stage) {
    let t = st.t;
    city(st);
    let y = GROUND - 0.25;
    // gang slides in and lines up; Blaze dashes at the new kid
    for i in 0..4 {
        let tx = 15.5 + i as f32 * 3.0;
        let mut x = lerp(tx + 16.0, tx, ease(seg(t, 3.0, 5.0)));
        if i == 0 {
            x -= 4.5 * (seg(t, 5.0, 5.4)) - 4.5 * seg(t, 5.6, 6.5);
        }
        let laugh = if t > 7.0 && t < 9.5 { (t * 12.0 + i as f32).sin().abs() * 0.5 } else { 0.0 };
        st.gang(i, x, y - 0.3 - laugh, Dir::Left);
    }
    // Nubby walks in, gets knocked over, stands back up
    let mut x = lerp(-2.0, 9.5, ease(seg(t, 0.0, 3.0)));
    let knock = ease(seg(t, 5.4, 6.2));
    x -= knock * 4.0;
    let hop = (seg(t, 5.4, 6.2) * PI).sin() * 2.0;
    let fallen = knock * PI / 2.0 * (1.0 - ease(seg(t, 9.5, 10.3)));
    let mouth = if t < 3.0 { st.walk_mouth() } else if t > 10.3 { 0.05 } else { 0.35 };
    st.chomp(x, y - hop + fallen * 0.15, Dir::Right, mouth, -fallen);
    if t > 6.2 && t < 9.5 {
        st.stars(x, y);
    }
    st.burst(9.0, y, seg(t, 5.4, 5.9), Color::new(1.0, 0.5, 0.2, 1.0));
    st.caption(0.4, 3.0, &["NUBBY JUST MOVED TO", "NEON CITY."]);
    st.caption(3.0, 5.2, &["BUT THESE STREETS BELONG", "TO THE EMBER GANG."]);
    st.caption(5.2, 7.0, &["BLAZE PICKS A FIGHT!"]);
    st.caption(7.0, 9.5, &["\"THIS IS OUR TURF,", "NEW KID!\""]);
    st.caption(9.5, 11.6, &["NUBBY DOESN'T KNOW HOW", "TO FIGHT... YET."]);
}

fn act2(st: &Stage) {
    let t = st.t;
    alley(st);
    let y = GROUND - 0.25;
    let tremble = if t < 6.5 { (t * 40.0).sin() * 0.06 } else { 0.0 };
    st.chomp(4.0 + tremble, y, Dir::Right, 0.1, 0.0);
    // the gang closes in, then gets sent flying
    let fly = ease(seg(t, 6.6, 8.6));
    for i in 0..4 {
        let tx = 11.5 + i as f32 * 3.0;
        let x = lerp(tx + 14.0, tx, ease(seg(t, 0.0, 3.0))) + fly * (14.0 + i as f32 * 2.0);
        let yy = y - 0.3 - (fly * PI).sin() * (3.0 + i as f32);
        st.gang(i, x, yy, Dir::Left);
        if t > 6.6 && t < 8.6 {
            st.stars(x, yy);
        }
    }
    // Master Moss drops in between them
    let my = lerp(-4.0, y - 0.1, ease(seg(t, 3.0, 4.4)));
    let spin = if t > 6.0 && t < 7.4 { (t - 6.0) * 14.0 } else { 0.4 };
    if t > 3.0 {
        master(st, 8.0, my, false, spin);
    }
    st.puff(8.0, y + 0.8, seg(t, 4.4, 5.2));
    st.burst(10.5, y, seg(t, 6.6, 7.2), Color::new(0.5, 1.0, 0.6, 1.0));
    st.caption(0.4, 3.0, &["THE GANG CORNERS NUBBY", "IN A DARK ALLEY."]);
    st.caption(3.0, 6.2, &["THEN A QUIET OLD STRANGER", "DROPS IN..."]);
    st.caption(6.2, 8.6, &["ONE SPIN OF HIS STAFF!"]);
    st.caption(8.6, 11.0, &["\"FIGHTING IS NOT ANGER,", "LITTLE ONE. IT IS BALANCE.\""]);
    st.caption(11.0, 12.7, &["MASTER MOSS AGREES", "TO TRAIN NUBBY."]);
}

fn act3(st: &Stage) {
    let t = st.t;
    garden(st);
    let y = GROUND - 0.25;
    if t < 4.5 {
        // polish the lanterns: circles left, circles right
        let lx = 15.0;
        let dir = if t < 2.25 { 1.0 } else { -1.0 };
        let a = t * 6.0 * dir;
        st.chomp(12.0, y, Dir::Right, 0.1, 0.0);
        if st.set(|s| s.lantern(lx, y - 1.4, -a)) {
            return act3_words(st);
        }
        let l = st.p(lx, y - 1.4);
        glow(l.x, l.y, st.ts() * 3.0, Color::new(1.0, 0.7, 0.3, 0.3 + 0.2 * (t * 3.0).sin().abs()));
        draw_rectangle(l.x - st.ts() * 0.8, l.y - st.ts() * 1.0, st.ts() * 1.6, st.ts() * 2.0, Color::new(1.0, 0.55, 0.25, 1.0));
        draw_rectangle(l.x - st.ts() * 1.0, l.y - st.ts() * 1.3, st.ts() * 2.0, st.ts() * 0.3, Color::new(0.3, 0.15, 0.1, 1.0));
        draw_rectangle(l.x - st.ts() * 0.2, l.y + st.ts() * 1.0, st.ts() * 0.4, st.ts() * 1.6, Color::new(0.3, 0.15, 0.1, 1.0));
        let rag = st.p(lx - 0.4 + a.cos() * 0.7, y - 1.4 + a.sin() * 0.7);
        draw_circle(rag.x, rag.y, st.ts() * 0.35, WHITE);
        if (t * 4.0).fract() < 0.3 {
            star(st.p(lx + 0.8, y - 2.6), st.ts() * 0.25, WHITE);
        }
    } else if t < 8.5 {
        // rake the sand
        let k = seg(t, 4.5, 8.5);
        let x = 14.0 + (k * TAU * 1.5).sin() * 8.0;
        let face = if (k * TAU * 1.5).cos() >= 0.0 { Dir::Right } else { Dir::Left };
        let fx = if face == Dir::Right { 1.0 } else { -1.0 };
        st.chomp(x, y, face, 0.1, 0.0);
        if st.set(|s| s.rake(x, fx)) {
            return act3_words(st);
        }
        for row in 0..3 {
            let yy = GROUND + 1.6 + row as f32 * 0.9;
            let mut prev = st.p(1.0, yy);
            for i in 1..=52 {
                let xx = 1.0 + i as f32 * 0.5;
                let p = st.p(xx, yy + (xx * 1.6 + row as f32).sin() * 0.25);
                draw_line(prev.x, prev.y, p.x, p.y, st.ts() * 0.08, Color::new(0.85, 0.8, 0.6, 0.6));
                prev = p;
            }
        }
        let a = st.p(x + fx * 0.8, y + 0.2);
        let b = st.p(x + fx * 2.4, y + 1.5);
        draw_line(a.x, a.y, b.x, b.y, st.ts() * 0.15, Color::new(0.6, 0.4, 0.2, 1.0));
        draw_line(b.x - st.ts() * 0.5, b.y, b.x + st.ts() * 0.5, b.y, st.ts() * 0.18, Color::new(0.6, 0.4, 0.2, 1.0));
    } else if t < 11.0 {
        // balance on the post
        let top = st.p(14.0, y - 2.6);
        if !st.set(|s| s.post(14.0, y - 2.6)) {
            draw_rectangle(top.x - st.ts() * 0.35, top.y, st.ts() * 0.7, st.ts() * 4.0, Color::new(0.45, 0.3, 0.18, 1.0));
        }
        let wob = (t * 3.0).sin() * 0.3 * (1.0 - seg(t, 9.5, 10.8));
        st.chomp(14.0 + wob, y - 3.85, Dir::Right, 0.05, wob * 0.6);
    } else {
        // the chores become blocks
        let strikes = [11.6f32, 12.3, 13.0];
        let thrust = strikes.iter().map(|&s| (1.0 - ((t - s) * 5.0).abs()).max(0.0)).fold(0.0f32, f32::max);
        master(st, 19.0 - thrust * 1.5, y - 0.1, true, PI / 2.0);
        st.chomp(11.0, y, Dir::Right, 0.1, 0.0);
        for &s in &strikes {
            let k = seg(t, s, s + 0.35);
            if k > 0.0 && k < 1.0 && !st.set(|q| q.block(12.6, y - 0.4, k)) {
                let c = st.p(12.6, y - 0.4);
                draw_circle_lines(c.x, c.y, st.ts() * (0.6 + k * 1.2), st.ts() * 0.15, Color::new(0.5, 1.0, 0.85, 1.0 - k));
                star(c, st.ts() * 0.4 * (1.0 - k), WHITE);
            }
        }
    }
    act3_words(st);
}

fn act3_words(st: &Stage) {
    st.caption(0.4, 4.5, &["POLISH EVERY LANTERN.", "CIRCLE RIGHT... CIRCLE LEFT."]);
    st.caption(4.5, 8.5, &["RAKE THE SAND GARDEN.", "SMOOTH AND STEADY."]);
    st.caption(8.5, 11.0, &["BALANCE ON THE POST", "UNTIL THE SUN RISES."]);
    st.caption(11.0, 13.6, &["THE CHORES WERE THE", "LESSONS ALL ALONG!"]);
}

fn act4(st: &Stage) {
    let t = st.t;
    arena(st);
    let y = GROUND - 0.25;
    // master watching from the corner
    master(st, 1.6, y - 0.1, false, 0.2);
    // three opponents, one after another
    let rounds = [(1usize, 0.5f32, 1.5f32), (2, 2.0, 3.0), (3, 3.5, 4.5)];
    let mut lunge = 0.0f32;
    for &(i, enter, hit) in &rounds {
        if t < enter || t > hit + 0.8 {
            continue;
        }
        let x = lerp(26.0, 14.0, ease(seg(t, enter, hit - 0.3)));
        if t < hit {
            st.gang(i, x, y - 0.3, Dir::Left);
        }
        st.puff(14.0, y - 0.3, seg(t, hit, hit + 0.8));
        lunge = lunge.max((1.0 - ((t - hit) * 4.0).abs()).max(0.0));
        st.burst(13.0, y - 0.3, seg(t, hit, hit + 0.4), ghost_rgb(i).into_color());
    }
    // Blaze's cheap shot
    let bx = if t < 5.5 {
        30.0
    } else if t < 6.5 {
        lerp(30.0, 19.0, ease(seg(t, 5.5, 6.5)))
    } else if t < 6.9 {
        lerp(19.0, 11.5, seg(t, 6.5, 6.9))
    } else {
        lerp(11.5, 19.0, ease(seg(t, 6.9, 8.0)))
    };
    if t > 6.5 && t < 7.0 {
        st.set(|s| s.blaze(bx, y - 0.3, 1.0));
        for k in (0..6).filter(|_| matches!(st.pass, Pass::Flat)) {
            let p = st.p(bx + k as f32 * 0.7, y - 0.3 + (k as f32).sin() * 0.2);
            glow(p.x, p.y, st.ts() * 1.0, Color::new(1.0, 0.5, 0.1, 0.5 - k as f32 * 0.07));
        }
    }
    st.gang(0, bx, y - 0.3, Dir::Left);
    let knock = ease(seg(t, 6.9, 7.6));
    let up = ease(seg(t, 9.6, 10.6));
    let x = 9.5 + lunge * 2.0 - knock * 4.5 + up * 2.0;
    let lie = knock * PI / 2.0 * (1.0 - up);
    st.chomp(x, y - (seg(t, 6.9, 7.6) * PI).sin() * 1.5 + lie * 0.15, Dir::Right, if lunge > 0.1 { 0.9 } else { 0.15 }, -lie + (t * 5.0).sin() * 0.08 * up);
    if t > 7.6 && t < 9.6 {
        st.stars(x, y);
    }
    if t > 6.9 && t < 7.3 && st.words() {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 0.2, 0.1, 0.25 * (1.0 - seg(t, 6.9, 7.3))));
    }
    st.caption(0.3, 5.4, &["THE NEON CUP TOURNAMENT!", "NUBBY WINS ROUND AFTER ROUND."]);
    st.caption(5.4, 9.2, &["BLAZE PLAYS DIRTY", "WITH A CHEAP SHOT!"]);
    st.caption(9.2, 12.6, &["\"GET UP, NUBBY.", "TRUST YOUR BALANCE.\""]);
}

trait IntoColor {
    fn into_color(self) -> Color;
}
impl IntoColor for [f32; 3] {
    fn into_color(self) -> Color {
        Color::new(self[0], self[1], self[2], 1.0)
    }
}

fn act5(st: &Stage) {
    let t = st.t;
    arena(st);
    let y = GROUND - 0.25;
    // the stance: Chomp rises, calm and glowing
    let rise = ease(seg(t, 3.0, 5.5)) * (1.0 - seg(t, 6.8, 7.0));
    let aura = seg(t, 3.0, 4.0) * (1.0 - seg(t, 7.4, 8.0));
    // the leap
    let leap = seg(t, 7.0, 7.6);
    let mut x = 9.0 + ease(leap) * 3.5;
    let mut cy = y - rise * 1.2 - (leap * PI).sin() * 3.0;
    let spin = if leap > 0.0 && leap < 1.0 { leap * TAU * 2.0 } else { 0.0 };
    if t > 7.6 {
        x = 12.5;
        cy = y;
    }
    if aura > 0.0 && !st.set(|s| s.aura(x, cy, [1.0, 0.75, 0.22], aura)) {
        let c = st.p(x, cy);
        glow(c.x, c.y, st.ts() * (3.0 + (t * 6.0).sin() * 0.3), Color::new(1.0, 0.9, 0.4, 0.45 * aura));
        draw_circle_lines(c.x, c.y, st.ts() * (1.8 + (t * 3.0).fract()), st.ts() * 0.08, Color::new(1.0, 0.95, 0.6, 0.6 * aura * (1.0 - (t * 3.0).fract())));
    }
    // Blaze charges and is sent flying
    let fly = ease(seg(t, 7.4, 9.0));
    let bx = lerp(19.0, 14.0, ease(seg(t, 6.0, 7.4))) + fly * 16.0;
    let by = y - 0.3 - (fly * PI * 0.8).sin() * 9.0;
    if t < 11.5 {
        st.gang(0, bx, by, Dir::Left);
        if t > 7.4 && t < 9.0 {
            st.stars(bx, by);
        }
    }
    st.burst(13.5, y - 1.0, seg(t, 7.4, 8.2), Color::new(1.0, 0.9, 0.4, 1.0));
    let mouth = if leap > 0.0 && leap < 1.0 { 1.0 } else if t > 9.0 { st.walk_mouth() * 0.6 } else { 0.08 };
    st.chomp(x, cy, Dir::Right, mouth, spin);
    // victory
    if t > 9.0 {
        let k = ease(seg(t, 9.0, 9.8));
        trophy(st, x, cy - 1.8 - 2.2 * k);
        confetti(st, 9.0);
    }
    // Blaze storms back in, blazing, and will not bow: the final battle is set
    if t > 11.5 {
        // they drop in from above, ninja style, so nobody walks in from off the stage
        let k = ease(seg(t, 11.5, 12.1));
        for i in 1..4 {
            let d = ease(seg(t, 11.7 + i as f32 * 0.15, 12.2 + i as f32 * 0.15));
            if d > 0.0 {
                st.gang(i, 19.5 + i as f32 * 2.4, lerp(4.0, y - 0.3, d), Dir::Left);
            }
        }
        let bx = 17.5 + (t * 30.0).sin() * 0.12 * seg(t, 12.1, 12.4);
        let by = lerp(4.0, y - 0.3, k);
        let c = st.p(bx, by);
        if !st.set(|s| s.blaze(bx, by, k)) {
            glow(c.x, c.y, st.ts() * (3.2 + 0.4 * (t * 6.0).sin()), Color::new(1.0, 0.35, 0.08, 0.5 * k));
        }
        st.gang(0, bx, by, Dir::Left);
        st.puff(bx, y, seg(t, 12.1, 12.7));
        master(st, 4.0, y - 0.1, false, 0.1);
    }
    st.caption(0.3, 3.0, &["THE FINAL ROUND.", "FIRST POINT WINS."]);
    st.caption(3.0, 6.2, &["NUBBY TAKES THE", "LOTUS STANCE..."]);
    st.caption(6.2, 9.0, &["THE LOTUS LEAP!"]);
    st.caption(9.0, 11.5, &["NUBBY IS THE", "NEON CUP CHAMPION!"]);
    st.caption(11.5, 13.6, &["BUT BLAZE WILL NOT BOW.", "ONE LAST BATTLE AWAITS..."]);
}

// ---------------------------------------------------------------- finale

/// The finale plays its story for this long, then holds on the end card.
pub const FINALE_CARD: f32 = 17.0;
/// The CONTINUE / END GAME choice appears this long after the end card.
pub const CHOICE_DELAY: f32 = 1.0;

/// Sound moments in the finale (same kinds as `cues`).
pub const FINALE_CUES: [(f32, u8); 5] = [(0.3, 0), (3.2, 1), (8.0, 2), (10.0, 1), (FINALE_CARD, 2)];

/// The Ember Dojo: lantern-lit, warm wood, the gang's banner.
fn dojo(st: &Stage) {
    if st.set(|_| {}) {
        return;
    }
    sky(st, Color::new(0.10, 0.02, 0.04, 1.0), Color::new(0.30, 0.08, 0.06, 1.0));
    // back wall panels
    for i in 0..7u32 {
        let a = st.p(i as f32 * 4.0 + 0.3, 5.0);
        draw_rectangle_lines(a.x, a.y, st.ts() * 3.4, st.ts() * 15.0, st.ts() * 0.1, Color::new(0.55, 0.22, 0.12, 0.5));
    }
    // hanging lanterns
    for i in 0..5u32 {
        let x = 2.5 + i as f32 * 5.75;
        let sway = (st.t * 1.5 + i as f32).sin() * 0.2;
        let top = st.p(x, 2.6);
        let c = st.p(x + sway, 6.2);
        draw_line(top.x, top.y, c.x, c.y - st.ts() * 0.8, st.ts() * 0.06, Color::new(0.4, 0.3, 0.25, 1.0));
        glow(c.x, c.y, st.ts() * 2.4, Color::new(1.0, 0.5, 0.2, 0.25));
        render::ellipse(c, vec2(st.ts() * 0.7, 0.0), vec2(0.0, st.ts() * 0.85), Color::new(0.9, 0.25, 0.12, 1.0), Color::new(1.0, 0.7, 0.35, 1.0));
    }
    let b = st.p(7.0, 9.5);
    draw_rectangle(b.x, b.y, st.ts() * 14.0, st.ts() * 2.6, Color::new(0.18, 0.05, 0.05, 1.0));
    draw_rectangle_lines(b.x, b.y, st.ts() * 14.0, st.ts() * 2.6, st.ts() * 0.12, Color::new(1.0, 0.45, 0.15, 1.0));
    let c = st.p(14.0, 10.25);
    font::centered("EMBER DOJO", c.x, c.y, st.ts() / 7.5 * 1.4, Color::new(1.0, 0.55, 0.2, 1.0), 1.0);
    // wooden floor boards
    let m = st.p(0.0, GROUND + 0.9);
    draw_rectangle(m.x, m.y, st.ts() * 28.0, st.ts() * 0.5, Color::new(0.55, 0.32, 0.15, 1.0));
}

/// After the final boss: Blaze's fire burns out, the Ember Gang bows, Master
/// Moss ties on Nubby's black belt and the bullies become friends; then the
/// "YOU BEAT THE GAME" card with the final score.
fn last_act(st: &Stage) {
    let t = st.t;
    let y = GROUND - 0.25;
    dojo(st);
    // Nubby: brown belt until Master Moss ties on the black one
    render::HERO_BELT.store(if t >= 8.0 { 6 } else { 5 }, std::sync::atomic::Ordering::Relaxed);
    // Blaze: dizzy, his fire fading, then down on one knee
    let fade = 1.0 - seg(t, 0.0, 2.6);
    let kneel = ease(seg(t, 1.8, 3.0));
    let cheer = seg(t, 10.0, 10.4);
    let hop = |i: u32| if t > 10.0 { ((t * 5.0 + i as f32 * 0.9).sin().max(0.0)) * 0.8 * cheer } else { 0.0 };
    let bow = |start: f32| ease(seg(t, start, start + 0.6)) * (1.0 - cheer) * 0.7;
    let bx = 16.5;
    let by = y - 0.3 + kneel * 0.35 * (1.0 - cheer) + bow(3.0) - hop(0);
    if fade > 0.0 && !st.set(|s| s.blaze(bx, by, fade)) {
        let c = st.p(bx, by);
        glow(c.x, c.y, st.ts() * 3.6, Color::new(1.0, 0.35, 0.08, 0.5 * fade));
    }
    if !st.set(|s| s.gang(0, bx, by, Dir::Left, 1.0 + 0.2 * fade, if fade > 0.35 { Regalia::Blaze } else { Regalia::None })) {
        render::draw_ghost(st.p(bx, by), st.ts() * CHAR_R * (1.0 + 0.2 * fade), ghost_rgb(0), GhostLook::Normal, Dir::Left, t);
    }
    if t < 3.0 {
        st.stars(bx, by - 0.2);
    }
    // the rest of the gang walk in and bow beside him
    // the rest of the gang drop in beside him (from above, never from off the stage) and bow
    for i in 1..4u32 {
        let arrive = ease(seg(t, 3.2 + i as f32 * 0.3, 3.8 + i as f32 * 0.3));
        if arrive <= 0.0 {
            continue;
        }
        let gx = 16.5 + i as f32 * 2.6;
        let gy = lerp(4.0, y - 0.3, arrive) + bow(4.6 + i as f32 * 0.3) - hop(i);
        st.gang(i as usize, gx, gy, Dir::Left);
        st.puff(gx, y, seg(t, 3.8 + i as f32 * 0.3, 4.4 + i as f32 * 0.3));
    }
    // Master Moss appears in a puff of smoke and ties on the black belt
    let staff = if t > 7.6 && t < 8.3 { 0.5 } else { 0.1 };
    if t > 6.5 {
        master(st, 4.5, y - 0.1, false, staff);
    }
    st.puff(4.5, y - 0.5, seg(t, 6.3, 7.1));
    let nx = 9.0;
    let ny = y - (if t > 13.5 { ((t - 13.5) * 6.0).sin().abs() * 0.9 } else { 0.0 });
    let face = if t > 6.2 && t < 9.5 { Dir::Left } else { Dir::Right };
    let mouth = if t > 10.0 { st.walk_mouth() * 0.7 } else { 0.1 };
    if t > 8.0 && !st.set(|s| s.aura(nx, ny, [1.0, 0.85, 0.5], 1.0 - seg(t, 8.0, 9.6))) {
        let k = seg(t, 8.0, 9.2);
        let c = st.p(nx, ny);
        glow(c.x, c.y, st.ts() * (2.6 + 1.5 * k), Color::new(1.0, 0.95, 0.7, 0.4 * (1.0 - k)));
    }
    st.burst(nx, ny, seg(t, 8.0, 8.8), Color::new(1.0, 0.95, 0.7, 1.0));
    st.chomp(nx, ny, face, mouth, 0.0);
    if t > 10.0 {
        trophy(st, nx, ny - 2.6 - 0.6 * ease(seg(t, 10.0, 10.8)));
        confetti(st, 10.0);
    }
    st.caption(0.3, 3.0, &["BLAZE IS BEATEN.", "HIS FIRE BURNS OUT."]);
    st.caption(3.0, 6.2, &["THE EMBER GANG BOWS", "TO NUBBY AT LAST."]);
    st.caption(6.2, 10.0, &["MASTER MOSS TIES ON", "THE BLACK BELT."]);
    st.caption(10.0, 13.5, &["BULLIES NO MORE -", "NOW THEY ARE FRIENDS."]);
    st.caption(13.5, FINALE_CARD, &["AND SO ENDS", "THE WAY OF NUBBY."]);
}

pub fn finale(v: &View, t: f32, score: u32, board: &str) {
    let marks = [(0.0, 16.0, 2.8, 14.0), (2.8, 14.5, 3.4, 22.0), (5.8, 17.0, 3.4, 23.0), (6.6, 8.0, 2.8, 16.0), (8.2, 8.5, 2.7, 12.5), (10.2, 13.0, 4.0, 25.0), (14.0, 14.0, 4.4, 27.0), (FINALE_CARD, 14.0, 4.6, 29.0)];
    stage(v, t, Place::Dojo, &marks, &FINALE_CUES, last_act);
    let px = v.ts / 7.5;
    let head = 1.0 - seg(t, FINALE_CARD - 0.5, FINALE_CARD);
    heading(v, "FINALE", head);
    if t < FINALE_CARD && (t * 2.0) as i32 % 2 == 0 && t > 1.5 {
        let c = v.row(14.0, 33.2);
        font::centered("ENTER OR TAP TO SKIP", c.x, c.y, px * 0.75, Color::new(0.7, 0.75, 0.9, 0.7), 0.0);
    }
    // the end card
    let k = seg(t, FINALE_CARD, FINALE_CARD + 0.8);
    if k > 0.0 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.01, 0.04, 0.78 * k));
        let gold = Color::new(1.0, 0.82, 0.22, k);
        let rise = (1.0 - ease(k)) * 1.5;
        let c = v.row(14.0, 5.0 + rise);
        glow(c.x, c.y + v.ts * 2.5, v.ts * 9.0, Color::new(1.0, 0.75, 0.2, 0.18 * k));
        font::centered("YOU BEAT", c.x, c.y, px * 2.6, gold, 1.6);
        let c = v.row(14.0, 8.4 + rise);
        font::centered("THE GAME!", c.x, c.y, px * 2.6, gold, 1.6);
        let c = v.row(14.0, 12.6);
        font::centered("THE END", c.x, c.y, px * 1.1, Color::new(0.4, 0.95, 0.8, k), 0.8);
        let c = v.row(14.0, 24.6);
        font::centered("FINAL SCORE", c.x, c.y, px * 0.9, Color::new(0.8, 0.82, 0.95, k), 0.2);
        let c = v.row(14.0, 26.0);
        font::centered(&score.to_string(), c.x, c.y, px * 1.8, Color::new(1.0, 1.0, 1.0, k), 1.0);
        let c = v.row(14.0, 28.4);
        font::centered(board, c.x, c.y, px * 0.8, Color::new(0.6, 0.85, 1.0, k), 0.3);
        // the CONTINUE / END GAME choice is drawn by the app below this
        if t > FINALE_CARD + CHOICE_DELAY {
            let c = v.row(14.0, 29.9);
            font::centered("CONTINUE PLAYING UNTIL YOUR LIVES RUN OUT?", c.x, c.y, px * 0.65, Color::new(0.8, 0.82, 0.95, 0.9), 0.0);
        }
    }
    let f = 1.0 - seg(t, 0.0, 0.6);
    if f > 0.0 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.02, f));
    }
}

