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
        // the five worlds' own colours, and a spare for Random Maze
        0 => Palette { wall: c(0.85, 0.30, 1.0), wall2: c(0.97, 0.82, 1.0), fill: c(0.24, 0.05, 0.36), dot: c(1.0, 0.90, 0.70) },
        1 => Palette { wall: c(0.15, 0.95, 0.52), wall2: c(0.78, 1.0, 0.88), fill: c(0.02, 0.25, 0.13), dot: c(1.0, 0.95, 0.75) },
        2 => Palette { wall: c(0.25, 0.72, 1.0), wall2: c(0.84, 0.97, 1.0), fill: c(0.04, 0.20, 0.36), dot: c(0.92, 0.98, 1.0) },
        3 => Palette { wall: c(0.47, 0.42, 1.0), wall2: c(0.86, 0.85, 1.0), fill: c(0.11, 0.09, 0.34), dot: c(1.0, 0.95, 0.65) },
        4 => Palette { wall: c(1.0, 0.47, 0.10), wall2: c(1.0, 0.88, 0.66), fill: c(0.33, 0.09, 0.03), dot: c(1.0, 0.92, 0.72) },
        _ => Palette { wall: c(1.0, 0.30, 0.50), wall2: c(1.0, 0.82, 0.88), fill: c(0.30, 0.04, 0.13), dot: c(0.88, 0.96, 1.0) },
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

/// A glow that hugs a shape: a soft band running round the outline `pts`
/// (a closed polygon, either winding), `c` at the edge fading to nothing
/// `width` further out. Used for the characters so their glow follows their
/// silhouette instead of sitting in a plain circle.
/// Convex hull (monotone chain), used for wide soft glows so notched outlines
/// don't make the halo cross over itself.
fn hull(pts: &[Vec2]) -> Vec<Vec2> {
    let mut p: Vec<Vec2> = pts.to_vec();
    p.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap().then(a.y.partial_cmp(&b.y).unwrap()));
    if p.len() < 3 {
        return p;
    }
    let cr = |o: Vec2, a: Vec2, b: Vec2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut h: Vec<Vec2> = Vec::with_capacity(p.len() * 2);
    for &q in p.iter().chain(p.iter().rev().skip(1)) {
        while h.len() >= 2 && cr(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    }
    h.pop();
    h
}

pub fn shape_glow(pts: &[Vec2], width: f32, c: Color) {
    let n = pts.len();
    if n < 3 || width <= 0.0 {
        return;
    }
    let mut area = 0.0;
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        area += a.x * b.y - b.x * a.y;
    }
    let out = |e: Vec2| -> Vec2 {
        let v = if area > 0.0 { vec2(e.y, -e.x) } else { vec2(-e.y, e.x) };
        v.normalize_or_zero()
    };
    let edge = with_a(c, 0.0);
    let mut verts: Vec<Vertex> = Vec::with_capacity(n * 4);
    let mut idx: Vec<u16> = Vec::with_capacity(n * 12);
    // per outline point: its inner vertex and the first / last of its outer vertices
    let mut joins: Vec<(u16, u16, u16)> = Vec::with_capacity(n);
    for i in 0..n {
        let p = pts[i];
        let (prev, next) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
        let n0 = out(p - prev);
        let n1 = out(next - p);
        let vi = verts.len() as u16;
        verts.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c));
        let cross = n0.x * n1.y - n0.y * n1.x;
        let convex = cross * area > 0.0;
        let turn = n0.dot(n1).clamp(-1.0, 1.0).acos();
        let first = verts.len() as u16;
        if convex && turn > 0.3 {
            // round the glow over a sharp outward corner
            let steps = (turn / 0.3).ceil() as i32;
            let sgn = cross.signum();
            for k in 0..=steps {
                let a = sgn * turn * k as f32 / steps as f32;
                let d = vec2(n0.x * a.cos() - n0.y * a.sin(), n0.x * a.sin() + n0.y * a.cos());
                let q = p + d * width;
                verts.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, edge));
            }
            for k in 0..steps as u16 {
                idx.extend_from_slice(&[vi, first + k, first + k + 1]);
            }
        } else {
            let mut nm = (n0 + n1).normalize_or_zero();
            if nm == Vec2::ZERO {
                nm = n1;
            }
            let k = (1.0 / nm.dot(n1).max(0.6)).min(1.3);
            // in a notch the halo would cross the opposite side, so keep it short
            let reach = if convex || turn < 0.3 { width * k } else { width * 0.3 };
            let q = p + nm * reach;
            verts.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, edge));
        }
        let last = verts.len() as u16 - 1;
        joins.push((vi, first, last));
    }
    for i in 0..n {
        let (vi, _, li) = joins[i];
        let (vj, fj, _) = joins[(i + 1) % n];
        idx.extend_from_slice(&[vi, li, fj, vi, fj, vj]);
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

/// Fill a polygon that is star-shaped around `centre` with a gradient from
/// `inner` (at the centre) to `outer` (at the outline).
pub fn fan_fill(centre: Vec2, pts: &[Vec2], inner: Color, outer: Color) {
    let mut verts = vec![Vertex::new(centre.x, centre.y, 0.0, 0.0, 0.0, inner)];
    for p in pts {
        verts.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, outer));
    }
    let n = pts.len() as u16;
    let mut idx = Vec::with_capacity(pts.len() * 3);
    for i in 0..n {
        idx.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]);
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

/// The colour of a glossy surface facing `n` (x right, y down, z toward us), lit from the
/// upper left, with cool light off the sky and `bounce` coming up from below.
pub fn shine(base: Color, n: Vec3, gloss: f32, bounce: Color) -> Color {
    let l = vec3(-0.45, -0.66, 0.60);
    let half = vec3(-0.25, -0.37, 0.895);
    let d = ((n.dot(l) + 0.30) / 1.30).max(0.0);
    let spec = n.dot(half).max(0.0).powi(38) * gloss;
    let edge = (1.0 - n.z).max(0.0).powi(3);
    let up = (0.5 - 0.5 * n.y).max(0.0);
    let one = |b: f32, sky: f32, bo: f32| (b * (0.50 + 0.14 * up + 0.62 * d * d) + spec + edge * (up * sky * 0.55 + (1.0 - up) * bo * 0.55)).min(1.0);
    Color::new(one(base.r, 0.75, bounce.r), one(base.g, 0.90, bounce.g), one(base.b, 1.0, bounce.b), base.a)
}

/// Set on slow hardware: the same pictures from fewer triangles.
pub static LEAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn lean() -> bool {
    LEAN.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    static BAKED: std::cell::RefCell<Vec<(u64, RenderTarget)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Draw the whole screen from a picture of what `draw` draws, made the first time and
/// whenever `key` (or the screen's size) changes. Two are kept: the maze, and its flash.
fn baked(key: u64, draw: impl Fn()) {
    let dpi = screen_dpi_scale();
    let (w, h) = (screen_width(), screen_height());
    let px = ((w * dpi).round().max(1.0) as u32, (h * dpi).round().max(1.0) as u32);
    let key = key ^ ((px.0 as u64) << 32 | px.1 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let have = BAKED.with(|b| b.borrow().iter().find(|(k, _)| *k == key).map(|(_, rt)| rt.clone()));
    let rt = have.unwrap_or_else(|| {
        // (the older of the two makes room first: they're as big as the screen)
        let spare = BAKED.with(|b| if b.borrow().len() >= 2 { b.borrow_mut().pop().map(|(_, rt)| rt) } else { None });
        let rt = spare.filter(|rt| rt.texture.size() == vec2(px.0 as f32, px.1 as f32)).unwrap_or_else(|| render_target(px.0, px.1));
        rt.texture.set_filter(FilterMode::Linear);
        push_camera_state();
        set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h)) });
        clear_background(BLACK);
        draw();
        pop_camera_state();
        BAKED.with(|b| b.borrow_mut().insert(0, (key, rt.clone())));
        rt
    });
    draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: true, ..Default::default() });
}

/// Fill the outline `pts` (star-shaped round `hub`) as if it were round: a ball of radius
/// `r` about `c`, lit.
pub fn solid(hub: Vec2, pts: &[Vec2], c: Vec2, r: f32, base: impl Fn(Vec2) -> Color, gloss: f32, bounce: Color) {
    // (fewer on a box that can't run the new look: it needs Classic to be quick)
    let rings: usize = if lean() { 4 } else { 9 };
    let n = pts.len();
    let at = |p: Vec2| {
        let q = (p - c) / r;
        let m = q.length_squared().min(0.985);
        let q = q.normalize_or_zero() * m.sqrt();
        let k = shine(base(p), vec3(q.x, q.y, (1.0 - m).sqrt()), gloss, bounce);
        Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, k)
    };
    let mut verts = Vec::with_capacity(n * rings + 1);
    verts.push(at(hub));
    for k in 1..=rings {
        let q = 1.0 - (1.0 - k as f32 / rings as f32).powf(1.5);
        verts.extend(pts.iter().map(|p| at(hub + (*p - hub) * q)));
    }
    let mut idx = Vec::with_capacity(n * rings * 6);
    for i in 0..n {
        let j = (i + 1) % n;
        idx.extend_from_slice(&[0, 1 + i as u16, 1 + j as u16]);
        for k in 0..rings - 1 {
            let (a, b) = ((1 + k * n) as u16, (1 + (k + 1) * n) as u16);
            let (i, j) = (i as u16, j as u16);
            idx.extend_from_slice(&[a + i, b + i, b + j, a + i, b + j, a + j]);
        }
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

/// A lit ball.
pub fn orb(c: Vec2, r: f32, base: Color, gloss: f32, bounce: Color) {
    let pts: Vec<Vec2> = (0..if r < 9.0 { 14 } else { 26 }).map(|i| c + Vec2::from_angle(i as f32 / if r < 9.0 { 14.0 } else { 26.0 } * TAU) * r).collect();
    solid(c, &pts, c, r, |_| base, gloss, bounce);
}

/// The soft shadow somebody casts on the table.
pub fn shadow(c: Vec2, r: f32) {
    ellipse(c + vec2(r * 0.10, r * 0.62), vec2(r * 1.18, 0.0), vec2(0.0, r * 0.66), Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.01, 0.80));
}

/// A closed polyline along `pts`.
pub fn outline(pts: &[Vec2], w: f32, c: Color) {
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_line(a.x, a.y, b.x, b.y, w, c);
        draw_circle(a.x, a.y, w * 0.5, c);
    }
}

/// Nubby's silhouette (the round body with the mouth cut out), matching
/// draw_hero, for his glow and the shield aura.
pub fn hero_outline(c: Vec2, r: f32, face: Dir, mouth: f32, scale: f32, spin: f32, grow: f32) -> Vec<Vec2> {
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
    let su = if (f.x * u.y - f.y * u.x) > 0.0 { 1.0 } else { -1.0 };
    let open = mouth.clamp(0.0, 1.0);
    let half = 0.03 + open * 1.02;
    let rr = r * (1.0 + 0.05 * open) * 1.06 + grow;
    let n = 40;
    if open < 0.08 {
        return (0..n).map(|i| c + vec2((TAU * i as f32 / n as f32).cos(), (TAU * i as f32 / n as f32).sin()) * rr).collect();
    }
    let start = ang + su * half;
    let sweep = su * (TAU - 2.0 * half);
    // pushing the outline outwards moves the hinge forward into the mouth gap
    let hinge = c - f * (r * 0.08) + f * (grow / half.sin().max(0.3)).min(rr * 0.8);
    let mut pts = vec![hinge];
    for i in 0..=n {
        let a = start + sweep * i as f32 / n as f32;
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    pts
}

/// Behind the Classic menus: the city, held well back.
pub fn background(t: f32) {
    crate::scenery::draw(0, screen_height() * 0.84, t);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.008, 0.006, 0.030, 0.50));
}

/// Many small circles in a few draw calls (instead of one call apiece): dots and
/// particles. Small circles get fewer sides, which nobody can see.
pub struct Circles {
    verts: Vec<Vertex>,
    idx: Vec<u16>,
}

impl Circles {
    pub fn new() -> Self {
        Circles { verts: Vec::with_capacity(4096), idx: Vec::with_capacity(8192) }
    }

    pub fn add(&mut self, x: f32, y: f32, r: f32, c: Color) {
        if r <= 0.0 || c.a <= 0.0 {
            return;
        }
        let n: u16 = if r < 3.0 { 8 } else if r < 8.0 { 12 } else { 20 };
        // (kept well inside the room set in main.rs for one draw call)
        if self.verts.len() + n as usize + 2 > 9000 || self.idx.len() + 3 * n as usize > 14000 {
            self.flush();
        }
        let base = self.verts.len() as u16;
        self.verts.push(Vertex::new(x, y, 0.0, 0.0, 0.0, c));
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            self.verts.push(Vertex::new(x + a.cos() * r, y + a.sin() * r, 0.0, 0.0, 0.0, c));
        }
        for i in 0..n {
            self.idx.extend_from_slice(&[base, base + 1 + i, base + 1 + (i + 1) % n]);
        }
    }

    pub fn flush(&mut self) {
        if !self.idx.is_empty() {
            draw_mesh(&Mesh { vertices: std::mem::take(&mut self.verts), indices: std::mem::take(&mut self.idx), texture: None });
            self.verts.reserve(4096);
            self.idx.reserve(8192);
        }
    }
}

thread_local! {
    /// The maze's walls and fills as ready-made meshes, for the game and the title's
    /// demo (two mazes on screen at most). They only change with the maze, its size
    /// on screen, its colours or the end-of-level flash, so they're built once
    /// rather than every frame.
    static MAZE_CACHE: std::cell::RefCell<Vec<(u64, Vec<Mesh>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Set while the maze is being built into the cache: draws are kept, not drawn.
    static RECORD: std::cell::RefCell<Option<Vec<Mesh>>> = const { std::cell::RefCell::new(None) };
}

fn maze_key(v: &View, g: &Game, flash_white: bool) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.ts.to_bits().hash(&mut h);
    g.palette_index().hash(&mut h);
    flash_white.hash(&mut h);
    // which maze: where it lives, the level, and a few of its pieces
    (&g.maze as *const _ as usize).hash(&mut h);
    g.level.hash(&mut h);
    g.maze.walls.len().hash(&mut h);
    g.maze.fills.len().hash(&mut h);
    let n = g.maze.walls.len();
    for w in [g.maze.walls.first(), g.maze.walls.get(n / 2), g.maze.walls.last()].into_iter().flatten() {
        format!("{w:?}").hash(&mut h);
    }
    h.finish()
}

/// draw_mesh, or into the cache while it's being built.
fn put_mesh(m: Mesh) {
    let left = RECORD.with(|r| match r.borrow_mut().as_mut() {
        Some(list) => {
            list.push(m);
            None
        }
        None => Some(m),
    });
    if let Some(m) = left {
        draw_mesh(&m);
    }
}

/// A filled circle as a mesh (so it can be cached).
fn put_circle(x: f32, y: f32, r: f32, c: Color) {
    let mut cs = Circles::new();
    cs.add(x, y, r, c);
    put_mesh(Mesh { vertices: cs.verts, indices: cs.idx, texture: None });
}

/// The maze, from the cache when it's unchanged; the cache is laid out with the
/// maze's corner at 0,0 and moved into place (so a screen shake doesn't rebuild it).
pub fn draw_maze(v: &View, g: &Game, flash_white: bool) {
    let key = maze_key(&View { ox: 0.0, oy: 0.0, ts: v.ts }, g, flash_white);
    let hit = MAZE_CACHE.with(|c| c.borrow().iter().any(|(k, _)| *k == key));
    if !hit {
        RECORD.with(|r| *r.borrow_mut() = Some(Vec::new()));
        build_maze(&View { ox: 0.0, oy: 0.0, ts: v.ts }, g, flash_white);
        let meshes = RECORD.with(|r| r.borrow_mut().take()).unwrap_or_default();
        MAZE_CACHE.with(|c| {
            let mut c = c.borrow_mut();
            c.insert(0, (key, meshes));
            c.truncate(4);
        });
    }
    let gl = unsafe { get_internal_gl() };
    gl.quad_gl.push_model_matrix(Mat4::from_translation(vec3(v.ox, v.oy, 0.0)));
    MAZE_CACHE.with(|c| {
        if let Some((_, ms)) = c.borrow().iter().find(|(k, _)| *k == key) {
            for m in ms {
                draw_mesh(m);
            }
        }
    });
    let gl = unsafe { get_internal_gl() };
    gl.quad_gl.pop_model_matrix();
}

fn build_maze(v: &View, g: &Game, flash_white: bool) {
    let pal = palette(g.palette_index());
    let ts = v.ts;
    // solid tint inside the wall blocks, ending exactly on the rounded outline
    let bg = Color::new(0.025, 0.022, 0.075, 1.0);
    let fill = Color::new(bg.r + (pal.fill.r - bg.r) * 0.6, bg.g + (pal.fill.g - bg.g) * 0.6, bg.b + (pal.fill.b - bg.b) * 0.6, 1.0);
    // blocks catch more light toward the top of the table
    let (y0, y1) = (v.p(0.0, 0.0).y, v.p(0.0, maze::H as f32).y);
    let lit = |x: f32, y: f32| {
        let k = 1.45 - 0.80 * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0) + 0.10 * ((x + y) / (ts * 5.0)).sin();
        Vertex::new(x, y, 0.0, 0.0, 0.0, Color::new(fill.r * k, fill.g * k, fill.b * k, 1.0))
    };
    for f in &g.maze.fills {
        match *f {
            FillPiece::Rect(x0, y0, x1, y1) => {
                let a = v.p(x0, y0);
                let b = v.p(x1, y1);
                put_mesh(Mesh { vertices: vec![lit(a.x, a.y), lit(b.x, a.y), lit(b.x, b.y), lit(a.x, b.y)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
            }
            FillPiece::Fan(px, py, ax, ay, r, st) => {
                let apex = v.p(px, py);
                let seg = 8;
                let mut verts = vec![lit(apex.x, apex.y)];
                for k in 0..=seg {
                    let an = st + PI / 2.0 * k as f32 / seg as f32;
                    let q = v.p(ax + an.cos() * r, ay + an.sin() * r);
                    verts.push(lit(q.x, q.y));
                }
                let mut idx = Vec::new();
                for i in 1..=seg as u16 {
                    idx.extend_from_slice(&[0, i, i + 1]);
                }
                put_mesh(Mesh { vertices: verts, indices: idx, texture: None });
            }
            FillPiece::Ring(cx, cy, r0, r1, st) => {
                let seg = 12;
                let mut verts = Vec::new();
                for k in 0..=seg {
                    let an = st + PI / 2.0 * k as f32 / seg as f32;
                    for r in [r0, r1] {
                        let q = v.p(cx + an.cos() * r, cy + an.sin() * r);
                        verts.push(lit(q.x, q.y));
                    }
                }
                let mut idx = Vec::new();
                for k in 0..seg as u16 {
                    let b = k * 2;
                    idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
                }
                put_mesh(Mesh { vertices: verts, indices: idx, texture: None });
            }
        }
    }
    let (core, glowc) = if flash_white {
        (Color::new(1.0, 1.0, 1.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0))
    } else {
        (pal.wall2, pal.wall)
    };
    // (width, strength, colour, how far down): a shadow on the table, light spilling out,
    // the tube itself with a shaded underside, and a shine along the top of it
    let deep = Color::new(glowc.r * 0.45, glowc.g * 0.45, glowc.b * 0.45, 1.0);
    let passes: [(f32, f32, Color, f32); 9] = [
        (0.62, 0.22, BLACK, 0.26),
        (0.34, 0.34, BLACK, 0.20),
        (1.30, 0.035, glowc, 0.0),
        (0.80, 0.07, glowc, 0.0),
        (0.46, 0.13, glowc, 0.0),
        (0.250, 1.0, deep, 0.025),
        (0.185, 1.0, glowc, 0.0),
        (0.095, 1.0, core, -0.015),
        (0.035, 0.95, WHITE, -0.035),
    ];
    let flat = *v;
    for (wf, a, col, down) in passes {
        let v = &View { ox: flat.ox, oy: flat.oy + down * ts, ts };
        let c = with_a(col, a);
        let w = (wf * ts).max(1.0);
        let hw = w * 0.5;
        // strokes butt-join exactly, so translucent glow passes have no bright seams
        let mut verts: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u16> = Vec::new();
        let flush = |verts: &mut Vec<Vertex>, idx: &mut Vec<u16>| {
            if !idx.is_empty() {
                put_mesh(Mesh { vertices: std::mem::take(verts), indices: std::mem::take(idx), texture: None });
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
                    put_circle(p.x, p.y, w, c);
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
            put_mesh(Mesh { vertices: cv, indices: ci, texture: None });
        }
    }
    // pen door
    let a = v.p(maze::DOOR_X0 as f32 - 0.1, maze::DOOR_Y as f32 + 0.5);
    let b = v.p(maze::DOOR_X0 as f32 + 2.1, maze::DOOR_Y as f32 + 0.5);
    put_line(a, b, ts * 0.32, Color::new(1.0, 0.6, 0.85, 0.25));
    put_line(a, b, ts * 0.14, Color::new(1.0, 0.72, 0.9, 1.0));
}

fn put_rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    let v = |a: f32, b: f32| Vertex::new(a, b, 0.0, 0.0, 0.0, c);
    put_mesh(Mesh { vertices: vec![v(x, y), v(x + w, y), v(x + w, y + h), v(x, y + h)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

fn put_line(a: Vec2, b: Vec2, w: f32, c: Color) {
    let d = (b - a).normalize_or_zero();
    let n = vec2(-d.y, d.x) * w * 0.5;
    let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c);
    put_mesh(Mesh { vertices: vec![v(a + n), v(b + n), v(b - n), v(a - n)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

pub fn draw_dots(v: &View, g: &Game) {
    let pal = palette(g.palette_index());
    let ts = v.ts;
    let blink = (g.time * 5.0).floor() as i32 % 2 == 0 || g.phase != Phase::Playing;
    let mut cs = Circles::new();
    for y in 0..H {
        for x in 0..W {
            let d = g.maze.dots[(y * W + x) as usize];
            if d == 0 {
                continue;
            }
            let p = v.p(x as f32 + 0.5, y as f32 + 0.5);
            if d == 1 {
                if !lean() {
                    cs.add(p.x, p.y, ts * 0.34, with_a(pal.dot, 0.06));
                    cs.add(p.x, p.y, ts * 0.22, with_a(pal.dot, 0.15));
                }
                cs.add(p.x, p.y, ts * 0.135, pal.dot);
                cs.add(p.x - ts * 0.035, p.y - ts * 0.04, ts * 0.055, WHITE);
            } else {
                // (power pills are few: drawn in order, over the dots so far)
                cs.flush();
                // the boss is putting this one out: it shrinks and stutters as a ring closes on it
                let out = g.guttering((x, y));
                if out > 0.0 {
                    let b = crate::tricks_flat::boss_color(g.boss());
                    let st = 0.5 + 0.5 * (g.time * (14.0 + 22.0 * out)).sin();
                    let r = ts * 0.42 * (1.0 - 0.45 * out);
                    glow(p.x, p.y, ts * 1.7, with_a(b, 0.35 + 0.35 * st));
                    orb(p, r, lerp_c(lerp_c(pal.dot, b, (out * 2.0).min(1.0)), BLACK, 0.55 * out * st), 0.9, b);
                    draw_circle_lines(p.x, p.y, ts * (1.55 - 1.0 * out), ts * 0.10, with_a(b, 0.95));
                    draw_circle_lines(p.x, p.y, ts * (1.55 - 1.0 * out), ts * 0.035, WHITE);
                    continue;
                }
                let pulse = 0.5 + 0.5 * (g.time * 6.0).sin();
                glow(p.x, p.y, ts * (0.9 + 0.25 * pulse), with_a(pal.dot, 0.35));
                if blink {
                    let r = ts * 0.42;
                    ellipse(p, vec2(r, 0.0), vec2(0.0, r), lerp_c(pal.dot, pal.wall, 0.15), Color::new(1.0, 1.0, 0.97, 1.0));
                    draw_circle(p.x - ts * 0.13, p.y - ts * 0.15, ts * 0.09, WHITE);
                    let a = g.time * 1.6;
                    let n = 26;
                    for i in 0..n {
                        let q = |k: usize| p + vec2((a + k as f32 / n as f32 * TAU).cos(), (a + k as f32 / n as f32 * TAU).sin()) * ts * 0.60;
                        draw_line(q(i).x, q(i).y, q(i + 1).x, q(i + 1).y, ts * 0.055, with_a(pal.wall2, i as f32 / n as f32));
                    }
                }
            }
        }
    }
    cs.flush();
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
    if let Some(e) = crate::gfx::engine() {
        return crate::gfx::show::hero(e, c, r * scale, face, mouth, spin);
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
    shadow(c, r);
    // a mint glow that hugs Nubby's outline, mouth and all
    let sil = hero_outline(c, r, face, mouth, 1.0, spin, 0.0);
    shape_glow(&sil, r * 1.1, Color::new(0.55, 1.0, 0.8, 0.16));
    shape_glow(&sil, r * 0.4, Color::new(0.6, 1.0, 0.85, 0.28));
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
    for (rr, shade) in [(r * 1.045, true), (r, false)] {
        let mut pts = vec![];
        if body_half > 0.0 {
            pts.push(hinge);
        }
        for i in 0..n {
            let a = start + sweep * i as f32 / (n - (body_half > 0.0) as usize) as f32;
            pts.push(c + vec2(a.cos(), a.sin()) * rr);
        }
        if shade {
            fan_fill(hinge, &pts, Color::new(0.03, 0.24, 0.23, 1.0), Color::new(0.03, 0.24, 0.23, 1.0));
        } else {
            solid(hinge, &pts, c, rr, |_| Color::new(0.30, 0.93, 0.70, 1.0), 0.85, Color::new(0.35, 1.0, 0.95, 1.0));
        }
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
    // a window's reflection, always from the same side whichever way he faces
    let sh = c + vec2(-0.40, -0.56) * r;
    if (sh - c).normalize().dot(f) < half.cos() || body_half == 0.0 {
        ellipse(sh, vec2(0.80, -0.60) * r * 0.20, vec2(0.60, 0.80) * r * 0.085, Color::new(1.0, 1.0, 1.0, 0.0), Color::new(1.0, 1.0, 1.0, 0.95));
    }
    // mouth: a plain, deep shadow inside
    if half > 0.08 {
        let m = 18;
        let mut mv = vec![Vertex::new(hinge.x, hinge.y, 0.0, 0.0, 0.0, Color::new(0.10, 0.005, 0.03, 1.0))];
        for i in 0..=m {
            let a = ang - su * half + su * 2.0 * half * i as f32 / m as f32;
            mv.push(Vertex::new(c.x + a.cos() * r * 0.86, c.y + a.sin() * r * 0.86, 0.0, 0.0, 0.0, Color::new(0.50, 0.05, 0.12, 1.0)));
        }
        let mut mi = Vec::new();
        for i in 1..=m as u16 {
            mi.extend_from_slice(&[0, i, i + 1]);
        }
        draw_mesh(&Mesh { vertices: mv, indices: mi, texture: None });
        // the tongue, lying on the lower jaw
        if open > 0.2 {
            let d = f * (half * 0.52).cos() - u * (half * 0.52).sin();
            let across = vec2(-d.y, d.x) * r * 0.50 * (half * 0.40).sin();
            ellipse(c + d * r * 0.50, d * r * 0.30, across, Color::new(0.80, 0.18, 0.26, 1.0), Color::new(1.0, 0.52, 0.55, 1.0));
        }
    }
    // soft lip edges so the shut mouth still reads as a smile
    let lw = (r * 0.06).max(1.0);
    let lipc = Color::new(0.04, 0.28, 0.27, 1.0);
    let inner = 0.62 - 0.45 * open; // a short smile when shut, full lips when open
    draw_line(c.x + lip_up.x * r * inner, c.y + lip_up.y * r * inner, c.x + lip_up.x * r * 0.97, c.y + lip_up.y * r * 0.97, lw, lipc);
    draw_line(c.x + lip_dn.x * r * inner, c.y + lip_dn.y * r * inner, c.x + lip_dn.x * r * 0.97, c.y + lip_dn.y * r * 0.97, lw, lipc);
    // rosy cheek under the near eye, well behind the mouth corner
    let ch = c - f * (r * 0.30) + u * (r * 0.02);
    ellipse(ch, f * (r * 0.14), u * (r * 0.08), Color::new(1.0, 0.5, 0.45, 0.0), Color::new(1.0, 0.5, 0.45, 0.8));
    // two neat glossy eyes tucked between the headband and the mouth, their
    // line following the tilt of the band (the far one a little smaller); sized
    // so the fully open mouth and the band never touch them
    let ink = Color::new(0.08, 0.10, 0.16, 1.0);
    for (k, sz, up) in [(-0.50f32, 0.14f32, 0.23f32), (-0.16, 0.175, 0.31)] {
        let e = c + u * (r * up) + f * (r * k);
        let (ax, ay) = (sz * 0.86, sz * 1.12);
        // a fine dark rim keeps the eye crisp at small sizes
        let rim = (r * 0.035).max(0.8);
        ellipse(e, f * (r * ax + rim), u * (r * ay + rim), ink, ink);
        ellipse(e, f * (r * ax), u * (r * ay), Color::new(0.88, 0.93, 0.98, 1.0), WHITE);
        // iris looks the way Nubby is going
        let p = e + f * (r * sz * 0.2) - u * (r * sz * 0.06);
        ellipse(p, f * (r * sz * 0.62), u * (r * sz * 0.86), Color::new(0.10, 0.08, 0.20, 1.0), Color::new(0.30, 0.24, 0.50, 1.0));
        draw_circle(p.x, p.y, r * sz * 0.3, Color::new(0.05, 0.04, 0.10, 1.0));
        // catch-lights
        let hl = p + u * (r * sz * 0.34) - f * (r * sz * 0.2);
        draw_circle(hl.x, hl.y, r * sz * 0.26, WHITE);
        let hl2 = p - u * (r * sz * 0.36) + f * (r * sz * 0.26);
        draw_circle(hl2.x, hl2.y, r * sz * 0.11, Color::new(1.0, 1.0, 1.0, 0.85));
        // a soft upper lid line for a friendlier, more finished look
        let lid0 = e + u * (r * ay * 0.92) - f * (r * ax * 0.7);
        let lid1 = e + u * (r * ay * 1.04) + f * (r * ax * 0.1);
        let lid2 = e + u * (r * ay * 0.86) + f * (r * ax * 0.8);
        let lw = (r * 0.04).max(1.0);
        draw_line(lid0.x, lid0.y, lid1.x, lid1.y, lw, ink);
        draw_line(lid1.x, lid1.y, lid2.x, lid2.y, lw, ink);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhostLook {
    Normal,
    Fright { white: bool },
    Eyes,
}

/// A chaser: a flame wisp (round core with three flickering tongues).
/// Frightened wisps go out into grey smoke.
/// Edible chasers: a bold electric blue that reads instantly against the maze
/// and the four chasers' own colours.
pub const EDIBLE_RGB: [f32; 3] = [0.14, 0.34, 1.0];

/// The shield around Nubby: a cyan aura that hugs his outline (`front` false,
/// drawn behind him, with a ripple rolling outward) and a bright rim with
/// sparks running round it (`front` true). It flickers in its last second, or
/// once it has blocked a chaser, so the player can see it is about to drop.
#[allow(clippy::too_many_arguments)]
pub fn draw_shield(c: Vec2, r: f32, face: Dir, mouth: f32, t: f32, left: f32, hit: bool, front: bool) {
    if let Some(e) = crate::gfx::engine() {
        if front {
            crate::gfx::show::shield(e, c, r, (left * 2.0).min(1.0), hit, t);
        }
        return;
    }
    let mut a = 0.85 + 0.15 * (t * 6.0).sin();
    if left < 1.0 || hit {
        a *= 0.35 + 0.65 * (t * 22.0).sin().abs();
    }
    let cyan = Color::new(0.45, 0.92, 1.0, 1.0);
    let pulse = r * 0.03 * (t * 5.0).sin();
    if !front {
        let sil = hero_outline(c, r, face, mouth, 1.0, 0.0, r * 0.1 + pulse);
        shape_glow(&sil, r * 1.7, with_a(cyan, 0.5 * a));
        shape_glow(&sil, r * 0.55, Color::new(0.75, 1.0, 1.0, 0.65 * a));
        let ph = (t * 1.25).fract();
        let rip = hero_outline(c, r, face, mouth, 1.0, 0.0, r * (0.2 + 0.9 * ph));
        outline(&rip, (r * 0.07).max(1.0), with_a(cyan, 0.6 * (1.0 - ph) * a));
        return;
    }
    let sil = hero_outline(c, r, face, mouth, 1.0, 0.0, r * 0.16 + pulse);
    outline(&sil, (r * 0.24).max(3.0), with_a(cyan, 0.35 * a));
    outline(&sil, (r * 0.1).max(2.0), with_a(cyan, 0.9 * a));
    outline(&sil, (r * 0.04).max(1.0), Color::new(0.95, 1.0, 1.0, a));
    // three sparks racing round the rim
    let n = sil.len();
    for k in 0..3 {
        let q = sil[(((t * 0.45 + k as f32 / 3.0).fract()) * n as f32) as usize % n];
        glow(q.x, q.y, r * 0.55, Color::new(1.0, 0.93, 0.55, 0.7 * a));
        draw_circle(q.x, q.y, r * 0.11, Color::new(1.0, 1.0, 0.9, a));
    }
}

/// Outline of a chaser: a hooded head with a slight peak, robe sides that
/// flare a little, and a ragged, smoky hem whose points flicker.
pub fn bully_outline(bc: Vec2, r: f32, t: f32) -> Vec<Vec2> {
    let mut pts = Vec::new();
    // hood: right side, over the top, to the left side
    let n = 18;
    for i in 0..=n {
        let a = -(i as f32 / n as f32) * PI;
        let peak = (1.0 - ((a + PI / 2.0).abs() / (PI / 2.0))).max(0.0).powf(3.0);
        pts.push(bc + vec2(a.cos() * r * 0.84, -r * 0.12 + a.sin() * r * (0.84 + 0.18 * peak)));
    }
    pts.push(bc + vec2(-r * 0.88, r * 0.22));
    pts.push(bc + vec2(-r * 0.93, r * 0.52));
    // ragged hem, left to right: four flickering points
    let tips = 4;
    for k in 0..tips {
        let kf = k as f32;
        let x = -0.93 + 1.86 * (kf + 0.5) / tips as f32 + (t * 8.0 + kf * 1.7).sin() * 0.07;
        let len = 0.36 + 0.09 * (t * 11.0 + kf * 2.3).sin() + if k % 2 == 0 { 0.05 } else { -0.03 };
        pts.push(bc + vec2(x * r, (0.52 + len) * r));
        if k + 1 < tips {
            let xn = -0.93 + 1.86 * (kf + 1.0) / tips as f32;
            pts.push(bc + vec2(xn * r, (0.52 + 0.05 * (t * 7.0 + kf).sin()) * r));
        }
    }
    pts.push(bc + vec2(r * 0.93, r * 0.52));
    pts.push(bc + vec2(r * 0.88, r * 0.22));
    pts
}

/// A tapered ribbon (hood-knot tail) waving as it streams out.
fn ribbon(from: Vec2, dir: Vec2, len: f32, w: f32, phase: f32, col: Color) {
    let d = dir.normalize_or_zero();
    let nrm = vec2(-d.y, d.x);
    let segs = 6;
    let mut prev: Option<(Vec2, Vec2)> = None;
    for i in 0..=segs {
        let q = i as f32 / segs as f32;
        let mid = from + d * (len * q) + nrm * ((q * 5.0 + phase).sin() * len * 0.14 * q);
        let hw = w * (1.0 - q * 0.75);
        let (a, b) = (mid + nrm * hw, mid - nrm * hw);
        if let Some((pa, pb)) = prev {
            draw_triangle(pa, pb, a, col);
            draw_triangle(pb, b, a, col);
        }
        prev = Some((a, b));
    }
}

/// The four chasers are shadow-ninja bullies from a rival dojo who torment
/// Nubby: a hooded body in their colour with a ragged, smoky hem, a black
/// belt, hood-knot tails streaming behind, a dark mask slit with glaring eyes
/// under scowling brows, and two fists that jab the way they move. Frightened
/// they turn electric blue, brows up, cowering behind their fists with a
/// wobbly mouth. Eaten, only the mask and eyes fly home. Every glow follows
/// the body's outline.
pub fn draw_ghost(c: Vec2, r: f32, col: [f32; 3], look: GhostLook, dir: Dir, t: f32) {
    if let Some(e) = crate::gfx::engine() {
        use crate::gfx::chars::{Mood, Regalia};
        let who = (0..4).find(|i| ghost_rgb(*i) == col).unwrap_or(0);
        let mood = match look {
            GhostLook::Normal => Mood::Hunting,
            GhostLook::Fright { white } => Mood::Scared(white),
            GhostLook::Eyes => Mood::Eyes,
        };
        return crate::gfx::show::chaser(e, c, r, who, mood, dir, Regalia::None, t);
    }
    let fright = matches!(look, GhostLook::Fright { .. });
    let flash = matches!(look, GhostLook::Fright { white: true });
    let show_body = !matches!(look, GhostLook::Eyes);
    let body = match look {
        GhostLook::Normal => rgba(col, 1.0),
        GhostLook::Fright { white: true } => Color::new(0.95, 0.96, 1.0, 1.0),
        GhostLook::Fright { white: false } => rgba(EDIBLE_RGB, 1.0),
        GhostLook::Eyes => WHITE,
    };
    let mv = match dir {
        Dir::None => Vec2::ZERO,
        d => d.v(),
    };
    let side = if mv.x < -0.1 { -1.0 } else { 1.0 };
    let shiver = if fright { (t * 47.0).sin() * r * 0.035 } else { 0.0 };
    let bc = c + vec2(shiver, r * 0.06);
    let ink = Color::new(0.03, 0.01, 0.06, 1.0);
    let dark = lerp_c(body, ink, 0.55);
    let rim = lerp_c(body, WHITE, 0.5);
    let fist_col = lerp_c(body, ink, 0.18);
    let fist_pos = |s: f32| -> Vec2 {
        if fright {
            // cowering: hands thrown up beside the hood, trembling
            bc + vec2(s * r * 0.98 + (t * 39.0 + s).sin() * r * 0.04, -r * 0.5)
        } else {
            let base = bc + vec2(s * r * 0.98, r * 0.3);
            let jab = ((t * 9.0 + if s > 0.0 { 0.0 } else { PI }).sin()).max(0.0) * r * 0.3;
            if mv == Vec2::ZERO { base + vec2(0.0, -jab * 0.3) } else { base + mv * jab }
        }
    };
    if show_body {
        let sil = bully_outline(bc, r, t);
        shadow(bc, r);
        if fright {
            let pulse = 0.5 + 0.5 * (t * 8.0).sin();
            shape_glow(&hull(&sil), r * (1.3 + 0.4 * pulse), with_a(body, 0.45 + 0.2 * pulse));
            shape_glow(&hull(&sil), r * 0.35, Color::new(0.75, 0.9, 1.0, 0.45 + 0.3 * pulse));
        } else {
            shape_glow(&hull(&sil), r * 1.1, with_a(body, 0.30));
            shape_glow(&hull(&sil), r * 0.32, with_a(lerp_c(body, WHITE, 0.3), 0.38));
        }
        // hood-knot tails stream out behind
        let back = if mv == Vec2::ZERO { vec2(-side, 0.35) } else { -mv + vec2(0.0, 0.25) };
        let knot = bc + vec2(-side * r * 0.55, -r * 0.62);
        for (k, (len, w)) in [(r * 0.95, r * 0.15), (r * 0.75, r * 0.12)].into_iter().enumerate() {
            let tilt = vec2(back.y, -back.x).normalize_or_zero() * (k as f32 - 0.5) * 0.6;
            ribbon(knot, back.normalize_or_zero() + tilt, len, w, t * 10.0 + k as f32 * 1.4, if k == 0 { dark } else { lerp_c(dark, ink, 0.3) });
        }
        // body with a soft light from the top
        outline(&sil, (r * 0.13).max(1.5), lerp_c(body, ink, 0.78));
        // cloth: folds fan out from the belt to the hem, and it darkens under the hood
        let hem = |p: Vec2| {
            let (x, y) = ((p.x - bc.x) / r, (p.y - bc.y) / r);
            let fold = if y > 0.42 { 0.20 * (x * 13.0).sin() * ((y - 0.42) * 4.0).min(1.0) } else { 0.0 };
            let under = 0.28 * (1.0 - ((y - 0.24) / 0.20).abs()).max(0.0);
            let k = 1.0 + fold - under;
            Color::new((body.r * k).min(1.0), (body.g * k).min(1.0), (body.b * k).min(1.0), 1.0)
        };
        solid(bc - vec2(0.0, r * 0.05), &sil, bc - vec2(0.0, r * 0.08), r * 1.02, hem, if flash { 0.4 } else { 0.62 }, lerp_c(body, WHITE, 0.25));
        // the seam up the hood, and a gleam on its crown
        draw_line(bc.x + side * r * 0.02, bc.y - r * 0.98, bc.x + side * r * 0.10, bc.y - r * 0.50, (r * 0.03).max(1.0), with_a(lerp_c(body, ink, 0.5), 0.7));
        ellipse(bc + vec2(-0.36, -0.68) * r, vec2(0.80, -0.60) * r * 0.17, vec2(0.60, 0.80) * r * 0.07, Color::new(1.0, 1.0, 1.0, 0.0), Color::new(1.0, 1.0, 1.0, 0.80));
        orb(knot, r * 0.14, lerp_c(body, ink, 0.25), 0.5, body);
        // black belt with its knot and tails
        let by = bc.y + r * 0.4;
        let bw = r * 0.89;
        let belt = if fright { Color::new(0.04, 0.06, 0.18, 1.0) } else { Color::new(0.05, 0.05, 0.07, 1.0) };
        gradient_rect(bc.x - bw, by - r * 0.09, bw * 2.0, r * 0.06, Color::new(0.34, 0.34, 0.40, 1.0), belt);
        gradient_rect(bc.x - bw, by - r * 0.03, bw * 2.0, r * 0.12, belt, Color::new(0.0, 0.0, 0.01, 1.0));
        draw_line(bc.x - bw, by - r * 0.07, bc.x + bw, by - r * 0.07, (r * 0.025).max(1.0), Color::new(0.4, 0.4, 0.45, 0.6));
        let kx = bc.x + side * r * 0.18;
        draw_rectangle(kx - r * 0.09, by - r * 0.1, r * 0.18, r * 0.2, belt);
        for s in [-1.0f32, 1.0] {
            let sway = (t * 6.0 + s).sin() * r * 0.04;
            draw_triangle(vec2(kx - r * 0.05, by + r * 0.05), vec2(kx + r * 0.05, by + r * 0.05), vec2(kx + s * r * 0.14 + sway, by + r * 0.36), belt);
        }
        // the fist behind (furthest from the way they face) goes under the body
    }
    // mask slit with the eyes
    let sy = bc.y - r * 0.16;
    let sw = r * 0.62;
    let sh = r * 0.28;
    // the whole eye leans a little and the pupil a lot, so the way a
    // chaser is heading reads at a glance (up and down as well as sideways)
    let look_off = vec2(mv.x * r * 0.05, mv.y * r * 0.04);
    let pupil_off = vec2(mv.x * r * 0.12, mv.y * r * 0.09);
    let slit = if show_body { ink } else { Color::new(0.06, 0.04, 0.12, 0.9) };
    draw_rectangle(bc.x - sw, sy - sh, sw * 2.0, sh * 2.0, slit);
    draw_circle(bc.x - sw, sy, sh, slit);
    draw_circle(bc.x + sw, sy, sh, slit);
    if show_body {
        // the mask's own sheen, and the hood's shadow across its top
        gradient_rect(bc.x - sw, sy + sh * 0.35, sw * 2.0, sh * 0.62, Color::new(0.30, 0.28, 0.42, 0.0), Color::new(0.34, 0.32, 0.48, 0.55));
        gradient_rect(bc.x - sw, sy - sh, sw * 2.0, sh * 0.5, Color::new(0.0, 0.0, 0.0, 0.9), Color::new(0.0, 0.0, 0.0, 0.0));
    }
    for s in [-1.0f32, 1.0] {
        let e = vec2(bc.x + s * r * 0.3, sy) + look_off;
        if fright {
            ellipse(e, vec2(r * 0.18, 0.0), vec2(0.0, r * 0.19), Color::new(0.72, 0.82, 1.0, 1.0), WHITE);
            let pp = e + pupil_off * 0.6;
            draw_circle(pp.x, pp.y, r * 0.07, if flash { Color::new(0.9, 0.1, 0.25, 1.0) } else { Color::new(0.05, 0.05, 0.2, 1.0) });
        } else {
            let hot = if show_body { lerp_c(body, WHITE, 0.88) } else { WHITE };
            glow(e.x, e.y, r * 0.34, with_a(if show_body { body } else { WHITE }, 0.3));
            // big bright eye whites with a dark pupil pushed hard towards the way it's going
            ellipse(e, vec2(r * 0.235, 0.0), vec2(0.0, r * 0.19), lerp_c(hot, body, 0.45), WHITE);
            let pp = e + pupil_off;
            ellipse(pp, vec2(r * 0.125, 0.0), vec2(0.0, r * 0.125), lerp_c(body, ink, 0.72), ink);
            draw_circle(pp.x - r * 0.045, pp.y - r * 0.05, r * 0.042, WHITE);
        }
    }
    if show_body {
        // brows: scowling down to the middle, or raised in a panic
        let bw = (r * 0.1).max(1.5);
        for s in [-1.0f32, 1.0] {
            let (outer, inner) = if fright {
                (vec2(bc.x + s * r * 0.55, sy - r * 0.31), vec2(bc.x + s * r * 0.12, sy - r * 0.46))
            } else {
                (vec2(bc.x + s * r * 0.6, sy - r * 0.42), vec2(bc.x + s * r * 0.1, sy - r * 0.22))
            };
            draw_line(outer.x, outer.y, inner.x, inner.y, bw, dark);
        }
        if fright {
            // a wobbly worried mouth on the mask
            let mc = if flash { Color::new(0.9, 0.1, 0.25, 1.0) } else { Color::new(0.92, 0.96, 1.0, 1.0) };
            let my = bc.y + r * 0.16;
            let n = 6;
            for k in 0..n {
                let x0 = bc.x - r * 0.36 + r * 0.72 * k as f32 / n as f32;
                let x1 = bc.x - r * 0.36 + r * 0.72 * (k + 1) as f32 / n as f32;
                let y0 = my + if k % 2 == 0 { -r * 0.06 } else { r * 0.06 };
                let y1 = my + if k % 2 == 0 { r * 0.06 } else { -r * 0.06 };
                draw_line(x0, y0, x1, y1, (r * 0.07).max(1.0), mc);
            }
        }
        // fists
        for s in [-1.0f32, 1.0] {
            let p = fist_pos(s);
            // a clenched fist: a rounded block, three knuckles on top, a thumb across
            let (hw, hh) = (r * 0.19, r * 0.15);
            let fist: Vec<Vec2> = (0..20)
                .map(|i| {
                    let a = TAU * i as f32 / 20.0;
                    let (ca, sa) = (a.cos(), a.sin());
                    // superellipse: squarish with soft corners
                    p + vec2(ca.signum() * ca.abs().powf(0.6) * hw, sa.signum() * sa.abs().powf(0.6) * hh)
                })
                .collect();
            shape_glow(&fist, r * 0.3, with_a(body, 0.35));
            outline(&fist, (r * 0.09).max(1.0), lerp_c(body, ink, 0.78));
            let _ = rim;
            solid(p, &fist, p, hw * 1.12, |_| lerp_c(fist_col, WHITE, 0.10), 0.5, body);
            let kw = (r * 0.03).max(1.0);
            for k in [-1.0f32, 0.0, 1.0] {
                let x = p.x + k * hw * 0.55;
                draw_line(x, p.y - hh * 0.95, x, p.y - hh * 0.25, kw, with_a(ink, 0.55));
            }
            draw_line(p.x - hw * 0.7 * s, p.y + hh * 0.25, p.x + hw * 0.35 * s, p.y + hh * 0.25, kw * 1.2, with_a(ink, 0.55));
        }
    } else {
        // eyes heading home leave a faint trail
        draw_circle(bc.x - mv.x * r * 0.7, sy - mv.y * r * 0.7, r * 0.1, Color::new(1.0, 1.0, 1.0, 0.25));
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
    if let Some(e) = crate::gfx::engine() {
        return crate::gfx::show::belt(e, c, r, kind, t);
    }
    let (cloth, edge) = belt_colors(kind);
    glow(c.x, c.y, r * 2.0, Color::new(cloth.r, cloth.g, cloth.b, 0.22));
    let bob = (t * 3.0).sin() * r * 0.04;
    let c = vec2(c.x, c.y + bob);
    let w = (r * 0.07).max(1.0);
    let fine = r > 9.0;
    let stitch = Color::new(edge.r, edge.g, edge.b, 0.75);
    let p = |x: f32, y: f32| vec2(c.x + x * r, c.y + y * r);
    // cloth: rounded across its width, with the light from above and a stitched hem
    let k = (kind >= 6) as i32 as f32;
    let tone = |q: f32| {
        // q runs 0..1 across the band
        let l = (1.0 - ((q - 0.30) / 0.72).powi(2)).clamp(0.0, 1.0);
        lerp_c(lerp_c(cloth, BLACK, 0.52), lerp_c(cloth, WHITE, 0.16 + 0.10 * k), l)
    };
    const STRIPS: usize = 7;
    // a strip of cloth: `mid(s)` is its centre line (0..1), `half(s)` its half width
    let strip = |n: usize, mid: &dyn Fn(f32) -> Vec2, half: &dyn Fn(f32) -> Vec2, dim: f32| {
        let (mut vs, mut ix) = (vec![], vec![]);
        for i in 0..=n {
            let s = i as f32 / n as f32;
            for j in 0..=STRIPS {
                let q = j as f32 / STRIPS as f32;
                let at = mid(s) + half(s) * (q * 2.0 - 1.0);
                // (the cloth creases on its way)
                let c = lerp_c(tone(q), BLACK, dim + 0.07 * (s * 17.0 + q * 2.0).sin().max(0.0));
                vs.push(Vertex::new(at.x, at.y, 0.0, 0.0, 0.0, c));
            }
        }
        let w = STRIPS + 1;
        for i in 0..n {
            for j in 0..STRIPS {
                let a = (i * w + j) as u16;
                let b = a + w as u16;
                ix.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
            }
        }
        let mut rim: Vec<Vec2> = (0..=n).map(|i| i as f32 / n as f32).map(|s| mid(s) - half(s)).collect();
        rim.extend((0..=n).rev().map(|i| i as f32 / n as f32).map(|s| mid(s) + half(s)));
        outline(&rim, w_edge(r) * 2.0, lerp_c(edge, BLACK, 0.35));
        draw_mesh(&Mesh { vertices: vs, indices: ix, texture: None });
        if fine {
            for i in 0..n * 2 {
                let (a, b) = (i as f32 / (n * 2) as f32, (i as f32 + 0.6) / (n * 2) as f32);
                for h in [-0.70f32, 0.70] {
                    let (a, b) = (mid(a) + half(a) * h, mid(b) + half(b) * h);
                    draw_line(a.x, a.y, b.x, b.y, (r * 0.03).max(0.8), stitch);
                }
            }
        }
    };
    let sway = (t * 2.3).sin() * 0.05;
    strip(10, &|s| p(-0.98 + 1.96 * s, -0.28 + 0.10 * (1.0 - (2.0 * s - 1.0).powi(2))), &|_| vec2(0.0, 0.22) * r, 0.0);
    // the two hanging ends
    let end = |side: f32, s: f32| p(side * (0.10 + 0.30 * s + 0.06 * (s * 3.0).sin()) + sway * s * s, -0.04 + 0.90 * s);
    let wide = |side: f32, s: f32| vec2(-0.15 - 0.03 * s, side * 0.055 * s) * r;
    strip(6, &|s| end(-1.0, s), &|s| wide(-1.0, s), 0.18);
    strip(6, &|s| end(1.0, s), &|s| wide(1.0, s), 0.0);
    if kind >= 6 {
        // black belt: gold bars across the right-hand end
        for k in 0..2 {
            let s = 0.62 + 0.17 * k as f32;
            let (a, b) = (end(1.0, s) - wide(1.0, s), end(1.0, s) + wide(1.0, s));
            draw_line(a.x, a.y, b.x, b.y, r * 0.105, Color::new(0.60, 0.38, 0.02, 1.0));
            draw_line(a.x, a.y - r * 0.012, b.x, b.y - r * 0.012, r * 0.065, Color::new(1.0, 0.84, 0.32, 1.0));
        }
    }
    // the knot: a soft square of cloth with one fold over it
    let knot: Vec<Vec2> = (0..28)
        .map(|i| {
            let a = i as f32 / 28.0 * TAU;
            let q = |v: f32| v.signum() * v.abs().powf(0.55);
            p(q(a.cos()) * 0.29, -0.20 + q(a.sin()) * 0.29)
        })
        .collect();
    outline(&knot, w_edge(r) * 2.0, lerp_c(edge, BLACK, 0.35));
    solid(p(0.0, -0.20), &knot, p(0.02, -0.18), r * 0.44, |_| lerp_c(cloth, WHITE, 0.08), if kind >= 6 { 0.7 } else { 0.35 }, cloth);
    let (fa, fb) = (p(-0.20, -0.38), p(0.20, 0.0));
    draw_line(fa.x, fa.y + w * 0.7, fb.x, fb.y + w * 0.7, w * 0.9, lerp_c(cloth, BLACK, 0.5));
    draw_line(fa.x, fa.y, fb.x, fb.y, w * 0.6, lerp_c(cloth, WHITE, 0.45));
}

fn w_edge(r: f32) -> f32 {
    (r * 0.05).max(1.0)
}

pub fn draw_particles(v: &View, g: &Game) {
    let mut cs = Circles::new();
    for p in &g.particles {
        let k = (p.life / p.max).clamp(0.0, 1.0);
        let s = v.p(p.pos.x, p.pos.y);
        let r = v.ts * p.size * (0.5 + k);
        // a halo, a tail behind it, and a white-hot middle
        cs.add(s.x, s.y, r * 2.8, rgba(p.color, 0.13 * k));
        cs.add(s.x, s.y, r * 1.8, rgba(p.color, 0.22 * k));
        for i in 1..4 {
            let q = s - p.vel * v.ts * 0.018 * i as f32;
            cs.add(q.x, q.y, r * (0.85 - 0.2 * i as f32), rgba(p.color, k * (0.55 - 0.14 * i as f32)));
        }
        cs.add(s.x, s.y, r, rgba(p.color, k));
        cs.add(s.x, s.y, r * 0.5, Color::new(1.0, 1.0, 1.0, 0.85 * k));
    }
    cs.flush();
}

/// The light round a boss (blue while frightened).
fn draw_boss_aura(c: Vec2, r: f32, t: f32, scared: bool, tint: Color) {
    let pulse = 0.5 + 0.5 * (t * 5.0).sin();
    let col = if scared { Color::new(0.3, 0.5, 1.0, 0.22) } else { Color::new(tint.r, tint.g, tint.b, 0.34 + 0.12 * pulse) };
    glow(c.x, c.y, r * (2.4 + 0.25 * pulse), col);
    if !scared {
        for k in 0..9 {
            // sparks drawn upward round it
            let q = (t * 0.55 + k as f32 / 9.0).fract();
            let a = k as f32 * 2.4 + t * 0.7;
            let e = c + vec2(a.cos() * r * (1.35 - 0.35 * q), r * (0.9 - 2.0 * q));
            let f = (q * PI).sin();
            glow(e.x, e.y, r * 0.24, with_a(tint, 0.55 * f));
            draw_circle(e.x, e.y, r * 0.055, with_a(lerp_c(tint, WHITE, 0.65), f));
        }
    }
}

/// A cut stone or spike from `a` to `b`: one face in the light, one out of it.
fn facet(a: Vec2, b: Vec2, w: f32, lit: Color, dim: Color) {
    let n = (b - a).perp().normalize_or_zero() * w;
    let (l, d) = if n.x + n.y < 0.0 { (n, -n) } else { (-n, n) };
    draw_triangle(a + l, a, b, lit);
    draw_triangle(a, a + d, b, dim);
}

/// What each boss wears, over its hood.
fn draw_regalia(c: Vec2, r: f32, boss: crate::levels::Boss, t: f32) {
    use crate::levels::Boss;
    let tint = crate::tricks_flat::boss_color(boss);
    let p = |x: f32, y: f32| c + vec2(x, y) * r;
    match boss {
        Boss::Sunny => {
            // a crown of the sun's rays
            for k in 0..9 {
                let a = -PI * (0.06 + 0.88 * k as f32 / 8.0);
                let d = Vec2::from_angle(a);
                let len = if k % 2 == 0 { 0.50 } else { 0.30 } + 0.04 * (t * 5.0 + k as f32).sin();
                facet(c + d * r * 0.98 - vec2(0.0, r * 0.08), c + d * r * (1.02 + len) - vec2(0.0, r * 0.08), r * 0.115, Color::new(1.0, 0.95, 0.55, 1.0), Color::new(0.92, 0.55, 0.05, 1.0));
            }
            orb(p(0.0, -0.86), r * 0.15, Color::new(1.0, 0.62, 0.10, 1.0), 1.0, WHITE);
        }
        Boss::Violet => {
            // horns, and three moons going round
            for s in [-1.0f32, 1.0] {
                let mut a = p(s * 0.52, -0.66);
                let mut w = r * 0.17;
                for k in 0..5 {
                    let q = (k + 1) as f32 / 5.0;
                    let b = p(s * (0.52 + 0.46 * (q * 1.7).sin()), -0.66 - 0.66 * q);
                    let n = (b - a).perp().normalize_or_zero();
                    let w1 = w * 0.74;
                    for (o, col) in [(1.0f32, Color::new(0.95, 0.85, 1.0, 1.0)), (-1.0, Color::new(0.42, 0.22, 0.66, 1.0))] {
                        let o = if n.x * s < 0.0 { o } else { -o };
                        draw_triangle(a, a + n * w * o, b + n * w1 * o, col);
                        draw_triangle(a, b + n * w1 * o, b, col);
                    }
                    a = b;
                    w = w1;
                }
            }
            for k in 0..3 {
                let a = t * 1.8 + k as f32 * TAU / 3.0;
                let q = p(a.cos() * 1.42, -0.05 + a.sin() * 0.44);
                glow(q.x, q.y, r * 0.42, with_a(tint, 0.6));
                orb(q, r * 0.13, Color::new(0.80, 0.60, 1.0, 1.0), 1.0, WHITE);
            }
        }
        Boss::Frost => {
            let (lit, dim) = (Color::new(0.93, 1.0, 1.0, 1.0), Color::new(0.33, 0.66, 0.92, 1.0));
            for k in 0..7 {
                let u = k as f32 / 6.0 * 2.0 - 1.0;
                let tall = [0.34f32, 0.50, 0.44, 0.74, 0.44, 0.50, 0.34][k as usize];
                let y = -0.98 + 0.38 * u * u;
                facet(p(u * 0.74, y + 0.10), p(u * 1.02, y - tall), r * 0.125, lit, dim);
            }
            for k in 0..4 {
                let a = t * 0.9 + k as f32 * TAU / 4.0;
                let q = p(a.cos() * 1.46, 0.05 + (t * 2.0 + k as f32).sin() * 0.10 + a.sin() * 0.30);
                glow(q.x, q.y, r * 0.36, with_a(tint, 0.45));
                facet(q, q - vec2(0.0, r * 0.26), r * 0.09, lit, dim);
                facet(q, q + vec2(0.0, r * 0.20), r * 0.09, lit, dim);
            }
        }
        Boss::Shadow => {
            // smoke that never settles
            for k in 0..12 {
                let q = (t * 0.5 + k as f32 / 12.0).fract();
                let u = ((k * 7) % 12) as f32 / 11.0 * 2.0 - 1.0;
                let e = p(u * 0.85 + (t * 2.0 + k as f32).sin() * 0.14 * q, -0.62 + 0.30 * u * u - 1.0 * q);
                let s = r * (0.26 + 0.22 * q);
                let f = (q * PI).sin();
                ellipse(e, vec2(s, 0.0), vec2(0.0, s), Color::new(0.30, 0.18, 0.55, 0.0), Color::new(0.10, 0.05, 0.22, 0.85 * f));
                ellipse(e, vec2(s * 0.45, 0.0), vec2(0.0, s * 0.45), Color::new(0.55, 0.35, 1.0, 0.0), Color::new(0.55, 0.38, 1.0, 0.40 * f));
            }
        }
        Boss::Blaze => {
            for k in 0..7 {
                let u = k as f32 / 6.0 * 2.0 - 1.0;
                crate::tricks_flat::flame(p(u * 0.72, -0.76 + 0.32 * u * u), r * (0.42 - 0.14 * u.abs()), t, k as usize * 3);
            }
        }
    }
}

/// A boss on its own in the Classic look (the world map, How to Play).
pub fn draw_boss(c: Vec2, r: f32, b: crate::levels::Boss, t: f32) {
    let col = crate::tricks_flat::boss_color(b);
    draw_boss_aura(c, r * 0.8, t, false, col);
    let who = if b == crate::levels::Boss::Shadow { 4 } else { b.slot() };
    draw_ghost(c, r * 0.8, ghost_rgb(who), GhostLook::Normal, Dir::Left, t);
    draw_regalia(c, r * 0.8, b, t);
}

thread_local! {
    /// Somewhere to draw one see-through figure first, so its parts don't show through
    /// each other.
    static FADED: std::cell::RefCell<Option<(RenderTarget, Material)>> = const { std::cell::RefCell::new(None) };
}

/// Draw something within `half` of `c` as one picture, `k` of it showing.
fn faded(v: &View, c: Vec2, half: f32, k: f32, draw: impl Fn()) {
    const PX: u32 = 384;
    let kept = FADED.with(|f| {
        f.borrow_mut()
            .get_or_insert_with(|| {
                let rt = render_target(PX, PX);
                rt.texture.set_filter(FilterMode::Linear);
                let over = miniquad::BlendState::new(miniquad::Equation::Add, miniquad::BlendFactor::One, miniquad::BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha));
                let m = load_material(
                    ShaderSource::Glsl {
                        vertex: "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying lowp vec2 uv; varying lowp vec4 color; uniform mat4 Model; uniform mat4 Projection; void main(){ gl_Position=Projection*Model*vec4(position,1); color=color0/255.0; uv=texcoord; }",
                        fragment: "#version 100\nvarying lowp vec2 uv; varying lowp vec4 color; uniform sampler2D Texture; void main(){ gl_FragColor=texture2D(Texture,uv)*color; }",
                    },
                    MaterialParams { pipeline_params: miniquad::PipelineParams { color_blend: Some(over), alpha_blend: Some(over), ..Default::default() }, ..Default::default() },
                );
                (rt, m.expect("a plain shader"))
            })
            .clone()
    });
    let (rt, m) = kept;
    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(None);
    }
    push_camera_state();
    let area = Rect::new(c.x - half, c.y - half, half * 2.0, half * 2.0);
    set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(area) });
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    draw();
    pop_camera_state();
    clip_sides(v);
    gl_use_material(&m);
    draw_texture_ex(&rt.texture, area.x, area.y, Color::new(k, k, k, k), DrawTextureParams { dest_size: Some(area.size()), flip_y: true, ..Default::default() });
    gl_use_default_material();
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
            // (somebody frozen stops in mid-stride, and rattles just before the ice breaks)
            let ice = crate::gfx::tricks::iced(g, i);
            let thaw = g.gift(crate::levels::Gift::Freeze);
            let p = if ice > 0.0 && thaw < 0.7 { p + vec2((g.time * 70.0 + i as f32).sin() * ts * 0.05 * (1.0 - thaw / 0.7), 0.0) } else { p };
            let frosted = |c: [f32; 3]| if ice > 0.0 { [0, 1, 2].map(|k| c[k] * 0.45 + [0.62, 0.86, 1.0][k] * 0.55) } else { c };
            let t = if ice > 0.0 { 0.0 } else if g.phase == Phase::Playing || g.demo { g.time } else { 0.0 };
            let freeze = |r: f32| {
                if ice > 0.0 {
                    let c = p + vec2(0.0, r * 0.06);
                    crate::tricks_flat::ice(&bully_outline(c, r, t + i as f32), c, r, ice, thaw, g.time, i, gh.fright);
                }
            };
            if g.is_boss(i) && look != GhostLook::Eyes {
                // a boss: bigger, wreathed in its own colour, with a crown
                let r = ts * 0.78 * 1.22;
                let scared = look != GhostLook::Normal;
                let col = crate::tricks_flat::boss_color(g.boss());
                draw_boss_aura(p, r, g.time, scared, col);
                draw_ghost(p, r, frosted(ghost_rgb(g.wears(i))), look, gh.dir, t + i as f32);
                freeze(r);
                if !scared {
                    draw_regalia(p, r, g.boss(), g.time);
                }
                continue;
            }
            draw_ghost(p, ts * 0.78, frosted(ghost_rgb(i)), look, gh.dir, t + i as f32);
            freeze(ts * 0.78);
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
        _ => {
            let shielded = g.shield_t > 0.0 && matches!(g.phase, Phase::Playing | Phase::EatPause);
            if shielded {
                draw_shield(p, ts * 0.8, pl.face, mouth, g.time, g.shield_t, g.shield_hit, false);
            }
            if g.veil > 0.01 {
                // hidden by the bamboo: the maze shows through him
                let glass = with_a(Color::new(0.55, 1.0, 0.80, 1.0), 0.95 * g.veil);
                faded(v, p, ts * 2.2, 1.0 - 0.45 * g.veil, || draw_hero(p, ts * 0.8, pl.face, mouth, 1.0, 0.0));
                outline(&hero_outline(p, ts * 0.8, pl.face, mouth, 1.0, 0.0, 0.0), (ts * 0.05).max(1.0), glass);
            } else {
                draw_hero(p, ts * 0.8, pl.face, mouth, 1.0, 0.0);
            }
            let ice = crate::gfx::tricks::iced(g, 4);
            if ice > 0.0 {
                crate::tricks_flat::ice(&hero_outline(p, ts * 0.8, pl.face, mouth, 1.0, 0.0, 0.0), p, ts * 0.8, ice, g.frozen_t, g.time, 4, false);
            }
            if shielded {
                draw_shield(p, ts * 0.8, pl.face, mouth, g.time, g.shield_t, g.shield_hit, true);
            }
        }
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
        Mode::Classic => "STORY",
        Mode::Random => "RANDOM",
    };
    let r = v.row(27.0, 0.4);
    let r2 = v.row(27.0, 1.5);
    if g.boss_stage() {
        // final boss: its name and the hits it can still take
        let fire = crate::tricks_flat::boss_color(g.boss());
        let head = if g.last_stage() { "FINAL BOSS" } else { "BOSS" };
        let hp = px * 0.85;
        font::glow_text(head, r.x - font::text_w(head, hp), r.y + px * 0.5, hp, fire, 1.0);
        let pip = px * 2.6;
        let mut x = r2.x - pip;
        let cy = r2.y + px * 3.5;
        for k in (0..g.boss_full()).rev() {
            let on = k < g.boss_hp;
            if on {
                glow(x, cy, pip * 1.6, Color::new(fire.r, fire.g, fire.b, 0.35));
                draw_poly(x, cy, 4, pip, 45.0, fire);
                draw_poly(x, cy, 4, pip * 0.45, 45.0, lerp_c(fire, WHITE, 0.6));
            } else {
                draw_poly_lines(x, cy, 4, pip, 45.0, px * 0.5, Color::new(0.5, 0.3, 0.3, 0.8));
            }
            x -= pip * 2.5;
        }
        let name = g.boss_name();
        font::glow_text(name, x + pip - px * 1.5 - font::text_w(name, px), r2.y, px, label, 0.6);
    } else {
        font::glow_text(mode, r.x - font::text_w(mode, px), r.y, px, Color::new(0.6, 0.85, 1.0, 1.0), 0.8);
        let lv = format!("LEVEL {}", g.level_name());
        font::glow_text(&lv, r2.x - font::text_w(&lv, px), r2.y, px, label, 0.6);
    }

    // lives (reserve) bottom-left, recent bonus items bottom-right
    let reserve = g.lives.saturating_sub(if matches!(g.phase, Phase::GameOver) { 0 } else { 1 });
    // the bottom bar has three zones that never overlap: lives on the left
    // (at most three icons, then "+N"), the button group in the middle
    // (see bar_slot) and the recent belts on the right
    for i in 0..reserve.min(3) {
        let p = v.row(1.5 + i as f32 * 1.7, 35.12);
        draw_hero(p, ts * 0.62, Dir::Left, 0.35, 1.0, 0.0);
    }
    if reserve > 3 {
        let p = v.row(6.3, 35.12);
        let px = ts / 7.5 * 0.85;
        font::glow_text(&format!("+{}", reserve - 3), p.x, p.y - px * 3.5, px, WHITE, 0.5);
    }
    // Random mode shows three recent belts so its wider button group fits
    let shown = if g.mode == Mode::Random { 3 } else { 4 };
    for (i, &k) in g.history.iter().rev().take(shown).enumerate() {
        let p = v.row(26.5 - i as f32 * 1.7, 35.12);
        draw_bonus(p, ts * 0.56, k, g.time);
    }
}

/// A spinning steel throwing-star trap with a pulsing red warning glow.
pub fn draw_star_trap(c: Vec2, r: f32, t: f32) {
    if let Some(e) = crate::gfx::engine() {
        return crate::gfx::show::star(e, c, r * 0.8, t, 1.0);
    }
    let pulse = 0.5 + 0.5 * (t * 6.0).sin();
    glow(c.x, c.y, r * (1.9 + 0.3 * pulse), Color::new(1.0, 0.2, 0.25, 0.35 + 0.15 * pulse));
    let rot = t * 2.5;
    shadow(c, r * 0.6);
    for k in 0..4 {
        let a = rot + k as f32 * PI / 2.0;
        let tip = c + Vec2::from_angle(a) * r;
        let (l, rr) = (c + Vec2::from_angle(a + 0.62) * r * 0.36, c + Vec2::from_angle(a - 0.62) * r * 0.36);
        // each face takes the light as it turns past it
        let face = |b: f32| {
            let q = 0.5 + 0.5 * (b + 2.2).cos();
            lerp_c(Color::new(0.30, 0.34, 0.46, 1.0), Color::new(0.97, 0.99, 1.0, 1.0), q * q)
        };
        let o = Vec2::from_angle(a) * r * 0.06;
        draw_triangle(tip + o, l + (l - c) * 0.14, rr + (rr - c) * 0.14, Color::new(0.10, 0.11, 0.17, 1.0));
        draw_triangle(tip, l, c, face(a + 1.2));
        draw_triangle(tip, rr, c, face(a - 1.2));
        // the ground edge
        draw_line(tip.x, tip.y, l.x, l.y, (r * 0.035).max(0.7), Color::new(1.0, 1.0, 1.0, 0.75));
    }
    orb(c, r * 0.23, Color::new(0.30, 0.33, 0.45, 1.0), 0.9, Color::new(1.0, 0.3, 0.35, 1.0));
    glow(c.x, c.y, r * 0.35, Color::new(1.0, 0.25, 0.3, 0.9));
    draw_circle(c.x, c.y, r * 0.09, Color::new(1.0, 0.45 + 0.4 * pulse, 0.45 + 0.4 * pulse, 1.0));
}

pub fn draw_center_message(v: &View, g: &Game) {
    if let Some((msg, t)) = &g.notice {
        if g.phase == Phase::Playing || g.phase == Phase::EatPause {
            let px = v.ts / 7.5;
            let a = (*t / 0.4).min(1.0);
            let p = v.p(14.0, 17.0);
            let px = px.min(px * v.ts * 26.0 / font::text_w(msg, px).max(1.0));
            let w = font::text_w(msg, px);
            macroquad::prelude::draw_rectangle(p.x - w / 2.0 - px * 3.0, p.y + v.ts * 0.15 - px * 3.0, w + px * 6.0, px * 13.0, Color::new(0.0, 0.0, 0.03, 0.72 * a));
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
            if g.boss_stage() && g.boss_hp > 0 {
                // a banner card over the top of the maze
                let fire = crate::tricks_flat::boss_color(g.boss());
                let tl = v.p(4.0, 5.2);
                let (w, h) = (ts * 20.0, ts * 5.4);
                glow(tl.x + w / 2.0, tl.y + h / 2.0, ts * 8.0, Color::new(fire.r, fire.g, fire.b, 0.18));
                draw_rectangle(tl.x, tl.y, w, h, Color::new(0.04, 0.02, 0.05, 0.92));
                draw_rectangle_lines(tl.x, tl.y, w, h, ts * 0.1, fire);
                let p = v.p(14.0, 5.7);
                let head = format!("{} {}", if g.last_stage() { "FINAL BOSS" } else { "BOSS" }, g.boss_name());
                font::centered(&head, p.x, p.y + ts * 0.15, px * 1.2, fire, 1.4);
                let p = v.p(14.0, 7.5);
                let left = if g.boss_hp == 1 { "ONE MORE HIT!".to_string() } else { format!("CATCH {} {} TIMES", g.boss_name(), g.boss_hp) };
                font::centered(&left, p.x, p.y + ts * 0.15, px * 0.8, Color::new(1.0, 0.9, 0.8, 1.0), 0.5);
                let p = v.p(14.0, 9.0);
                let s = g.boss().trick();
                let q = (px * 0.62).min(ts * 19.0 / font::text_w(s, 1.0));
                font::centered(s, p.x, p.y + ts * 0.15, q, Color::new(1.0, 1.0, 1.0, 0.85), 0.2);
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
    crate::ui::glass(r, r.h * 0.55, Color::new(0.75, 0.82, 1.0, 1.0), 0.0);
}

/// Pause and sound buttons. In play they sit in the free gap of the bottom row
/// (between the lives and the bonus row); on the title only the sound button
/// shows, in the top-right corner of the playfield.
/// The in-play button group, centred on the bottom row and evenly spaced:
/// slot 0 shield, 1 sound, 2 pause, 3 star trap, 4 new maze (Random only).
/// `n` is how many buttons show (4, or 5 in Random mode).
pub fn bar_slot(v: &View, i: usize, n: usize) -> Rect {
    if crate::hud::on() {
        return crate::hud::slot(i, n);
    }
    let (size, gap) = (1.6, 0.35);
    let total = n as f32 * size + (n as f32 - 1.0) * gap;
    let x = 14.0 - total / 2.0 + i as f32 * (size + gap);
    let p = v.row(x, 34.32);
    Rect::new(p.x, p.y, v.ts * size, v.ts * size)
}

/// Star-trap button (play only), right of the pause button, with the number held.
pub fn draw_trap_button(v: &View, held: u32, t: f32, n: usize) -> Rect {
    if crate::hud::on() {
        return crate::hud::power(3, n, held, 0.0, t);
    }
    let ts = v.ts;
    let r = bar_slot(v, 3, n);
    let s = r.w;
    let on = held > 0;
    crate::ui::glass(r, r.h * 0.55, Color::new(1.0, 0.4, 0.45, if on { 1.0 } else { 0.6 }), if on { 0.45 } else { 0.0 });
    draw_star_trap(vec2(r.x + s * 0.45, r.y + s * 0.5), s * 0.3, if on { t } else { 0.0 });
    let px = ts / 7.5 * 0.75;
    font::glow_text(&held.to_string(), r.x + s - px * 6.0, r.y + s - px * 7.6, px, if on { WHITE } else { Color::new(0.6, 0.6, 0.7, 1.0) }, 0.6);
    r
}

/// The shield button (keyboard E / Shift, controller bumpers). Mirrors the
/// star-trap button on the other side of the pause and sound buttons. While a
/// shield is up, a ring round the button drains as the shield runs down.
pub fn draw_shield_button(v: &View, held: u32, active: f32, t: f32, n: usize) -> Rect {
    if crate::hud::on() {
        return crate::hud::power(0, n, held, active, t);
    }
    let ts = v.ts;
    let r = bar_slot(v, 0, n);
    let s = r.w;
    let on = held > 0 || active > 0.0;
    let cyan = Color::new(0.45, 0.92, 1.0, 1.0);
    crate::ui::glass(r, r.h * 0.55, Color::new(0.4, 0.88, 1.0, if on { 1.0 } else { 0.6 }), if on { 0.45 } else { 0.0 });
    let c = vec2(r.x + s * 0.45, r.y + s * 0.5);
    if active > 0.0 {
        glow(c.x, c.y, s * 0.6, with_a(cyan, 0.35 + 0.15 * (t * 6.0).sin()));
    }
    // a crest shield emblem
    let w = s * 0.26;
    let top = c.y - s * 0.27;
    let mid = c.y + s * 0.02;
    let tip = vec2(c.x, c.y + s * 0.3);
    let fill = if on { Color::new(0.2, 0.55, 0.85, 1.0) } else { Color::new(0.25, 0.3, 0.4, 1.0) };
    let edge = if on { Color::new(0.85, 1.0, 1.0, 1.0) } else { Color::new(0.5, 0.55, 0.65, 1.0) };
    let tl = vec2(c.x - w, top);
    let tr = vec2(c.x + w, top);
    let ml = vec2(c.x - w, mid);
    let mr = vec2(c.x + w, mid);
    draw_triangle(tl, tr, mr, fill);
    draw_triangle(tl, mr, ml, fill);
    draw_triangle(ml, mr, tip, fill);
    let lw = (s * 0.05).max(1.0);
    for (a, b) in [(tl, tr), (tr, mr), (mr, tip), (tip, ml), (ml, tl)] {
        draw_line(a.x, a.y, b.x, b.y, lw, edge);
    }
    draw_line(c.x, top + s * 0.06, c.x, tip.y - s * 0.08, lw, with_a(edge, 0.6));
    if active > 0.0 {
        // remaining time as a draining ring
        let frac = (active / crate::tables::SHIELD_TIME).clamp(0.0, 1.0);
        let rr = s * 0.44;
        let seg = 32;
        let n = (seg as f32 * frac).ceil() as i32;
        for k in 0..n {
            let a0 = -TAU / 4.0 + TAU * k as f32 / seg as f32;
            let a1 = -TAU / 4.0 + TAU * (k + 1) as f32 / seg as f32;
            draw_line(c.x + a0.cos() * rr, c.y + a0.sin() * rr, c.x + a1.cos() * rr, c.y + a1.sin() * rr, lw * 1.2, cyan);
        }
    }
    let px = ts / 7.5 * 0.75;
    font::glow_text(&held.to_string(), r.x + s - px * 6.0, r.y + s - px * 7.6, px, if held > 0 { WHITE } else { Color::new(0.6, 0.6, 0.7, 1.0) }, 0.6);
    r
}

/// Random mode only: a button that swaps in a freshly generated maze
/// (keyboard N). Sits right of the star-trap button.
pub fn draw_new_maze_button(v: &View, active: bool, t: f32) -> Rect {
    let full = bar_slot(v, 4, 5);
    if crate::hud::on() {
        crate::hud::small(4, 5);
    }
    let r = squared(full);
    let s = r.w;
    let col = Color::new(0.45, 1.0, 0.85, if active { 1.0 } else { 0.35 });
    if !crate::hud::on() {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.3, 1.0, 0.8, if active { 0.12 } else { 0.04 }));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(col.r, col.g, col.b, if active { 0.7 } else { 0.25 }));
    }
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
    full
}

/// The square in the middle of a button, for its picture.
fn squared(r: Rect) -> Rect {
    let s = r.w.min(r.h);
    Rect::new(r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0, s, s)
}

pub fn draw_buttons(v: &View, title: bool, paused: bool, muted: bool, n: usize) -> (Rect, Rect) {
    let ts = v.ts;
    let on = crate::hud::on();
    let (pf, mf) = if title {
        let s = ts * 1.7;
        let p = v.row(28.0, 0.2);
        (Rect::new(-100.0, -100.0, 0.0, 0.0), if on { crate::hud::corner(v) } else { Rect::new(p.x - s - ts * 0.2, p.y, s, s) })
    } else {
        (bar_slot(v, 2, n), bar_slot(v, 1, n))
    };
    if on {
        let edge = Color::new(0.62, 0.70, 0.95, 1.0);
        if !title {
            crate::ui::glass(pf, pf.h * 0.42, edge, 0.0);
        }
        crate::ui::glass(mf, mf.h * 0.42, edge, 0.0);
    }
    let icon_box = |r: Rect| {
        if !on {
            icon_box(r)
        }
    };
    let (pr, mr) = (squared(pf), squared(mf));
    let s = mr.w;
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
    (pf, mf)
}

thread_local! {
    /// what the 3D picture remembers between frames: the game in play, and the demo
    /// behind the title
    static STAGES: std::cell::RefCell<[crate::gfx::world::Stage; 2]> = std::cell::RefCell::new([crate::gfx::world::Stage::new(), crate::gfx::world::Stage::new()]);
}

/// Whole game scene (used for play and, dimmed, behind the title).
/// Draw only between the maze's left and right edges.
fn clip_sides(v: &View) {
    let left = v.p(0.0, 0.0).x;
    let right = v.p(maze::W as f32, 0.0).x;
    let dpi = screen_dpi_scale();
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_gl.scissor(Some(((left * dpi).floor() as i32, 0, ((right - left) * dpi).ceil() as i32, (screen_height() * dpi).ceil() as i32)));
}

pub fn draw_game(v: &View, g: &Game, hi: u32, show_hud: bool) {
    HERO_BELT.store(g.bonus_kind().min(6), std::sync::atomic::Ordering::Relaxed);
    if let Some(e) = crate::gfx::engine() {
        STAGES.with(|s| {
            let st = &mut s.borrow_mut()[!show_hud as usize];
            st.show(e, g, crate::hud::layout().area, !show_hud);
            if show_hud {
                crate::hud::popups(g, st);
                crate::hud::draw(g, hi);
                crate::hud::message(g, st);
            }
        });
        return;
    }
    let flash = g.phase == Phase::LevelDone && g.phase_t >= 1.0 && ((g.phase_t - 1.0) / 0.2) as i32 % 2 == 0;
    let shake = if g.shake > 0.0 {
        vec2((g.time * 90.0).sin(), (g.time * 77.0).cos()) * g.shake * v.ts * 0.12
    } else {
        Vec2::ZERO
    };
    let v2 = View { ox: v.ox + shake.x, oy: v.oy + shake.y, ts: v.ts };
    let still = |t: f32| {
        crate::scenery::draw(g.palette_index() % 5, screen_height() * 0.84, t);
        crate::scenery::board(v.row(-0.7, 0.05), v.row(28.7, 35.98), v.ts, palette(g.palette_index()).wall);
    };
    if show_hud && lean() {
        // slow hardware: everything that stands still is one ready-made picture
        baked(maze_key(v, g, flash), || {
            still(8.0);
            draw_maze(v, g, flash);
        });
    } else {
        if show_hud {
            still(get_time() as f32);
        }
        draw_maze(&v2, g, flash);
    }
    crate::tricks_flat::floor(&v2, g);
    draw_dots(&v2, g);
    draw_particles(&v2, g);
    // characters vanish into the tunnels at the maze edge, as in the arcade
    clip_sides(&v2);
    draw_actors(&v2, g);
    crate::tricks_flat::action(&v2, g);
    crate::tricks_flat::dark(&v2, g);
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    gl.quad_gl.scissor(None);
    if show_hud {
        draw_hud(v, g, hi, false);
        crate::tricks_flat::timers(v, g);
        draw_center_message(&v2, g);
    }
}

/// The shield emblem for the 3D display's button.
pub fn shield_mark(c: Vec2, s: f32, a: f32, lit: bool, t: f32) {
    if lit {
        glow(c.x, c.y, s * 1.9, Color::new(0.3, 0.9, 1.0, 0.35 + 0.15 * (t * 6.0).sin()));
    }
    // two halves of a crest, one lighter, with a bright rim
    let side = |x: f32| [vec2(0.0, -1.0), vec2(0.82 * x, -0.72), vec2(0.80 * x, 0.08), vec2(0.46 * x, 0.66), vec2(0.0, 1.05)];
    for (k, col) in [(1.18, Color::new(0.80, 0.98, 1.0, a)), (1.0, Color::new(0.10, 0.42, 0.68, a))] {
        for x in [-1.0f32, 1.0] {
            let p = side(x);
            let c2 = if k == 1.0 && x < 0.0 { Color::new(0.20, 0.62, 0.88, a) } else { col };
            for q in 1..4 {
                draw_triangle(c + p[0] * s * k, c + p[q] * s * k, c + p[q + 1] * s * k, c2);
            }
        }
    }
    draw_triangle(c + vec2(-0.42, -0.55) * s, c + vec2(-0.12, -0.70) * s, c + vec2(-0.40, 0.10) * s, Color::new(1.0, 1.0, 1.0, 0.45 * a));
}
