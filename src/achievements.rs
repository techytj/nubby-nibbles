//! Achievements: goals the player unlocks across games, kept on disk, with a
//! pop-up when one is earned and a screen to browse them all.

use crate::font;
use crate::game::{Event, Game, Mode};
use crate::render::{self, View};
use crate::ui::{draw_rectangle, draw_rectangle_lines};
use macroquad::prelude::*;

pub struct Ach {
    pub name: &'static str,
    pub desc: &'static str,
}

pub const LIST: [Ach; 24] = [
    Ach { name: "FIRST CLEAR", desc: "CLEAR YOUR FIRST MAZE" },
    Ach { name: "ON A ROLL", desc: "CLEAR 5 MAZES IN ONE GAME" },
    Ach { name: "DOJO MASTER", desc: "BEAT VIOLET, THE SECOND BOSS" },
    Ach { name: "FLAWLESS", desc: "CLEAR 3 MAZES IN A ROW WITHOUT LOSING A LIFE" },
    Ach { name: "EXPLORER", desc: "CLEAR 3 RANDOM MODE MAZES IN ONE GAME" },
    Ach { name: "BULLY BUSTER", desc: "CATCH 25 SCARED BULLIES IN ONE GAME" },
    Ach { name: "CLEAN SWEEP", desc: "CATCH ALL FOUR ON ONE POWER PILL" },
    Ach { name: "BULLY HUNTER", desc: "CATCH 250 BULLIES IN TOTAL" },
    Ach { name: "BELT COLLECTOR", desc: "EARN 3 STAR TRAPS IN ONE GAME" },
    Ach { name: "TRAPPER", desc: "KNOCK OUT A BULLY WITH A STAR TRAP" },
    Ach { name: "UNTOUCHABLE", desc: "BLOCK A HIT WITH A SHIELD" },
    Ach { name: "ONE MORE TRY", desc: "EARN 3 EXTRA LIVES IN ONE GAME" },
    Ach { name: "HIGH ROLLER", desc: "SCORE 50,000 IN ONE GAME" },
    Ach { name: "LEGEND", desc: "SCORE 100,000 IN ONE GAME" },
    Ach { name: "CHOMP CHAMP", desc: "EAT 25,000 DOTS IN TOTAL" },
    Ach { name: "STORY TIME", desc: "WATCH 3 STORY SCENES IN ONE GAME" },
    Ach { name: "GRANDMASTER", desc: "BEAT THE FINAL BOSS AND FINISH STORY MODE" },
    Ach { name: "IRON WILL", desc: "FINISH STORY MODE STARTING WITH 3 LIVES" },
    Ach { name: "NO SCRATCH", desc: "BEAT THE FINAL BOSS WITHOUT LOSING A LIFE" },
    Ach { name: "LIGHTNING KICK", desc: "BEAT THE FINAL BOSS IN UNDER 60 SECONDS" },
    Ach { name: "HALL OF FAME", desc: "FINISH STORY MODE WITH 150,000 POINTS" },
    Ach { name: "SECOND WIND", desc: "PLAY ON AFTER THE ENDING AND CLEAR A MAZE" },
    Ach { name: "ENDLESS DOJO", desc: "REACH LEVEL 30 IN ANY MODE" },
    Ach { name: "BELT RAINBOW", desc: "EAT A BELT OF ALL SEVEN COLOURS" },
];

/// The two pages of the achievements screen: (tab name, achievements shown).
pub const TABS: [(&str, [usize; 12]); 2] = [
    ("DOJO SKILLS", [0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14]),
    ("STORY AND SCORE", [2, 15, 16, 17, 18, 19, 20, 21, 22, 23, 12, 13]),
];

/// Goals (estimated design values).
pub const HUNTER_CATCHES: u64 = 250;
pub const CHAMP_DOTS: u64 = 25_000;
pub const ROLL_CLEARS: u32 = 5;
pub const FLAWLESS_STREAK: u32 = 3;
pub const EXPLORER_CLEARS: u32 = 3;
pub const BUSTER_CATCHES: u32 = 25;
pub const COLLECTOR_TRAPS: u32 = 3;
pub const EXTRA_LIVES: u32 = 3;
pub const STORY_SCENES: u32 = 3;
pub const BOSS_FAST: f32 = 60.0;
pub const FAME_SCORE: u32 = 150_000;
pub const ENDLESS_LEVEL: u32 = 30;
pub const BELT_KINDS: u32 = 7;

#[derive(Default)]
pub struct Achievements {
    pub unlocked: Vec<bool>,
    /// lifetime dots eaten and bullies caught, and belt colours eaten (bits)
    pub dots: u64,
    pub catches: u64,
    pub belts: u32,
    /// this game: mazes cleared, clears in a row without dying, Random clears,
    /// catches, traps earned, extra lives, story scenes, starting lives
    clears: u32,
    streak: u32,
    random_clears: u32,
    game_catches: u32,
    traps: u32,
    extras: u32,
    scenes: u32,
    start_lives: u32,
    died_here: bool,
    /// the boss stage: when it began (game time) and whether a life was lost there
    boss_start: Option<f32>,
    boss_died: bool,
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

    /// A new game starts with this many lives.
    pub fn start_game(&mut self, lives: u32) {
        self.clears = 0;
        self.streak = 0;
        self.random_clears = 0;
        self.game_catches = 0;
        self.traps = 0;
        self.extras = 0;
        self.scenes = 0;
        self.start_lives = lives;
        self.died_here = false;
        self.boss_start = None;
        self.boss_died = false;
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
                self.game_catches += 1;
                if self.game_catches >= BUSTER_CATCHES {
                    self.unlock(5);
                }
                if g.combo >= 4 {
                    self.unlock(6);
                }
                if self.catches >= HUNTER_CATCHES {
                    self.unlock(7);
                }
            }
            Event::Fruit => {
                self.belts |= 1 << g.bonus_kind().min(BELT_KINDS as usize - 1);
                if self.belts.count_ones() >= BELT_KINDS {
                    self.unlock(23);
                }
            }
            Event::Death => {
                self.died_here = true;
                self.streak = 0;
                if g.last_stage() {
                    self.boss_died = true;
                }
            }
            Event::LevelClear => {
                self.clears += 1;
                self.unlock(0);
                if self.clears >= ROLL_CLEARS {
                    self.unlock(1);
                }
                if !self.died_here {
                    self.streak += 1;
                }
                if self.streak >= FLAWLESS_STREAK {
                    self.unlock(3);
                }
                if g.mode == Mode::Random {
                    self.random_clears += 1;
                    if self.random_clears >= EXPLORER_CLEARS {
                        self.unlock(4);
                    }
                }
                if g.boss_stage() && g.level == 10 {
                    self.unlock(2);
                }
                if g.won {
                    self.unlock(21);
                }
                self.died_here = false;
            }
            Event::TrapEarned => {
                self.traps += 1;
                if self.traps >= COLLECTOR_TRAPS {
                    self.unlock(8);
                }
            }
            Event::TrapKill => self.unlock(9),
            Event::ShieldBlock => self.unlock(10),
            Event::ExtraLife => {
                self.extras += 1;
                if self.extras >= EXTRA_LIVES {
                    self.unlock(11);
                }
            }
            Event::Story => {
                self.scenes += 1;
                if self.scenes >= STORY_SCENES {
                    self.unlock(15);
                }
            }
            Event::Victory => {
                self.unlock(16);
                if self.start_lives <= 3 {
                    self.unlock(17);
                }
                if !self.boss_died {
                    self.unlock(18);
                }
                if self.boss_start.map_or(false, |s| g.time - s < BOSS_FAST) {
                    self.unlock(19);
                }
                if g.score >= FAME_SCORE {
                    self.unlock(20);
                }
            }
            _ => {}
        }
        self.check(g);
    }

    /// Goals that depend on where the game has got to.
    pub fn check(&mut self, g: &Game) {
        if g.last_stage() && self.boss_start.is_none() && !g.won {
            self.boss_start = Some(g.time);
        }
        if g.level >= ENDLESS_LEVEL {
            self.unlock(22);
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
        format!("unlocked={}\ndots={}\ncatches={}\nbelts={}\n", ids.join(","), self.dots, self.catches, self.belts)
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
            } else if let Some(v) = line.strip_prefix("belts=") {
                a.belts = v.trim().parse().unwrap_or(0);
            }
        }
        a
    }

    /// How far along a lifetime goal is, for the screen (None for the rest).
    fn progress(&self, i: usize) -> Option<(u64, u64)> {
        match i {
            7 => Some((self.catches.min(HUNTER_CATCHES), HUNTER_CATCHES)),
            14 => Some((self.dots.min(CHAMP_DOTS), CHAMP_DOTS)),
            23 => Some((self.belts.count_ones().min(BELT_KINDS) as u64, BELT_KINDS as u64)),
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

/// The achievements screen, one page (tab) at a time. Returns the tappable
/// areas: 10 + page for the page tabs, 1 for BACK.
pub fn draw_screen(v: &View, a: &Achievements, tab: usize, t: f32) -> Vec<(Rect, usize)> {
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.01, 0.04, 0.8));
    let ts = v.ts;
    let px = ts / 7.5;
    let pulse = 0.5 + 0.5 * (t * 4.0).sin();
    let mut hits = Vec::new();
    let c = v.row(14.0, 0.8);
    font::centered("ACHIEVEMENTS", c.x, c.y, px * 2.0, GOLD, 1.4);
    let c = v.row(14.0, 3.3);
    let got = format!("{} OF {} UNLOCKED", a.count(), LIST.len());
    font::centered(&got, c.x, c.y, px * 0.7, Color::new(0.78, 0.82, 0.96, 0.9), 0.3);
    // overall progress bar
    let bar = v.row(5.0, 4.45);
    draw_rectangle(bar.x, bar.y, ts * 18.0, ts * 0.26, Color::new(0.15, 0.13, 0.08, 0.9));
    draw_rectangle(bar.x, bar.y, ts * 18.0 * a.count() as f32 / LIST.len() as f32, ts * 0.26, GOLD);

    // page tabs, each with its own count
    let tab = tab.min(TABS.len() - 1);
    for (k, (name, ids)) in TABS.iter().enumerate() {
        let top = v.row(2.5 + k as f32 * 11.75, 5.3);
        let r = Rect::new(top.x, top.y, ts * 11.25, ts * 1.9);
        let on = k == tab;
        draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.16, 0.12, 0.04, 0.92) } else { Color::new(0.06, 0.06, 0.1, 0.6) });
        if on {
            for q in 0..3 {
                let g = q as f32 * ts * 0.1;
                draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.08, Color::new(GOLD.r, GOLD.g, GOLD.b, (0.5 - q as f32 * 0.15) * (0.6 + 0.4 * pulse)));
            }
        }
        draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.07, Color::new(GOLD.r, GOLD.g, GOLD.b, if on { 1.0 } else { 0.35 }));
        let n = ids.iter().filter(|&&i| a.unlocked[i]).count();
        let label = format!("{}  {}/{}", name, n, ids.len());
        let lp = (px * 0.72).min(r.w * 0.88 / font::text_w(&label, 1.0).max(1.0));
        font::centered(&label, r.x + r.w / 2.0, r.y + (r.h - lp * 7.0) / 2.0, lp, if on { WHITE } else { Color::new(0.62, 0.64, 0.75, 1.0) }, if on { 0.7 } else { 0.0 });
        hits.push((r, 10 + k));
    }

    for (slot, &i) in TABS[tab].1.iter().enumerate() {
        let ach = &LIST[i];
        let (col, row) = (slot % 2, slot / 2);
        let top = v.row(2.5 + col as f32 * 11.75, 7.9 + row as f32 * 3.75);
        let r = Rect::new(top.x, top.y, ts * 11.25, ts * 3.4);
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
        let tw = ts * 8.8;
        let np = (px * 0.7).min(tw / font::text_w(ach.name, 1.0).max(1.0));
        let dp = px * 0.44;
        let step = ts * 0.6;
        // wrap the description into at most three short lines
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for w in ach.desc.split_whitespace() {
            let next = if cur.is_empty() { w.to_string() } else { format!("{} {}", cur, w) };
            if font::text_w(&next, dp) > tw && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = w.to_string();
            } else {
                cur = next;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines.truncate(3);
        let prog = if on { None } else { a.progress(i) };
        // name, lines and progress bar centred as one block
        let block = np * 7.0 + ts * 0.3 + lines.len() as f32 * step - (step - dp * 7.0) + if prog.is_some() { ts * 0.42 } else { 0.0 };
        let y0 = r.y + (r.h - block) / 2.0;
        font::glow_text(ach.name, x, y0, np, if on { WHITE } else { Color::new(0.62, 0.64, 0.75, 1.0) }, if on { 0.6 } else { 0.0 });
        let dc = if on { Color::new(1.0, 0.88, 0.6, 0.9) } else { Color::new(0.55, 0.57, 0.68, 0.9) };
        for (k, l) in lines.iter().enumerate() {
            font::glow_text(l, x, y0 + np * 7.0 + ts * 0.3 + k as f32 * step, dp, dc, 0.0);
        }
        if let Some((n, of)) = prog {
            let y = y0 + block - ts * 0.14;
            draw_rectangle(x, y, tw, ts * 0.14, Color::new(0.2, 0.2, 0.28, 1.0));
            draw_rectangle(x, y, tw * n as f32 / of as f32, ts * 0.14, Color::new(0.5, 0.7, 1.0, 1.0));
        }
    }

    let top = v.row(9.0, 31.0);
    let r = Rect::new(top.x, top.y, ts * 10.0, ts * 2.3);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.09, 0.16, 0.9));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(0.75, 0.8, 1.0, 0.6 + 0.4 * pulse));
    font::centered("BACK", r.x + r.w / 2.0, r.y + (r.h - px * 7.0) / 2.0, px, WHITE, 0.6);
    hits.push((r, 1));
    let c = v.row(14.0, 34.0);
    let hint = "LEFT / RIGHT OR TAP A TAB TO TURN THE PAGE";
    let hp = (px * 0.62).min(ts * 25.0 / font::text_w(hint, 1.0).max(1.0));
    font::centered(hint, c.x, c.y, hp, Color::new(0.7, 0.75, 0.9, 0.7), 0.0);
    hits
}
