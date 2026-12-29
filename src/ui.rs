//! Glass panels: rounded, softly lit shapes for the menus and the score display.
//! `draw_rectangle` and `draw_rectangle_lines` here take the place of macroquad's own
//! on the menu screens, so every box in the game shares one look.

use macroquad::prelude::*;
use std::f32::consts::PI;

fn ring(r: Rect, rad: f32, n: usize) -> Vec<Vec2> {
    let rad = rad.min(r.w * 0.5).min(r.h * 0.5).max(0.01);
    let mut p = Vec::with_capacity((n + 1) * 4);
    for (q, (cx, cy)) in [(r.x + r.w - rad, r.y + r.h - rad), (r.x + rad, r.y + r.h - rad), (r.x + rad, r.y + rad), (r.x + r.w - rad, r.y + rad)].iter().enumerate() {
        for k in 0..=n {
            let a = (q as f32 + k as f32 / n as f32) * PI / 2.0;
            p.push(vec2(cx + a.cos() * rad, cy + a.sin() * rad));
        }
    }
    p
}

/// A rounded box shaded from `top` to `bottom`.
pub fn rounded(r: Rect, rad: f32, top: Color, bottom: Color) {
    if r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let p = ring(r, rad, 6);
    let at = |v: Vec2| {
        let k = ((v.y - r.y) / r.h).clamp(0.0, 1.0);
        let c = Color::new(top.r + (bottom.r - top.r) * k, top.g + (bottom.g - top.g) * k, top.b + (bottom.b - top.b) * k, top.a + (bottom.a - top.a) * k);
        Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c)
    };
    let mut vertices = vec![at(r.center())];
    vertices.extend(p.iter().map(|v| at(*v)));
    let n = p.len() as u16;
    let indices = (0..n).flat_map(|k| [0, 1 + k, 1 + (k + 1) % n]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// A rounded outline `w` thick, inside the box's edge.
pub fn outline(r: Rect, rad: f32, w: f32, top: Color, bottom: Color) {
    let (a, b) = (ring(r, rad, 6), ring(Rect::new(r.x + w, r.y + w, (r.w - 2.0 * w).max(0.1), (r.h - 2.0 * w).max(0.1)), (rad - w).max(0.1), 6));
    let at = |v: Vec2| {
        let k = ((v.y - r.y) / r.h.max(0.1)).clamp(0.0, 1.0);
        let c = Color::new(top.r + (bottom.r - top.r) * k, top.g + (bottom.g - top.g) * k, top.b + (bottom.b - top.b) * k, top.a + (bottom.a - top.a) * k);
        Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c)
    };
    let n = a.len() as u16;
    let vertices = a.iter().zip(&b).flat_map(|(p, q)| [at(*p), at(*q)]).collect();
    let indices = (0..n)
        .flat_map(|k| {
            let (i, j) = (k * 2, (k + 1) % n * 2);
            [i, i + 1, j + 1, i, j + 1, j]
        })
        .collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

fn a(c: Color, k: f32) -> Color {
    Color::new(c.r, c.g, c.b, (c.a * k).min(1.0))
}

/// Light spilling out round a box.
pub fn halo(r: Rect, rad: f32, reach: f32, c: Color) {
    for k in 0..5 {
        let g = reach * (k as f32 + 0.5) / 5.0;
        outline(Rect::new(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g), rad + g, reach / 5.0 + 0.5, a(c, 0.42 * (1.0 - k as f32 / 5.0).powi(2)), a(c, 0.42 * (1.0 - k as f32 / 5.0).powi(2)));
    }
}

/// A pane of dark glass with a lit rim. `u` is the size of a menu tile.
pub fn glass(r: Rect, u: f32, edge: Color, lit: f32) {
    let rad = (u * 0.55).min(r.h * 0.32);
    for k in 0..3 {
        let g = u * (0.10 + 0.13 * k as f32);
        rounded(Rect::new(r.x - g * 0.5, r.y + g * 0.6, r.w + g, r.h + g * 0.6), rad + g * 0.5, Color::new(0.0, 0.0, 0.02, 0.13), Color::new(0.0, 0.0, 0.02, 0.13));
    }
    if lit > 0.0 {
        halo(r, rad, u * 0.75, a(edge, lit));
    }
    let k = 0.10 + 0.15 * lit;
    rounded(r, rad, Color::new(0.035 + edge.r * k, 0.040 + edge.g * k, 0.075 + edge.b * k, 0.90), Color::new(0.012 + edge.r * k * 0.35, 0.013 + edge.g * k * 0.35, 0.035 + edge.b * k * 0.35, 0.90));
    // the shine across the top half
    rounded(Rect::new(r.x + u * 0.08, r.y + u * 0.07, r.w - u * 0.16, r.h * 0.42), rad * 0.85, Color::new(1.0, 1.0, 1.0, 0.07 + 0.05 * lit), Color::new(1.0, 1.0, 1.0, 0.005));
    outline(r, rad, (u * 0.065).max(1.0), a(edge, 0.55 + 0.45 * lit), a(edge, 0.16 + 0.55 * lit));
}

/// A bar that fills from the left.
pub fn meter(r: Rect, k: f32, c: Color) {
    rounded(r, r.h, Color::new(0.0, 0.0, 0.03, 0.75), Color::new(0.1, 0.1, 0.16, 0.75));
    let k = k.clamp(0.0, 1.0);
    if k > 0.0 {
        let f = Rect::new(r.x, r.y, (r.w * k).max(r.h), r.h);
        halo(f, r.h * 0.5, r.h * 0.9, a(c, 0.5));
        rounded(f, r.h, Color::new((c.r + 0.35).min(1.0), (c.g + 0.35).min(1.0), (c.b + 0.35).min(1.0), 1.0), c);
    }
}

pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, c: Color) {
    // covering the whole screen, or a hairline: leave square
    if !crate::hud::on() || w >= screen_width() * 0.98 || w.min(h) < 5.0 {
        macroquad::prelude::draw_rectangle(x, y, w, h, c);
        return;
    }
    let k = |v: f32, m: f32| (v * m).min(1.0);
    let top = Color::new(k(c.r + 0.02, 1.35), k(c.g + 0.02, 1.35), k(c.b + 0.03, 1.35), c.a);
    rounded(Rect::new(x, y, w, h), w.min(h) * 0.20, top, Color::new(c.r * 0.72, c.g * 0.72, c.b * 0.80, c.a));
}

pub fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
    if !crate::hud::on() || w.min(h) < 5.0 {
        macroquad::prelude::draw_rectangle_lines(x, y, w, h, t, c);
        return;
    }
    // (macroquad's line straddles the edge at half its width, so this matches it)
    outline(Rect::new(x, y, w, h), w.min(h) * 0.20, (t * 0.5).max(1.0), c, a(c, 0.62));
}
