//! Story Mode's world map: start from any world already reached.

use crate::font;
use crate::gfx::chars::{Mood, Regalia};
use crate::gfx::world::NAMES;
use crate::levels::{Boss, TRICKS, WORLDS};
use crate::render::{self, View};
use crate::ui;
use macroquad::prelude::*;

pub const BACK: usize = WORLDS;

pub const COLORS: [Color; WORLDS] = [
    Color::new(1.0, 0.32, 0.92, 1.0),
    Color::new(0.30, 1.0, 0.62, 1.0),
    Color::new(0.42, 0.85, 1.0, 1.0),
    Color::new(0.72, 0.56, 1.0, 1.0),
    Color::new(1.0, 0.52, 0.16, 1.0),
];

pub const BOSSES: [Boss; WORLDS] = [Boss::Sunny, Boss::Violet, Boss::Frost, Boss::Shadow, Boss::Blaze];

/// The level a world opens on.
pub fn first_level(world: usize) -> u32 {
    world as u32 * crate::levels::STAGES + 1
}

fn path() -> Option<std::path::PathBuf> {
    crate::scores::data_dir().map(|d| d.join("progress.txt"))
}

/// The furthest world reached (0 is the first).
pub fn load() -> usize {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("world=")?.trim().parse::<usize>().ok()))
        .unwrap_or(0)
        .min(WORLDS - 1)
}

pub fn save(world: usize) {
    if let Some(p) = path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, format!("world={world}\n"));
    }
}

fn fit(s: &str, px: f32, w: f32) -> f32 {
    px.min(px * w / font::text_w(s, px).max(1.0))
}

/// A boss on its own, as on the map and in How to Play.
pub fn portrait(b: Boss, c: Vec2, r: f32, t: f32) {
    let shadow = b == Boss::Shadow;
    let who = if shadow { 4 } else { b.slot() };
    if let Some(e) = crate::gfx::engine() {
        let reg = [Regalia::Sunny, Regalia::Violet, Regalia::Frost, Regalia::Shadow, Regalia::Blaze][b as usize];
        crate::gfx::show::chaser(e, c, r, who, Mood::Hunting, crate::game::Dir::Down, reg, t);
    } else {
        render::draw_boss(c, r, b, t);
    }
}

/// Draws the map; gives back where each world (and BACK) is, for taps and the d-pad.
pub fn draw(v: &View, reached: usize, sel: usize, t: f32) -> Vec<(Rect, usize)> {
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.01, 0.04, 0.55));
    let wide = sw > sh * 1.15;
    let u = if wide { (sw / 64.0).min(sh / 36.0) } else { v.ts };
    let px = u / 7.5;
    let pulse = 0.5 + 0.5 * (t * 4.0).sin();
    let gold = Color::new(1.0, 0.82, 0.22, 1.0);
    let mut out = vec![];
    // cards slide in one after another
    let come = |i: usize| {
        let k = ((t - 0.05 * i as f32) / 0.32).clamp(0.0, 1.0);
        1.0 - (1.0 - k).powi(3)
    };
    let (mid, top) = (sw / 2.0, if wide { sh / 2.0 - u * 15.4 } else { v.row(14.0, 0.9).y });
    font::centered("CHOOSE A WORLD", mid, top, px * if wide { 2.6 } else { 2.0 }, gold, 1.4);
    let (cw, ch, gap) = if wide { (u * 11.4, u * 19.0, u * 0.9) } else { (u * 26.0, u * 5.0, u * 0.62) };
    for w in 0..WORLDS {
        let open = w <= reached;
        let lit = sel == w;
        let k = come(w);
        let r = if wide {
            let x0 = mid - (cw * 5.0 + gap * 4.0) / 2.0;
            Rect::new(x0 + w as f32 * (cw + gap), top + u * 5.2 + (1.0 - k) * u * 5.0, cw, ch)
        } else {
            Rect::new(mid - cw / 2.0 + (1.0 - k) * u * 6.0, top + u * 3.6 + w as f32 * (ch + gap), cw, ch)
        };
        let col = if open { COLORS[w] } else { Color::new(0.42, 0.45, 0.58, 1.0) };
        ui::glass(r, u, col, if lit { 0.65 + 0.35 * pulse } else if open { 0.10 } else { 0.0 });
        let white = if open { WHITE } else { Color::new(0.62, 0.65, 0.76, 1.0) };
        let soft = Color::new(0.80, 0.84, 0.96, if open { 0.95 } else { 0.6 });
        let number = format!("WORLD {}", w + 1);
        let boss = if open { format!("BOSS: {}", BOSSES[w].name()) } else { "BOSS: ???".to_string() };
        let trick = if open { TRICKS[w].words().0 } else { "???" };
        let last = if !open {
            format!("BEAT {} FIRST", if w == reached + 1 { BOSSES[w - 1].name() } else { "THE BOSS" })
        } else if w == reached && w > 0 {
            "CARRY ON HERE".to_string()
        } else {
            format!("LEVELS {0}-1 TO {0}-5", w + 1)
        };
        if wide {
            let (cx, room) = (r.x + r.w / 2.0, r.w - u * 1.2);
            font::centered(&number, cx, r.y + u * 0.9, px * 0.95, col, 0.5);
            font::centered(NAMES[w], cx, r.y + u * 2.35, fit(NAMES[w], px * 1.45, room), white, if lit { 1.2 } else { 0.4 });
            let c = vec2(cx, r.y + u * 8.8);
            if open {
                render::glow(c.x, c.y, u * 5.0, Color::new(col.r, col.g, col.b, 0.26));
                portrait(BOSSES[w], c, u * if lit { 2.75 + 0.12 * pulse } else { 2.45 }, t + w as f32);
            } else {
                lock(c, u * 1.7, col);
            }
            font::centered(&boss, cx, r.y + u * 13.0, fit(&boss, px * 0.95, room), white, 0.2);
            font::centered(trick, cx, r.y + u * 14.6, fit(trick, px * 0.80, room), soft, 0.0);
            font::centered(&last, cx, r.y + u * 16.7, fit(&last, px * 0.80, room), if w == reached { gold } else { soft }, 0.2);
        } else {
            let c = vec2(r.x + u * 2.9, r.y + r.h / 2.0);
            if open {
                render::glow(c.x, c.y, u * 3.0, Color::new(col.r, col.g, col.b, 0.26));
                portrait(BOSSES[w], c, u * if lit { 1.75 } else { 1.6 }, t + w as f32);
            } else {
                lock(c, u * 1.1, col);
            }
            let (x, room) = (r.x + u * 5.8, r.w - u * 6.6);
            font::glow_text(&number, x, r.y + u * 0.6, px * 0.72, col, 0.4);
            font::right(&last, r.x + r.w - u * 0.8, r.y + u * 0.6, px * 0.66, if w == reached { gold } else { soft }, 0.2);
            font::glow_text(NAMES[w], x, r.y + u * 1.65, fit(NAMES[w], px * 1.45, room), white, if lit { 1.0 } else { 0.3 });
            let line = format!("{boss}  -  {trick}");
            font::text(&line, x, r.y + u * 3.55, fit(&line, px * 0.72, room), soft);
        }
        out.push((r, w));
    }
    let bw = u * 10.0;
    let y = if wide { top + u * 5.2 + ch + u * 1.6 } else { top + u * 3.6 + 5.0 * (ch + gap) + u * 0.35 };
    let r = Rect::new(mid - bw / 2.0, y, bw, u * 2.4);
    let lit = sel == BACK;
    ui::glass(r, u, Color::new(0.75, 0.8, 1.0, 1.0), if lit { 0.65 + 0.35 * pulse } else { 0.0 });
    font::centered("BACK", mid, y + u * 0.72, px * 1.1, WHITE, if lit { 1.0 } else { 0.0 });
    out.push((r, BACK));
    out
}

fn lock(c: Vec2, r: f32, col: Color) {
    let n = 14;
    let top = c + vec2(0.0, -r * 0.25);
    for i in 0..n {
        let p = |k: usize| {
            let a = std::f32::consts::PI * (1.0 + k as f32 / n as f32);
            top + vec2(a.cos() * r * 0.42, a.sin() * r * 0.55)
        };
        let (a, b) = (p(i), p(i + 1));
        draw_line(a.x, a.y, b.x, b.y, r * 0.17, col);
        draw_circle(b.x, b.y, r * 0.085, col);
    }
    ui::rounded(Rect::new(c.x - r * 0.62, c.y - r * 0.28, r * 1.24, r * 0.98), r * 0.16, col, Color::new(col.r * 0.6, col.g * 0.6, col.b * 0.6, 1.0));
    draw_circle(c.x, c.y + r * 0.12, r * 0.13, Color::new(0.03, 0.03, 0.08, 1.0));
    draw_rectangle(c.x - r * 0.05, c.y + r * 0.12, r * 0.10, r * 0.28, Color::new(0.03, 0.03, 0.08, 1.0));
}
