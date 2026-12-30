//! The painted places behind the Classic look: a skyline, a moonlit garden, mountains
//! under the northern lights, a storm and a volcano. Everything that stands still is
//! built once and kept; only light, weather and sparks are drawn afresh.

use crate::render::{ellipse, glow};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

fn hash(i: usize) -> f32 {
    let x = (i as f32 * 12.9898 + 4.1).sin() * 43758.547;
    x - x.floor()
}

fn c(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

fn fade(a: Color, k: f32) -> Color {
    Color { a: a.a * k, ..a }
}

#[derive(Default)]
struct Paint {
    v: Vec<Vertex>,
    i: Vec<u16>,
    out: Vec<Mesh>,
}

impl Paint {
    fn room(&mut self) {
        if self.v.len() > 3000 {
            self.flush();
        }
    }
    fn flush(&mut self) {
        if !self.i.is_empty() {
            self.out.push(Mesh { vertices: std::mem::take(&mut self.v), indices: std::mem::take(&mut self.i), texture: None });
        }
    }
    fn quad(&mut self, p: [(f32, f32); 4], k: [Color; 4]) {
        self.room();
        let b = self.v.len() as u16;
        for n in 0..4 {
            self.v.push(Vertex::new(p[n].0, p[n].1, 0.0, 0.0, 0.0, k[n]));
        }
        self.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    fn tri(&mut self, p: [(f32, f32); 3], k: [Color; 3]) {
        self.room();
        let b = self.v.len() as u16;
        for n in 0..3 {
            self.v.push(Vertex::new(p[n].0, p[n].1, 0.0, 0.0, 0.0, k[n]));
        }
        self.i.extend([b, b + 1, b + 2]);
    }
    /// Shaded from top to bottom.
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) {
        self.quad([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], [top, top, bottom, bottom]);
    }
    fn disc(&mut self, x: f32, y: f32, rx: f32, ry: f32, mid: Color, edge: Color) {
        self.room();
        let b = self.v.len() as u16;
        let n = 36u16;
        self.v.push(Vertex::new(x, y, 0.0, 0.0, 0.0, mid));
        for k in 0..=n {
            let a = k as f32 / n as f32 * TAU;
            self.v.push(Vertex::new(x + a.cos() * rx, y + a.sin() * ry, 0.0, 0.0, 0.0, edge));
        }
        for k in 1..=n {
            self.i.extend([b, b + k, b + k + 1]);
        }
    }
    /// A ridge of land across the screen, from its outline down to `base`.
    fn ridge(&mut self, w: f32, base: f32, steps: usize, top: Color, bottom: Color, y: impl Fn(f32) -> f32) {
        for k in 0..steps {
            let (a, b) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
            self.quad([(a * w, y(a)), (b * w, y(b)), (b * w, base), (a * w, base)], [top, top, bottom, bottom]);
        }
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), wa: f32, wb: f32, ka: Color, kb: Color) {
        let d = vec2(b.0 - a.0, b.1 - a.1).normalize_or_zero();
        let n = vec2(-d.y, d.x) * 0.5;
        self.quad([(a.0 + n.x * wa, a.1 + n.y * wa), (b.0 + n.x * wb, b.1 + n.y * wb), (b.0 - n.x * wb, b.1 - n.y * wb), (a.0 - n.x * wa, a.1 - n.y * wa)], [ka, kb, kb, ka]);
    }
    fn stars(&mut self, w: f32, h: f32, n: usize, k: f32) {
        for i in 0..n {
            let (x, y) = (hash(i * 3) * w, hash(i * 3 + 1).powf(1.3) * h);
            let r = (h * 0.0012 * (1.0 + 2.0 * hash(i * 3 + 2))).max(0.6);
            let a = k * (0.25 + 0.75 * hash(i * 5)) * (1.0 - y / h);
            self.disc_small(x, y, r, Color::new(0.85, 0.9, 1.0, a));
        }
    }
    fn disc_small(&mut self, x: f32, y: f32, r: f32, k: Color) {
        self.quad([(x, y - r * 1.4), (x + r * 1.4, y), (x, y + r * 1.4), (x - r * 1.4, y)], [k; 4]);
    }
}

fn build(place: usize, w: f32, h: f32, hy: f32) -> Vec<Mesh> {
    let mut p = Paint::default();
    let u = h / 36.0;
    match place {
        0 => {
            // the city at dusk
            p.rect(0.0, 0.0, w, hy * 0.55, c(0.020, 0.012, 0.075), c(0.105, 0.030, 0.215));
            p.rect(0.0, hy * 0.55, w, hy * 0.45, c(0.105, 0.030, 0.215), c(0.50, 0.115, 0.40));
            p.stars(w, hy * 0.7, 90, 0.8);
            p.disc(w * 0.5, hy, w * 0.55, hy * 0.42, Color::new(1.0, 0.35, 0.55, 0.40), Color::new(1.0, 0.25, 0.6, 0.0));
            for layer in 0..3usize {
                let near = layer as f32 / 2.0;
                let bw = u * (1.7 + 1.3 * near);
                let body = [c(0.22, 0.065, 0.30), c(0.095, 0.035, 0.185), c(0.026, 0.018, 0.070)][layer];
                let n = (w / bw) as usize + 2;
                for i in 0..n {
                    let s = layer * 401 + i * 7;
                    // (taller toward the sides, where there's room to see them)
                    let mid = ((i as f32 * bw / w - 0.5).abs() * 2.0).powf(1.4);
                    let bh = hy * (0.12 + 0.16 * hash(s) + 0.40 * mid * (0.35 + 0.65 * hash(s + 1))) * (1.0 - 0.18 * near);
                    let (x, y, ww) = (i as f32 * bw - bw * 0.5 * hash(s + 2), hy - bh, bw * (0.78 + 0.2 * hash(s + 3)));
                    p.rect(x, y, ww, bh, mix(body, c(0.5, 0.2, 0.7), 0.12), body);
                    p.rect(x + ww * 0.72, y, ww * 0.28, bh, fade(BLACK, 0.30), fade(BLACK, 0.30));
                    if hash(s + 4) > 0.55 {
                        p.line((x + ww * 0.5, y), (x + ww * 0.5, y - u * 1.3), u * 0.09, u * 0.04, body, body);
                        p.disc(x + ww * 0.5, y - u * 1.3, u * 0.35, u * 0.35, Color::new(1.0, 0.25, 0.35, 0.8), Color::new(1.0, 0.2, 0.3, 0.0));
                    }
                    if layer > 0 {
                        let cell = u * (0.38 + 0.12 * near);
                        let (cols, rows) = (((ww - cell * 0.6) / cell) as usize, ((bh - cell) / (cell * 1.45)) as usize);
                        for wy in 0..rows.min(40) {
                            for wx in 0..cols {
                                let q = s * 131 + wy * 17 + wx;
                                if hash(q) > 0.60 {
                                    let k = if hash(q + 1) > 0.35 { c(1.0, 0.72, 0.36) } else { c(0.40, 0.80, 1.0) };
                                    let a = (0.25 + 0.60 * hash(q + 2)) * (0.45 + 0.55 * near);
                                    p.rect(x + cell * (0.45 + wx as f32), y + cell * (0.7 + 1.45 * wy as f32), cell * 0.56, cell * 0.80, fade(k, a), fade(k, a * 0.65));
                                }
                            }
                        }
                        if hash(s + 5) > 0.62 {
                            // a lit edge down one side
                            let k = [c(1.0, 0.25, 0.75), c(0.25, 0.90, 1.0), c(0.7, 0.4, 1.0)][i % 3];
                            p.rect(x - u * 0.22, y, u * 0.44, bh, fade(k, 0.22), fade(k, 0.0));
                            p.rect(x, y, u * 0.07, bh, fade(k, 0.95), fade(k, 0.15));
                        }
                    }
                }
            }
            // wet street, with the light lying on it
            p.rect(0.0, hy, w, h - hy, c(0.17, 0.045, 0.21), c(0.012, 0.010, 0.040));
            for i in 0..26usize {
                let x = (i as f32 / 25.0 - 0.5) * w;
                p.line((w * 0.5 + x, hy), (w * 0.5 + x * 4.5, h), 1.0, u * 0.10, Color::new(1.0, 0.3, 0.8, 0.30), Color::new(1.0, 0.3, 0.8, 0.10));
            }
            for k in 1..7 {
                let y = hy + (h - hy) * (k as f32 / 6.5).powi(2);
                p.rect(0.0, y, w, (u * 0.02 * k as f32).max(1.0), Color::new(1.0, 0.3, 0.8, 0.24), Color::new(1.0, 0.3, 0.8, 0.10));
            }
        }
        1 => {
            // the garden by moonlight
            p.rect(0.0, 0.0, w, hy * 0.6, c(0.008, 0.030, 0.070), c(0.020, 0.115, 0.135));
            p.rect(0.0, hy * 0.6, w, hy * 0.4, c(0.020, 0.115, 0.135), c(0.110, 0.300, 0.235));
            p.stars(w, hy * 0.7, 110, 0.9);
            let (mx, my, mr) = (w * 0.86, hy * 0.20, u * 2.3);
            p.disc(mx, my, mr * 5.0, mr * 5.0, Color::new(0.75, 1.0, 0.85, 0.24), Color::new(0.6, 1.0, 0.8, 0.0));
            p.disc(mx, my, mr, mr, c(1.0, 0.99, 0.90), c(0.88, 0.93, 0.80));
            for (x, y, r) in [(-0.35, -0.2, 0.24), (0.25, 0.32, 0.30), (0.38, -0.38, 0.14), (-0.15, 0.50, 0.13)] {
                p.disc(mx + x * mr, my + y * mr, r * mr, r * mr, Color::new(0.68, 0.76, 0.66, 0.55), Color::new(0.75, 0.82, 0.70, 0.12));
            }
            for k in 0..4usize {
                let q = k as f32 / 3.0;
                let top = mix(c(0.075, 0.235, 0.205), c(0.010, 0.060, 0.050), q);
                let f = 2.0 + k as f32 * 1.4;
                let base = hy * (0.60 + 0.11 * k as f32);
                p.ridge(w, hy, 60, top, mix(top, c(0.13, 0.33, 0.26), 0.55 * (1.0 - q)), move |x| base - hy * 0.075 * ((x * f * PI + k as f32 * 1.9).sin() + 0.45 * (x * f * 7.3 + k as f32).sin()));
            }
            // pagodas, one each side
            for (px, s) in [(w * 0.115, 1.0f32), (w * 0.93, 0.62)] {
                let mut y = hy;
                for tier in 0..4 {
                    let tw = u * s * (5.0 - tier as f32 * 0.85);
                    let th = u * s * 2.7;
                    let dark = c(0.022, 0.040, 0.050);
                    p.rect(px - tw * 0.36, y - th, tw * 0.72, th, c(0.050, 0.055, 0.060), dark);
                    for e in [-1.0f32, 0.0, 1.0] {
                        let x = px + e * tw * 0.22;
                        p.disc(x, y - th * 0.45, tw * 0.22, th * 0.6, Color::new(1.0, 0.6, 0.2, 0.30), Color::new(1.0, 0.5, 0.1, 0.0));
                        p.rect(x - tw * 0.065, y - th * 0.72, tw * 0.13, th * 0.55, c(1.0, 0.82, 0.45), c(1.0, 0.55, 0.20));
                    }
                    // a roof with its corners turned up
                    let ry = y - th;
                    let (l, r) = (px - tw * 0.72, px + tw * 0.72);
                    p.quad([(px - tw * 0.26, ry - th * 0.42), (px + tw * 0.26, ry - th * 0.42), (px + tw * 0.46, ry), (px - tw * 0.46, ry)], [c(0.09, 0.15, 0.15), c(0.09, 0.15, 0.15), dark, dark]);
                    p.tri([(px - tw * 0.26, ry - th * 0.42), (px - tw * 0.40, ry), (l, ry - th * 0.20)], [c(0.09, 0.15, 0.15), dark, dark]);
                    p.tri([(px + tw * 0.26, ry - th * 0.42), (px + tw * 0.40, ry), (r, ry - th * 0.20)], [c(0.09, 0.15, 0.15), dark, dark]);
                    y -= th * 1.32;
                }
                p.line((px, y + u * s * 0.9), (px, y - u * s * 1.2), u * s * 0.22, u * s * 0.03, c(0.10, 0.16, 0.15), c(0.10, 0.16, 0.15));
            }
            // the pond
            p.rect(0.0, hy, w, h - hy, c(0.075, 0.225, 0.190), c(0.006, 0.030, 0.034));
            for i in 0..24usize {
                let q = hash(i + 700);
                let y = hy + (h - hy) * q;
                let ww = u * (1.0 + 3.0 * hash(i + 720)) * (0.5 + q);
                p.disc(mx + (hash(i + 740) - 0.5) * mr * 2.2, y, ww, u * 0.10, Color::new(0.9, 1.0, 0.85, 0.40), Color::new(0.8, 1.0, 0.8, 0.0));
            }
            // bamboo at both edges, near enough to touch
            for i in 0..18usize {
                let s = i * 13 + 900;
                let left = i % 2 == 0;
                let off = hash(s).powf(1.4) * w * 0.10;
                let x = if left { off } else { w - off };
                let lean = (hash(s + 1) - 0.4) * u * 2.4 * if left { 1.0 } else { -1.0 };
                let tw = u * (0.26 + 0.24 * hash(s + 2));
                let tone = 0.55 + 0.45 * hash(s + 3);
                let top = -u * 2.0 + hash(s + 4) * h * 0.30;
                let at = |k: f32| (x + lean * k * k, h + (top - h) * k);
                for j in 0..9 {
                    let (a, b) = (at(j as f32 / 9.0), at((j + 1) as f32 / 9.0));
                    let g = |q: f32| c(0.045 * tone * q, 0.225 * tone * q, 0.085 * tone * q);
                    p.line(a, b, tw, tw * 0.94, g(0.55), g(0.75));
                    p.line((a.0 - tw * 0.14, a.1), (b.0 - tw * 0.14, b.1), tw * 0.5, tw * 0.47, g(1.2), g(1.5));
                    p.line((b.0 - tw * 0.58, b.1), (b.0 + tw * 0.58, b.1), tw * 0.17, tw * 0.17, g(2.0), g(2.0));
                    if j > 3 {
                        for l in 0..3usize {
                            let an = PI * 0.5 + (hash(s + j * 5 + l) - 0.5) * 2.6;
                            let len = u * (1.0 + 1.0 * hash(s + j * 7 + l));
                            let (dx, dy) = (an.cos() * len, an.sin() * len);
                            let n = (-dy * 0.10, dx * 0.10);
                            p.tri([b, (b.0 + dx * 0.4 + n.0, b.1 + dy * 0.4 + n.1), (b.0 + dx, b.1 + dy)], [g(1.0), g(1.9), g(1.3)]);
                            p.tri([b, (b.0 + dx * 0.4 - n.0, b.1 + dy * 0.4 - n.1), (b.0 + dx, b.1 + dy)], [g(0.8), g(1.1), g(1.3)]);
                        }
                    }
                }
            }
        }
        2 => {
            // mountains under the northern lights
            p.rect(0.0, 0.0, w, hy * 0.6, c(0.006, 0.018, 0.075), c(0.020, 0.090, 0.200));
            p.rect(0.0, hy * 0.6, w, hy * 0.4, c(0.020, 0.090, 0.200), c(0.170, 0.390, 0.520));
            p.stars(w, hy * 0.8, 150, 1.0);
            for layer in 0..3usize {
                let near = layer as f32 / 2.0;
                let n = 7 + layer;
                for i in 0..n {
                    let s = layer * 77 + i * 9 + 40;
                    let cx = (i as f32 + 0.2 + 0.6 * hash(s)) / n as f32 * w;
                    let ph = hy * (0.24 + 0.22 * hash(s + 1)) * (1.15 - 0.45 * near);
                    let half = ph * (0.75 + 0.4 * hash(s + 2));
                    let tip = (cx, hy - ph);
                    let dark = mix(c(0.105, 0.255, 0.385), c(0.018, 0.060, 0.125), near);
                    let lit = mix(c(0.255, 0.470, 0.600), c(0.075, 0.190, 0.300), near);
                    let foot = mix(c(0.170, 0.385, 0.510), dark, near * 0.8);
                    let crease = (cx + half * 0.14, hy);
                    p.tri([tip, crease, (cx - half, hy)], [lit, foot, foot]);
                    p.tri([tip, (cx + half, hy), crease], [dark, foot, dark]);
                    // snow, ragged at its lower edge
                    let snow = mix(c(0.62, 0.84, 0.95), c(0.50, 0.76, 0.92), near);
                    for z in 0..5usize {
                        let (a, b) = (z as f32 / 5.0, (z + 1) as f32 / 5.0);
                        let low = 0.26 + 0.16 * hash(s + z + 3);
                        let q = |k: f32, d: f32| (cx - half * d + (half * d * 1.14) * k, hy - ph * (1.0 - d));
                        p.tri([tip, q(a, 0.24), q((a + b) * 0.5, low)], [c(0.88, 0.97, 1.0), snow, fade(snow, 0.75)]);
                        p.tri([tip, q((a + b) * 0.5, low), q(b, 0.24)], [c(0.88, 0.97, 1.0), fade(snow, 0.75), snow]);
                    }
                }
            }
            for i in 0..34usize {
                let x = hash(i + 300) * w;
                let s = u * (1.4 + 1.8 * hash(i + 340));
                let y = hy + u * 0.5 * hash(i + 380);
                for k in 0..4 {
                    let q = k as f32;
                    let ww = s * (0.42 - 0.07 * q);
                    let yy = y - s * 0.42 * q;
                    p.tri([(x, yy - s * 0.75), (x + ww, yy), (x - ww, yy)], [c(0.42, 0.68, 0.80), c(0.012, 0.060, 0.095), c(0.030, 0.110, 0.155)]);
                }
            }
            // the frozen lake
            p.rect(0.0, hy, w, h - hy, c(0.185, 0.430, 0.550), c(0.012, 0.050, 0.110));
            for i in 0..26usize {
                let (x, q) = (hash(i + 500) * w, hash(i + 530));
                let y = hy + (h - hy) * q;
                let l = u * (1.5 + 4.0 * hash(i + 560)) * (0.4 + q);
                p.line((x, y), (x + l, y + (hash(i + 590) - 0.5) * u * 1.4 * q), u * 0.02 + 1.0, 1.0, Color::new(0.8, 0.97, 1.0, 0.45), Color::new(0.8, 0.97, 1.0, 0.0));
            }
        }
        3 => {
            // storm over the peaks
            p.rect(0.0, 0.0, w, hy * 0.6, c(0.016, 0.012, 0.050), c(0.070, 0.050, 0.165));
            p.rect(0.0, hy * 0.6, w, hy * 0.4, c(0.070, 0.050, 0.165), c(0.245, 0.190, 0.435));
            for layer in 0..3usize {
                let near = layer as f32 / 2.0;
                let top = mix(c(0.165, 0.125, 0.310), c(0.018, 0.014, 0.050), near);
                let base = hy * (0.66 + 0.12 * near);
                p.ridge(w, hy, 90, top, mix(top, c(0.26, 0.21, 0.45), 0.5 * (1.0 - near)), move |x| {
                    let f = |s: f32| ((x * s + layer as f32 * 0.37).fract() - 0.5).abs() * 2.0;
                    base - hy * (0.30 * f(3.0) * (0.5 + (x - 0.5).abs()) + 0.10 * f(7.0) + 0.035 * f(19.0))
                });
            }
            for i in 0..70usize {
                let (x, q) = (hash(i + 60) * w, hash(i + 160));
                let y = hy * (0.02 + 0.30 * q);
                let r = u * (3.0 + 4.5 * hash(i + 260));
                let k = mix(c(0.040, 0.032, 0.090), c(0.180, 0.145, 0.320), hash(i + 360));
                p.disc(x, y, r * 1.8, r * 0.75, fade(k, 0.55), fade(k, 0.0));
            }
            p.rect(0.0, hy, w, h - hy, c(0.125, 0.095, 0.245), c(0.010, 0.008, 0.032));
        }
        _ => {
            // the volcano
            p.rect(0.0, 0.0, w, hy * 0.5, c(0.032, 0.008, 0.016), c(0.170, 0.032, 0.022));
            p.rect(0.0, hy * 0.5, w, hy * 0.5, c(0.170, 0.032, 0.022), c(0.640, 0.190, 0.040));
            for (vx, vh, half) in [(w * 0.13, hy * 0.62, w * 0.24), (w * 0.90, hy * 0.46, w * 0.20)] {
                let top = hy - vh;
                let m = half * 0.13;
                p.disc(vx, top, half * 0.95, vh * 0.55, Color::new(1.0, 0.40, 0.08, 0.60), Color::new(1.0, 0.25, 0.0, 0.0));
                let (lit, dark) = (c(0.125, 0.040, 0.034), c(0.040, 0.012, 0.016));
                p.quad([(vx - m, top), (vx + m * 0.2, top + vh * 0.02), (vx + half * 0.15, hy), (vx - half, hy)], [lit, lit, dark, dark]);
                p.quad([(vx + m * 0.2, top + vh * 0.02), (vx + m, top), (vx + half, hy), (vx + half * 0.15, hy)], [dark, dark, dark, dark]);
                p.disc(vx, top, m * 1.05, m * 0.24, c(1.0, 0.85, 0.40), c(1.0, 0.38, 0.06));
                // rivers of fire down its side
                for r in 0..4usize {
                    let mut a = (vx + m * (r as f32 - 1.5) * 0.45, top);
                    for k in 0..9usize {
                        let q = (k + 1) as f32 / 9.0;
                        let b = (vx + (r as f32 - 1.5) * (m * 0.45 + half * 0.26 * q) + (hash(r * 20 + k) - 0.5) * half * 0.10, top + vh * q);
                        let ww = u * (0.16 + 0.30 * q);
                        p.line(a, b, ww * 4.0, ww * 4.0, Color::new(1.0, 0.25, 0.02, 0.20), Color::new(1.0, 0.25, 0.02, 0.20));
                        p.line(a, b, ww, ww, c(1.0, 0.62 - 0.25 * q, 0.14), c(1.0, 0.55 - 0.25 * q, 0.10));
                        a = b;
                    }
                }
            }
            for layer in 0..2usize {
                let base = hy * (0.90 + 0.07 * layer as f32);
                let top = [c(0.140, 0.036, 0.026), c(0.036, 0.011, 0.014)][layer];
                p.ridge(w, hy + u, 80, top, mix(top, c(0.45, 0.12, 0.03), 0.35), move |x| {
                    let f = |s: f32| ((x * s + layer as f32 * 0.31).fract() - 0.5).abs() * 2.0;
                    base - hy * (0.10 * f(6.0) + 0.05 * f(17.0))
                });
            }
            // the lava field: dark crust, with the glow showing through
            p.rect(0.0, hy, w, h - hy, c(0.600, 0.170, 0.030), c(0.200, 0.035, 0.012));
            for i in 0..90usize {
                let q = hash(i + 800).sqrt();
                let (x, y) = (hash(i + 830) * w * 1.1 - w * 0.05, hy + (h - hy) * q);
                let r = u * (0.9 + 1.7 * hash(i + 860)) * (0.35 + 0.9 * q);
                let k = c(0.060 + 0.03 * hash(i), 0.018, 0.016);
                p.disc(x, y, r * 1.7, r * 0.55, k, mix(k, c(0.20, 0.045, 0.02), 0.6));
            }
        }
    }
    // darker toward the corners
    let d = Color::new(0.0, 0.0, 0.01, 0.55);
    let o = fade(d, 0.0);
    p.quad([(0.0, 0.0), (w * 0.22, 0.0), (w * 0.22, h), (0.0, h)], [d, o, o, d]);
    p.quad([(w, 0.0), (w * 0.78, 0.0), (w * 0.78, h), (w, h)], [d, o, o, d]);
    p.rect(0.0, 0.0, w, h * 0.18, fade(d, 0.8), o);
    p.flush();
    p.out
}

thread_local! {
    static KEPT: RefCell<Vec<((usize, u32, u32, u32), Vec<Mesh>)>> = const { RefCell::new(Vec::new()) };
}

/// The whole screen, `hy` down to the horizon. `place` is a world, 0-4.
pub fn draw(place: usize, hy: f32, t: f32) {
    let place = if place > 4 { 0 } else { place };
    let (w, h) = (screen_width(), screen_height());
    let key = (place, w.to_bits(), h.to_bits(), hy.to_bits());
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        if !k.iter().any(|(q, _)| *q == key) {
            k.insert(0, (key, build(place, w, h, hy)));
            k.truncate(3);
        }
        for m in &k.iter().find(|(q, _)| *q == key).unwrap().1 {
            draw_mesh(m);
        }
    });
    let u = h / 36.0;
    match place {
        0 => {
            // traffic in the sky
            for i in 0..12usize {
                let way = if i % 2 == 0 { 1.0 } else { -1.0 };
                let q = (t * (0.020 + 0.022 * hash(i + 10)) + hash(i)).fract();
                let x = if way > 0.0 { q } else { 1.0 - q } * w;
                let y = hy * (0.22 + 0.45 * hash(i + 20));
                let k = if way > 0.0 { c(0.45, 0.90, 1.0) } else { c(1.0, 0.35, 0.55) };
                ellipse(vec2(x - way * u * 0.7, y), vec2(u * 0.9, 0.0), vec2(0.0, u * 0.07), fade(k, 0.0), fade(k, 0.55));
                glow(x, y, u * 0.42, fade(k, 0.9));
            }
        }
        1 => {
            for i in 0..26usize {
                let a = t * (0.25 + 0.3 * hash(i)) + i as f32;
                let x = w * hash(i + 30) + a.sin() * u * 1.8;
                let y = h * (0.35 + 0.6 * hash(i + 60)) + (a * 1.7).cos() * u * 0.9;
                let k = (0.5 + 0.5 * (t * (1.0 + hash(i + 90)) + i as f32 * 2.0).sin()).powi(2);
                glow(x, y, u * 0.62, Color::new(0.75, 1.0, 0.35, 0.55 * k));
                glow(x, y, u * 0.16, Color::new(1.0, 1.0, 0.75, k));
            }
        }
        2 => {
            // curtains of light
            for band in 0..3usize {
                let n = 44;
                let mut v = vec![];
                let mut ix: Vec<u16> = vec![];
                for i in 0..=n {
                    let x = i as f32 / n as f32;
                    let b = band as f32;
                    let y = hy * (0.24 + 0.09 * b) + hy * 0.055 * ((x * 7.0 + t * 0.22 + b * 2.0).sin() + 0.6 * (x * 15.0 - t * 0.31 + b).sin());
                    let tall = hy * (0.16 + 0.07 * (x * 9.0 + t * 0.4 + b * 3.0).sin());
                    let k = 0.34 * (0.45 + 0.55 * (x * 23.0 + t * 0.7 + b * 5.0).sin().abs()) * (0.55 + 0.45 * (x * 4.0 - t * 0.2 + b).sin());
                    let (lo, hi) = ([c(0.20, 1.0, 0.65), c(0.20, 0.90, 1.0), c(0.45, 0.60, 1.0)][band], c(0.55, 0.30, 1.0));
                    for (yy, col) in [(y - tall, fade(hi, 0.0)), (y - tall * 0.35, fade(mix(lo, hi, 0.4), k * 0.55)), (y, fade(lo, k)), (y + tall * 0.10, fade(lo, 0.0))] {
                        v.push(Vertex::new(x * w, yy, 0.0, 0.0, 0.0, col));
                    }
                    if i < n {
                        let q = (i * 4) as u16;
                        for r in 0..3 {
                            ix.extend([q + r, q + r + 1, q + r + 5, q + r, q + r + 5, q + r + 4]);
                        }
                    }
                }
                draw_mesh(&Mesh { vertices: v, indices: ix, texture: None });
            }
            fall(80, t, w, h, |i| (0.030 + 0.045 * hash(i + 3), 0.018 * (t * 0.7 + i as f32).sin(), u * (0.05 + 0.10 * hash(i + 5)), Color::new(0.9, 0.98, 1.0, 0.30 + 0.55 * hash(i + 7))));
        }
        3 => {
            // now and then a strike, and the clouds light up from inside
            let beat = t * 0.31;
            let (n, q) = (beat.floor() as usize, beat.fract() * 3.2);
            if q < 0.55 {
                let k = (1.0 - q / 0.55) * if q > 0.12 && q < 0.20 { 0.3 } else { 1.0 };
                let side = if n % 2 == 0 { 0.02 + 0.22 * hash(n + 11) } else { 0.76 + 0.22 * hash(n + 11) };
                let mut a = vec2(side * w, hy * 0.18);
                glow(a.x, a.y, w * 0.22, Color::new(0.65, 0.55, 1.0, 0.55 * k));
                for i in 0..9usize {
                    let b = vec2(side * w + (hash(n * 17 + i) - 0.5) * u * 3.6, hy * (0.18 + 0.075 * (i + 1) as f32));
                    draw_line(a.x, a.y, b.x, b.y, u * 0.70, Color::new(0.6, 0.45, 1.0, 0.22 * k));
                    draw_line(a.x, a.y, b.x, b.y, u * 0.15, Color::new(0.97, 0.93, 1.0, k));
                    if i % 3 == 1 {
                        let e = b + vec2((hash(n + i * 5) - 0.5) * u * 5.0, u * 2.2);
                        draw_line(b.x, b.y, e.x, e.y, u * 0.07, Color::new(0.85, 0.75, 1.0, 0.8 * k));
                    }
                    a = b;
                }
                draw_rectangle(0.0, 0.0, w, h, Color::new(0.55, 0.50, 1.0, 0.07 * k));
            }
            for i in 0..110usize {
                let q = (t * (0.95 + 0.55 * hash(i + 2)) + hash(i)).fract();
                let (x, y) = (hash(i + 40) * w * 1.1 - q * u * 2.5, q * h * 1.1 - u * 2.0);
                let l = u * (0.8 + 0.9 * hash(i + 80));
                draw_line(x, y, x - l * 0.10, y + l, (u * 0.035).max(1.0), Color::new(0.70, 0.72, 1.0, 0.10 + 0.20 * hash(i + 120)));
            }
        }
        _ => {
            glow(w * 0.13, hy * 0.38, u * (6.0 + (t * 1.7).sin()), Color::new(1.0, 0.55, 0.15, 0.30));
            for i in 0..70usize {
                let q = (t * (0.05 + 0.08 * hash(i + 3)) + hash(i)).fract();
                let x = hash(i + 50) * w + (t * 0.9 + i as f32).sin() * u * 1.3 * q;
                let y = h * (1.02 - q * 0.95);
                let k = (q * 8.0).min(1.0) * (1.0 - q);
                let r = u * (0.06 + 0.09 * hash(i + 7));
                glow(x, y, r * 4.0, Color::new(1.0, 0.35, 0.05, 0.40 * k));
                draw_circle(x, y, r, Color::new(1.0, 0.75 - 0.3 * q, 0.25, k));
            }
        }
    }
}

fn fall(n: usize, t: f32, w: f32, h: f32, one: impl Fn(usize) -> (f32, f32, f32, Color)) {
    for i in 0..n {
        let (speed, drift, r, k) = one(i);
        let q = (t * speed + hash(i)).fract();
        draw_circle((hash(i + 40) + drift) * w, q * h * 1.04 - r, r, k);
    }
}

/// The smoked-glass table a Classic maze lies on, from `a` to `b`, lit in the wall colour.
pub fn board(a: Vec2, b: Vec2, ts: f32, edge: Color) {
    let r = Rect::new(a.x, a.y, b.x - a.x, b.y - a.y);
    for k in 0..4 {
        let g = ts * (0.35 + 0.45 * k as f32);
        crate::ui::rounded(Rect::new(r.x - g, r.y - g * 0.5, r.w + g * 2.0, r.h + g * 2.0), ts * 1.4 + g, Color::new(0.0, 0.0, 0.01, 0.16), Color::new(0.0, 0.0, 0.01, 0.16));
    }
    crate::ui::halo(r, ts * 1.3, ts * 1.1, fade(edge, 0.34));
    crate::ui::rounded(r, ts * 1.3, Color::new(0.020 + edge.r * 0.030, 0.018 + edge.g * 0.030, 0.055 + edge.b * 0.035, 0.955), Color::new(0.008, 0.008, 0.028, 0.965));
    crate::ui::outline(r, ts * 1.3, (ts * 0.055).max(1.0), Color::new(1.0, 1.0, 1.0, 0.30), fade(edge, 0.25));
}
