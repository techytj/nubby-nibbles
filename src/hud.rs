//! The score display. Two layouts: on a wide screen the maze stands in the middle with
//! a panel down each side; on a tall one (a phone, a narrow window) the panels become
//! strips above and below it.

use crate::font;
use crate::game::{Game, Mode, Phase};
use crate::gfx::{self, world::Area, world::Stage};
use crate::render::{self, View};
use crate::tables::*;
use crate::ui;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Layout {
    pub wide: bool,
    /// size of one display unit in screen units
    pub u: f32,
    pub left: Rect,
    pub right: Rect,
    pub area: Area,
}

/// Is the 3D display in use (rather than the flat fallback)?
pub fn on() -> bool {
    gfx::engine().is_some()
}

pub fn layout() -> Layout {
    let (sw, sh) = (screen_width(), screen_height().max(1.0));
    if sw / sh > 1.2 {
        let m = sh * 0.035;
        let side = ((sw - sh * 1.17) / 2.0 - m * 1.6).clamp(sw * 0.145, sw * 0.24);
        let u = (side / 9.6).min(sh / 26.0);
        let k = 2.0 * (side + m * 1.7) / sw;
        Layout { wide: true, u, left: Rect::new(m, m, side, sh - 2.0 * m), right: Rect::new(sw - m - side, m, side, sh - 2.0 * m), area: Area { x0: -1.0 + k, x1: 1.0 - k, y0: -0.95, y1: 0.95 } }
    } else {
        let u = (sw / 28.0).min(sh / 38.0);
        let (top, bottom) = (u * 4.4, u * 3.6);
        let m = 0.03;
        Layout {
            wide: false,
            u,
            left: Rect::new(u * 0.6, u * 0.5, sw - u * 1.2, top - u * 0.7),
            right: Rect::new(u * 0.6, sh - bottom + u * 0.3, sw - u * 1.2, bottom - u * 0.8),
            area: Area { x0: -1.0 + m, x1: 1.0 - m, y0: -1.0 + 2.0 * bottom / sh, y1: 1.0 - 2.0 * top / sh },
        }
    }
}

/// Buttons: 0 shield, 1 sound, 2 pause, 3 star trap, 4 new maze (Random only).
pub fn slot(i: usize, n: usize) -> Rect {
    let l = layout();
    let u = l.u;
    if l.wide {
        let r = l.right;
        let half = (r.w - u * 0.7) / 2.0;
        let small = (r.w - u * 0.7 * (n - 3) as f32) / (n - 2) as f32;
        let low = r.y + r.h - u * 2.4;
        match i {
            0 => Rect::new(r.x, r.y + r.h - u * 8.0, half, u * 4.8),
            3 => Rect::new(r.x + half + u * 0.7, r.y + r.h - u * 8.0, half, u * 4.8),
            1 => Rect::new(r.x, low, small, u * 2.4),
            2 => Rect::new(r.x + small + u * 0.7, low, small, u * 2.4),
            _ => Rect::new(r.x + (small + u * 0.7) * 2.0, low, small, u * 2.4),
        }
    } else {
        // the middle of the bottom strip; big enough for a thumb
        let (size, gap) = (u * 2.6, u * 0.45);
        let total = n as f32 * size + (n as f32 - 1.0) * gap;
        Rect::new(screen_width() / 2.0 - total / 2.0 + i as f32 * (size + gap), l.right.y, size, size)
    }
}

const GOLD: Color = Color::new(1.0, 0.80, 0.30, 1.0);
const SOFT: Color = Color::new(0.70, 0.76, 0.92, 1.0);

pub fn neon(g: &Game) -> Color {
    let n = gfx::world::look(g.world()).neon;
    Color::new((n[0].powf(0.6) * 0.9 + 0.1).min(1.0), (n[1].powf(0.6) * 0.9 + 0.1).min(1.0), (n[2].powf(0.6) * 0.9 + 0.1).min(1.0), 1.0)
}

fn grouped(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Largest size up to `px` at which `s` fits in `w`.
fn fit(s: &str, px: f32, w: f32) -> f32 {
    px.min(w / font::text_w(s, 1.0).max(0.01))
}

thread_local! {
    /// the score on show, counting up to the real one
    static SHOWN: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

fn rolling(score: u32) -> (u32, f32) {
    let (mut v, mut bump) = SHOWN.get();
    let dt = get_frame_time().min(0.1);
    let to = score as f32;
    if to < v || to - v > 60000.0 {
        v = to;
    }
    if to - v > 90.0 {
        bump = 1.0;
    }
    v = if to - v < 1.0 { to } else { v + (to - v) * (1.0 - (-dt * 11.0).exp()) };
    bump = (bump - dt * 2.6).max(0.0);
    SHOWN.set((v, bump));
    (v.round() as u32, bump)
}

fn lives_left(g: &Game) -> u32 {
    g.lives.saturating_sub(if g.phase == Phase::GameOver { 0 } else { 1 })
}

pub fn title_of(g: &Game) -> (String, String) {
    if g.boss_stage() && g.boss_hp > 0 {
        return ("BOSS FIGHT".into(), g.boss_name().into());
    }
    match g.mode {
        Mode::Classic => (gfx::world::NAMES[g.world()].into(), format!("LEVEL {}", g.level_name())),
        Mode::Random => ("RANDOM MAZE".into(), format!("LEVEL {}", g.level)),
    }
}

fn pips(g: &Game, x: f32, cy: f32, s: f32) {
    let fire = crate::tricks_flat::boss_color(g.boss());
    for k in 0..g.boss_full() {
        let cx = x + k as f32 * s * 2.5 + s;
        if k < g.boss_hp {
            render::glow(cx, cy, s * 2.0, Color { a: 0.4, ..fire });
            draw_poly(cx, cy, 4, s, 0.0, fire);
            draw_poly(cx, cy, 4, s * 0.45, 0.0, Color::new(1.0, 1.0, 0.95, 0.75));
        } else {
            draw_poly_lines(cx, cy, 4, s, 0.0, s * 0.18, Color::new(0.6, 0.4, 0.4, 0.8));
        }
    }
}

pub fn draw(g: &Game, hi: u32) {
    let l = layout();
    let (u, px) = (l.u, l.u / 7.5);
    let edge = neon(g);
    let (score, bump) = rolling(g.score);
    let best = hi.max(g.score);
    let (small, big) = title_of(g);
    let eaten = 1.0 - g.maze.dots_left() as f32 / g.maze.total_dots.max(1) as f32;
    let reserve = lives_left(g);
    if l.wide {
        let r = l.left;
        // score
        let c = Rect::new(r.x, r.y, r.w, u * 6.2);
        ui::glass(c, u, edge, 0.10 + 0.5 * bump);
        font::glow_text("SCORE", c.x + u * 0.7, c.y + u * 0.65, px * 0.85, SOFT, 0.0);
        let s = grouped(score);
        let p = fit(&s, px * 2.5, c.w - u * 1.4);
        font::glow_text(&s, c.x + u * 0.7, c.y + u * 2.0, p, Color::new(1.0, 1.0 - 0.15 * bump, 1.0 - 0.6 * bump, 1.0), 0.5 + bump);
        let line = format!("BEST  {}", grouped(best));
        font::glow_text(&line, c.x + u * 0.7, c.y + u * 4.75, fit(&line, px * 0.85, c.w - u * 1.4), GOLD, 0.3);
        // lives
        let c = Rect::new(r.x, c.y + c.h + u * 0.7, r.w, u * 4.3);
        ui::glass(c, u, edge, 0.0);
        font::glow_text("LIVES", c.x + u * 0.7, c.y + u * 0.6, px * 0.85, SOFT, 0.0);
        let n = reserve.min(4);
        for i in 0..n {
            render::draw_hero(vec2(c.x + u * (1.6 + i as f32 * 1.95), c.y + u * 2.85), u * 0.78, crate::game::Dir::Right, 0.35, 1.0, 0.0);
        }
        if reserve > 4 {
            let t = format!("+{}", reserve - 4);
            font::right(&t, c.x + c.w - u * 0.5, c.y + u * 0.6, px, WHITE, 0.3);
        }
        // belts
        let c = Rect::new(r.x, c.y + c.h + u * 0.7, r.w, u * 4.3);
        ui::glass(c, u, edge, 0.0);
        font::glow_text("BELTS EARNED", c.x + u * 0.7, c.y + u * 0.6, px * 0.85, SOFT, 0.0);
        for (i, k) in g.history.iter().rev().take(4).rev().enumerate() {
            render::draw_bonus(vec2(c.x + u * (1.6 + i as f32 * 2.0), c.y + u * 2.85), u * 0.82, *k, g.time);
        }
        if g.history.is_empty() {
            font::text("NONE YET", c.x + u * 0.7, c.y + u * 2.4, px * 0.9, Color::new(0.55, 0.6, 0.75, 0.7));
        }
        // where we are
        let r = l.right;
        let c = Rect::new(r.x, r.y, r.w, u * 6.2);
        ui::glass(c, u, edge, 0.10);
        font::glow_text(&small, c.x + u * 0.7, c.y + u * 0.65, fit(&small, px * 0.85, c.w - u * 1.4), edge, 0.5);
        font::glow_text(&big, c.x + u * 0.7, c.y + u * 2.0, fit(&big, px * 1.9, c.w - u * 1.4), WHITE, 0.6);
        if g.boss_stage() && g.boss_hp > 0 {
            pips(g, c.x + u * 0.7, c.y + u * 4.95, u * 0.52);
        } else {
            ui::meter(Rect::new(c.x + u * 0.7, c.y + u * 4.75, c.w - u * 1.4, u * 0.5), eaten, edge);
        }
        // what's happening now
        let mut y = c.y + c.h + u * 0.7;
        for (name, left, col, kind) in happening(g) {
            let c = Rect::new(r.x, y, r.w, u * 3.1);
            ui::glass(c, u, col, 0.6);
            let x = c.x + if let Some(k) = kind { crate::tricks_flat::gift(vec2(c.x + u * 1.6, c.y + c.h / 2.0), u * 0.95, k, g.time); u * 3.0 } else { u * 0.7 };
            let w = c.x + c.w - u * 0.7 - x;
            font::glow_text(name, x, c.y + u * 0.6, fit(name, px, w), WHITE, 0.6);
            ui::meter(Rect::new(x, c.y + u * 1.95, w, u * 0.5), left, col);
            y += c.h + u * 0.45;
        }
    } else {
        let c = l.left;
        ui::glass(c, u, edge, 0.10 + 0.4 * bump);
        font::glow_text("SCORE", c.x + u * 0.8, c.y + u * 0.55, px * 0.75, SOFT, 0.0);
        let s = grouped(score);
        font::glow_text(&s, c.x + u * 0.8, c.y + u * 1.65, fit(&s, px * 1.6, c.w * 0.34), WHITE, 0.5 + bump);
        let cx = c.x + c.w / 2.0;
        font::centered("BEST", cx, c.y + u * 0.55, px * 0.75, GOLD, 0.0);
        let s = grouped(best);
        font::centered(&s, cx, c.y + u * 1.75, fit(&s, px * 1.3, c.w * 0.27), GOLD, 0.3);
        let x = c.x + c.w - u * 0.8;
        font::right(&small, x, c.y + u * 0.55, fit(&small, px * 0.75, c.w * 0.34), edge, 0.4);
        font::right(&big, x, c.y + u * 1.75, fit(&big, px * 1.3, c.w * 0.32), WHITE, 0.4);
        if g.boss_stage() && g.boss_hp > 0 {
            pips(g, x - u * 0.9 * g.boss_full() as f32, c.y + c.h - u * 0.28, u * 0.34);
        } else {
            ui::meter(Rect::new(c.x + u * 0.8, c.y + c.h - u * 0.45, c.w - u * 1.6, u * 0.16), eaten, edge);
        }
        // timers sit in a row of chips just under the score
        let now = happening(g);
        if !now.is_empty() {
            let w = ((c.w - u * 0.5) / now.len() as f32 - u * 0.4).min(u * 9.0);
            let x0 = cx - (w + u * 0.4) * now.len() as f32 / 2.0 + u * 0.2;
            for (i, (name, left, col, kind)) in now.into_iter().enumerate() {
                let b = Rect::new(x0 + i as f32 * (w + u * 0.4), c.y + c.h + u * 0.35, w, u * 1.75);
                ui::glass(b, u * 0.7, col, 0.6);
                let x = b.x + if let Some(k) = kind { crate::tricks_flat::gift(vec2(b.x + u * 0.95, b.y + b.h / 2.0), u * 0.6, k, g.time); u * 1.8 } else { u * 0.6 };
                let w = b.x + b.w - u * 0.5 - x;
                font::text(name, x, b.y + u * 0.32, fit(name, px * 0.62, w), WHITE);
                ui::meter(Rect::new(x, b.y + u * 1.12, w, u * 0.28), left, col);
            }
        }
        // lives and belts either side of the buttons
        let y = l.right.y + u * 1.3;
        let room = slot(0, if g.mode == Mode::Random { 5 } else { 4 }).x - u * 0.6;
        let n = (((room - u * 0.4) / (u * 1.7)) as u32).clamp(1, 3);
        for i in 0..reserve.min(n) {
            render::draw_hero(vec2(u * 1.5 + i as f32 * u * 1.7, y), u * 0.72, crate::game::Dir::Right, 0.35, 1.0, 0.0);
        }
        if reserve > n {
            font::glow_text(&format!("+{}", reserve - n), u * 0.7, y + u * 1.0, px * 0.8, WHITE, 0.3);
        }
        for (i, k) in g.history.iter().rev().take(n as usize).enumerate() {
            render::draw_bonus(vec2(screen_width() - u * 1.5 - i as f32 * u * 1.7, y), u * 0.72, *k, g.time);
        }
    }
}

/// Everything running on a timer: (name, share left, colour, gift).
fn happening(g: &Game) -> Vec<(&'static str, f32, Color, Option<crate::levels::Gift>)> {
    let mut v = vec![];
    if !matches!(g.phase, Phase::Playing | Phase::EatPause) {
        return v;
    }
    if g.fright_t > 0.0 {
        v.push(("POWER TIME", g.fright_t / g.spec().fright_time.max(0.1), Color::new(0.35, 0.60, 1.0, 1.0), None));
    }
    for k in crate::levels::GIFTS {
        if g.gift(k) > 0.0 {
            let c = k.rgb();
            v.push((k.name(), g.gift(k) / k.secs(), Color::new(c[0], c[1], c[2], 1.0), Some(k)));
        }
    }
    v
}

/// READY!, boss banners and notices, over the maze.
pub fn message(g: &Game, st: &Stage) {
    let l = layout();
    let ts = st.tile().max(6.0);
    let px = ts / 7.5;
    let mid = st.on_screen(vec2(14.0, 17.5), 0.6);
    let w = ts * 24.0;
    let say = |s: &str, y: f32, k: f32, c: Color, a: f32| {
        // a dark brush stroke behind the words keeps them clear of the maze
        let p = fit(s, px * k, w);
        let tw = font::text_w(s, p);
        let (h, x) = (p * 13.0, mid.x - tw / 2.0 - p * 9.0);
        let dark = Color::new(0.0, 0.0, 0.03, 0.72 * a);
        let clear = Color::new(0.0, 0.0, 0.03, 0.0);
        let (y0, x1, x2, x3) = (y - p * 3.2, x + p * 14.0, x + tw + p * 4.0, x + tw + p * 18.0);
        for (a0, a1, c0, c1) in [(x, x1, clear, dark), (x1, x2, dark, dark), (x2, x3, dark, clear)] {
            let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
            draw_mesh(&Mesh { vertices: vec![v(a0, y0, c0), v(a1, y0, c1), v(a1, y0 + h, c1), v(a0, y0 + h, c0)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        }
        font::centered(s, mid.x, y, p, Color::new(c.r, c.g, c.b, a), 1.3 * a);
    };
    if let Some((msg, t)) = &g.notice {
        if g.phase == Phase::Playing || g.phase == Phase::EatPause {
            say(msg, mid.y, 1.5, Color::new(1.0, 0.80, 0.42, 1.0), (*t / 0.4).clamp(0.0, 1.0));
        }
    }
    match g.phase {
        Phase::Ready if !g.demo => {
            let k = (st.born / 0.35).clamp(0.0, 1.0);
            let (small, big) = title_of(g);
            let top = st.on_screen(vec2(14.0, 6.6), 0.6);
            if g.boss_stage() && g.boss_hp > 0 {
                let fire = Color { a: k, ..crate::tricks_flat::boss_color(g.boss()) };
                let (bw, bh) = (ts * 19.0, ts * 6.4);
                let r = Rect::new(top.x - bw / 2.0, top.y - bh * 0.35, bw, bh);
                ui::glass(r, ts * 1.2, fire, 0.7 * k);
                font::centered(&small, top.x, r.y + bh * 0.12, px * 1.1, fire, 0.8);
                font::centered(&big, top.x, r.y + bh * 0.33, fit(&big, px * 2.4, bw * 0.9), WHITE, 1.4);
                let s = g.boss_hint();
                font::centered(&s, top.x, r.y + bh * 0.76, fit(&s, px * 0.95, bw * 0.9), Color::new(1.0, 0.9, 0.8, k), 0.3);
            } else if st.born < 5.0 && g.phase_t < READY_TIME * 1.4 {
                let slide = (1.0 - k) * (1.0 - k) * ts * 6.0;
                let c = neon(g);
                font::centered(&small, top.x - slide, top.y - px * 9.0, px * 1.25, Color::new(c.r, c.g, c.b, k), 1.0);
                font::centered(&big, top.x + slide, top.y + px * 3.0, px * 2.6, Color::new(1.0, 1.0, 1.0, k), 1.2);
            }
            let beat = 1.0 + 0.05 * (g.time * 8.0).sin();
            say("READY!", mid.y, 2.0 * beat, Color::new(1.0, 0.86, 0.25, 1.0), k);
        }
        Phase::GameOver => say("GAME OVER", mid.y, 2.4, Color::new(1.0, 0.28, 0.34, 1.0), 1.0),
        _ => {}
    }
    let _ = l;
}

/// Points floating up from what was caught.
pub fn popups(g: &Game, st: &Stage) {
    let ts = st.tile();
    // the gang has lost him
    if g.hidden && g.phase == crate::game::Phase::Playing {
        for (i, gh) in g.ghosts.iter().enumerate() {
            if gh.state == crate::game::GState::Active && !gh.fright && g.gift(crate::levels::Gift::Freeze) <= 0.0 {
                let s = st.on_screen(gh.pos, 2.2 + (g.time * 4.0 + i as f32).sin() * 0.12);
                font::centered("?", s.x, s.y - ts * 0.6, ts * 0.17, Color::new(0.62, 1.0, 0.55, 1.0), 1.3);
            }
        }
    }
    for p in &g.popups {
        let rise = if p.ghost { 0.0 } else { (2.0 - p.t) * 0.7 };
        let s = st.on_screen(p.pos, 1.1 + rise);
        let c = if p.ghost { Color::new(0.50, 0.96, 1.0, 1.0) } else { Color::new(1.0, 0.75, 0.92, 1.0) };
        font::centered(&grouped(p.value), s.x, s.y - ts * 0.4, ts * 0.17, c, 1.3);
    }
}

fn button(r: Rect, edge: Color, on: bool) {
    ui::glass(r, (r.h * 0.42).min(r.w * 0.42), edge, if on { 0.35 } else { 0.0 });
}

/// Shield and star-trap buttons: a picture, how many are held, and the key on wide
/// screens. `left` is the shield's time still to run.
pub fn power(i: usize, n: usize, held: u32, left: f32, t: f32) -> Rect {
    let l = layout();
    let r = slot(i, n);
    let shield = i == 0;
    let edge = if shield { Color::new(0.35, 0.88, 1.0, 1.0) } else { Color::new(1.0, 0.40, 0.42, 1.0) };
    let live = held > 0 || left > 0.0;
    button(r, edge, live);
    let px = l.u / 7.5;
    let c = if l.wide { vec2(r.x + r.w * 0.36, r.y + r.h * 0.42) } else { r.center() - vec2(r.w * 0.08, 0.0) };
    let s = if l.wide { l.u * 1.05 } else { r.w * 0.26 };
    if shield {
        render::shield_mark(c, s * 1.05, if live { 1.0 } else { 0.35 }, left > 0.0, t);
    } else if let Some(e) = gfx::engine() {
        gfx::show::star(e, c, s * 0.80, if held > 0 { t } else { 0.3 }, if held > 0 { 1.0 } else { 0.35 });
    }
    let tint = if live { WHITE } else { Color::new(0.55, 0.58, 0.70, 1.0) };
    if l.wide {
        font::right(&held.to_string(), r.x + r.w - l.u * 0.5, r.y + r.h * 0.20, px * 1.7, tint, 0.4);
        let name = if shield { "SHIELD" } else { "TRAP" };
        font::centered(name, r.x + r.w / 2.0, r.y + r.h - l.u * 1.15, fit(name, px * 0.80, r.w * 0.86), tint, 0.0);
    } else {
        font::right(&held.to_string(), r.x + r.w - px * 1.6, r.y + r.h - px * 8.6, px * 0.95, tint, 0.4);
    }
    if left > 0.0 {
        ui::meter(Rect::new(r.x + r.w * 0.08, r.y - l.u * 0.42, r.w * 0.84, l.u * 0.24), left / SHIELD_TIME, edge);
    }
    r
}

/// The sound, pause and new-maze buttons' panes.
pub fn small(i: usize, n: usize) -> Rect {
    let r = slot(i, n);
    button(r, Color::new(0.62, 0.70, 0.95, 1.0), false);
    r
}

/// The sound button on menu screens: the top right corner.
pub fn corner(v: &View) -> Rect {
    let u = layout().u.max(v.ts * 0.8);
    Rect::new(screen_width() - u * 3.0, u * 0.6, u * 2.4, u * 2.4)
}
