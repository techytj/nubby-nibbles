//! The worlds' tricks, gifts and boss moves in the Classic look: flat neon shapes.

use crate::font;
use crate::game::{Dir, Game, Phase};
use crate::levels::{Boss, Gift, Trick, GIFTS, VENT_FIRE, VENT_REST, VENT_WARN};
use crate::render::{glow, View};
use crate::tables::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

fn hash(i: usize) -> f32 {
    let x = (i as f32 * 78.233).sin() * 43758.547;
    x - x.floor()
}

fn rgb(c: [f32; 3], a: f32) -> Color {
    Color::new(c[0], c[1], c[2], a)
}

/// Laid into the corridors, under everybody's feet.
pub fn floor(v: &View, g: &Game) {
    let (ts, t) = (v.ts, get_time() as f32);
    let me = g.player.pos;
    for sp in &g.tricks.spots {
        let c = v.p(sp.tile.0 as f32 + 0.5, sp.tile.1 as f32 + 0.5);
        let (tx, ty) = (sp.tile.0 as f32 + 0.5, sp.tile.1 as f32 + 0.5);
        let id = sp.tile.0 as usize * 31 + sp.tile.1 as usize * 7;
        match g.tricks.kind {
            Trick::Boost => {
                let along = if sp.across { tx - me.x } else { ty - me.y };
                let way = if along >= 0.0 { 1.0 } else { -1.0 };
                let k = (1.0 - (t * 2.6 - sp.step as f32 * 0.25 * way).rem_euclid(1.0)).powi(2);
                let d = if sp.across { vec2(way, 0.0) } else { vec2(0.0, way) } * ts;
                let n = vec2(-d.y, d.x);
                // a lit track let into the floor, with arrows racing along it
                let e = n * 0.40;
                let h = d * 0.5;
                for (w, a) in [(0.92f32, 0.10f32), (0.70, 0.14), (0.44, 0.16)] {
                    draw_line(c.x - h.x, c.y - h.y, c.x + h.x, c.y + h.y, ts * w, Color::new(0.05, 0.60, 0.85, a));
                }
                for s in [-1.0f32, 1.0] {
                    let (a, b) = (c + e * s - h, c + e * s + h);
                    draw_line(a.x, a.y, b.x, b.y, ts * 0.13, Color::new(0.1, 0.7, 1.0, 0.25));
                    draw_line(a.x, a.y, b.x, b.y, ts * 0.045, Color::new(0.55, 0.95, 1.0, 0.55 + 0.45 * k));
                }
                if k > 0.25 {
                    glow(c.x, c.y, ts * 0.9, Color::new(0.2, 0.9, 1.0, 0.35 * k));
                }
                for (off, w, col) in [(0.0f32, 0.20f32, Color::new(0.1, 0.6, 1.0, 0.18 + 0.40 * k)), (0.0, 0.11, Color::new(0.25, 0.92, 1.0, 0.40 + 0.60 * k)), (0.015, 0.04, Color::new(1.0, 1.0, 1.0, 0.15 + 0.85 * k))] {
                    let tip = c + d * (0.22 + off);
                    for s in [-1.0f32, 1.0] {
                        let b = c - d * 0.10 + n * 0.27 * s;
                        draw_line(tip.x, tip.y, b.x, b.y, ts * w, col);
                    }
                    draw_circle(tip.x, tip.y, ts * w * 0.5, col);
                }
            }
            Trick::Bamboo => {
                // moss underfoot, and the canes up the sides: the lane itself stays clear
                crate::render::ellipse(c, vec2(ts * 0.78, 0.0), vec2(0.0, ts * 0.78), Color::new(0.05, 0.40, 0.14, 0.0), Color::new(0.07, 0.42, 0.15, if sp.clock <= 0.0 { 0.75 } else { 0.28 }));
                let tall = g.tricks.grown(sp);
                if sp.clock > 0.0 && sp.clock < 0.5 {
                    glow(c.x, c.y, ts * 1.2, Color::new(0.4, 1.0, 0.45, (sp.clock * TAU).sin().max(0.0) * 0.6));
                }
                let near = (1.0 - c.distance(v.p(me.x, me.y)) / (ts * 1.8)).max(0.0);
                let n = if sp.across { 6 } else { 8 };
                for i in 0..n {
                    let h = |k: usize| hash(id + i * 7 + k);
                    let sway = ts * (0.05 * (t * 1.4 + c.x + i as f32).sin() + 0.09 * near * (t * 11.0 + i as f32).sin());
                    if sp.across {
                        let root = c + vec2(-0.44 + 0.176 * i as f32 + (h(0) - 0.5) * 0.08, -0.40 - 0.08 * h(1)) * ts;
                        cane(root, root + vec2(sway + (h(2) - 0.5) * ts * 0.2, -ts * (0.62 + 0.42 * h(3))) * tall, ts * (0.052 + 0.014 * h(4)), h(5), id + i);
                    } else {
                        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                        let root = c + vec2(side * (0.46 + 0.07 * h(1)), -0.40 + 0.25 * (i / 2) as f32 + 0.30) * ts;
                        cane(root, root + vec2(side * ts * (0.16 + 0.14 * h(2)) + sway, -ts * (0.45 + 0.30 * h(3))) * tall, ts * (0.046 + 0.012 * h(4)), h(5), id + i);
                    }
                }
            }
            Trick::Ice => {
                // black ice: deep blue under a bright skin, with cracks and a passing gleam
                let h = ts * 0.44;
                let (ax, ay) = if sp.across { (ts * 0.5, h) } else { (h, ts * 0.5) };
                let q = |x: f32, y: f32, k: Color| Vertex::new(c.x + x, c.y + y, 0.0, 0.0, 0.0, k);
                let (top, low) = (Color::new(0.42, 0.80, 1.0, 0.80), Color::new(0.04, 0.24, 0.55, 0.85));
                draw_mesh(&Mesh { vertices: vec![q(-ax, -ay, top), q(ax, -ay, top), q(ax, ay, low), q(-ax, ay, low)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
                let rim = Color::new(0.88, 0.98, 1.0, 0.95);
                for s in [-1.0f32, 1.0] {
                    let (a, b) = if sp.across { (vec2(-ax, s * h), vec2(ax, s * h)) } else { (vec2(s * h, -ay), vec2(s * h, ay)) };
                    draw_line(c.x + a.x, c.y + a.y, c.x + b.x, c.y + b.y, ts * 0.055, rim);
                    // frost creeping in from the edge
                    for k in 0..4 {
                        let o = a.lerp(b, (k as f32 + 0.2 + 0.6 * hash(id + k)) / 4.0);
                        let into = if sp.across { vec2(0.0, -s) } else { vec2(-s, 0.0) } * ts * (0.10 + 0.14 * hash(id + k + 9));
                        let side = into.perp() * 0.45;
                        draw_triangle(c + o + side, c + o - side, c + o + into, Color::new(0.88, 0.98, 1.0, 0.60));
                    }
                }
                let mut a = vec2(-0.30 + 0.2 * hash(id), 0.26) * ts;
                for k in 0..3 {
                    let b = a + vec2(0.20 * (hash(id + k + 20) - 0.2), -0.19) * ts;
                    draw_line(c.x + a.x, c.y + a.y, c.x + b.x, c.y + b.y, (ts * 0.03).max(1.0), Color::new(0.92, 1.0, 1.0, 0.55));
                    a = b;
                }
                let g = (t * 0.55 - (tx + ty) * 0.11).rem_euclid(2.2);
                if g < 1.0 {
                    let x = (g * 2.0 - 1.0) * ax;
                    let w = ts * 0.10;
                    let k = (g * PI).sin();
                    draw_mesh(&Mesh { vertices: vec![q((x + w).clamp(-ax, ax), -ay, Color::new(1.0, 1.0, 1.0, 0.75 * k)), q((x + w * 2.6).clamp(-ax, ax), -ay, Color::new(1.0, 1.0, 1.0, 0.0)), q((x - w).clamp(-ax, ax), ay, Color::new(1.0, 1.0, 1.0, 0.0)), q((x - w * 2.6).clamp(-ax, ax), ay, Color::new(1.0, 1.0, 1.0, 0.45 * k))], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
                }
            }
            Trick::Gate => {
                let warn = g.tricks.warning(sp);
                let side = if sp.across { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) } * ts;
                let violet = Color::new(0.65, 0.5, 1.0, 1.0);
                let hot = if sp.live { 1.0 } else { warn * (0.5 + 0.5 * (t * 34.0).sin()) };
                // a contact strip let into the floor between the posts
                let (a, b) = (c - side * 0.5, c + side * 0.5);
                draw_line(a.x, a.y, b.x, b.y, ts * 0.24, Color::new(0.07, 0.06, 0.15, 1.0));
                draw_line(a.x, a.y, b.x, b.y, ts * 0.07, Color::new(0.30 + 0.6 * hot, 0.24 + 0.55 * hot, 0.62 + 0.38 * hot, 1.0));
                for s in [-1.0f32, 1.0] {
                    let p = c + side * 0.60 * s;
                    crate::render::shadow(p, ts * 0.26);
                    glow(p.x, p.y, ts * (0.6 + 0.8 * hot), Color { a: 0.35 + 0.45 * hot, ..violet });
                    // a steel foot, a copper coil, a crystal
                    crate::render::orb(p, ts * 0.27, Color::new(0.24, 0.25, 0.36, 1.0), 0.7, violet);
                    draw_circle_lines(p.x, p.y, ts * 0.205, ts * 0.05, Color::new(0.95, 0.62, 0.26, 1.0));
                    crate::render::orb(p, ts * 0.155, Color::new(0.62 + 0.38 * hot, 0.46 + 0.5 * hot, 1.0, 1.0), 1.0, WHITE);
                }
                if sp.live {
                    glow(c.x, c.y, ts * 1.9, Color::new(0.65, 0.5, 1.0, 0.60));
                    glow(c.x, c.y, ts * 0.8, Color::new(0.92, 0.86, 1.0, 0.55));
                    let frame = (t * 24.0) as usize;
                    let along = vec2(side.y, side.x);
                    // two bolts from post to post: a wide glow, then violet, then white
                    for bolt in 0..2 {
                        let at = |i: usize| {
                            let j = if i == 0 || i == 6 { 0.0 } else { (hash(frame * 7 + bolt * 91 + i * 13 + id) - 0.5) * 0.62 + if bolt == 0 { 0.10 } else { -0.10 } };
                            c + side * (-0.55 + 1.1 * i as f32 / 6.0) + along * j
                        };
                        for (w, col) in [(0.26f32, Color::new(0.45, 0.25, 1.0, 0.35)), (0.13, Color::new(0.70, 0.52, 1.0, 1.0)), (0.055, WHITE)] {
                            for i in 0..6 {
                                let (a, b) = (at(i), at(i + 1));
                                draw_line(a.x, a.y, b.x, b.y, ts * w, col);
                                draw_circle(b.x, b.y, ts * w * 0.5, col);
                            }
                        }
                    }
                }
            }
            Trick::Vent => {
                let warn = g.tricks.warning(sp);
                let hot = if sp.live { 1.0 } else { warn * warn * (0.82 + 0.18 * (t * 26.0).sin()) };
                glow(c.x, c.y, ts * (0.75 + 0.9 * hot), Color::new(1.0, 0.35, 0.05, 0.20 + 0.65 * hot));
                // an iron ring round a shaft with fire at the bottom of it
                let r = ts * 0.44;
                crate::render::orb(c, r, Color::new(0.34 + 0.25 * hot, 0.27, 0.27, 1.0), 0.6, Color::new(1.0, 0.45, 0.15, 1.0));
                let k = 0.35 + 0.65 * hot + 0.08 * (t * 3.0 + id as f32).sin();
                crate::render::ellipse(c, vec2(r * 0.76, 0.0), vec2(0.0, r * 0.76), Color::new(0.10 * k, 0.01, 0.0, 1.0), Color::new(1.0 * k, (0.40 + 0.35 * hot) * k, 0.08 * k, 1.0));
                for i in -2..=2 {
                    let y = r * 0.29 * i as f32;
                    let w = ((r * 0.80).powi(2) - y * y).max(0.0).sqrt();
                    draw_line(c.x - w, c.y + y, c.x + w, c.y + y, ts * 0.062, Color::new(0.10 + 0.55 * hot, 0.075 + 0.12 * hot, 0.075, 1.0));
                    draw_line(c.x - w, c.y + y - ts * 0.022, c.x + w, c.y + y - ts * 0.022, (ts * 0.018).max(0.8), Color::new(0.55 + 0.45 * hot, 0.42 + 0.3 * hot, 0.38, 0.9));
                }
                for i in 0..4 {
                    let q = c + Vec2::from_angle(PI / 4.0 + i as f32 * PI / 2.0) * r * 0.88;
                    draw_circle(q.x, q.y, ts * 0.036, Color::new(0.78, 0.70, 0.66, 1.0));
                }
                // sparks rise as the pressure builds
                if warn > 0.0 && !sp.live {
                    for i in 0..5 {
                        let q = (t * 1.6 + hash(id + i)).fract();
                        let p = c + vec2((hash(id + i * 3) - 0.5) * ts * 0.6, -q * ts * 1.1);
                        glow(p.x, p.y, ts * 0.16, Color::new(1.0, 0.45, 0.1, (1.0 - q) * warn));
                        draw_circle(p.x, p.y, ts * 0.035, Color::new(1.0, 0.92, 0.6, (1.0 - q) * warn));
                    }
                }
            }
        }
    }
}

/// One tongue of flame standing on `c`, about `r` wide and twice as tall.
pub fn flame(c: Vec2, r: f32, t: f32, seed: usize) {
    if r < 0.5 {
        return;
    }
    let s = seed as f32;
    for (k, edge, mid) in [
        (1.0f32, Color::new(0.95, 0.16, 0.02, 0.0), Color::new(1.0, 0.30, 0.03, 0.95)),
        (0.80, Color::new(1.0, 0.33, 0.03, 0.95), Color::new(1.0, 0.55, 0.08, 1.0)),
        (0.52, Color::new(1.0, 0.68, 0.14, 1.0), Color::new(1.0, 0.88, 0.40, 1.0)),
        (0.26, Color::new(1.0, 0.93, 0.62, 1.0), WHITE),
    ] {
        let tall = r * 2.1 * k * (1.0 + 0.13 * (t * 15.0 + s * 2.1).sin());
        let sway = |q: f32| r * 0.34 * q * q * (t * 8.0 + s * 1.3 - q * 3.4).sin();
        let mut pts = vec![];
        const N: usize = 11;
        // up one side to the tip and down the other: round below, drawn out above
        for i in 0..=2 * N {
            let side = if i <= N { 1.0 } else { -1.0 };
            let q = if i <= N { i } else { 2 * N - i } as f32 / N as f32;
            let w = r * 0.62 * k * (q.powf(0.72) * PI).sin().max(0.0).powf(0.62) * (1.0 - 0.42 * q);
            pts.push(c + vec2(side * w + sway(q), r * 0.32 * k - tall * q));
        }
        crate::render::fan_fill(c + vec2(sway(0.25), r * 0.32 * k - tall * 0.28), &pts, mid, edge);
    }
}

/// A burst of flame with its light and embers.
fn fire(c: Vec2, r: f32, t: f32, seed: usize) {
    if r < 0.5 {
        return;
    }
    glow(c.x, c.y, r * 2.3, Color::new(1.0, 0.38, 0.06, 0.50));
    for (x, k, n) in [(-0.42f32, 0.62f32, 1usize), (0.42, 0.66, 2), (0.0, 1.0, 0)] {
        flame(c + vec2(x * r, r * 0.10 * (1.0 - k)), r * k, t, seed * 5 + n);
    }
    for i in 0..5 {
        let q = (t * 1.1 + hash(seed * 11 + i)).fract();
        let p = c + vec2((hash(seed + i * 7) - 0.5) * r * 1.5 + (t * 6.0 + i as f32).sin() * r * 0.12, r * 0.2 - q * r * 2.9);
        draw_circle(p.x, p.y, r * 0.055 * (1.4 - q), Color::new(1.0, 0.80 - 0.4 * q, 0.30, (1.0 - q) * 0.95));
    }
}

pub fn gift(c: Vec2, r: f32, k: Gift, t: f32) {
    if let Some(e) = crate::gfx::engine() {
        return crate::gfx::show::gift(e, c, r, k, t);
    }
    // a glass ball with the gift floating in it
    let col = rgb(k.rgb(), 1.0);
    let mix = |a: Color, b: Color, q: f32| Color::new(a.r + (b.r - a.r) * q, a.g + (b.g - a.g) * q, a.b + (b.b - a.b) * q, 1.0);
    let (lit, dim) = (mix(col, WHITE, 0.55), mix(col, BLACK, 0.45));
    glow(c.x, c.y, r * 2.1, rgb(k.rgb(), 0.42));
    crate::render::orb(c, r * 1.02, mix(col, Color::new(0.02, 0.03, 0.08, 1.0), 0.80), 0.0, col);
    crate::render::ellipse(c + vec2(0.0, r * 0.42), vec2(r * 0.72, 0.0), vec2(0.0, r * 0.46), rgb(k.rgb(), 0.0), rgb(k.rgb(), 0.42));
    match k {
        Gift::Magnet => {
            let arc = |off: Vec2, w: f32, red: Color, tip: Color| {
                let c = c + off;
                let n = 16;
                for i in 0..n {
                    let (a, b) = (PI + PI * i as f32 / n as f32, PI + PI * (i + 1) as f32 / n as f32 + 0.03);
                    draw_line(c.x + a.cos() * r * 0.40, c.y - r * 0.04 + a.sin() * r * 0.40, c.x + b.cos() * r * 0.40, c.y - r * 0.04 + b.sin() * r * 0.40, w, red);
                }
                for s in [-1.0f32, 1.0] {
                    draw_line(c.x + s * r * 0.40, c.y - r * 0.06, c.x + s * r * 0.40, c.y + r * 0.24, w, red);
                    draw_line(c.x + s * r * 0.40, c.y + r * 0.22, c.x + s * r * 0.40, c.y + r * 0.50, w, tip);
                }
            };
            arc(vec2(0.0, r * 0.05), r * 0.36, Color::new(0.25, 0.0, 0.04, 1.0), Color::new(0.25, 0.27, 0.34, 1.0));
            arc(Vec2::ZERO, r * 0.29, Color::new(1.0, 0.16, 0.26, 1.0), Color::new(0.90, 0.93, 1.0, 1.0));
            arc(vec2(-r * 0.05, -r * 0.05), r * 0.07, Color::new(1.0, 0.72, 0.76, 0.9), WHITE);
        }
        Gift::Turbo => {
            let bolt = |o: Vec2, m: f32, a: Color, b: Color| {
                let p = |x: f32, y: f32| c + (vec2(x, y) * m + o) * r;
                draw_triangle(p(0.22, -0.70), p(-0.42, 0.10), p(0.08, 0.10), a);
                draw_triangle(p(-0.22, 0.70), p(0.42, -0.10), p(-0.08, -0.10), b);
            };
            bolt(vec2(0.03, 0.06), 1.10, dim, dim);
            bolt(Vec2::ZERO, 1.0, lit, col);
        }
        Gift::Freeze => {
            for (w, c2) in [(0.20f32, dim), (0.11, col), (0.05, WHITE)] {
                for i in 0..6 {
                    let d = Vec2::from_angle(i as f32 * PI / 3.0 + t * 0.6) * r;
                    let e = c + d * 0.66;
                    draw_line(c.x, c.y, e.x, e.y, r * w, c2);
                    for s in [-1.0f32, 1.0] {
                        let (a, b) = (c + d * 0.38, c + d * 0.56 + d.perp() * 0.18 * s);
                        draw_line(a.x, a.y, b.x, b.y, r * w * 0.8, c2);
                    }
                }
            }
        }
        Gift::Double => {
            let px = r / 6.6;
            font::centered("X2", c.x + px * 0.5, c.y - px * 3.0, px, dim, 0.0);
            font::centered("X2", c.x, c.y - px * 3.5, px, lit, 0.6);
        }
    }
    // the glass: a bright rim, a window in the top and light pooling underneath
    draw_circle_lines(c.x, c.y, r * 0.98, r * 0.09, col);
    draw_circle_lines(c.x, c.y, r * 1.0, r * 0.035, lit);
    crate::render::ellipse(c + vec2(-0.26, -0.52) * r, vec2(0.86, -0.50) * r * 0.42, vec2(0.50, 0.86) * r * 0.20, Color::new(1.0, 1.0, 1.0, 0.0), Color::new(1.0, 1.0, 1.0, 0.72));
    let q = Vec2::from_angle(t * 1.7) * r * 1.28;
    for s in [1.0f32, -1.0] {
        glow(c.x + q.x * s, c.y + q.y * s, r * 0.26, rgb(k.rgb(), 0.8));
        draw_circle(c.x + q.x * s, c.y + q.y * s, r * 0.065, WHITE);
    }
}

/// Over the maze and the characters.
pub fn action(v: &View, g: &Game) {
    let (ts, t) = (v.ts, get_time() as f32);
    let live = matches!(g.phase, Phase::Playing | Phase::EatPause);
    let me = v.p(g.player.pos.x, g.player.pos.y);
    for sp in &g.tricks.spots {
        let c = v.p(sp.tile.0 as f32 + 0.5, sp.tile.1 as f32 + 0.5);
        match g.tricks.kind {
            Trick::Bamboo if sp.across => {
                // a few low shoots on the near side
                let id = sp.tile.0 as usize * 31 + sp.tile.1 as usize * 7;
                for i in 0..5 {
                    let x = c.x + ts * (-0.42 + 0.21 * i as f32 + (hash(id + i) - 0.5) * 0.1);
                    let y = c.y + ts * 0.56;
                    for s in [-1.0f32, 0.1, 1.0] {
                        let tip = vec2(x + s * ts * 0.12 + ts * 0.02 * (t * 1.8 + x).sin(), y - ts * (0.17 + 0.09 * hash(id + i * 3)));
                        draw_triangle(vec2(x - ts * 0.028, y), vec2(x + ts * 0.028, y), tip, Color::new(0.18, 0.62 + 0.25 * hash(id + i + 2), 0.20, 1.0));
                    }
                }
            }
            Trick::Vent if sp.live => {
                let k = ((sp.clock - VENT_REST - VENT_WARN) / VENT_FIRE).clamp(0.0, 1.0);
                fire(c, ts * 0.8 * (k * 9.0).min(1.0) * ((1.0 - k) * 6.0).min(1.0), t, sp.group as usize);
            }
            _ => {}
        }
    }
    for (n, f) in g.flames.iter().enumerate() {
        let k = (f.1 / 0.4).min(1.0) * ((FLAME_TIME - f.1) / 0.3).clamp(0.2, 1.0);
        fire(v.p(f.0 .0 as f32 + 0.5, f.0 .1 as f32 + 0.5), ts * 0.55 * k, t, n);
    }
    if let Some(p) = &g.present {
        let going = GIFT_LIFETIME - p.t;
        if going > 3.0 || (going * 5.0).fract() < 0.65 {
            let c = v.p(p.tile.0 as f32 + 0.5, p.tile.1 as f32 + 0.5 + (t * 2.8).sin() * 0.08);
            gift(c, ts * 0.72 * (p.t * 4.0).min(1.0), p.kind, t);
        }
    }
    for b in &g.shots {
        let c = v.p(b.pos.x, b.pos.y);
        let back = b.dir.v() * ts;
        for i in (1..6).rev() {
            let q = c - back * 0.24 * i as f32;
            let col = if b.fire { Color::new(1.0, 0.45, 0.1, 0.5 - 0.08 * i as f32) } else { Color::new(0.6, 0.9, 1.0, 0.5 - 0.08 * i as f32) };
            draw_circle(q.x, q.y, ts * (0.32 - 0.04 * i as f32), col);
        }
        if b.fire {
            fire(c, ts * 0.45, t, 1);
        } else {
            glow(c.x, c.y, ts, Color::new(0.4, 0.85, 1.0, 0.5));
            draw_poly(c.x, c.y, 4, ts * 0.42, t * 400.0, Color::new(0.75, 0.95, 1.0, 1.0));
            draw_poly(c.x, c.y, 4, ts * 0.22, t * 400.0, WHITE);
        }
    }
    if g.boss_warn > 0.0 && g.phase == Phase::Playing {
        let b = g.ghosts[g.boss_slot()].pos;
        let c = v.p(b.x, b.y);
        let col = boss_color(g.boss());
        for k in 0..2 {
            let q = (t * 2.0 + k as f32 * 0.5).fract();
            draw_circle_lines(c.x, c.y, ts * (2.4 - 1.5 * q), ts * 0.1, Color::new(col.r, col.g, col.b, q));
        }
        if g.boss() == Boss::Violet {
            let c = v.p(g.boss_spot.0 as f32 + 0.5, g.boss_spot.1 as f32 + 0.5);
            let q = (t * 1.6).fract();
            glow(c.x, c.y, ts * 1.6, Color::new(0.7, 0.4, 1.0, 0.5));
            draw_circle_lines(c.x, c.y, ts * (1.4 - q), ts * 0.12, Color::new(0.85, 0.6, 1.0, 1.0));
            draw_line(c.x - ts * 0.35, c.y - ts * 0.35, c.x + ts * 0.35, c.y + ts * 0.35, ts * 0.13, WHITE);
            draw_line(c.x + ts * 0.35, c.y - ts * 0.35, c.x - ts * 0.35, c.y + ts * 0.35, ts * 0.13, WHITE);
        }
    }
    if !live {
        return;
    }
    if (g.boost_t > 0.0 || g.gift(Gift::Turbo) > 0.0) && g.player.moving && g.player.dir != Dir::None {
        let d = g.player.dir.v();
        let col = if g.gift(Gift::Turbo) > 0.0 { Color::new(1.0, 0.8, 0.2, 0.8) } else { Color::new(0.3, 0.95, 1.0, 0.8) };
        for i in 0..4 {
            let a = me + (vec2(-d.y, d.x) * (i as f32 - 1.5) * 0.36 - d * 0.75) * ts;
            let b = a - d * ts * (0.6 + 0.5 * hash((t * 20.0) as usize + i));
            draw_line(a.x, a.y, b.x, b.y, ts * 0.08, col);
        }
    }
    if g.gift(Gift::Magnet) > 0.0 {
        let k = (t * 1.1).fract();
        draw_circle_lines(me.x, me.y, ts * (MAGNET_REACH * (1.0 - k) + 0.4), ts * 0.09, Color::new(1.0, 0.35, 0.5, k * 0.7));
    }
    if g.gift(Gift::Double) > 0.0 {
        for i in 0..5 {
            let q = me + Vec2::from_angle(t * 2.2 + i as f32 * TAU / 5.0) * ts * 1.05;
            draw_poly(q.x, q.y, 4, ts * 0.13, 0.0, rgb(Gift::Double.rgb(), 0.9));
        }
    }
    if g.hidden {
        for (i, gh) in g.ghosts.iter().enumerate() {
            if gh.state == crate::game::GState::Active && !gh.fright && g.gift(Gift::Freeze) <= 0.0 {
                let q = v.p(gh.pos.x, gh.pos.y - 1.75 + (t * 4.0 + i as f32).sin() * 0.08);
                font::centered("?", q.x, q.y, ts * 0.11, Color::new(0.62, 1.0, 0.55, 1.0), 1.0);
            }
        }
    }
}

/// One stick of bamboo: shaded round, jointed, with leaves.
fn cane(a: Vec2, b: Vec2, w: f32, tone: f32, seed: usize) {
    let g = |r: f32, gr: f32, bl: f32| Color::new(r * (0.8 + 0.4 * tone), gr * (0.8 + 0.3 * tone), bl, 1.0);
    let n = vec2(a.y - b.y, b.x - a.x).normalize_or_zero();
    draw_line(a.x, a.y, b.x, b.y, w * 2.0, g(0.05, 0.27, 0.09));
    let o = n * w * 0.12;
    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 1.45, g(0.20, 0.62, 0.17));
    let o = n * w * 0.42;
    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, w * 0.42, g(0.66, 0.95, 0.45));
    for k in 1..4 {
        let q = a.lerp(b, k as f32 / 4.0);
        let d = n * w * 1.25;
        draw_line(q.x - d.x, q.y - d.y, q.x + d.x, q.y + d.y, w * 0.55, g(0.62, 0.84, 0.36));
    }
    // (none on stubble)
    let leafy = ((a.distance(b) / w - 4.0) / 6.0).clamp(0.0, 1.0);
    for k in 0..(5.0 * leafy).ceil() as usize {
        let q = a.lerp(b, 1.0 - 0.13 * k as f32);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let an = -PI / 2.0 + side * (0.9 + 0.8 * hash(seed + k * 3));
        let d = Vec2::from_angle(an) * w * (4.2 + 2.4 * hash(seed + k)) * (0.4 + 0.6 * leafy);
        let m = q + d * 0.42;
        let e = d.perp() * 0.16;
        draw_triangle(q, m + e, q + d, g(0.13, 0.50, 0.15));
        draw_triangle(q, m - e, q + d, g(0.32, 0.82, 0.26));
    }
}

/// Somebody frozen: ice in their own shape `sil`, not a box round them. Edible ones keep
/// their deep blue. `k` how far it has set, `left` until it breaks.
pub fn ice(sil: &[Vec2], c: Vec2, r: f32, k: f32, left: f32, t: f32, seed: usize, edible: bool) {
    let (deep, pale) = if edible { (Color::new(0.10, 0.35, 1.0, 0.30 * k), Color::new(0.65, 0.85, 1.0, 0.16 * k)) } else { (Color::new(0.20, 0.62, 0.95, 0.58 * k), Color::new(0.85, 0.97, 1.0, 0.34 * k)) };
    glow(c.x, c.y, r * 1.8, Color::new(0.35, 0.80, 1.0, 0.28 * k));
    // crystals at the feet, behind and then in front, each cut in two faces
    let shard = |x: f32, tall: f32, lean: f32, w: f32| {
        let base = c + vec2(x * r, r * 1.02);
        let tip = base + vec2(lean, -tall * k) * r;
        let mid = base + vec2(0.12 * w * r, 0.0);
        draw_triangle(base - vec2(w * r, 0.0), mid, tip, Color::new(0.80, 0.96, 1.0, 0.96));
        draw_triangle(mid, base + vec2(w * r, 0.0), tip, Color::new(0.30, 0.66, 0.92, 0.96));
        draw_line(mid.x, mid.y, tip.x, tip.y, (r * 0.03).max(1.0), Color::new(1.0, 1.0, 1.0, 0.75));
    };
    crate::render::fan_fill(c - vec2(r * 0.25, r * 0.3), sil, pale, deep);
    // cut faces across the body, clear of the eyes
    let col = Color::new(0.92, 0.99, 1.0, 0.50 * k);
    let w = (r * 0.035).max(1.0);
    for (a, b) in [((-0.50, -0.62), (-0.10, -0.88)), ((-0.62, -0.42), (-0.50, -0.62)), ((-0.10, -0.88), (0.16, -0.56)), ((0.60, 0.22), (0.34, 0.60)), ((-0.58, 0.28), (-0.20, 0.44)), ((-0.20, 0.44), (0.34, 0.60))] {
        draw_line(c.x + a.0 * r, c.y + a.1 * r, c.x + b.0 * r, c.y + b.1 * r, w, col);
    }
    crate::render::outline(sil, (r * 0.10).max(1.5), Color::new(0.55, 0.86, 1.0, 0.95 * k));
    crate::render::outline(sil, (r * 0.04).max(1.0), Color::new(1.0, 1.0, 1.0, 0.95 * k));
    for (i, (x, tall, w)) in [(-0.98f32, 0.72f32, 0.13f32), (0.96, 0.62, 0.13), (-0.70, 0.42, 0.12), (0.68, 0.46, 0.12), (-0.36, 0.24, 0.10), (0.34, 0.28, 0.10), (0.0, 0.17, 0.09)].into_iter().enumerate() {
        shard(x, tall * (0.85 + 0.3 * hash(seed * 5 + i)), x * 0.34, w);
    }
    // glints
    for i in 0..3 {
        let q = (t * 0.8 + hash(seed * 3 + i * 5)).fract();
        let p = c + vec2(hash(seed + i * 9) * 1.5 - 0.75, hash(seed + i * 4) * 1.3 - 0.85) * r;
        let s = (q * PI).sin() * r * 0.26 * k;
        for d in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
            let e = d.perp() * 0.16;
            draw_triangle(p - e * s, p + e * s, p + d * s, WHITE);
            draw_triangle(p - e * s, p + e * s, p - d * s, WHITE);
        }
    }
    if left < 0.6 {
        glow(c.x, c.y, r * 1.5, Color::new(0.9, 1.0, 1.0, (1.0 - left / 0.6) * (0.35 + 0.3 * (t * 40.0).sin())));
    }
}

pub fn boss_color(b: Boss) -> Color {
    match b {
        Boss::Sunny => Color::new(1.0, 0.78, 0.15, 1.0),
        Boss::Violet => Color::new(0.72, 0.45, 1.0, 1.0),
        Boss::Frost => Color::new(0.65, 0.88, 1.0, 1.0),
        Boss::Shadow => Color::new(0.55, 0.45, 0.85, 1.0),
        Boss::Blaze => Color::new(1.0, 0.45, 0.15, 1.0),
    }
}

/// Shadow's darkness: everything but a pool of light round Nubby.
pub fn dark(v: &View, g: &Game) {
    if g.dark <= 0.0 {
        return;
    }
    let ts = v.ts;
    let c = v.p(g.player.pos.x, g.player.pos.y);
    let col = Color::new(0.0, 0.0, 0.02, 0.93 * g.dark);
    let clear = Color::new(0.0, 0.0, 0.02, 0.0);
    let (a, b) = (v.p(0.0, -0.2), v.p(crate::maze::W as f32, crate::maze::H as f32 + 0.2));
    let (r0, r1) = (ts * 2.6, ts * 5.0);
    let n = 40;
    let mut verts = vec![];
    let mut idx: Vec<u16> = vec![];
    // keep each corner of the ring inside the board, so it never spills over the score
    let fit = |p: Vec2| vec2(p.x.clamp(a.x, b.x), p.y.clamp(a.y, b.y));
    let far = (b - a).length();
    for i in 0..=n {
        let d = Vec2::from_angle(i as f32 / n as f32 * TAU);
        for (r, k) in [(r0, clear), (r1, col), (far, col)] {
            let p = fit(c + d * r);
            verts.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, k));
        }
        if i < n {
            let o = (i * 3) as u16;
            for k in 0..2 {
                idx.extend([o + k, o + k + 1, o + k + 3, o + k + 1, o + k + 4, o + k + 3]);
            }
        }
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
    // eyes in the dark
    for gh in &g.ghosts {
        if matches!(gh.state, crate::game::GState::Active) {
            let p = v.p(gh.pos.x, gh.pos.y - 0.12);
            for s in [-1.0f32, 1.0] {
                draw_circle(p.x + s * ts * 0.24, p.y, ts * 0.15, Color::new(1.0, 1.0, 1.0, g.dark));
                let d = gh.dir.v() * ts * 0.06;
                draw_circle(p.x + s * ts * 0.24 + d.x, p.y + d.y, ts * 0.07, Color::new(0.1, 0.1, 0.4, g.dark));
            }
        }
    }
}

/// Timers for the gifts held, along the gap above the maze (Classic look).
pub fn timers(v: &View, g: &Game) {
    let ts = v.ts;
    let held: Vec<Gift> = GIFTS.into_iter().filter(|k| g.gift(*k) > 0.0).collect();
    for (i, k) in held.iter().enumerate() {
        let c = v.row(14.0 + (i as f32 - (held.len() as f32 - 1.0) / 2.0) * 5.4, 3.0);
        let r = Rect::new(c.x - ts * 2.5, c.y - ts * 0.42, ts * 5.0, ts * 0.84);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.02, 0.03, 0.07, 0.9));
        gift(vec2(r.x + ts * 0.5, c.y), ts * 0.40, *k, 0.0);
        let w = r.w - ts * 1.4;
        draw_rectangle(r.x + ts * 1.15, c.y - ts * 0.13, w, ts * 0.26, Color::new(1.0, 1.0, 1.0, 0.15));
        draw_rectangle(r.x + ts * 1.15, c.y - ts * 0.13, w * (g.gift(*k) / k.secs()).min(1.0), ts * 0.26, rgb(k.rgb(), 1.0));
    }
}
