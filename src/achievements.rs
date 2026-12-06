//! Achievements: goals the player unlocks across games, kept on disk, with a
//! pop-up when one is earned and a screen to browse them all.

use crate::font;
use crate::game::{Event, Game, Mode};
use crate::render::{self, View};
use macroquad::prelude::*;

pub struct Ach {
    pub name: &'static str,
    pub desc: &'static str,
}

pub const LIST: [Ach; 16] = [
    Ach { name: "FIRST CLEAR", desc: "CLEAR YOUR FIRST MAZE" },
    Ach { name: "ON A ROLL", desc: "CLEAR 3 MAZES IN ONE GAME" },
    Ach { name: "DOJO MASTER", desc: "REACH LEVEL 10" },
    Ach { name: "FLAWLESS", desc: "CLEAR A MAZE WITHOUT LOSING A LIFE" },
    Ach { name: "EXPLORER", desc: "CLEAR A RANDOM MODE MAZE" },
    Ach { name: "BULLY BUSTER", desc: "CATCH A SCARED BULLY" },
    Ach { name: "CLEAN SWEEP", desc: "CATCH ALL FOUR ON ONE POWER PILL" },
    Ach { name: "BULLY HUNTER", desc: "CATCH 100 BULLIES" },
    Ach { name: "BELT COLLECTOR", desc: "EAT BOTH BELTS IN ONE LEVEL" },
    Ach { name: "TRAPPER", desc: "KNOCK OUT A BULLY WITH A STAR TRAP" },
    Ach { name: "UNTOUCHABLE", desc: "BLOCK A HIT WITH A SHIELD" },
    Ach { name: "ONE MORE TRY", desc: "EARN AN EXTRA LIFE" },
    Ach { name: "HIGH ROLLER", desc: "SCORE 50,000 IN ONE GAME" },
    Ach { name: "LEGEND", desc: "SCORE 100,000 IN ONE GAME" },
    Ach { name: "CHOMP CHAMP", desc: "EAT 10,000 DOTS IN TOTAL" },
    Ach { name: "STORY TIME", desc: "WATCH A STORY SCENE" },
];

/// Lifetime goals (estimated design values).
pub const HUNTER_CATCHES: u64 = 100;
pub const CHAMP_DOTS: u64 = 10_000;

#[derive(Default)]
pub struct Achievements {
    pub unlocked: Vec<bool>,
    /// lifetime dots eaten and bullies caught
    pub dots: u64,
    pub catches: u64,
    /// this game: mazes cleared, and whether a life was lost on this maze
    clears: u32,
    died_here: bool,
    /// newly unlocked, waiting to be shown
    pub fresh: Vec<usize>,
}

impl Achievements {
    pub fn new() -> Achievements {
        Achievements { unlocked: vec![false; LIST.len()], ..Default::default() }
    }

    pub fn count(&self) -> usize {
        self.unlocked.iter().filter(|&&u| u).count()
    }

    fn unlock(&mut self, i: usize) {
        if !self.unlocked[i] {
            self.unlocked[i] = true;
            self.fresh.push(i);
        }
    }

    /// A new game starts.
    pub fn start_game(&mut self) {
        self.clears = 0;
        self.died_here = false;
    }

    /// React to one game event (the game state is read after the event).
    pub fn on_event(&mut self, e: Event, g: &Game) {
        match e {
            Event::Chomp => {
                self.dots += 1;
                if self.dots >= CHAMP_DOTS {
                    self.unlock(14);
                }
            }
            Event::GhostEaten => {
                self.catches += 1;
                self.unlock(5);
                if g.combo >= 4 {
                    self.unlock(6);
                }
                if self.catches >= HUNTER_CATCHES {
                    self.unlock(7);
                }
            }
            Event::Death => self.died_here = true,
            Event::LevelClear => {
                self.clears += 1;
                self.unlock(0);
                if self.clears >= 3 {
                    self.unlock(1);
                }
                if !self.died_here {
                    self.unlock(3);
                }
                if g.mode == Mode::Random {
                    self.unlock(4);
                }
                self.died_here = false;
            }
            Event::TrapEarned => self.unlock(8),
            Event::TrapKill => self.unlock(9),
            Event::ShieldBlock => self.unlock(10),
            Event::ExtraLife => self.unlock(11),
            Event::Story => self.unlock(15),
            _ => {}
        }
        self.check(g);
    }

    /// Goals that depend on where the game has got to.
    pub fn check(&mut self, g: &Game) {
        if g.level >= 10 {
            self.unlock(2);
        }
        if g.score >= 50_000 {
            self.unlock(12);
        }
        if g.score >= 100_000 {
            self.unlock(13);
        }
    }

    pub fn to_text(&self) -> String {
        let ids: Vec<String> = (0..LIST.len()).filter(|&i| self.unlocked[i]).map(|i| i.to_string()).collect();
        format!("unlocked={}\ndots={}\ncatches={}\n", ids.join(","), self.dots, self.catches)
    }

    pub fn from_text(s: &str) -> Achievements {
        let mut a = Achievements::new();
        for line in s.lines() {
            if let Some(v) = line.strip_prefix("unlocked=") {
                for id in v.split(',').filter_map(|x| x.trim().parse::<usize>().ok()) {
                    if id < LIST.len() {
                        a.unlocked[id] = true;
                    }
                }
            } else if let Some(v) = line.strip_prefix("dots=") {
                a.dots = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("catches=") {
                a.catches = v.trim().parse().unwrap_or(0);
            }
        }
        a
    }

    /// How far along a counted goal is, for the screen (None for one-off goals).
    fn progress(&self, i: usize) -> Option<(u64, u64)> {
        match i {
            7 => Some((self.catches.min(HUNTER_CATCHES), HUNTER_CATCHES)),
            14 => Some((self.dots.min(CHAMP_DOTS), CHAMP_DOTS)),
            _ => None,
        }
    }
}

const GOLD: Color = Color::new(1.0, 0.82, 0.22, 1.0);

/// A little trophy cup.
pub fn trophy(c: Vec2, s: f32, col: Color) {
    let base = Color::new(col.r * 0.7, col.g * 0.7, col.b * 0.7, col.a);
    // bowl
    draw_triangle(c + vec2(-s * 0.55, -s * 0.6), c + vec2(s * 0.55, -s * 0.6), c + vec2(0.0, s * 0.15), col);
    draw_rectangle(c.x - s * 0.55, c.y - s * 0.7, s * 1.1, s * 0.3, col);
    draw_circle(c.x, c.y - s * 0.1, s * 0.33, col);
    // handles
    let w = (s * 0.12).max(1.0);
    draw_circle_lines(c.x - s * 0.58, c.y - s * 0.35, s * 0.22, w, col);
    draw_circle_lines(c.x + s * 0.58, c.y - s * 0.35, s * 0.22, w, col);
    // stem and base
    draw_rectangle(c.x - s * 0.08, c.y + s * 0.1, s * 0.16, s * 0.35, base);
    draw_rectangle(c.x - s * 0.38, c.y + s * 0.45, s * 0.76, s * 0.22, base);
    // shine
    draw_line(c.x - s * 0.3, c.y - s * 0.55, c.x - s * 0.18, c.y - s * 0.2, (s * 0.08).max(1.0), Color::new(1.0, 1.0, 1.0, 0.55 * col.a));
}

/// The unlock pop-up near the top of the maze; `t` runs from 0 to TOAST_TIME.
pub const TOAST_TIME: f32 = 3.2;

pub fn draw_toast(v: &View, i: usize, t: f32) {
    let ts = v.ts;
    let px = ts / 7.5;
    let slide = (t / 0.25).min(1.0).min(((TOAST_TIME - t) / 0.3).clamp(0.0, 1.0));
    let ease = 1.0 - (1.0 - slide) * (1.0 - slide);
    // sits over the score band so it never hides the maze
    let top = v.row(4.0, 0.2 - (1.0 - ease) * 3.0);
    let r = Rect::new(top.x, top.y, ts * 20.0, ts * 2.8);
    let a = ease;
    render::glow(r.x + r.w / 2.0, r.y + r.h / 2.0, ts * 7.0, Color::new(1.0, 0.8, 0.3, 0.12 * a));
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.07, 0.05, 0.02, 0.92 * a));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(GOLD.r, GOLD.g, GOLD.b, a));
    let sparkle = 0.5 + 0.5 * (t * 10.0).sin();
    trophy(vec2(r.x + ts * 1.5, r.y + r.h / 2.0 + ts * 0.1), ts * 0.85, Color::new(GOLD.r, GOLD.g, GOLD.b, a));
    render::glow(r.x + ts * 1.5, r.y + r.h / 2.0, ts * (0.9 + 0.3 * sparkle), Color::new(1.0, 0.9, 0.5, 0.25 * a));
    font::glow_text("ACHIEVEMENT UNLOCKED", r.x + ts * 3.0, r.y + ts * 0.45, px * 0.6, Color::new(1.0, 0.9, 0.6, 0.9 * a), 0.0);
    let name = LIST[i].name;
    let np = px.min(ts * 16.3 / font::text_w(name, 1.0).max(1.0));
    font::glow_text(name, r.x + ts * 3.0, r.y + ts * 1.35, np, Color::new(1.0, 1.0, 1.0, a), 0.9 * a);
}

/// The achievements screen. Returns the BACK button's area.
pub fn draw_screen(v: &View, a: &Achievements, t: f32) -> Rect {
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.01, 0.04, 0.8));
    let ts = v.ts;
    let px = ts / 7.5;
    let c = v.row(14.0, 0.8);
    font::centered("ACHIEVEMENTS", c.x, c.y, px * 2.0, GOLD, 1.4);
    let c = v.row(14.0, 3.5);
    let got = format!("{} OF {} UNLOCKED", a.count(), LIST.len());
    font::centered(&got, c.x, c.y, px * 0.8, Color::new(0.78, 0.82, 0.96, 0.9), 0.3);
    // overall progress bar
    let bar = v.row(5.0, 4.9);
    draw_rectangle(bar.x, bar.y, ts * 18.0, ts * 0.32, Color::new(0.15, 0.13, 0.08, 0.9));
    draw_rectangle(bar.x, bar.y, ts * 18.0 * a.count() as f32 / LIST.len() as f32, ts * 0.32, GOLD);

    for (i, ach) in LIST.iter().enumerate() {
        let (col, row) = (i % 2, i / 2);
        let top = v.row(2.5 + col as f32 * 11.75, 6.0 + row as f32 * 3.0);
        let r = Rect::new(top.x, top.y, ts * 11.25, ts * 2.7);
        let on = a.unlocked[i];
        let edge = if on { GOLD } else { Color::new(0.45, 0.47, 0.6, 1.0) };
        draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.14, 0.1, 0.03, 0.9) } else { Color::new(0.05, 0.05, 0.09, 0.85) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.06, Color::new(edge.r, edge.g, edge.b, if on { 0.9 } else { 0.35 }));
        let ic = vec2(r.x + ts * 1.1, r.y + r.h / 2.0 + ts * 0.05);
        if on {
            render::glow(ic.x, ic.y, ts * 1.0, Color::new(1.0, 0.8, 0.3, 0.18 + 0.06 * (t * 3.0 + i as f32).sin()));
            trophy(ic, ts * 0.62, GOLD);
        } else {
            trophy(ic, ts * 0.62, Color::new(0.3, 0.31, 0.4, 1.0));
        }
        let x = r.x + ts * 2.1;
        let np = (px * 0.72).min(ts * 8.8 / font::text_w(ach.name, 1.0).max(1.0));
        font::glow_text(ach.name, x, r.y + ts * 0.4, np, if on { WHITE } else { Color::new(0.62, 0.64, 0.75, 1.0) }, if on { 0.6 } else { 0.0 });
        let dp = px * 0.46;
        let words = ach.desc;
        // two short lines at most
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for w in words.split_whitespace() {
            let next = if cur.is_empty() { w.to_string() } else { format!("{} {}", cur, w) };
            if font::text_w(&next, dp) > ts * 8.9 && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = w.to_string();
            } else {
                cur = next;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        let dc = if on { Color::new(1.0, 0.88, 0.6, 0.9) } else { Color::new(0.55, 0.57, 0.68, 0.9) };
        for (k, l) in lines.iter().take(2).enumerate() {
            font::glow_text(l, x, r.y + ts * (1.2 + k as f32 * 0.6), dp, dc, 0.0);
        }
        if let (Some((n, of)), false) = (a.progress(i), on) {
            let w = ts * 8.9;
            let y = r.y + r.h - ts * 0.38;
            draw_rectangle(x, y, w, ts * 0.14, Color::new(0.2, 0.2, 0.28, 1.0));
            draw_rectangle(x, y, w * n as f32 / of as f32, ts * 0.14, Color::new(0.5, 0.7, 1.0, 1.0));
        }
    }

    let top = v.row(9.0, 31.0);
    let r = Rect::new(top.x, top.y, ts * 10.0, ts * 2.3);
    let pulse = 0.5 + 0.5 * (t * 4.0).sin();
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.09, 0.16, 0.9));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(0.75, 0.8, 1.0, 0.6 + 0.4 * pulse));
    font::centered("BACK", r.x + r.w / 2.0, r.y + (r.h - px * 7.0) / 2.0, px, WHITE, 0.6);
    r
}
