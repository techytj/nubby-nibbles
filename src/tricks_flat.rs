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
                let col = Color::new(0.2, 0.95, 1.0, 0.28 + 0.72 * k);
                for s in [-1.0f32, 1.0] {
                    draw_line(c.x + d.x * 0.24, c.y + d.y * 0.24, c.x - d.x * 0.16 + n.x * 0.34 * s, c.y - d.y * 0.16 + n.y * 0.34 * s, ts * 0.11, col);
                }
            }
            Trick::Bamboo => {
                draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.5, ts, ts, Color::new(0.05, 0.35, 0.10, 0.45));
            }
            Trick::Ice => {
                draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.5, ts, ts, Color::new(0.45, 0.80, 1.0, 0.36));
                let o = (hash(id) - 0.5) * ts * 0.4;
                for k in [-0.18f32, 0.12] {
                    draw_line(c.x - ts * 0.22 + o, c.y + ts * (0.25 + k), c.x + ts * 0.18 + o, c.y - ts * (0.15 - k), ts * 0.05, Color::new(0.9, 0.98, 1.0, 0.55));
                }
            }
            Trick::Gate => {
                let warn = g.tricks.warning(sp);
                let side = if sp.across { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) } * ts;
                let col = Color::new(0.75, 0.62, 1.0, 1.0);
                let hot = if sp.live { 1.0 } else { warn * (0.5 + 0.5 * (t * 34.0).sin()) };
                for s in [-1.0f32, 1.0] {
                    let p = c + side * 0.55 * s;
                    glow(p.x, p.y, ts * (0.5 + 0.7 * hot), Color::new(0.65, 0.5, 1.0, 0.35 + 0.4 * hot));
                    draw_circle(p.x, p.y, ts * 0.15, col);
                }
                if sp.live {
                    glow(c.x, c.y, ts * 1.2, Color::new(0.65, 0.5, 1.0, 0.45));
                    let frame = (t * 24.0) as usize;
                    let along = vec2(side.y, side.x);
                    for bolt in 0..2 {
                        let mut a = c - side * 0.55;
                        for i in 1..=6 {
                            let j = if i == 6 { 0.0 } else { hash(frame * 7 + bolt * 91 + i * 13 + id) - 0.5 };
                            let b = c + side * (-0.55 + 1.1 * i as f32 / 6.0) + along * j * 0.5;
                            draw_line(a.x, a.y, b.x, b.y, ts * 0.09, if bolt == 0 { WHITE } else { col });
                            a = b;
                        }
                    }
                }
            }
            Trick::Vent => {
                let warn = g.tricks.warning(sp);
                let hot = if sp.live { 1.0 } else { warn * warn };
                draw_circle(c.x, c.y, ts * 0.36, Color::new(0.18 + 0.5 * hot, 0.08, 0.05, 1.0));
                draw_circle_lines(c.x, c.y, ts * 0.36, ts * 0.08, Color::new(0.55 + 0.45 * hot, 0.25 + 0.2 * hot, 0.12, 1.0));
                for k in [-0.14f32, 0.0, 0.14] {
                    draw_line(c.x - ts * 0.24, c.y + ts * k, c.x + ts * 0.24, c.y + ts * k, ts * 0.05, Color::new(0.6 + 0.4 * hot, 0.3, 0.15, 1.0));
                }
                glow(c.x, c.y, ts * (0.6 + 0.7 * hot), Color::new(1.0, 0.35, 0.05, 0.15 + 0.6 * hot));
            }
        }
    }
}

fn fire(c: Vec2, r: f32, t: f32, seed: usize) {
    glow(c.x, c.y, r * 1.9, Color::new(1.0, 0.4, 0.08, 0.5));
    for (k, col) in [(1.0f32, Color::new(1.0, 0.35, 0.06, 1.0)), (0.62, Color::new(1.0, 0.75, 0.2, 1.0)), (0.3, Color::new(1.0, 0.97, 0.75, 1.0))] {
        let tip = vec2(c.x + (t * 11.0 + seed as f32).sin() * r * 0.18, c.y - r * (1.35 + 0.2 * (t * 17.0 + seed as f32 * 2.0).sin()) * k);
        draw_circle(c.x, c.y + r * 0.12, r * 0.58 * k, col);
        draw_triangle(vec2(c.x - r * 0.57 * k, c.y + r * 0.05), vec2(c.x + r * 0.57 * k, c.y + r * 0.05), tip, col);
    }
}

pub fn gift(c: Vec2, r: f32, k: Gift, t: f32) {
    if let Some(e) = crate::gfx::engine() {
        return crate::gfx::show::gift(e, c, r, k, t);
    }
    let col = rgb(k.rgb(), 1.0);
    glow(c.x, c.y, r * 2.0, rgb(k.rgb(), 0.35));
    draw_circle(c.x, c.y, r, Color::new(0.03, 0.04, 0.08, 0.95));
    draw_circle_lines(c.x, c.y, r, r * 0.12, col);
    match k {
        Gift::Magnet => {
            for i in 0..12 {
                let (a, b) = (PI + PI * i as f32 / 12.0, PI + PI * (i + 1) as f32 / 12.0);
                draw_line(c.x + a.cos() * r * 0.42, c.y + a.sin() * r * 0.42, c.x + b.cos() * r * 0.42, c.y + b.sin() * r * 0.42, r * 0.28, col);
            }
            for s in [-1.0f32, 1.0] {
                draw_line(c.x + s * r * 0.42, c.y - r * 0.04, c.x + s * r * 0.42, c.y + r * 0.26, r * 0.28, col);
                draw_line(c.x + s * r * 0.42, c.y + r * 0.26, c.x + s * r * 0.42, c.y + r * 0.50, r * 0.28, WHITE);
            }
        }
        Gift::Turbo => {
            draw_triangle(c + vec2(0.22, -0.70) * r, c + vec2(-0.40, 0.08) * r, c + vec2(0.06, 0.08) * r, col);
            draw_triangle(c + vec2(-0.22, 0.70) * r, c + vec2(0.40, -0.08) * r, c + vec2(-0.06, -0.08) * r, col);
        }
        Gift::Freeze => {
            for i in 0..3 {
                let d = Vec2::from_angle(i as f32 * PI / 3.0 + t * 0.6) * r * 0.62;
                draw_line(c.x - d.x, c.y - d.y, c.x + d.x, c.y + d.y, r * 0.13, col);
            }
        }
        Gift::Double => {
            let px = r / 6.0;
            font::centered("X2", c.x, c.y - px * 3.5, px, col, 0.6);
        }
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
            Trick::Bamboo => {
                // canes in front of whoever is standing in it
                let id = sp.tile.0 as usize * 31 + sp.tile.1 as usize * 7;
                for i in 0..5 {
                    let x = c.x + ts * (-0.42 + 0.21 * i as f32 + (hash(id + i) - 0.5) * 0.1);
                    let near = (1.0 - c.distance(me) / (ts * 1.3)).max(0.0);
                    let sway = ts * (0.05 * (t * 1.6 + x).sin() + 0.12 * near * (t * 13.0).sin());
                    let tall = ts * (0.85 + 0.35 * hash(id + i + 9));
                    let y = c.y + ts * 0.5;
                    let green = Color::new(0.25 + 0.2 * hash(id + i + 3), 0.75, 0.25, 0.92);
                    draw_line(x, y, x + sway, y - tall, ts * 0.075, green);
                    for s in [-1.0f32, 1.0] {
                        draw_line(x + sway, y - tall * 0.85, x + sway + s * ts * 0.17, y - tall * 0.70, ts * 0.05, Color::new(0.45, 0.95, 0.35, 0.92));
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
    let ice = |c: Vec2, r: f32| {
        draw_rectangle(c.x - r, c.y - r, r * 2.0, r * 2.0, Color::new(0.55, 0.85, 1.0, 0.42));
        draw_rectangle_lines(c.x - r, c.y - r, r * 2.0, r * 2.0, ts * 0.16, Color::new(0.85, 0.97, 1.0, 0.95));
        draw_line(c.x - r * 0.6, c.y - r * 0.1, c.x - r * 0.1, c.y - r * 0.6, ts * 0.08, Color::new(1.0, 1.0, 1.0, 0.8));
    };
    if g.gift(Gift::Freeze) > 0.0 {
        for gh in &g.ghosts {
            if gh.state == crate::game::GState::Active {
                ice(v.p(gh.pos.x, gh.pos.y), ts * 0.86);
            }
        }
    }
    if g.frozen_t > 0.0 {
        ice(me, ts * 0.92);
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
