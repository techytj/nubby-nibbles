//! The opening intro and the HOW TO PLAY pages.

use crate::font;
use crate::game::{self, Dir};
use crate::render::{self, GhostLook, View};
use macroquad::prelude::*;

/// How long the opening intro runs before the title appears (seconds).
pub const INTRO_LEN: f32 = 4.6;

/// The HOW TO PLAY pages.
pub const HELP_TABS: [&str; 3] = ["CONTROLS", "CHARACTERS", "POWER-UPS"];

const GOLD: Color = Color::new(1.0, 0.82, 0.22, 1.0);
const MINT: Color = Color::new(0.45, 1.0, 0.82, 1.0);
const SOFT: Color = Color::new(0.78, 0.82, 0.96, 0.92);
const SKY: Color = Color::new(0.35, 0.75, 1.0, 1.0);
const PINK: Color = Color::new(1.0, 0.45, 0.8, 1.0);

fn with_a(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// Largest text size up to `px` that fits `text` in `w` pixels.
fn fit(text: &str, px: f32, w: f32) -> f32 {
    px.min(w / font::text_w(text, 1.0).max(1.0))
}

/// Split `text` into lines no wider than `w` pixels at size `px`.
fn wrap(text: &str, px: f32, w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
        if font::text_w(&next, px) > w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// A dark glass panel with a thin neon edge.
fn panel(r: Rect, edge: Color, ts: f32) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(edge.r * 0.08 + 0.01, edge.g * 0.08 + 0.01, edge.b * 0.1 + 0.03, 0.82));
    draw_rectangle(r.x, r.y, r.w, ts * 0.06, with_a(edge, 0.5));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.06, with_a(edge, 0.45));
}

/// One letter-by-letter word of the logo; letters pop in from `start`.
fn logo_word(word: &str, cx: f32, y: f32, px: f32, col: Color, t: f32, start: f32) {
    let total = font::text_w(word, px);
    let x0 = cx - total / 2.0;
    for (i, ch) in word.chars().enumerate() {
        let lt = t - start - i as f32 * 0.07;
        if lt <= 0.0 {
            continue;
        }
        // a quick neon flicker as each letter lights up
        let flick = if lt < 0.18 { if ((lt * 60.0) as i32) % 2 == 0 { 0.35 } else { 1.0 } } else { 1.0 };
        let drop = (1.0 - (lt / 0.2).min(1.0)) * px * 3.0;
        let s = ch.to_string();
        let x = x0 + i as f32 * px * 6.0;
        font::glow_text(&s, x, y - drop, px, with_a(col, flick), 1.6 * flick);
    }
}

/// The opening intro: the logo lights up letter by letter, then Nubby dashes
/// across eating a line of dots with the four bullies hot on his heels.
pub fn draw_intro(v: &View, t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    let ts = v.ts;
    let px = ts / 7.5;
    let big = px * 3.4;
    let cx = v.row(14.0, 0.0).x;

    // soft spotlight behind the logo
    let pulse = 0.5 + 0.5 * (t * 2.0).sin();
    render::glow(cx, v.row(0.0, 11.0).y, ts * (9.0 + pulse), Color::new(0.2, 0.9, 0.7, 0.07 * (t / 1.0).min(1.0)));

    let hue = (t * 0.8).sin() * 0.5 + 0.5;
    logo_word("NUBBY", cx, v.row(0.0, 8.0).y, big, Color::new(0.45 + 0.2 * hue, 0.98, 0.8, 1.0), t, 0.25);
    logo_word("NIBBLES", cx, v.row(0.0, 11.6).y, big, GOLD, t, 0.7);

    // the chase across the middle of the screen
    let row = 19.0;
    let y = v.row(0.0, row).y;
    let run = ((t - 1.3) / 2.6).clamp(0.0, 1.0);
    let hero_x = -ts * 2.0 + run * (sw + ts * 14.0);
    let mut dx = ts * 1.0;
    while dx < sw {
        if dx > hero_x {
            draw_circle(dx, y, ts * 0.13, Color::new(1.0, 0.85, 0.6, 0.9));
        }
        dx += ts * 1.5;
    }
    if t > 1.3 && t < 4.2 {
        let mouth = (t * 14.0).sin() * 0.5 + 0.5;
        render::draw_hero(vec2(hero_x, y), ts * 0.8, Dir::Right, mouth, 1.0, 0.0);
        for i in 0..4 {
            let gx = hero_x - ts * (3.4 + i as f32 * 2.3);
            let bob = (t * 9.0 + i as f32).sin() * ts * 0.1;
            render::draw_ghost(vec2(gx, y + bob), ts * 0.8, game::ghost_rgb(i), GhostLook::Normal, Dir::Right, t + i as f32);
        }
    }

    // tagline
    let ta = ((t - 2.0) / 0.6).clamp(0.0, 1.0);
    if ta > 0.0 {
        let c = v.row(14.0, 23.4);
        font::centered("A NEON MAZE CHASE", c.x, c.y, px * 1.1, with_a(SOFT, ta), 0.5 * ta);
        let c = v.row(14.0, 25.2);
        font::centered("OUTRUN THE SHADOW DOJO BULLIES", c.x, c.y, fit("OUTRUN THE SHADOW DOJO BULLIES", px * 0.75, ts * 24.0), with_a(PINK, ta * 0.85), 0.0);
    }
    if t > 1.0 && ((t * 2.0) as i32) % 2 == 0 {
        let c = v.row(14.0, 31.5);
        font::centered("TAP OR PRESS ANY KEY", c.x, c.y, px * 0.7, Color::new(0.7, 0.75, 0.9, 0.7), 0.0);
    }

    // fade in from black, fade out into the title
    let a = (t / 0.45).min(1.0).min(((INTRO_LEN - t) / 0.45).clamp(0.0, 1.0));
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.02, 1.0 - a));
}

/// Draw the HOW TO PLAY screen. Returns the tappable areas: 10 + page for the
/// page tabs, 1 for BACK.
pub fn draw_help(v: &View, tab: usize, t: f32, pad: Option<crate::pad::Brand>) -> Vec<(Rect, usize)> {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.01, 0.04, 0.78));
    let ts = v.ts;
    let px = ts / 7.5;
    let pulse = 0.5 + 0.5 * (t * 4.0).sin();
    let mut hits = Vec::new();

    let c = v.row(14.0, 0.8);
    font::centered("HOW TO PLAY", c.x, c.y, px * 2.2, GOLD, 1.4);

    // page tabs
    let tab_cols = [SKY, PINK, MINT];
    for (k, name) in HELP_TABS.iter().enumerate() {
        let top = v.row(2.5 + k as f32 * 7.83, 4.0);
        let r = Rect::new(top.x, top.y, ts * 7.33, ts * 2.1);
        let on = k == tab;
        let edge = tab_cols[k];
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(edge.r * 0.15, edge.g * 0.13, edge.b * 0.18, if on { 0.92 } else { 0.45 }));
        if on {
            for q in 0..3 {
                let g = q as f32 * ts * 0.1;
                draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.08, with_a(edge, (0.5 - q as f32 * 0.15) * (0.6 + 0.4 * pulse)));
            }
        }
        draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.07, with_a(edge, if on { 1.0 } else { 0.4 }));
        let lp = fit(name, px * 0.85, r.w * 0.86);
        font::centered(name, r.x + r.w / 2.0, r.y + (r.h - lp * 7.0) / 2.0, lp, if on { WHITE } else { SOFT }, if on { 0.8 } else { 0.0 });
        hits.push((r, 10 + k));
    }

    match tab {
        0 => controls_page(v, pad),
        1 => characters_page(v, t),
        _ => powerups_page(v, t),
    }

    // back
    let top = v.row(9.0, 31.0);
    let r = Rect::new(top.x, top.y, ts * 10.0, ts * 2.3);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.09, 0.16, 0.9));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, with_a(Color::new(0.75, 0.8, 1.0, 1.0), 0.6 + 0.4 * pulse));
    font::centered("BACK", r.x + r.w / 2.0, r.y + (r.h - px * 7.0) / 2.0, px, WHITE, 0.6);
    hits.push((r, 1));
    let c = v.row(14.0, 34.0);
    let hint = "LEFT / RIGHT OR TAP A TAB TO TURN THE PAGE";
    font::centered(hint, c.x, c.y, fit(hint, px * 0.62, ts * 25.0), Color::new(0.7, 0.75, 0.9, 0.7), 0.0);
    hits
}

/// A titled panel of "input -> action" lines.
fn control_block(v: &View, top_row: f32, title: &str, edge: Color, lines: &[(&str, &str)], lit: bool) -> f32 {
    let ts = v.ts;
    let px = ts / 7.5;
    let h = 1.75 + lines.len() as f32 * 0.95;
    let p = v.row(2.5, top_row);
    panel(Rect::new(p.x, p.y, ts * 23.0, ts * h), edge, ts);
    let tp = px * 0.75;
    font::glow_text(title, p.x + ts * 0.6, p.y + ts * 0.45, tp, if lit { WHITE } else { edge }, 0.8);
    if lit {
        let tw = font::text_w(title, tp);
        font::glow_text("CONNECTED", p.x + ts * 1.2 + tw, p.y + ts * 0.55, px * 0.5, MINT, 0.6);
    }
    for (i, (key, what)) in lines.iter().enumerate() {
        let y = p.y + ts * (1.55 + i as f32 * 0.95);
        let kp = fit(key, px * 0.56, ts * 10.3);
        font::glow_text(key, p.x + ts * 0.6, y, kp, edge, 0.0);
        let wp = fit(what, px * 0.56, ts * 10.6);
        font::glow_text(what, p.x + ts * 11.6, y, wp, SOFT, 0.0);
    }
    top_row + h
}

fn controls_page(v: &View, pad: Option<crate::pad::Brand>) {
    let kb = [
        ("ARROWS / WASD", "MOVE NUBBY"),
        ("SPACE", "DROP A STAR TRAP"),
        ("E OR SHIFT", "SWITCH ON A SHIELD"),
        ("P OR ESC", "PAUSE"),
        ("M", "SOUND ON / OFF"),
        ("N", "NEW MAZE - RANDOM MODE"),
    ];
    let touch = [("SWIPE", "MOVE NUBBY"), ("BUTTONS UNDER THE MAZE", "SHIELD, SOUND, PAUSE, TRAP")];
    let pad_lines = [
        ("D-PAD / LEFT STICK", "MOVE NUBBY"),
        ("A / CROSS - X, Y TOO", "SELECT, DROP A TRAP"),
        ("LB RB / L1 R1", "SWITCH ON A SHIELD"),
        ("MENU / OPTIONS", "PAUSE"),
        ("B / CIRCLE", "BACK"),
        ("VIEW / SHARE", "NEW MAZE - RANDOM MODE"),
    ];
    let next = control_block(v, 7.0, "KEYBOARD", SKY, &kb, false);
    let next = control_block(v, next + 0.5, "TOUCH AND MOUSE", PINK, &touch, false);
    control_block(v, next + 0.5, "XBOX OR PLAYSTATION CONTROLLER", MINT, &pad_lines, pad.is_some());
}

/// A character card: picture on the left, name, tag and a short description.
fn card(v: &View, top_row: f32, h: f32, name: &str, name_col: Color, tag: &str, text: &str, draw: impl FnOnce(Vec2, f32)) {
    let ts = v.ts;
    let px = ts / 7.5;
    let p = v.row(2.5, top_row);
    panel(Rect::new(p.x, p.y, ts * 23.0, ts * h), name_col, ts);
    draw(vec2(p.x + ts * 2.0, p.y + ts * h / 2.0), ts * 0.85);
    let x = p.x + ts * 4.1;
    let np = px * 0.82;
    let lp = px * 0.5;
    let step = ts * 0.68;
    let lines = wrap(text, lp, ts * 18.2);
    let n = lines.len().min(3);
    // name, a small gap, then the lines; the whole block centred in the card
    let block = np * 7.0 + ts * 0.32 + n as f32 * step - (step - lp * 7.0);
    let y0 = p.y + (ts * h - block) / 2.0;
    font::glow_text(name, x, y0, np, name_col, 0.9);
    if !tag.is_empty() {
        let tp = px * 0.55;
        font::glow_text(tag, x + font::text_w(name, np) + ts * 0.5, y0 + (np - tp) * 7.0, tp, with_a(SOFT, 0.85), 0.0);
    }
    for (i, line) in lines.iter().take(3).enumerate() {
        font::glow_text(line, x, y0 + np * 7.0 + ts * 0.32 + i as f32 * step, lp, with_a(SOFT, 0.92), 0.0);
    }
}

fn characters_page(v: &View, t: f32) {
    card(v, 7.0, 3.6, "NUBBY", MINT, "THE HERO", "A YOUNG KARATE STUDENT WITH A BIG APPETITE. CLEAR EVERY DOT TO EARN YOUR NEXT BELT.", |c, r| {
        render::draw_hero(c, r, Dir::Right, (t * 8.0).sin() * 0.5 + 0.5, 1.0, 0.0)
    });
    let c = v.row(14.0, 11.15);
    font::centered("THE SHADOW DOJO BULLIES", c.x, c.y, (v.ts / 7.5) * 0.85, PINK, 0.8);
    let what = [
        "HEADS STRAIGHT FOR NUBBY AND SPEEDS UP AS THE MAZE EMPTIES.",
        "AIMS JUST AHEAD OF NUBBY TO CUT HIM OFF.",
        "TEAMS UP WITH BLAZE TO BOX NUBBY IN.",
        "CHASES FROM AFAR, THEN WANDERS OFF UP CLOSE.",
    ];
    for i in 0..4 {
        let col = game::ghost_rgb(i);
        let row = 12.5 + i as f32 * 3.15;
        card(v, row, 2.9, game::NAMES[i], Color::new(col[0], col[1], col[2], 1.0), game::ROLES[i], what[i], |c, r| {
            render::draw_ghost(c, r * 0.92, col, GhostLook::Normal, Dir::Right, t + i as f32)
        });
    }
    let blue = Color::new(0.35, 0.55, 1.0, 1.0);
    card(v, 25.3, 3.6, "SCARED!", blue, "", "AFTER A POWER PILL THEY TURN BLUE - CATCH THEM! CAUGHT ONES RUN HOME AS EYES.", |c, r| {
        render::draw_ghost(c, r * 0.92, game::ghost_rgb(0), GhostLook::Fright { white: ((t * 3.0) as i32) % 4 == 0 }, Dir::Left, t)
    });
}

fn powerups_page(v: &View, t: f32) {
    let warm = Color::new(1.0, 0.85, 0.6, 1.0);
    let rows: [(&str, Color, &str); 6] = [
        ("DOTS - 10", warm, "EAT THEM ALL TO CLEAR THE MAZE."),
        ("POWER PILL - 50", Color::new(1.0, 0.7, 0.4, 1.0), "THE BULLIES TURN BLUE FOR A FEW SECONDS. CATCH THEM FOR 200, 400, 800 AND 1600."),
        ("KARATE BELT", GOLD, "APPEARS TWICE A LEVEL. GRAB IT FOR 100 UP TO 5000 POINTS."),
        ("STAR TRAP", Color::new(1.0, 0.35, 0.4, 1.0), "EAT BOTH BELTS IN A LEVEL TO EARN ONE, HOLD UP TO 4. DROP IT TO KNOCK OUT A BULLY - DO NOT TOUCH IT YOURSELF!"),
        ("SHIELD", SKY, "CATCH ALL FOUR ON ONE POWER PILL TO EARN ONE, HOLD UP TO 3. LASTS 5 SECONDS OR BLOCKS ONE HIT."),
        ("EXTRA LIFE", MINT, "A FREE LIFE EVERY 10,000 POINTS. PICK 3, 5 OR 7 STARTING LIVES IN SETTINGS."),
    ];
    for (i, (name, col, text)) in rows.into_iter().enumerate() {
        let row = 7.0 + i as f32 * 3.9;
        card(v, row, 3.6, name, col, "", text, |c, r| match i {
            0 => {
                for k in 0..3 {
                    let x = c.x + (k as f32 - 1.0) * r * 0.75;
                    render::glow(x, c.y, r * 0.35, Color::new(1.0, 0.8, 0.5, 0.25));
                    draw_circle(x, c.y, r * 0.15, warm);
                }
            }
            1 => {
                let p = 0.5 + 0.5 * (t * 5.0).sin();
                render::glow(c.x, c.y, r * (0.9 + 0.2 * p), Color::new(1.0, 0.7, 0.4, 0.35));
                draw_circle(c.x, c.y, r * 0.42, Color::new(1.0, 0.85, 0.65, 1.0));
            }
            2 => render::draw_bonus(c, r * 0.8, ((t * 0.7) as usize) % 7, t),
            3 => render::draw_star_trap(c, r * 0.55, t),
            4 => {
                render::draw_shield(c, r * 0.7, Dir::Right, 0.5, t, 1.0, false, false);
                render::draw_hero(c, r * 0.7, Dir::Right, 0.5, 1.0, 0.0);
                render::draw_shield(c, r * 0.7, Dir::Right, 0.5, t, 1.0, false, true);
            }
            _ => {
                render::draw_hero(c, r * 0.7, Dir::Right, 0.4, 1.0, 0.0);
                font::centered("+1", c.x + r * 0.9, c.y - r * 1.0, r * 0.06, MINT, 0.8);
            }
        });
    }
}
