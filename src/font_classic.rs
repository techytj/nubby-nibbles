//! A crisp 5x7 arcade-style pixel font with an optional neon glow.

use macroquad::prelude::*;

fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 17, 25, 21, 19, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        ':' => [0, 12, 12, 0, 12, 12, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        ',' => [0, 0, 0, 0, 12, 4, 8],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '>' => [8, 4, 2, 1, 2, 4, 8],
        '<' => [2, 4, 8, 16, 8, 4, 2],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '"' => [10, 10, 10, 0, 0, 0, 0],
        '%' => [25, 26, 2, 4, 8, 11, 19],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        _ => [0; 7],
    }
}

/// Width of `text` when each font pixel is `px` screen pixels.
pub fn text_w(text: &str, px: f32) -> f32 {
    let n = text.chars().count() as f32;
    (n * 6.0 - 1.0).max(0.0) * px
}

/// Draws text with its top-left corner at (x, y).
pub fn text(s: &str, x: f32, y: f32, px: f32, color: Color) {
    let mut cx = x;
    let p = px.max(1.0);
    for ch in s.chars() {
        let g = glyph(ch.to_ascii_uppercase());
        for (row, bits) in g.iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    draw_rectangle(cx + col as f32 * px, y + row as f32 * px, p + 0.35, p + 0.35, color);
                }
            }
        }
        cx += 6.0 * px;
    }
}

/// Text with a soft neon glow behind it.
pub fn glow_text(s: &str, x: f32, y: f32, px: f32, color: Color, glow: f32) {
    if glow > 0.0 {
        let gc = Color::new(color.r, color.g, color.b, (0.05 * glow * color.a).min(0.12));
        let mut cx = x;
        for ch in s.chars() {
            let g = glyph(ch.to_ascii_uppercase());
            for (row, bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        let px0 = cx + col as f32 * px;
                        let py0 = y + row as f32 * px;
                        draw_circle(px0 + px * 0.5, py0 + px * 0.5, px * 1.7, gc);
                    }
                }
            }
            cx += 6.0 * px;
        }
    }
    text(s, x, y, px, color);
}

pub fn centered(s: &str, cx: f32, y: f32, px: f32, color: Color, glow: f32) {
    glow_text(s, cx - text_w(s, px) / 2.0, y, px, color, glow);
}
