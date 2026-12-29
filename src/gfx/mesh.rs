//! Meshes for the 3D look, all made in code: a small builder with the shapes the
//! characters and props are sculpted from, and the maze sculptor that turns a level's
//! tiles into raised, bevelled walls.
//!
//! Local axes for characters: +X is forwards, +Y up, +Z the character's right side.

use crate::maze::{Maze, Tile, H, W};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// pos 3, normal 3, uv 2, colour 4. `uv.y` is the tint mask: 1 takes the draw call's
/// tint, 0 keeps the vertex's own colour. `uv.x` is free for each shader's use.
/// Colour alpha is a roughness multiplier.
pub const FLOATS: usize = 12;

#[derive(Clone, Default)]
pub struct Builder {
    pub v: Vec<f32>,
    pub i: Vec<u16>,
    /// applied to everything added
    pub m: Mat4,
    pub col: [f32; 4],
    pub tint: f32,
}

impl Builder {
    pub fn new() -> Self {
        Builder { v: vec![], i: vec![], m: Mat4::IDENTITY, col: [1.0, 1.0, 1.0, 1.0], tint: 1.0 }
    }

    pub fn count(&self) -> usize {
        self.v.len() / FLOATS
    }

    /// The colour of what follows; it takes the draw call's tint.
    pub fn tinted(&mut self, shade: f32, rough: f32) -> &mut Self {
        self.col = [shade, shade, shade, rough];
        self.tint = 1.0;
        self
    }

    /// The colour of what follows, whatever the tint.
    pub fn fixed(&mut self, c: [f32; 3], rough: f32) -> &mut Self {
        self.col = [c[0], c[1], c[2], rough];
        self.tint = 0.0;
        self
    }

    pub fn at(&mut self, m: Mat4) -> &mut Self {
        self.m = m;
        self
    }

    pub fn vert(&mut self, p: Vec3, n: Vec3, u: f32) -> u16 {
        let k = self.count() as u16;
        let q = self.m.transform_point3(p);
        // normals by the inverse transpose, so squashed shapes still light properly
        let nm = Mat3::from_mat4(self.m).inverse().transpose();
        let n = (nm * n).normalize_or_zero();
        self.v.extend_from_slice(&[q.x, q.y, q.z, n.x, n.y, n.z, u, self.tint, self.col[0], self.col[1], self.col[2], self.col[3]]);
        k
    }

    pub fn tri(&mut self, a: u16, b: u16, c: u16) {
        self.i.extend_from_slice(&[a, b, c]);
    }

    pub fn quad(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.i.extend_from_slice(&[a, b, c, a, c, d]);
    }

    pub fn sphere(&mut self, seg: usize, rings: usize) -> &mut Self {
        let base = self.count() as u16;
        for r in 0..=rings {
            let th = PI * r as f32 / rings as f32;
            for s in 0..=seg {
                let ph = TAU * s as f32 / seg as f32;
                let p = vec3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
                self.vert(p, p, 0.0);
            }
        }
        self.grid(base, seg, rings);
        self
    }

    fn grid(&mut self, base: u16, seg: usize, rings: usize) {
        let w = seg as u16 + 1;
        for r in 0..rings as u16 {
            for s in 0..seg as u16 {
                let a = base + r * w + s;
                self.quad(a, a + 1, a + w + 1, a + w);
            }
        }
    }

    /// A shape turned round the Y axis from (radius, height) points, top to bottom.
    /// `f` can bend each point after it is turned.
    pub fn lathe(&mut self, prof: &[(f32, f32)], seg: usize, f: impl Fn(Vec3, f32, usize) -> Vec3) -> &mut Self {
        let base = self.count() as u16;
        let n = prof.len();
        let at = |i: usize, s: usize| -> Vec3 {
            let (r, y) = prof[i];
            let ph = TAU * (s % seg) as f32 / seg as f32;
            f(vec3(r * ph.cos(), y, r * ph.sin()), ph, i)
        };
        for i in 0..n {
            for s in 0..=seg {
                let p = at(i, s);
                let du = at(i, s + 1) - at(i, s + seg - 1);
                let (a, b) = (at(i.saturating_sub(1), s), at((i + 1).min(n - 1), s));
                let mut nn = du.cross(b - a).normalize_or_zero();
                if nn.length_squared() < 0.5 {
                    nn = if i == 0 { Vec3::Y } else { -Vec3::Y };
                }
                if nn.dot(vec3(p.x, 0.0, p.z)) < -1e-4 {
                    nn = -nn;
                }
                self.vert(p, nn, i as f32 / (n - 1) as f32);
            }
        }
        self.grid(base, seg, n - 1);
        self
    }

    pub fn torus(&mut self, major: f32, minor: f32, seg: usize, side: usize) -> &mut Self {
        let base = self.count() as u16;
        for i in 0..=side {
            let a = TAU * i as f32 / side as f32;
            for s in 0..=seg {
                let ph = TAU * s as f32 / seg as f32;
                let n = vec3(a.cos() * ph.cos(), a.sin(), a.cos() * ph.sin());
                let p = vec3(major * ph.cos(), 0.0, major * ph.sin()) + n * minor;
                self.vert(p, n, s as f32 / seg as f32);
            }
        }
        self.grid(base, seg, side);
        self
    }

    /// A box with rounded edges: half sizes `h`, edge radius `r`.
    pub fn rbox(&mut self, h: Vec3, r: f32, n: usize) -> &mut Self {
        // a sphere pushed out to the box's corners
        let base = self.count() as u16;
        let r = r.min(h.x).min(h.y).min(h.z).max(0.0005);
        let c = h - Vec3::splat(r);
        let (seg, rings) = (n * 4, n * 2);
        let mut cols = vec![];
        for q in 0..4 {
            for k in 0..=n {
                cols.push(((q as f32 + k as f32 / n as f32) * PI / 2.0, q));
            }
        }
        let mut rows = vec![];
        for q in 0..2 {
            for k in 0..=n {
                rows.push(((q as f32 + k as f32 / n as f32) * PI / 2.0, q));
            }
        }
        let _ = (seg, rings);
        for &(th, rq) in &rows {
            for &(ph, cq) in cols.iter().chain(std::iter::once(&(TAU, 0))) {
                let nn = vec3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
                let s = vec3(if cq == 0 || cq == 3 { 1.0 } else { -1.0 }, if rq == 0 { 1.0 } else { -1.0 }, if cq < 2 { 1.0 } else { -1.0 });
                self.vert(s * c + nn * r, nn, 0.0);
            }
        }
        self.grid(base, cols.len(), rows.len() - 1);
        // flat lids: the poles of the pushed-out sphere leave the top and bottom open
        for (y, up) in [(h.y, 1.0), (-h.y, -1.0)] {
            let n = vec3(0.0, up, 0.0);
            let a = self.vert(vec3(-c.x, y, -c.z), n, 0.0);
            let b = self.vert(vec3(c.x, y, -c.z), n, 0.0);
            let d = self.vert(vec3(c.x, y, c.z), n, 0.0);
            let e = self.vert(vec3(-c.x, y, c.z), n, 0.0);
            self.quad(a, b, d, e);
        }
        self
    }

    /// A tapered rod from `a` to `b` with round ends.
    pub fn rod(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, seg: usize) -> &mut Self {
        let ax = b - a;
        let len = ax.length().max(1e-4);
        let q = Quat::from_rotation_arc(Vec3::Y, ax / len);
        let keep = self.m;
        self.m = keep * Mat4::from_rotation_translation(q, a);
        let mut prof = vec![];
        for k in 0..=5 {
            let t = PI / 2.0 * k as f32 / 5.0;
            prof.push((rb * t.sin(), len + rb * t.cos()));
        }
        for k in 0..=5 {
            let t = PI / 2.0 * k as f32 / 5.0;
            prof.push((ra * t.cos(), -ra * t.sin()));
        }
        self.lathe(&prof, seg, |p, _, _| p);
        self.m = keep;
        self
    }

    /// A round tube through points.
    pub fn tube(&mut self, pts: &[Vec3], r: f32, seg: usize) -> &mut Self {
        let base = self.count() as u16;
        let n = pts.len();
        let mut up = vec3(0.13, 0.9, 0.31).normalize();
        for i in 0..n {
            let t = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or_zero();
            let side = t.cross(up).normalize_or_zero();
            up = side.cross(t).normalize_or_zero();
            let rr = if i == 0 || i == n - 1 { r * 0.35 } else { r };
            for s in 0..=seg {
                let a = TAU * s as f32 / seg as f32;
                let nn = side * a.cos() + up * a.sin();
                self.vert(pts[i] + nn * rr, nn, i as f32 / (n - 1) as f32);
            }
        }
        self.grid(base, seg, n - 1);
        self
    }

    /// A cloth ribbon along -X from the origin, `uv.x` running 0..1 to its loose end
    /// (the shader waves it by that much).
    pub fn ribbon(&mut self, len: f32, w0: f32, w1: f32, seg: usize) -> &mut Self {
        for side in [1.0f32, -1.0] {
            let base = self.count() as u16;
            for k in 0..=seg {
                let t = k as f32 / seg as f32;
                let w = (w0 + (w1 - w0) * t) * 0.5;
                // the loose end is cut to a swallow tail
                for (j, e) in [-1.0f32, 0.0, 1.0].iter().enumerate() {
                    let notch = if j == 1 && k == seg { len * 0.12 } else { 0.0 };
                    let bulge = (1.0 - e.abs()) * 0.018 * side;
                    self.vert(vec3(-len * t + notch, w * e, bulge + side * 0.008), vec3(0.0, e * 0.35, side), t);
                }
            }
            for k in 0..seg as u16 {
                for j in 0..2u16 {
                    let a = base + k * 3 + j;
                    self.quad(a, a + 1, a + 4, a + 3);
                }
            }
        }
        self
    }

    pub fn cone(&mut self, r: f32, h: f32, seg: usize) -> &mut Self {
        self.lathe(&[(0.0, h), (r * 0.5, h * 0.5), (r, 0.0), (r * 0.9, -0.02), (0.0, -0.02)], seg, |p, _, _| p)
    }

    /// A five-pointed star standing in the XY plane, thick in Z.
    pub fn star(&mut self, points: usize, r0: f32, r1: f32, d: f32) -> &mut Self {
        for s in [1.0f32, -1.0] {
            let n = points * 2;
            let ring: Vec<Vec3> = (0..n)
                .map(|k| {
                    let a = PI / 2.0 + TAU * k as f32 / n as f32;
                    let r = if k % 2 == 0 { r0 } else { r1 };
                    vec3(a.cos() * r, a.sin() * r, 0.0)
                })
                .collect();
            let tip = vec3(0.0, 0.0, d * s);
            for k in 0..n {
                let (a, b) = (ring[k], ring[(k + 1) % n]);
                let mut nn = (a - tip).cross(b - tip).normalize_or_zero();
                if nn.z * s < 0.0 {
                    nn = -nn;
                }
                let x = self.vert(tip, nn, 0.0);
                let y = self.vert(a, nn, 1.0);
                let z = self.vert(b, nn, 1.0);
                self.tri(x, y, z);
            }
        }
        self
    }
}

/// How far a wall's top edge is rounded over, in tiles.
pub const BEVEL: f32 = 0.17;
/// Wall height in tiles.
pub const WALL_H: f32 = 0.62;
/// Distance from the middle of a corridor to the foot of its walls.
pub const CORRIDOR: f32 = 0.98;
/// How far the outer rim reaches past the playfield.
pub const RIM: f32 = 0.62;

/// A flat shape given by its distance field: positive inside, negative outside.
pub trait Solid {
    fn wall(&self, p: Vec2) -> f32;
    fn grad(&self, p: Vec2) -> Vec2 {
        let e = 0.02;
        let g = vec2(self.wall(p + vec2(e, 0.0)) - self.wall(p - vec2(e, 0.0)), self.wall(p + vec2(0.0, e)) - self.wall(p - vec2(0.0, e)));
        g.normalize_or_zero()
    }
}

/// How to raise a `Solid`: where to sample it, how finely, the edge and the height.
#[derive(Clone, Copy)]
pub struct Carve {
    pub origin: Vec2,
    pub cells: (usize, usize),
    pub step: f32,
    pub bevel: f32,
    pub height: f32,
    pub foot: f32,
}

/// Distance field of a level: positive inside solid walls (distance to the wall face),
/// negative out in the corridors.
pub struct Field {
    /// corridor centre lines, each with how much narrower than a corridor it is
    segs: Vec<Vec<(Vec2, Vec2, f32)>>,
}

const CELL: usize = 2;

impl Field {
    pub fn new(m: &Maze) -> Self {
        let open = |x: i32, y: i32| -> bool {
            if y < 0 || y >= H {
                return false;
            }
            if x < 0 || x >= W {
                // the tunnels carry on out through the rim
                let ex = if x < 0 { 0 } else { W - 1 };
                return m.tile(ex, y) != Tile::Wall && m.tunnel_rows.contains(&y);
            }
            m.tile(x, y) != Tile::Wall
        };
        // bucket the corridor centre lines so each lookup only sees its neighbours
        let (bw, bh) = ((W as usize + 8) / CELL + 1, (H as usize + 8) / CELL + 1);
        let mut segs = vec![vec![]; bw * bh];
        let mut add = |a: Vec2, b: Vec2, tight: f32| {
            let (lo, hi) = (a.min(b) - 3.0, a.max(b) + 3.0);
            for by in 0..bh {
                for bx in 0..bw {
                    let c0 = vec2((bx * CELL) as f32 - 4.0, (by * CELL) as f32 - 4.0);
                    let c1 = c0 + CELL as f32;
                    if c1.x >= lo.x && c0.x <= hi.x && c1.y >= lo.y && c0.y <= hi.y {
                        segs[by * bw + bx].push((a, b, tight));
                    }
                }
            }
        };
        for y in 0..H {
            for x in -3..W + 3 {
                if !open(x, y) {
                    continue;
                }
                let a = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let (r, d) = (open(x + 1, y) && x + 1 < W + 3, open(x, y + 1));
                // the pen and its gate sit right against the corridor: carve them
                // narrower, so a proper wall is left between
                let pen = |x: i32, y: i32| x >= 0 && x < W && matches!(m.tile(x, y), Tile::Pen | Tile::Door);
                let tight = |q: bool| if q { CORRIDOR - 0.52 } else { 0.0 };
                if r {
                    add(a, a + vec2(1.0, 0.0), tight(pen(x, y) || pen(x + 1, y)));
                }
                if d {
                    add(a, a + vec2(0.0, 1.0), tight(pen(x, y) || pen(x, y + 1)));
                }
                if !r && !d {
                    add(a, a, tight(pen(x, y)));
                }
            }
        }
        Field { segs }
    }

    /// How far a point is from the corridors running across, and from those running down
    /// the screen (capped at 3 tiles).
    fn lanes(&self, p: Vec2) -> (f32, f32) {
        let bw = (W as usize + 8) / CELL + 1;
        let bh = (H as usize + 8) / CELL + 1;
        let bx = (((p.x + 4.0) / CELL as f32).max(0.0) as usize).min(bw - 1);
        let by = (((p.y + 4.0) / CELL as f32).max(0.0) as usize).min(bh - 1);
        let (mut h, mut v) = (3.0f32, 3.0f32);
        for &(a, b, tight) in &self.segs[by * bw + bx] {
            let ab = b - a;
            let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            let d = (p - a - ab * t).length() + tight;
            if ab.y == 0.0 {
                h = h.min(d);
            }
            if ab.x == 0.0 {
                v = v.min(d);
            }
        }
        (h, v)
    }

}

impl Solid for Field {
    fn wall(&self, p: Vec2) -> f32 {
        let c = vec2(W as f32 / 2.0, H as f32 / 2.0);
        let half = c + RIM;
        let r = 1.3;
        let q = (p - c).abs() - half + r;
        let bx = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r;
        // where a block turns a corner, round it
        const ROUND: f32 = 0.30;
        let (h, v) = self.lanes(p);
        let (h, v) = (h - CORRIDOR, v - CORRIDOR);
        let f = if h < ROUND && v < ROUND { ROUND - vec2(ROUND - h, ROUND - v).length() } else { h.min(v) };
        f.min(-bx)
    }
}

/// The raised walls of a level, in pieces small enough for 16-bit indices.
/// Per vertex: `uv.x` runs along the wall (tiles), colour r is the height up the side
/// (0 foot, 1 rim, 2 flat top), colour g how deep into the wall's top a point is.
pub fn sculpt(f: &Field) -> Vec<Builder> {
    const N: usize = 7; // samples per tile
    raise(f, Carve { origin: vec2(-1.0, -1.0), cells: ((W as usize + 2) * N, (H as usize + 2) * N), step: 1.0 / N as f32, bevel: BEVEL, height: WALL_H, foot: -0.02 })
}

/// Raise any flat shape into a bevelled solid lying in the XZ plane.
pub fn raise(f: &dyn Solid, c: Carve) -> Vec<Builder> {
    let Carve { step, bevel, height, .. } = c;
    let (ox, oy) = (c.origin.x, c.origin.y);
    let (nx, ny) = c.cells;
    let at = |i: usize, j: usize| vec2(ox + i as f32 * step, oy + j as f32 * step);
    let mut val = vec![0.0f32; (nx + 1) * (ny + 1)];
    for j in 0..=ny {
        for i in 0..=nx {
            // nudged off zero so no corner sits exactly on the edge
            let w = f.wall(at(i, j)) - bevel;
            val[j * (nx + 1) + i] = if w.abs() < 1e-4 { 1e-4 } else { w };
        }
    }
    let v = |i: usize, j: usize| val[j * (nx + 1) + i];
    let mut out: Vec<Builder> = vec![Builder::new()];
    // the edge between two samples, moved on to the true edge
    let cross = |a: (usize, usize), b: (usize, usize)| -> Vec2 {
        let (va, vb) = (v(a.0, a.1), v(b.0, b.1));
        let t = va / (va - vb);
        let mut p = at(a.0, a.1).lerp(at(b.0, b.1), t);
        for _ in 0..2 {
            p -= f.grad(p) * (f.wall(p) - bevel);
        }
        p
    };
    let room = |out: &mut Vec<Builder>| {
        if out.last().unwrap().count() > 60000 {
            out.push(Builder::new());
        }
    };
    let top = |b: &mut Builder, p: Vec2, d: f32| -> u16 {
        b.col = [2.0, d.min(3.0), 0.0, 1.0];
        b.tint = 0.0;
        b.vert(vec3(p.x, height, p.y), Vec3::Y, 0.0)
    };
    let mut edges: Vec<(Vec2, Vec2)> = vec![];
    for j in 0..ny {
        let mut run: Option<usize> = None;
        for i in 0..=nx {
            let c = if i < nx { [v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)] } else { [-1.0; 4] };
            let full = c.iter().all(|x| *x > 0.0);
            if full && run.is_none() {
                run = Some(i);
            }
            // long flat stretches become strips of at most four samples: few triangles,
            // and the depth into the wall is still sampled often enough to shade by
            if let Some(s) = run {
                if !full || i - s >= 4 {
                    room(&mut out);
                    let b = out.last_mut().unwrap();
                    let q = [at(s, j), at(i, j), at(i, j + 1), at(s, j + 1)];
                    let k: Vec<u16> = q.iter().map(|p| top(b, *p, f.wall(*p))).collect();
                    b.quad(k[0], k[1], k[2], k[3]);
                    run = if full { Some(i) } else { None };
                }
            }
            if i == nx || full || c.iter().all(|x| *x <= 0.0) {
                continue;
            }
            // marching squares: walk the cell's corners, collecting the solid part
            let cs = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let mut poly: Vec<(Vec2, bool)> = vec![];
            for k in 0..4 {
                let (a, b) = (cs[k], cs[(k + 1) % 4]);
                if c[k] > 0.0 {
                    poly.push((at(a.0, a.1), false));
                }
                if (c[k] > 0.0) != (c[(k + 1) % 4] > 0.0) {
                    poly.push((cross(a, b), true));
                }
            }
            room(&mut out);
            let b = out.last_mut().unwrap();
            let ids: Vec<u16> = poly.iter().map(|(p, e)| top(b, *p, if *e { bevel } else { f.wall(*p) })).collect();
            for k in 1..ids.len().saturating_sub(1) {
                b.tri(ids[0], ids[k], ids[k + 1]);
            }
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 && a.0.distance(b.0) > 1e-5 {
                    edges.push((a.0, b.0));
                }
            }
        }
    }
    // join the edge pieces into loops, so the light running along the rim is unbroken
    let key = |p: Vec2| ((p.x * 2000.0).round() as i32, (p.y * 2000.0).round() as i32);
    let mut from: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    for (k, e) in edges.iter().enumerate() {
        from.entry(key(e.0)).or_default().push(k);
    }
    let mut used = vec![false; edges.len()];
    for s in 0..edges.len() {
        if used[s] {
            continue;
        }
        let mut path = vec![edges[s].0];
        let mut k = s;
        loop {
            used[k] = true;
            path.push(edges[k].1);
            match from.get(&key(edges[k].1)).and_then(|c| c.iter().find(|c| !used[**c])) {
                Some(n) => k = *n,
                None => break,
            }
        }
        side_strip(f, c, &path, &mut out);
    }
    out
}

/// The rounded edge and upright side below one loop of a wall's top.
fn side_strip(f: &dyn Solid, c: Carve, path: &[Vec2], out: &mut Vec<Builder>) {
    let (bevel, height) = (c.bevel, c.height);
    const ARC: usize = 5;
    let rows = ARC + 2;
    if out.last().unwrap().count() + path.len() * rows > 64000 {
        out.push(Builder::new());
    }
    let b = out.last_mut().unwrap();
    b.tint = 0.0;
    let base = b.count() as u16;
    let mut along = 0.0;
    for (k, p) in path.iter().enumerate() {
        if k > 0 {
            along += p.distance(path[k - 1]);
        }
        let g = f.grad(*p);
        let foot = *p - g * bevel;
        for r in 0..rows {
            let (q, y, n, h) = if r <= ARC {
                let a = PI / 2.0 * r as f32 / ARC as f32;
                let q = *p - g * (bevel * a.sin());
                (q, height - bevel * (1.0 - a.cos()), vec3(-g.x * a.sin(), a.cos(), -g.y * a.sin()), 1.0 + a.cos())
            } else {
                (foot, c.foot, vec3(-g.x, 0.0, -g.y), 0.0)
            };
            b.col = [h, (f.wall(q)).max(0.0), 1.0, 1.0];
            b.vert(vec3(q.x, y, q.y), n, along);
        }
    }
    let w = rows as u16;
    for k in 0..path.len() as u16 - 1 {
        for r in 0..w - 1 {
            let a = base + k * w + r;
            b.quad(a, a + 1, a + w + 1, a + w);
        }
    }
}

/// The level's light map: r distance into the corridor from the nearest wall (0..2
/// tiles), g the soft shade walls throw around them, b solid wall. It covers the
/// playfield plus two tiles all round.
pub const MAP_PAD: f32 = 2.0;
pub const MAP_N: usize = 10;

pub fn light_map(f: &Field) -> (u16, u16, Vec<u8>) {
    let (w, h) = ((W as usize + 4) * MAP_N, (H as usize + 4) * MAP_N);
    let mut d = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = vec2((x as f32 + 0.5) / MAP_N as f32 - MAP_PAD, (y as f32 + 0.5) / MAP_N as f32 - MAP_PAD);
            d[y * w + x] = f.wall(p);
        }
    }
    // the shade: solid walls blurred twice each way
    let mut a: Vec<f32> = d.iter().map(|v| if *v > 0.0 { 1.0 } else { 0.0 }).collect();
    let r = (MAP_N * 6 / 10) as i32;
    for _ in 0..2 {
        // along the rows, then down the columns: (lines, length, step along, step across)
        for (lines, n, along, across) in [(h, w, 1, w), (w, h, w, 1)] {
            let src = a.clone();
            for m in 0..lines {
                let get = |k: i32| src[m * across + k.clamp(0, n as i32 - 1) as usize * along];
                let mut sum: f32 = (-r..=r).map(get).sum();
                for k in 0..n as i32 {
                    a[m * across + k as usize * along] = sum / (2 * r + 1) as f32;
                    sum += get(k + r + 1) - get(k - r);
                }
            }
        }
    }
    let mut px = Vec::with_capacity(w * h * 4);
    for k in 0..w * h {
        px.push(((-d[k]).clamp(0.0, 2.0) * 127.5) as u8);
        px.push((a[k].clamp(0.0, 1.0) * 255.0) as u8);
        px.push(((d[k] * 4.0 + 0.5).clamp(0.0, 1.0) * 255.0) as u8);
        px.push(255);
    }
    (w as u16, h as u16, px)
}

/// Tileable noise: r clouds, g cracks (0 on a crack), b grain, a a second cloud layer.
pub fn noise(n: usize) -> Vec<u8> {
    let hash = |x: i32, y: i32, s: i32| -> f32 {
        let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (s as u32).wrapping_mul(2246822519);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
    };
    let value = |u: f32, v: f32, per: i32, s: i32| -> f32 {
        let (x, y) = (u * per as f32, v * per as f32);
        let (xi, yi) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - xi as f32, y - yi as f32);
        let sm = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let g = |a: i32, b: i32| hash(a.rem_euclid(per), b.rem_euclid(per), s);
        let a = g(xi, yi) + (g(xi + 1, yi) - g(xi, yi)) * sm(fx);
        let b = g(xi, yi + 1) + (g(xi + 1, yi + 1) - g(xi, yi + 1)) * sm(fx);
        a + (b - a) * sm(fy)
    };
    let fbm = |u: f32, v: f32, per: i32, s: i32| -> f32 {
        let (mut t, mut a, mut p) = (0.0, 0.5, per);
        for o in 0..5 {
            t += value(u, v, p, s + o) * a;
            a *= 0.5;
            p *= 2;
        }
        t / 0.97
    };
    let cells = 9i32;
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
            // cracks: the borders between scattered cells, wobbled so they look natural
            let wu = u + (fbm(u, v, 6, 40) - 0.5) * 0.05;
            let wv = v + (fbm(u, v, 6, 50) - 0.5) * 0.05;
            let (cx, cy) = (wu * cells as f32, wv * cells as f32);
            let (mut d1, mut d2) = (9.0f32, 9.0f32);
            for j in -1..=1 {
                for i in -1..=1 {
                    let (gx, gy) = (cx.floor() as i32 + i, cy.floor() as i32 + j);
                    let (hx, hy) = (gx.rem_euclid(cells), gy.rem_euclid(cells));
                    let p = vec2(gx as f32 + hash(hx, hy, 7), gy as f32 + hash(hx, hy, 8));
                    let d = p.distance(vec2(cx, cy));
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                    } else {
                        d2 = d2.min(d);
                    }
                }
            }
            let to = |f: f32| (f.clamp(0.0, 1.0) * 255.0) as u8;
            out.extend_from_slice(&[to(fbm(u, v, 4, 1)), to((d2 - d1) * 2.2), to(hash(x as i32, y as i32, 3)), to(fbm(u, v, 8, 20))]);
        }
    }
    out
}

/// The land far below each world, as one mesh: city towers, garden isles, ice spires,
/// storm crags, basalt columns.
pub fn land(style: usize) -> Builder {
    let mut b = Builder::new();
    let hash = |i: i32, j: i32, k: i32| -> f32 {
        let x = (i as f32 * 127.1 + j as f32 * 311.7 + k as f32 * 74.7).sin() * 43758.547;
        x - x.floor()
    };
    let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
    let sc = |x: f32, y: f32, z: f32| Mat4::from_scale(vec3(x, y, z));
    match style {
        0 => {
            let g = -34.0;
            for i in -8..11 {
                for j in -10..8 {
                    let c = vec2((i as f32 + 0.5) * 7.5, (j as f32 + 0.5) * 7.5);
                    let n = if hash(i, j, 0) > 0.55 { 1 } else { 4 };
                    for k in 0..n {
                        let h = 5.0 + hash(i, j, 10 + k).powi(2) * 19.0;
                        let (o, w) = if n == 1 { (Vec2::ZERO, vec2(1.9 + hash(i, j, 3) * 0.7, 1.9 + hash(i, j, 4) * 0.7)) } else { (vec2(if k % 2 == 0 { -1.35 } else { 1.35 }, if k < 2 { -1.35 } else { 1.35 }), vec2(0.75 + hash(i, j, 20 + k) * 0.4, 0.75 + hash(i, j, 30 + k) * 0.4)) };
                        b.fixed([hash(i, j, 40 + k), hash(i, j, 50 + k), hash(i, j, 60 + k)], 1.0);
                        let p = c + o;
                        b.at(tr(p.x, g + h * 0.5, p.y)).rbox(vec3(w.x, h * 0.5, w.y), 0.001, 1);
                        if h > 14.0 {
                            // a setback and a mast
                            b.at(tr(p.x, g + h + 0.8, p.y)).rbox(vec3(w.x * 0.6, 0.8, w.y * 0.6), 0.001, 1);
                            b.at(tr(p.x, g + h + 2.6, p.y)).rbox(vec3(0.05, 1.2, 0.05), 0.001, 1);
                        }
                    }
                }
            }
        }
        1 => {
            for k in 0..46 {
                let a = hash(k, 1, 1) * TAU;
                let r = 24.0 + hash(k, 2, 1) * 34.0;
                let p = vec2(14.0 + a.cos() * r * 1.2, 12.0 + a.sin() * r);
                let s = 1.4 + hash(k, 3, 1) * 3.0;
                b.fixed([0.055, 0.075, 0.060], 1.0).at(tr(p.x, -20.4, p.y) * Mat4::from_rotation_y(a) * sc(s * 1.3, s * 0.75, s)).lathe(&[(0.0, 1.0), (0.45, 0.88), (0.80, 0.55), (0.98, 0.15), (1.0, -0.3)], 9, |p, _, i| p * (1.0 + 0.12 * hash(k, i as i32, 9)));
                b.fixed([0.045, 0.13, 0.030], 1.0).at(tr(p.x, -20.4 + s * 0.52, p.y) * sc(s * 0.92, s * 0.34, s * 0.75)).sphere(12, 7);
                if hash(k, 4, 1) > 0.45 {
                    // a cloud-pruned pine
                    let h = 2.2 + hash(k, 5, 1) * 2.0;
                    let base = vec3(p.x, -20.4 + s * 0.7, p.y);
                    b.fixed([0.10, 0.055, 0.03], 1.0).at(Mat4::IDENTITY).rod(base, base + vec3(0.5, h, 0.2), 0.22, 0.10, 7);
                    for q in 0..4 {
                        let t = 0.45 + q as f32 * 0.18;
                        let o = vec3((hash(k, q, 6) - 0.5) * 2.4, h * t + 0.3, (hash(k, q, 7) - 0.5) * 2.4);
                        b.fixed([0.020, 0.105 + 0.03 * q as f32, 0.045], 1.0).at(Mat4::from_translation(base + o) * sc(1.25 - q as f32 * 0.16, 0.42, 1.1 - q as f32 * 0.14)).sphere(12, 6);
                    }
                }
            }
        }
        2 => {
            for k in 0..70 {
                let a = hash(k, 1, 2) * TAU;
                let r = 24.0 + hash(k, 2, 2) * 34.0;
                let p = vec2(14.0 + a.cos() * r * 1.2, 12.0 + a.sin() * r);
                let h = 6.0 + hash(k, 3, 2).powi(2) * 15.0;
                let w = 1.0 + hash(k, 4, 2) * 1.8;
                b.fixed([0.16, 0.30, 0.42], 1.0).at(tr(p.x, -31.0, p.y) * Mat4::from_rotation_z((hash(k, 5, 2) - 0.5) * 0.5) * Mat4::from_rotation_y(a) * sc(w, h, w)).lathe(&[(0.0, 1.0), (0.38, 0.80), (0.72, 0.42), (1.0, 0.0)], 6, |p, _, _| p);
            }
        }
        3 => {
            for k in 0..38 {
                let a = hash(k, 1, 3) * TAU;
                let r = 25.0 + hash(k, 2, 3) * 32.0;
                let p = vec2(14.0 + a.cos() * r * 1.2, 12.0 + a.sin() * r);
                let h = 8.0 + hash(k, 3, 3) * 13.0;
                let w = 2.2 + hash(k, 4, 3) * 2.6;
                b.fixed([0.060, 0.060, 0.090], 1.0).at(tr(p.x, -30.0, p.y) * Mat4::from_rotation_y(a) * sc(w, h, w)).lathe(&[(0.0, 1.0), (0.16, 0.93), (0.30, 0.72), (0.52, 0.50), (0.66, 0.28), (1.0, 0.0)], 8, |p, ph, i| {
                    let j = 1.0 + 0.42 * (hash(k, (ph * 1.2732) as i32, i as i32) - 0.5);
                    vec3(p.x * j, p.y, p.z * j)
                });
            }
        }
        _ => {
            for k in 0..60 {
                let a = hash(k, 1, 4) * TAU;
                let r = 23.0 + hash(k, 2, 4) * 34.0;
                let c = vec2(14.0 + a.cos() * r * 1.2, 12.0 + a.sin() * r);
                for q in 0..5 {
                    let o = vec2((q as f32 * 1.26).cos(), (q as f32 * 1.26).sin()) * if q == 0 { 0.0 } else { 1.55 };
                    let h = 3.0 + hash(k, q, 5) * 9.0;
                    b.fixed([0.050, 0.032, 0.030], 1.0).at(tr(c.x + o.x, -25.0, c.y + o.y) * sc(0.92, h, 0.92)).lathe(&[(0.0, 1.0), (0.90, 1.0), (1.0, 0.97), (1.0, 0.0)], 6, |p, _, _| p);
                }
            }
        }
    }
    b
}

/// Words as a solid: the letters are drawn large with the game's font, then turned into
/// a distance field. One unit is a capital's height; the text is centred on the origin.
pub struct Words {
    d: Vec<f32>,
    w: usize,
    h: usize,
    scale: f32,
    pub width: f32,
}

impl Words {
    pub fn new(text: &str, font: &[u8], cap: f32) -> Words {
        let f = fontdue::Font::from_bytes(font, fontdue::FontSettings::default()).expect("built-in font");
        let px = cap / 0.70;
        let pad = (cap * 0.35) as usize;
        let glyphs: Vec<_> = text.chars().map(|c| f.rasterize(c, px)).collect();
        let total: f32 = glyphs.iter().map(|g| g.0.advance_width * 1.02).sum();
        let (w, h) = (total.ceil() as usize + pad * 2, cap as usize + pad * 2);
        let mut cov = vec![0.0f32; w * h];
        let mut x = pad as f32;
        for (m, bits) in &glyphs {
            let left = x + m.xmin as f32;
            let top = pad as i32 + cap as i32 - (m.height as i32 + m.ymin);
            for j in 0..m.height {
                for i in 0..m.width {
                    let (px, py) = (left as i32 + i as i32, top + j as i32);
                    if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                        let c = &mut cov[py as usize * w + px as usize];
                        *c = c.max(bits[j * m.width + i] as f32 / 255.0);
                    }
                }
            }
            x += m.advance_width * 1.02;
        }
        // exact distances, one axis at a time
        let edt = |inside: bool| -> Vec<f32> {
            let mut g: Vec<f32> = cov.iter().map(|c| if (*c > 0.5) == inside { 0.0 } else { 1e9 }).collect();
            let line = |v: &[f32]| -> Vec<f32> {
                let n = v.len();
                let (mut k, mut hull, mut z) = (0usize, vec![0usize; n], vec![0.0f32; n + 1]);
                z[0] = -1e18;
                z[1] = 1e18;
                for q in 1..n {
                    loop {
                        let p = hull[k];
                        let s = ((v[q] + (q * q) as f32) - (v[p] + (p * p) as f32)) / (2 * q - 2 * p) as f32;
                        if s <= z[k] && k > 0 {
                            k -= 1;
                            continue;
                        }
                        k += 1;
                        hull[k] = q;
                        z[k] = s;
                        z[k + 1] = 1e18;
                        break;
                    }
                }
                let mut k = 0;
                (0..n)
                    .map(|q| {
                        while z[k + 1] < q as f32 {
                            k += 1;
                        }
                        let p = hull[k];
                        (q as f32 - p as f32).powi(2) + v[p]
                    })
                    .collect()
            };
            for y in 0..h {
                let r = line(&g[y * w..(y + 1) * w]);
                g[y * w..(y + 1) * w].copy_from_slice(&r);
            }
            for x in 0..w {
                let col: Vec<f32> = (0..h).map(|y| g[y * w + x]).collect();
                for (y, v) in line(&col).into_iter().enumerate() {
                    g[y * w + x] = v;
                }
            }
            g.into_iter().map(f32::sqrt).collect()
        };
        let (a, b) = (edt(false), edt(true));
        let d = a.iter().zip(&b).map(|(a, b)| (a - b) / cap).collect();
        Words { d, w, h, scale: cap, width: total / cap }
    }

    pub fn build(&self, bevel: f32, height: f32) -> Vec<Builder> {
        let step = 1.0 / 26.0;
        let (sx, sy) = (self.w as f32 / self.scale, self.h as f32 / self.scale);
        raise(self, Carve { origin: vec2(-sx / 2.0, -sy / 2.0), cells: ((sx / step) as usize, (sy / step) as usize), step, bevel, height, foot: 0.0 })
    }
}

impl Solid for Words {
    fn wall(&self, p: Vec2) -> f32 {
        let q = p * self.scale + vec2(self.w as f32, self.h as f32) / 2.0 - 0.5;
        let (x, y) = (q.x.clamp(0.0, self.w as f32 - 1.001), q.y.clamp(0.0, self.h as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let g = |a: usize, b: usize| self.d[b * self.w + a];
        (g(i, j) * (1.0 - fx) + g(i + 1, j) * fx) * (1.0 - fy) + (g(i, j + 1) * (1.0 - fx) + g(i + 1, j + 1) * fx) * fy
    }
}
