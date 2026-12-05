//! Drawing: neon maze, characters, HUD and overlays. Everything is procedural.

use crate::font;
use crate::game::*;
use crate::maze::{self, FillPiece, WallPiece, H, W};
use crate::tables::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Rows of the playfield: 3 HUD rows above the maze, 2 below.
pub const ROWS: f32 = 36.0;
pub const COLS: f32 = 28.0;
pub const MAZE_TOP: f32 = 3.0;

#[derive(Clone, Copy)]
pub struct View {
    pub ox: f32,
    pub oy: f32,
    pub ts: f32,
}

impl View {
    pub fn fit() -> View {
        let sw = screen_width();
        let sh = screen_height();
        let ts = (sw / COLS).min(sh / ROWS);
        View { ox: (sw - COLS * ts) / 2.0, oy: (sh - ROWS * ts) / 2.0, ts }
    }
    /// maze tile coordinates -> screen
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.ox + x * self.ts, self.oy + (y + MAZE_TOP) * self.ts)
    }
    /// playfield row coordinates (including HUD rows) -> screen
    pub fn row(&self, x: f32, row: f32) -> Vec2 {
        vec2(self.ox + x * self.ts, self.oy + row * self.ts)
    }
}

pub struct Palette {
    pub wall: Color,
    pub wall2: Color,
    pub fill: Color,
    pub dot: Color,
}

pub fn palette(i: usize) -> Palette {
    let c = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
    match i % 6 {
        0 => Palette { wall: c(0.85, 0.30, 1.0), wall2: c(0.95, 0.78, 1.0), fill: c(0.20, 0.04, 0.30), dot: c(1.0, 0.90, 0.70) },
        1 => Palette { wall: c(1.0, 0.30, 0.45), wall2: c(1.0, 0.75, 0.80), fill: c(0.28, 0.04, 0.12), dot: c(0.85, 0.95, 1.0) },
        2 => Palette { wall: c(1.0, 0.60, 0.15), wall2: c(1.0, 0.88, 0.60), fill: c(0.30, 0.12, 0.02), dot: c(0.90, 1.0, 0.95) },
        3 => Palette { wall: c(0.20, 0.90, 0.80), wall2: c(0.75, 1.0, 0.95), fill: c(0.02, 0.20, 0.20), dot: c(1.0, 0.90, 0.75) },
        4 => Palette { wall: c(1.0, 0.85, 0.25), wall2: c(1.0, 0.97, 0.75), fill: c(0.25, 0.18, 0.02), dot: c(0.95, 0.85, 1.0) },
        _ => Palette { wall: c(0.45, 1.0, 0.40), wall2: c(0.85, 1.0, 0.80), fill: c(0.05, 0.22, 0.06), dot: c(1.0, 0.85, 0.90) },
    }
}

fn rgba(c: [f32; 3], a: f32) -> Color {
    Color::new(c[0], c[1], c[2], a)
}
fn with_a(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

pub fn gradient_rect(x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) {
    let v = |px: f32, py: f32, c: Color| Vertex::new(px, py, 0.0, 0.0, 0.0, c);
    let mesh = Mesh {
        vertices: vec![v(x, y, top), v(x + w, y, top), v(x + w, y + h, bottom), v(x, y + h, bottom)],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mesh);
}

/// Soft radial glow made of a centre-coloured fan fading to transparent.
pub fn glow(x: f32, y: f32, r: f32, c: Color) {
    let n = 28;
    let mut verts = vec![Vertex::new(x, y, 0.0, 0.0, 0.0, c)];
    let edge = with_a(c, 0.0);
    for i in 0..=n {
        let a = i as f32 / n as f32 * TAU;
        verts.push(Vertex::new(x + a.cos() * r, y + a.sin() * r, 0.0, 0.0, 0.0, edge));
    }
    let mut idx = Vec::new();
    for i in 1..=n as u16 {
        idx.extend_from_slice(&[0, i, i + 1]);
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

pub fn background(t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    gradient_rect(0.0, 0.0, sw, sh * 0.5, Color::new(0.02, 0.02, 0.07, 1.0), Color::new(0.035, 0.03, 0.10, 1.0));
    gradient_rect(0.0, sh * 0.5, sw, sh * 0.5, Color::new(0.035, 0.03, 0.10, 1.0), Color::new(0.015, 0.015, 0.05, 1.0));
    let r = sw.max(sh);
    glow(sw * 0.5 + (t * 0.1).sin() * sw * 0.1, sh * 0.45, r * 0.55, Color::new(0.10, 0.08, 0.30, 0.35));
}

pub fn draw_maze(v: &View, g: &Game, flash_white: bool) {
    let pal = palette(g.palette_index());
    let ts = v.ts;
    // solid tint inside the wall blocks, ending exactly on the rounded outline
    let bg = Color::new(0.025, 0.022, 0.075, 1.0);
    let fill = Color::new(bg.r + (pal.fill.r - bg.r) * 0.6, bg.g + (pal.fill.g - bg.g) * 0.6, bg.b + (pal.fill.b - bg.b) * 0.6, 1.0);
    for f in &g.maze.fills {
        match *f {
            FillPiece::Rect(x0, y0, x1, y1) => {
                let a = v.p(x0, y0);
                let b = v.p(x1, y1);
                draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, fill);
            }
            FillPiece::Fan(px, py, ax, ay, r, st) => {
                let apex = v.p(px, py);
                let seg = 8;
                let mut verts = vec![Vertex::new(apex.x, apex.y, 0.0, 0.0, 0.0, fill)];
                for k in 0..=seg {
                    let an = st + PI / 2.0 * k as f32 / seg as f32;
                    let q = v.p(ax + an.cos() * r, ay + an.sin() * r);
                    verts.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, fill));
                }
                let mut idx = Vec::new();
                for i in 1..=seg as u16 {
                    idx.extend_from_slice(&[0, i, i + 1]);
                }
                draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
            }
            FillPiece::Ring(cx, cy, r0, r1, st) => {
                let seg = 12;
                let mut verts = Vec::new();
                for k in 0..=seg {
                    let an = st + PI / 2.0 * k as f32 / seg as f32;
                    for r in [r0, r1] {
                        let q = v.p(cx + an.cos() * r, cy + an.sin() * r);
                        verts.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, fill));
                    }
                }
                let mut idx = Vec::new();
                for k in 0..seg as u16 {
                    let b = k * 2;
                    idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
                }
                draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
            }
        }
    }
    let (core, glowc) = if flash_white {
        (Color::new(1.0, 1.0, 1.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0))
    } else {
        (pal.wall2, pal.wall)
    };
    let passes: [(f32, f32, Color); 3] = [(0.42, 0.10, glowc), (0.22, 0.35, glowc), (0.085, 1.0, core)];
    for (wf, a, col) in passes {
        let c = with_a(col, a);
        let w = (wf * ts).max(1.0);
        let hw = w * 0.5;
        // strokes butt-join exactly, so translucent glow passes have no bright seams
        let mut verts: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u16> = Vec::new();
        let flush = |verts: &mut Vec<Vertex>, idx: &mut Vec<u16>| {
            if !idx.is_empty() {
                draw_mesh(&Mesh { vertices: std::mem::take(verts), indices: std::mem::take(idx), texture: None });
            }
        };
        let quad = |verts: &mut Vec<Vertex>, idx: &mut Vec<u16>, p: [Vec2; 4]| {
            let base = verts.len() as u16;
            for q in p {
                verts.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c));
            }
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        for piece in &g.maze.walls {
            if verts.len() > 3000 {
                flush(&mut verts, &mut idx);
            }
            match *piece {
                WallPiece::Line(x0, y0, x1, y1) => {
                    let a = v.p(x0, y0);
                    let b = v.p(x1, y1);
                    let d = (b - a).normalize_or_zero();
                    let n = vec2(-d.y, d.x) * hw;
                    quad(&mut verts, &mut idx, [a + n, b + n, b - n, a - n]);
                }
                WallPiece::Arc(cx, cy, r, start) => {
                    let seg = if r > 0.75 { 14 } else { 8 };
                    for k in 0..seg {
                        let a0 = start + PI / 2.0 * k as f32 / seg as f32;
                        let a1 = start + PI / 2.0 * (k + 1) as f32 / seg as f32;
                        let o = v.p(cx, cy);
                        let rr = r * ts;
                        let pt = |an: f32, rad: f32| o + vec2(an.cos(), an.sin()) * rad;
                        quad(&mut verts, &mut idx, [pt(a0, rr - hw), pt(a0, rr + hw), pt(a1, rr + hw), pt(a1, rr - hw)]);
                    }
                }
                WallPiece::Dot(x, y) => {
                    let p = v.p(x, y);
                    draw_circle(p.x, p.y, w, c);
                }
            }
        }
        flush(&mut verts, &mut idx);
        // rounded ends
        for &(x, y, dx, dy) in &g.maze.caps {
            let p = v.p(x, y);
            let base = dy.atan2(dx) - PI / 2.0;
            let seg = 8;
            let mut cv = vec![Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)];
            for k in 0..=seg {
                let an = base + PI * k as f32 / seg as f32;
                cv.push(Vertex::new(p.x + an.cos() * hw, p.y + an.sin() * hw, 0.0, 0.0, 0.0, c));
            }
            let mut ci = Vec::new();
            for i in 1..=seg as u16 {
                ci.extend_from_slice(&[0, i, i + 1]);
            }
            draw_mesh(&Mesh { vertices: cv, indices: ci, texture: None });
        }
    }
    // pen door
    let a = v.p(maze::DOOR_X0 as f32 - 0.1, maze::DOOR_Y as f32 + 0.5);
    let b = v.p(maze::DOOR_X0 as f32 + 2.1, maze::DOOR_Y as f32 + 0.5);
    draw_line(a.x, a.y, b.x, b.y, ts * 0.32, Color::new(1.0, 0.6, 0.85, 0.25));
    draw_line(a.x, a.y, b.x, b.y, ts * 0.14, Color::new(1.0, 0.72, 0.9, 1.0));
}

pub fn draw_dots(v: &View, g: &Game) {
    let pal = palette(g.palette_index());
    let ts = v.ts;
    let blink = (g.time * 5.0).floor() as i32 % 2 == 0 || g.phase != Phase::Playing;
    for y in 0..H {
        for x in 0..W {
            let d = g.maze.dots[(y * W + x) as usize];
            if d == 0 {
                continue;
            }
            let p = v.p(x as f32 + 0.5, y as f32 + 0.5);
            if d == 1 {
                draw_circle(p.x, p.y, ts * 0.26, with_a(pal.dot, 0.10));
                draw_circle(p.x, p.y, ts * 0.12, pal.dot);
            } else {
                let pulse = 0.5 + 0.5 * (g.time * 6.0).sin();
                glow(p.x, p.y, ts * (0.9 + 0.25 * pulse), with_a(pal.dot, 0.35));
                if blink {
                    draw_circle(p.x, p.y, ts * 0.42, pal.dot);
                    draw_circle(p.x - ts * 0.12, p.y - ts * 0.12, ts * 0.12, Color::new(1.0, 1.0, 1.0, 0.8));
                }
            }
        }
    }
}

/// Filled ellipse with axes `a` and `b` (vectors), optional centre colour.
pub fn ellipse(c: Vec2, a: Vec2, b: Vec2, edge: Color, centre: Color) {
    let n = 28;
    let mut verts = vec![Vertex::new(c.x, c.y, 0.0, 0.0, 0.0, centre)];
    for i in 0..=n {
        let t = i as f32 / n as f32 * TAU;
        let p = c + a * t.cos() + b * t.sin();
        verts.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, edge));
    }
    let mut idx = Vec::new();
    for i in 1..=n as u16 {
        idx.extend_from_slice(&[0, i, i + 1]);
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

fn lerp_c(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

pub const HERO_RGB: [f32; 3] = [0.50, 0.94, 0.76];

/// The belt rank Nubby's headband shows (the current level's bonus belt).
pub static HERO_BELT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The headband is a strip between the lines ly = k + BAND_TILT * lx (k from
/// BAND_LO to BAND_HI) in Nubby's own frame: high over the brow, sloping down
/// to the knot at the back of the head.
const BAND_TILT: f32 = 0.38;
const BAND_LO: f32 = 0.64;
const BAND_HI: f32 = 0.88;
const BAND_RHO: f32 = 1.035;

/// Where the band line for `k` meets the head outline: (back point, front point).
fn band_cut(k: f32) -> Option<(Vec2, Vec2)> {
    let m = BAND_TILT;
    let (a, b, cc) = (1.0 + m * m, 2.0 * k * m, k * k - BAND_RHO * BAND_RHO);
    let disc = b * b - 4.0 * a * cc;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let (x0, x1) = ((-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a));
    Some((vec2(x0, k + m * x0), vec2(x1, k + m * x1)))
}

/// The hero Nubby: a soft pastel-mint round buddy with big glossy eyes, rosy
/// cheeks and a red karate headband; the whole front opens into a big mouth.
pub fn draw_hero(c: Vec2, r: f32, face: Dir, mouth: f32, scale: f32, spin: f32) {
    if scale <= 0.01 {
        return;
    }
    let r = r * scale;
    let ang = match face {
        Dir::Right | Dir::None => 0.0,
        Dir::Down => PI / 2.0,
        Dir::Left => PI,
        Dir::Up => -PI / 2.0,
    } + spin;
    let f = vec2(ang.cos(), ang.sin());
    let mut u = vec2(f.y, -f.x);
    if matches!(face, Dir::Left | Dir::Down) {
        u = -u;
    }
    glow(c.x, c.y, r * 2.2, Color::new(0.55, 1.0, 0.8, 0.16));
    let light = Color::new(0.90, 1.0, 0.95, 1.0);
    let mid = rgba(HERO_RGB, 1.0);
    let deep = Color::new(0.22, 0.66, 0.60, 1.0);
    // headband in the colour of the current belt rank
    let belt = HERO_BELT.load(std::sync::atomic::Ordering::Relaxed).min(6);
    let (band_red, belt_edge) = belt_colors(belt);
    let band_dark = lerp_c(band_red, Color::new(0.0, 0.0, 0.02, 1.0), if belt == 0 { 0.4 } else { 0.5 });
    let band_hl = if belt == 0 { belt_edge } else { lerp_c(band_red, WHITE, if belt == 6 { 0.35 } else { 0.5 }) };
    // headband tails flutter behind the head (drawn first so the head covers their roots)
    let to_w = |lx: f32, ly: f32, rr: f32| c + f * (lx * rr) + u * (ly * rr);
    let flutter = (mouth * 3.0).sin();
    let knot_l = match (band_cut(BAND_LO), band_cut(BAND_HI)) {
        (Some((bl, _)), Some((tl, _))) => ((bl + tl) * 0.5).normalize() * 1.0,
        _ => vec2(-0.9, 0.45),
    };
    for (k, (dx, dy, len)) in [(-1.0f32, -0.30f32, 0.62f32), (-0.70, -0.80, 0.52)].into_iter().enumerate() {
        let d = vec2(dx, dy).normalize();
        let nrm = vec2(-d.y, d.x);
        let segs = 6;
        let mut pts = Vec::new();
        for i in 0..=segs {
            let q = i as f32 / segs as f32;
            let wave = (q * 5.0 + flutter * 1.6 + k as f32 * 1.3).sin() * 0.07 * q;
            let mid = knot_l + d * (len * q) + nrm * wave;
            let w = 0.11 * (1.0 - q) + 0.05;
            pts.push((mid + nrm * w, mid - nrm * w));
        }
        for i in 0..segs {
            let (a0, b0) = pts[i];
            let (a1, b1) = pts[i + 1];
            let (a0, b0, a1, b1) = (to_w(a0.x, a0.y, r), to_w(b0.x, b0.y, r), to_w(a1.x, a1.y, r), to_w(b1.x, b1.y, r));
            let col = if k == 0 { band_red } else { lerp_c(band_red, band_dark, 0.35) };
            draw_triangle(a0, b0, a1, col);
            draw_triangle(b0, b1, a1, col);
        }
        let (ta, tb) = pts[segs];
        let (ta, tb) = (to_w(ta.x, ta.y, r), to_w(tb.x, tb.y, r));
        draw_line(ta.x, ta.y, tb.x, tb.y, (r * 0.05).max(1.0), band_dark);
    }
    // jaw: the body opens like a hinged mouth, up to ~60 degrees each side
    let open = mouth.clamp(0.0, 1.0);
    let half = 0.03 + open * 1.02;
    let r = r * (1.0 + 0.05 * open);
    let lip_up = f * half.cos() + u * half.sin();
    let lip_dn = f * half.cos() - u * half.sin();
    // which way round the circle is "towards u" in screen angles
    let su = if (f.x * u.y - f.y * u.x) > 0.0 { 1.0 } else { -1.0 };
    // soft rim, then the body with a gentle top-left light, leaving the mouth open
    let n = 48;
    // shut: the body closes completely, leaving only the little smile
    let body_half = if open < 0.08 { 0.0 } else { half };
    let start = ang + su * body_half;
    let sweep = su * (TAU - 2.0 * body_half);
    let hinge = c - f * (r * 0.08);
    for (rr, shade) in [(r * 1.06, true), (r, false)] {
        let mut verts = vec![Vertex::new(hinge.x, hinge.y, 0.0, 0.0, 0.0, if shade { deep } else { light })];
        for i in 0..=n {
            let a = start + sweep * i as f32 / n as f32;
            let k = 0.5 + 0.5 * (a - PI * 1.25).cos();
            let col = if shade { Color::new(0.12, 0.45, 0.44, 1.0) } else { lerp_c(deep, lerp_c(mid, light, 0.35), k) };
            verts.push(Vertex::new(c.x + a.cos() * rr, c.y + a.sin() * rr, 0.0, 0.0, 0.0, col));
        }
        let mut idx = Vec::new();
        for i in 1..=n as u16 {
            idx.extend_from_slice(&[0, i, i + 1]);
        }
        draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
    }
    // the headband: a strip across the crown, tilted down towards the front,
    // clipped to the head and kept out of the open mouth
    {
        let (m, rho) = (BAND_TILT, BAND_RHO);
        if let (Some((bl, br)), Some((tl, tr))) = (band_cut(BAND_LO), band_cut(BAND_HI)) {
            let mut poly = vec![bl, br];
            let arc = |from: Vec2, to: Vec2, out: &mut Vec<Vec2>| {
                let (a0, mut a1) = (from.y.atan2(from.x), to.y.atan2(to.x));
                if a1 < a0 {
                    a1 += TAU;
                }
                for i in 1..6 {
                    let a = a0 + (a1 - a0) * i as f32 / 6.0;
                    out.push(vec2(a.cos(), a.sin()) * rho);
                }
            };
            arc(br, tr, &mut poly);
            poly.push(tr);
            poly.push(tl);
            arc(tl, bl, &mut poly);
            // keep the part above the upper lip when the mouth is open
            if body_half > 0.0 {
                let h = vec2(-0.08, 0.0);
                let d = vec2(half.cos(), half.sin());
                let side = |p: Vec2| d.x * (p.y - h.y) - d.y * (p.x - h.x);
                let mut out = Vec::new();
                for i in 0..poly.len() {
                    let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                    let (sp, sq) = (side(p), side(q));
                    if sp >= 0.0 {
                        out.push(p);
                    }
                    if (sp >= 0.0) != (sq >= 0.0) {
                        out.push(p + (q - p) * (sp / (sp - sq)));
                    }
                }
                poly = out;
            }
            if poly.len() >= 3 {
                let cen = poly.iter().fold(Vec2::ZERO, |a, p| a + *p) / poly.len() as f32;
                let shade = |p: Vec2| {
                    let k = ((p.y - m * p.x - BAND_LO) / (BAND_HI - BAND_LO)).clamp(0.0, 1.0);
                    lerp_c(band_dark, lerp_c(band_red, band_hl, 0.3), 0.45 + 0.55 * k)
                };
                let mut verts = vec![{
                    let w = to_w(cen.x, cen.y, r);
                    Vertex::new(w.x, w.y, 0.0, 0.0, 0.0, band_red)
                }];
                for p in &poly {
                    let w = to_w(p.x, p.y, r);
                    verts.push(Vertex::new(w.x, w.y, 0.0, 0.0, 0.0, shade(*p)));
                }
                let n = poly.len() as u16;
                let mut idx = Vec::new();
                for i in 0..n {
                    idx.extend_from_slice(&[0, i + 1, (i + 1) % n + 1]);
                }
                draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
                // crisp edges: dark under-edge, bright highlight along the top
                let lw = (r * 0.045).max(1.0);
                let (b0, b1) = (to_w(bl.x, bl.y, r), to_w(poly[1].x, poly[1].y, r));
                draw_line(b0.x, b0.y, b1.x, b1.y, lw, band_dark);
                if let (Some(i0), Some(i1)) = (poly.iter().position(|p| *p == tr), poly.iter().position(|p| *p == tl)) {
                    let (t0, t1) = (to_w(poly[i0].x, poly[i0].y, r), to_w(poly[i1].x, poly[i1].y, r));
                    draw_line(t0.x, t0.y, t1.x, t1.y, lw * 0.8, band_hl);
                } else if let Some(i1) = poly.iter().position(|p| *p == tl) {
                    // the front was trimmed by the mouth: highlight from the cut to the back
                    let i0 = (i1 + poly.len() - 1) % poly.len();
                    let (t0, t1) = (to_w(poly[i0].x, poly[i0].y, r), to_w(poly[i1].x, poly[i1].y, r));
                    draw_line(t0.x, t0.y, t1.x, t1.y, lw * 0.8, band_hl);
                }
            }
            // the knot at the back of the head
            let kc = to_w(knot_l.x, knot_l.y, r);
            draw_circle(kc.x, kc.y, r * 0.15, band_dark);
            draw_circle(kc.x, kc.y, r * 0.12, band_red);
            draw_circle(kc.x - (f.x - u.x) * r * 0.03, kc.y - (f.y - u.y) * r * 0.03, r * 0.045, band_hl);
        }
    }
    // glossy shine on the brow
    let sh = c + u * (r * 0.34) - f * (r * 0.52);
    ellipse(sh, (u - f).normalize() * (r * 0.16), (u + f).normalize() * (r * 0.09), Color::new(1.0, 1.0, 1.0, 0.0), Color::new(1.0, 1.0, 1.0, 0.55));
    // mouth: a plain, deep shadow inside
    if half > 0.08 {
        let m = 18;
        let mut mv = vec![Vertex::new(hinge.x, hinge.y, 0.0, 0.0, 0.0, Color::new(0.03, 0.04, 0.07, 1.0))];
        for i in 0..=m {
            let a = ang - su * half + su * 2.0 * half * i as f32 / m as f32;
            mv.push(Vertex::new(c.x + a.cos() * r * 0.86, c.y + a.sin() * r * 0.86, 0.0, 0.0, 0.0, Color::new(0.10, 0.13, 0.18, 1.0)));
        }
        let mut mi = Vec::new();
        for i in 1..=m as u16 {
            mi.extend_from_slice(&[0, i, i + 1]);
        }
        draw_mesh(&Mesh { vertices: mv, indices: mi, texture: None });
    }
    // soft lip edges so the shut mouth still reads as a smile
    let lw = (r * 0.06).max(1.0);
    let lipc = Color::new(0.14, 0.42, 0.40, 1.0);
    let inner = 0.62 - 0.45 * open; // a short smile when shut, full lips when open
    draw_line(c.x + lip_up.x * r * inner, c.y + lip_up.y * r * inner, c.x + lip_up.x * r * 0.97, c.y + lip_up.y * r * 0.97, lw, lipc);
    draw_line(c.x + lip_dn.x * r * inner, c.y + lip_dn.y * r * inner, c.x + lip_dn.x * r * 0.97, c.y + lip_dn.y * r * 0.97, lw, lipc);
    // rosy cheek under the eyes, well behind the mouth corner
    let ch = c - f * (r * 0.30) + u * (r * 0.12);
    ellipse(ch, f * (r * 0.15), u * (r * 0.09), Color::new(1.0, 0.5, 0.45, 0.0), Color::new(1.0, 0.5, 0.45, 0.85));
    // big glossy eyes (the far one a little smaller)
    for (k, sz) in [(-0.30f32, 0.18f32), (0.12, 0.23)] {
        let e = c + u * (r * 0.33) + f * (r * k);
        ellipse(e, f * (r * sz * 0.86), u * (r * sz * 1.12), WHITE, WHITE);
        let p = e + f * (r * sz * 0.18) - u * (r * sz * 0.08);
        ellipse(p, f * (r * sz * 0.66), u * (r * sz * 0.9), Color::new(0.10, 0.08, 0.20, 1.0), Color::new(0.26, 0.20, 0.42, 1.0));
        draw_circle(p.x - r * sz * 0.25, p.y - r * sz * 0.35, r * sz * 0.32, WHITE);
        draw_circle(p.x + r * sz * 0.28, p.y + r * sz * 0.3, r * sz * 0.14, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}

pub enum GhostLook {
    Normal,
    Fright { white: bool },
    Eyes,
}

/// A chaser: a flame wisp (round core with three flickering tongues).
/// Frightened wisps go out into grey smoke.
pub fn draw_ghost(c: Vec2, r: f32, col: [f32; 3], look: GhostLook, dir: Dir, t: f32) {
    let (body, show_body) = match look {
        GhostLook::Normal => (rgba(col, 1.0), true),
        GhostLook::Fright { white } => {
            if white {
                (Color::new(0.95, 0.96, 1.0, 1.0), true)
            } else {
                (Color::new(0.42, 0.48, 0.58, 1.0), true)
            }
        }
        GhostLook::Eyes => (WHITE, false),
    };
    let fright = matches!(look, GhostLook::Fright { .. });
    let bc = c + vec2(0.0, r * 0.22);
    if show_body {
        glow(c.x, c.y, r * 2.4, with_a(body, if fright { 0.15 } else { 0.28 }));
        let hot = lerp_c(body, WHITE, 0.55);
        // flame tongues
        for k in [-1.0f32, 1.0, 0.0] {
            let sway = (t * 9.0 + k * 1.9).sin() * r * 0.14;
            let h = if k == 0.0 { 1.25 } else { 0.95 };
            let tip = vec2(bc.x + k * r * 0.42 + sway, bc.y - r * h - (t * 13.0 + k).sin().abs() * r * 0.1);
            let l = vec2(bc.x + k * r * 0.42 - r * 0.42, bc.y - r * 0.15);
            let rr = vec2(bc.x + k * r * 0.42 + r * 0.42, bc.y - r * 0.15);
            draw_triangle(l, rr, tip, body);
        }
        // round core with a hot centre
        ellipse(bc, vec2(r * 0.8, 0.0), vec2(0.0, r * 0.72), body, hot);
        // flicker sparks below
        for k in 0..2 {
            let ph = (t * 2.3 + k as f32 * 0.5).fract();
            let p = bc + vec2((k as f32 - 0.5) * r * 0.7, r * (0.6 + ph * 0.6));
            draw_circle(p.x, p.y, r * 0.09 * (1.0 - ph), with_a(body, 1.0 - ph));
        }
    }
    let (dx, dy) = match dir {
        Dir::None => (0.0, 0.0),
        d => {
            let v = d.v();
            (v.x, v.y)
        }
    };
    let ey = bc.y - r * 0.12;
    match look {
        GhostLook::Fright { white } => {
            let jit = (t * 40.0).sin() * r * 0.03;
            for s in [-1.0f32, 1.0] {
                let e = vec2(bc.x + s * r * 0.3 + jit, ey);
                draw_circle(e.x, e.y, r * 0.2, WHITE);
                draw_circle(e.x, e.y, r * 0.07, if white { Color::new(0.9, 0.1, 0.25, 1.0) } else { Color::new(0.1, 0.1, 0.2, 1.0) });
            }
            ellipse(vec2(bc.x, bc.y + r * 0.3), vec2(r * 0.1, 0.0), vec2(0.0, r * 0.13), Color::new(0.1, 0.1, 0.2, 1.0), Color::new(0.1, 0.1, 0.2, 1.0));
        }
        _ => {
            for s in [-1.0f32, 1.0] {
                let ex = bc.x + s * r * 0.3 + dx * r * 0.12;
                let eyy = ey + dy * r * 0.1;
                // slanted, determined eyes
                ellipse(vec2(ex, eyy), vec2(r * 0.2, -s * r * 0.04), vec2(0.0, r * 0.24), WHITE, WHITE);
                draw_circle(ex + dx * r * 0.1, eyy + dy * r * 0.12, r * 0.11, Color::new(0.08, 0.06, 0.15, 1.0));
            }
            if !show_body {
                // eyes heading home leave a faint trail
                draw_circle(bc.x - dx * r * 0.6, ey - dy * r * 0.6, r * 0.12, Color::new(1.0, 1.0, 1.0, 0.25));
            }
        }
    }
}

/// Bonus belts in karate rank order: white, yellow, orange, green, blue, brown, black.
pub const BELT_NAMES: [&str; 7] = ["WHITE", "YELLOW", "ORANGE", "GREEN", "BLUE", "BROWN", "BLACK"];

fn belt_colors(kind: usize) -> (Color, Color) {
    // (cloth, outline/stitching)
    match kind {
        0 => (Color::new(0.97, 0.97, 0.95, 1.0), Color::new(0.42, 0.45, 0.55, 1.0)),
        1 => (Color::new(1.0, 0.86, 0.16, 1.0), Color::new(0.55, 0.38, 0.0, 1.0)),
        2 => (Color::new(1.0, 0.52, 0.10, 1.0), Color::new(0.50, 0.18, 0.0, 1.0)),
        3 => (Color::new(0.20, 0.74, 0.30, 1.0), Color::new(0.03, 0.30, 0.10, 1.0)),
        4 => (Color::new(0.22, 0.46, 0.96, 1.0), Color::new(0.05, 0.14, 0.45, 1.0)),
        5 => (Color::new(0.56, 0.33, 0.16, 1.0), Color::new(0.24, 0.12, 0.04, 1.0)),
        _ => (Color::new(0.12, 0.12, 0.15, 1.0), Color::new(0.62, 0.62, 0.70, 1.0)),
    }
}

/// A filled four-sided patch with an outline.
fn quad(p: [Vec2; 4], fill: Color, edge: Color, w: f32) {
    draw_triangle(p[0], p[1], p[2], fill);
    draw_triangle(p[0], p[2], p[3], fill);
    for i in 0..4 {
        let (a, b) = (p[i], p[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, w, edge);
    }
}

/// A tied karate belt: the waist band, a square knot and two hanging ends,
/// with stitching rows; the black belt carries gold rank bars.
pub fn draw_bonus(c: Vec2, r: f32, kind: usize, t: f32) {
    let (cloth, edge) = belt_colors(kind);
    glow(c.x, c.y, r * 2.0, Color::new(cloth.r, cloth.g, cloth.b, 0.22));
    let bob = (t * 3.0).sin() * r * 0.04;
    let c = vec2(c.x, c.y + bob);
    let w = (r * 0.07).max(1.0);
    let fine = r > 9.0;
    let dark = lerp_c(cloth, edge, 0.45);
    let stitch = Color::new(edge.r, edge.g, edge.b, 0.75);
    let p = |x: f32, y: f32| vec2(c.x + x * r, c.y + y * r);
    // waist band, curving gently like a belt round a waist
    let segs = 8;
    let band_y = |x: f32| -0.50 + 0.10 * (1.0 - x * x);
    for i in 0..segs {
        let x0 = -0.98 + 1.96 * i as f32 / segs as f32;
        let x1 = -0.98 + 1.96 * (i + 1) as f32 / segs as f32;
        let (y0, y1) = (band_y(x0), band_y(x1));
        draw_triangle(p(x0, y0), p(x1, y1), p(x1, y1 + 0.44), cloth);
        draw_triangle(p(x0, y0), p(x1, y1 + 0.44), p(x0, y0 + 0.44), cloth);
    }
    // band outline and stitching rows
    for i in 0..segs {
        let x0 = -0.98 + 1.96 * i as f32 / segs as f32;
        let x1 = -0.98 + 1.96 * (i + 1) as f32 / segs as f32;
        let (y0, y1) = (band_y(x0), band_y(x1));
        for (off, col, lw) in [(0.0, edge, w), (0.44, edge, w), (0.14, stitch, w * 0.45), (0.30, stitch, w * 0.45)] {
            if lw < w && !fine {
                continue;
            }
            let (a, b) = (p(x0, y0 + off), p(x1, y1 + off));
            draw_line(a.x, a.y, b.x, b.y, lw, col);
        }
    }
    for x in [-0.98f32, 0.98] {
        let (a, b) = (p(x, band_y(x)), p(x, band_y(x) + 0.44));
        draw_line(a.x, a.y, b.x, b.y, w, edge);
    }
    // the two hanging ends, splayed like an upside-down V
    let tails = [
        [p(-0.24, -0.04), p(0.04, 0.02), p(-0.20, 0.88), p(-0.56, 0.78)],
        [p(-0.04, 0.02), p(0.24, -0.04), p(0.58, 0.78), p(0.22, 0.88)],
    ];
    for (k, q) in tails.iter().enumerate() {
        quad(*q, if k == 0 { dark } else { cloth }, edge, w);
        if fine {
            // stitching down the middle of each end
            let (a, b) = ((q[0] + q[1]) * 0.5, (q[2] + q[3]) * 0.5);
            let a = a + (b - a) * 0.15;
            draw_line(a.x, a.y, b.x + (a.x - b.x) * 0.08, b.y + (a.y - b.y) * 0.08, w * 0.45, stitch);
        }
    }
    // black belt: gold rank bars across the right-hand end
    if kind >= 6 {
        let gold = Color::new(1.0, 0.80, 0.22, 1.0);
        for k in 0..2 {
            let s0 = 0.55 + k as f32 * 0.17;
            let s1 = s0 + 0.09;
            let q = tails[1];
            let l = |s: f32| q[0] + (q[3] - q[0]) * s;
            let rr = |s: f32| q[1] + (q[2] - q[1]) * s;
            quad([l(s0), rr(s0), rr(s1), l(s1)], gold, Color::new(0.55, 0.38, 0.0, 1.0), w * 0.5);
        }
    }
    // the square knot over the middle, with a diagonal fold
    let knot = [p(-0.30, -0.54), p(0.30, -0.50), p(0.28, 0.10), p(-0.28, 0.06)];
    quad(knot, cloth, edge, w);
    let (fa, fb) = (p(-0.22, -0.44), p(0.20, 0.02));
    draw_line(fa.x, fa.y, fb.x, fb.y, w * 0.8, dark);
    // a soft sheen along the top of the band
    let sheen = Color::new(1.0, 1.0, 1.0, if kind >= 5 { 0.22 } else { 0.35 });
    for i in 0..segs {
        let x0 = -0.9 + 1.8 * i as f32 / segs as f32;
        let x1 = -0.9 + 1.8 * (i + 1) as f32 / segs as f32;
        if x1 > -0.34 && x0 < 0.34 {
            continue;
        }
        let (a, b) = (p(x0, band_y(x0) + 0.07), p(x1, band_y(x1) + 0.07));
        draw_line(a.x, a.y, b.x, b.y, w * 0.7, sheen);
    }
}

pub fn draw_particles(v: &View, g: &Game) {
    for p in &g.particles {
        let k = (p.life / p.max).clamp(0.0, 1.0);
        let s = v.p(p.pos.x, p.pos.y);
        draw_circle(s.x, s.y, v.ts * p.size * (0.5 + k), rgba(p.color, k));
    }
}

pub fn draw_actors(v: &View, g: &Game) {
    let ts = v.ts;
    let hide_ghosts = (g.phase == Phase::Dying && g.phase_t >= DEATH_FREEZE)
        || (g.phase == Phase::LevelDone && g.phase_t >= 0.9)
        || g.phase == Phase::GameOver;
    // bonus fruit
    if let Some(b) = &g.bonus {
        let bounce = if b.moving { (g.time * 8.0).sin().abs() * 0.25 } else { 0.0 };
        let p = v.p(b.pos.x, b.pos.y - bounce);
        draw_bonus(p, ts * 0.72, b.kind, g.time);
    }
    if !hide_ghosts {
        let sp = g.spec();
        for (i, gh) in g.ghosts.iter().enumerate() {
            if g.phase == Phase::EatPause && gh.state == GState::Eyes && g.popups.iter().any(|p| p.ghost && p.pos.distance(gh.pos) < 0.3) {
                continue; // the score replaces the eaten chaser during the pause
            }
            let look = match gh.state {
                GState::Eyes | GState::Entering => GhostLook::Eyes,
                _ if gh.fright => {
                    let flash_len = sp.flashes as f32 * FLASH_PERIOD;
                    let white = g.fright_t < flash_len && ((g.fright_t / FLASH_PERIOD * 2.0).floor() as i32) % 2 == 0;
                    GhostLook::Fright { white }
                }
                _ => GhostLook::Normal,
            };
            let p = v.p(gh.pos.x, gh.pos.y);
            let t = if g.phase == Phase::Playing || g.demo { g.time } else { 0.0 };
            draw_ghost(p, ts * 0.78, ghost_rgb(i), look, gh.dir, t + i as f32);
        }
    }
    // hero
    let pl = &g.player;
    let p = v.p(pl.pos.x, pl.pos.y);
    // one full chomp per tile travelled, i.e. one bite per dot
    let mouth = if pl.moving || g.phase != Phase::Playing {
        // snappy chomp: lingers wide open, then slams shut once per tile (one bite per dot)
        (0.5 - 0.5 * (pl.mouth * TAU).cos()).powf(0.6)
    } else {
        0.55
    };
    match g.phase {
        Phase::Dying if g.phase_t >= DEATH_FREEZE => {
            let k = ((g.phase_t - DEATH_FREEZE) / (DEATH_ANIM * 0.75)).min(1.0);
            draw_hero(p, ts * 0.8, pl.face, 0.3 + k * 0.7, 1.0 - k, k * k * TAU * 2.0);
        }
        Phase::LevelDone | Phase::Ready => draw_hero(p, ts * 0.8, pl.face, 0.4, 1.0, 0.0),
        Phase::GameOver => {}
        _ => draw_hero(p, ts * 0.8, pl.face, mouth, 1.0, 0.0),
    }
    // star traps (hidden while the hero's death plays out)
    if !(g.phase == Phase::Dying && g.phase_t >= DEATH_FREEZE) && g.phase != Phase::GameOver {
        for tr in &g.traps {
            let p = v.p(tr.tile.0 as f32 + 0.5, tr.tile.1 as f32 + 0.5);
            draw_star_trap(p, ts * 0.62, tr.t);
        }
    }
    // score pop-ups
    for pop in &g.popups {
        let s = v.p(pop.pos.x, pop.pos.y);
        let txt = format!("{}", pop.value);
        let col = if pop.ghost { Color::new(0.45, 0.95, 1.0, 1.0) } else { Color::new(1.0, 0.7, 0.9, 1.0) };
        let rise = if pop.ghost { 0.0 } else { (2.0 - pop.t) * 0.3 * ts };
        font::centered(&txt, s.x, s.y - ts * 0.35 - rise, ts * 0.11, col, 1.0);
    }
}

pub fn draw_hud(v: &View, g: &Game, hi: u32, blink: bool) {
    let ts = v.ts;
    let px = ts / 7.5;
    let label = Color::new(0.95, 0.95, 1.0, 1.0);
    let accent = Color::new(1.0, 0.82, 0.25, 1.0);
    let p = v.row(3.0, 0.4);
    if blink || (g.time * 3.0).floor() as i32 % 2 == 0 || g.phase != Phase::Playing {
        font::glow_text("1UP", p.x, p.y, px, accent, 1.0);
    }
    let s = format!("{:>6}", if g.score == 0 { "00".to_string() } else { g.score.to_string() });
    let p2 = v.row(1.0, 1.5);
    font::glow_text(&s, p2.x, p2.y, px, label, 0.6);
    let c = v.row(14.0, 0.4);
    font::centered("HIGH SCORE", c.x, c.y, px, accent, 1.0);
    let hs = if hi == 0 { "".to_string() } else { hi.to_string() };
    let c2 = v.row(14.0, 1.5);
    font::centered(&hs, c2.x, c2.y, px, label, 0.6);
    let mode = match g.mode {
        Mode::Classic => "CLASSIC",
        Mode::Random => "RANDOM",
    };
    let r = v.row(27.0, 0.4);
    font::glow_text(mode, r.x - font::text_w(mode, px), r.y, px, Color::new(0.6, 0.85, 1.0, 1.0), 0.8);
    let lv = format!("LEVEL {}", g.level);
    let r2 = v.row(27.0, 1.5);
    font::glow_text(&lv, r2.x - font::text_w(&lv, px), r2.y, px, label, 0.6);

    // lives (reserve) bottom-left, recent bonus items bottom-right
    let reserve = g.lives.saturating_sub(if matches!(g.phase, Phase::GameOver) { 0 } else { 1 });
    for i in 0..reserve.min(5) {
        let p = v.row(2.2 + i as f32 * 2.0, 35.15);
        draw_hero(p, ts * 0.72, Dir::Left, 0.35, 1.0, 0.0);
    }
    // Random mode shows three recent fruits so the new-maze button fits
    let shown = if g.mode == Mode::Random { 3 } else { 4 };
    for (i, &k) in g.history.iter().rev().take(shown).enumerate() {
        let p = v.row(25.8 - i as f32 * 2.0, 35.15);
        draw_bonus(p, ts * 0.62, k, g.time);
    }
}

/// A spinning steel throwing-star trap with a pulsing red warning glow.
pub fn draw_star_trap(c: Vec2, r: f32, t: f32) {
    let pulse = 0.5 + 0.5 * (t * 6.0).sin();
    glow(c.x, c.y, r * (1.9 + 0.3 * pulse), Color::new(1.0, 0.2, 0.25, 0.35 + 0.15 * pulse));
    let rot = t * 2.5;
    let steel = Color::new(0.80, 0.85, 0.95, 1.0);
    let dark = Color::new(0.45, 0.50, 0.62, 1.0);
    for k in 0..4 {
        let a = rot + k as f32 * PI / 2.0;
        let tip = c + vec2(a.cos(), a.sin()) * r;
        let l = c + vec2((a + 0.6).cos(), (a + 0.6).sin()) * r * 0.32;
        let rr = c + vec2((a - 0.6).cos(), (a - 0.6).sin()) * r * 0.32;
        draw_triangle(tip, l, c, steel);
        draw_triangle(tip, rr, c, dark);
    }
    draw_circle(c.x, c.y, r * 0.22, Color::new(0.25, 0.28, 0.38, 1.0));
    draw_circle(c.x, c.y, r * 0.1, Color::new(1.0, 0.3, 0.35, 0.6 + 0.4 * pulse));
}

pub fn draw_center_message(v: &View, g: &Game) {
    if let Some((msg, t)) = &g.notice {
        if g.phase == Phase::Playing || g.phase == Phase::EatPause {
            let px = v.ts / 7.5;
            let a = (*t / 0.4).min(1.0);
            let p = v.p(14.0, 17.0);
            font::centered(msg, p.x, p.y + v.ts * 0.15, px, Color::new(1.0, 0.45, 0.5, a), 1.2);
        }
    }
    let ts = v.ts;
    let px = ts / 7.5;
    let y = g.maze.player_row as f32 - 6.0;
    let y = if y < 18.0 { 17.0 } else { 17.0 };
    match g.phase {
        Phase::Ready if !g.demo => {
            if g.first_ready {
                let p = v.p(14.0, 11.0 - 0.0);
                font::centered("PLAYER ONE", p.x, p.y + ts * 0.15, px, Color::new(0.4, 0.95, 1.0, 1.0), 1.0);
            }
            let p = v.p(14.0, y);
            font::centered("READY!", p.x, p.y + ts * 0.15, px, Color::new(1.0, 0.86, 0.2, 1.0), 1.2);
        }
        Phase::GameOver => {
            let p = v.p(14.0, y);
            font::centered("GAME  OVER", p.x, p.y + ts * 0.15, px, Color::new(1.0, 0.25, 0.3, 1.0), 1.2);
        }
        _ => {}
    }
}

fn icon_box(r: Rect) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.06));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(1.0, 1.0, 1.0, 0.25));
}

/// Pause and sound buttons. In play they sit in the free gap of the bottom row
/// (between the lives and the bonus row); on the title only the sound button
/// shows, in the top-right corner of the playfield.
/// Star-trap button (play only), right of the pause button, with the number held.
pub fn draw_trap_button(v: &View, held: u32, t: f32) -> Rect {
    let ts = v.ts;
    let s = ts * 1.7;
    let p = v.row(14.0, 34.27);
    let r = Rect::new(p.x + ts * 2.15, p.y, s, s);
    let on = held > 0;
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.25, 0.3, if on { 0.16 } else { 0.05 }));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(1.0, 0.4, 0.45, if on { 0.7 } else { 0.25 }));
    draw_star_trap(vec2(r.x + s * 0.45, r.y + s * 0.5), s * 0.3, if on { t } else { 0.0 });
    let px = ts / 7.5 * 0.75;
    font::glow_text(&held.to_string(), r.x + s - px * 6.0, r.y + s - px * 7.6, px, if on { WHITE } else { Color::new(0.6, 0.6, 0.7, 1.0) }, 0.6);
    r
}

/// Random mode only: a button that swaps in a freshly generated maze
/// (keyboard N). Sits right of the star-trap button.
pub fn draw_new_maze_button(v: &View, active: bool, t: f32) -> Rect {
    let ts = v.ts;
    let s = ts * 1.7;
    let p = v.row(14.0, 34.27);
    let r = Rect::new(p.x + ts * 4.15, p.y, s, s);
    let col = Color::new(0.45, 1.0, 0.85, if active { 1.0 } else { 0.35 });
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.3, 1.0, 0.8, if active { 0.12 } else { 0.04 }));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(col.r, col.g, col.b, if active { 0.7 } else { 0.25 }));
    // a little maze tile with a circular "regenerate" arrow round it
    let c = vec2(r.x + s * 0.5, r.y + s * 0.5);
    let spin = if active { (t * 0.8).sin() * 0.25 } else { 0.0 };
    let rr = s * 0.3;
    let w = (s * 0.07).max(1.0);
    let seg = 14;
    for k in 0..seg {
        let a0 = spin + 0.5 + (TAU - 1.3) * k as f32 / seg as f32;
        let a1 = spin + 0.5 + (TAU - 1.3) * (k + 1) as f32 / seg as f32;
        draw_line(c.x + a0.cos() * rr, c.y + a0.sin() * rr, c.x + a1.cos() * rr, c.y + a1.sin() * rr, w, col);
    }
    let ae = spin + 0.5 + TAU - 1.3;
    let tip = c + vec2(ae.cos(), ae.sin()) * rr;
    let tang = vec2(-ae.sin(), ae.cos());
    let nrm = vec2(ae.cos(), ae.sin());
    draw_triangle(tip + tang * (s * 0.13), tip + nrm * (s * 0.1), tip - nrm * (s * 0.1), col);
    let q = s * 0.09;
    draw_rectangle_lines(c.x - q * 1.5, c.y - q * 1.5, q * 3.0, q * 3.0, w * 0.8, col);
    draw_line(c.x - q * 0.5, c.y - q * 1.5, c.x - q * 0.5, c.y + q * 0.5, w * 0.8, col);
    draw_line(c.x + q * 0.5, c.y - q * 0.5, c.x + q * 0.5, c.y + q * 1.5, w * 0.8, col);
    r
}

pub fn draw_buttons(v: &View, title: bool, paused: bool, muted: bool) -> (Rect, Rect) {
    let ts = v.ts;
    let s = ts * 1.7;
    let (pr, mr) = if title {
        let p = v.row(28.0, 0.2);
        (Rect::new(-100.0, -100.0, 0.0, 0.0), Rect::new(p.x - s - ts * 0.2, p.y, s, s))
    } else {
        let p = v.row(14.0, 34.27);
        (Rect::new(p.x + ts * 0.15, p.y, s, s), Rect::new(p.x - s - ts * 0.15, p.y, s, s))
    };
    let c = Color::new(1.0, 1.0, 1.0, 0.8);
    if !title {
        let r = pr;
        icon_box(r);
        if paused {
            draw_triangle(vec2(r.x + s * 0.36, r.y + s * 0.28), vec2(r.x + s * 0.36, r.y + s * 0.72), vec2(r.x + s * 0.72, r.y + s * 0.5), c);
        } else {
            draw_rectangle(r.x + s * 0.32, r.y + s * 0.28, s * 0.12, s * 0.44, c);
            draw_rectangle(r.x + s * 0.56, r.y + s * 0.28, s * 0.12, s * 0.44, c);
        }
    }
    let m = mr;
    icon_box(m);
    draw_rectangle(m.x + s * 0.22, m.y + s * 0.4, s * 0.14, s * 0.2, c);
    draw_triangle(vec2(m.x + s * 0.3, m.y + s * 0.5), vec2(m.x + s * 0.52, m.y + s * 0.26), vec2(m.x + s * 0.52, m.y + s * 0.74), c);
    let lw = (ts * 0.09).max(1.5);
    if muted {
        draw_line(m.x + s * 0.6, m.y + s * 0.36, m.x + s * 0.8, m.y + s * 0.64, lw, c);
        draw_line(m.x + s * 0.8, m.y + s * 0.36, m.x + s * 0.6, m.y + s * 0.64, lw, c);
    } else {
        draw_line(m.x + s * 0.62, m.y + s * 0.38, m.x + s * 0.66, m.y + s * 0.62, lw, c);
        draw_line(m.x + s * 0.74, m.y + s * 0.3, m.x + s * 0.8, m.y + s * 0.7, lw, c);
    }
    (pr, mr)
}

/// Whole game scene (used for play and, dimmed, behind the title).
pub fn draw_game(v: &View, g: &Game, hi: u32, show_hud: bool) {
    HERO_BELT.store(g.bonus_kind().min(6), std::sync::atomic::Ordering::Relaxed);
    let flash = g.phase == Phase::LevelDone && g.phase_t >= 1.0 && ((g.phase_t - 1.0) / 0.2) as i32 % 2 == 0;
    let shake = if g.shake > 0.0 {
        vec2((g.time * 90.0).sin(), (g.time * 77.0).cos()) * g.shake * v.ts * 0.12
    } else {
        Vec2::ZERO
    };
    let v2 = View { ox: v.ox + shake.x, oy: v.oy + shake.y, ts: v.ts };
    draw_maze(&v2, g, flash);
    draw_dots(&v2, g);
    draw_particles(&v2, g);
    // characters vanish into the tunnels at the maze edge, as in the arcade
    let left = v2.p(0.0, 0.0).x;
    let right = v2.p(maze::W as f32, 0.0).x;
    let dpi = screen_dpi_scale();
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_gl.scissor(Some(((left * dpi).floor() as i32, 0, ((right - left) * dpi).ceil() as i32, (screen_height() * dpi).ceil() as i32)));
    draw_actors(&v2, g);
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_gl.scissor(None);
    if show_hud {
        draw_hud(v, g, hi, false);
        draw_center_message(&v2, g);
    }
}
