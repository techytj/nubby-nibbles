//! The game's lettering: Exo 2 (SIL Open Font License, see assets/fonts/OFL.txt).
//!
//! Sizes are given in `px`, a seventh of a capital's height, as they were with the old
//! pixel font, so every screen's layout carries over.

use crate::font_classic as classic;
use macroquad::prelude::*;
use std::cell::RefCell;

pub const HEAVY: &[u8] = include_bytes!("../assets/fonts/Exo2-ExtraBold.ttf");
const MEDIUM: &[u8] = include_bytes!("../assets/fonts/Exo2-SemiBold.ttf");

thread_local! {
    // (never freed: by the time the program closes, the graphics driver has already gone)
    static FONTS: RefCell<Option<&'static [Font; 2]>> = const { RefCell::new(None) };
}

/// Capitals are this much of the type size tall in Exo 2.
const CAP: f32 = 0.70;
/// A touch smaller than the pixel font it replaced, whose letters were narrower.
const SIZE: f32 = 6.3 / CAP;

fn with<R>(px: f32, f: impl FnOnce(&Font) -> R) -> R {
    FONTS.with(|c| {
        let mut c = c.borrow_mut();
        let fonts = c.get_or_insert_with(|| {
            let mut f = [load_ttf_font_from_bytes(MEDIUM).expect("built-in font"), load_ttf_font_from_bytes(HEAVY).expect("built-in font")];
            f.iter_mut().for_each(|f| f.set_filter(FilterMode::Linear));
            Box::leak(Box::new(f))
        });
        // small text in the lighter weight stays open and readable
        f(&fonts[(px * screen_dpi_scale() > 2.6) as usize])
    })
}

/// Whole-number sizes keep the letter sheet small; the rest is scaling.
fn size(px: f32) -> (u16, f32) {
    let want = px * SIZE;
    let dpi = screen_dpi_scale();
    let mut s = (want * dpi).ceil().max(6.0);
    if s > 40.0 {
        s = (s / 8.0).ceil() * 8.0;
    }
    let s = s.min(220.0);
    (s as u16, want / s)
}

/// Width of `text` at size `px`.
pub fn text_w(text: &str, px: f32) -> f32 {
    if !crate::hud::on() {
        return classic::text_w(text, px);
    }
    let (s, k) = size(px);
    with(px, |f| measure_text(&text.to_uppercase(), Some(f), s, k).width)
}

fn put(s: &str, x: f32, y: f32, px: f32, color: Color) {
    let (fs, k) = size(px);
    with(px, |f| {
        draw_text_ex(s, x, y + px * 6.65, TextParams { font: Some(f), font_size: fs, font_scale: k, color, ..Default::default() });
    })
}

/// Draws text with its top-left corner at (x, y).
pub fn text(s: &str, x: f32, y: f32, px: f32, color: Color) {
    if !crate::hud::on() {
        return classic::text(s, x, y, px, color);
    }
    put(&s.to_uppercase(), x, y, px, color);
}

/// Text with a soft neon glow behind it.
pub fn glow_text(s: &str, x: f32, y: f32, px: f32, color: Color, glow: f32) {
    if !crate::hud::on() {
        return classic::glow_text(s, x, y, px, color, glow);
    }
    let s = s.to_uppercase();
    // a shadow first, so letters hold up over a busy picture
    let sh = Color::new(0.0, 0.0, 0.02, 0.55 * color.a);
    put(&s, x + px * 0.35, y + px * 0.6, px, sh);
    if glow > 0.0 {
        for (r, a, n) in [(0.55, 0.070, 8), (1.15, 0.036, 14), (1.9, 0.018, 20)] {
            let c = Color::new(color.r, color.g, color.b, a * glow.min(1.6) * color.a);
            for k in 0..n {
                let t = k as f32 / n as f32 * std::f32::consts::TAU;
                put(&s, x + t.cos() * r * px, y + t.sin() * r * px, px, c);
            }
        }
    }
    put(&s, x, y, px, color);
}

pub fn centered(s: &str, cx: f32, y: f32, px: f32, color: Color, glow: f32) {
    glow_text(s, cx - text_w(s, px) / 2.0, y, px, color, glow);
}

pub fn right(s: &str, x: f32, y: f32, px: f32, color: Color, glow: f32) {
    glow_text(s, x - text_w(s, px), y, px, color, glow);
}
