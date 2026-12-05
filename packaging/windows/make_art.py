#!/usr/bin/env python3
"""Draws the Windows installer artwork (wizard side panel and page header)
from the game icon. Run once after changing the icon; the BMPs are committed.

    python3 packaging/windows/make_art.py
"""
import os
import random

from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ICON = os.path.join(HERE, "..", "icons", "nubby-nibbles.png")
FONT = "/usr/share/fonts/google-noto/NotoSans-Bold.ttf"
TOP, BOTTOM = (8, 12, 30), (22, 10, 40)
WALL = (110, 70, 230)
MINT, GOLD = (115, 255, 209), (255, 216, 74)
S = 4  # draw at 4x, then shrink for smooth edges


def gradient(w, h):
    img = Image.new("RGB", (w, h))
    px = img.load()
    for y in range(h):
        t = y / max(h - 1, 1)
        c = tuple(int(TOP[i] + (BOTTOM[i] - TOP[i]) * t) for i in range(3))
        for x in range(w):
            px[x, y] = c
    return img


def maze(img, cell, seed):
    """Faint neon maze walls and dots behind everything."""
    w, h = img.size
    rnd = random.Random(seed)
    lines = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(lines)
    for gy in range(0, h // cell + 1):
        for gx in range(0, w // cell + 1):
            x, y = gx * cell, gy * cell
            r = rnd.random()
            if r < 0.30:
                d.rounded_rectangle([x + cell * 0.2, y + cell * 0.2, x + cell * 1.8, y + cell * 0.8],
                                    radius=cell * 0.3, outline=WALL + (120,), width=S)
            elif r < 0.50:
                d.rounded_rectangle([x + cell * 0.2, y + cell * 0.2, x + cell * 0.8, y + cell * 1.8],
                                    radius=cell * 0.3, outline=WALL + (120,), width=S)
            elif r < 0.85:
                cx, cy, rr = x + cell * 0.5, y + cell * 0.5, cell * 0.07
                d.ellipse([cx - rr, cy - rr, cx + rr, cy + rr], fill=(255, 210, 160, 110))
    glow = lines.filter(ImageFilter.GaussianBlur(S * 3))
    img.paste(glow, (0, 0), glow)
    img.paste(lines, (0, 0), lines)


def vignette(img, cx, cy, radius, alpha):
    """Darken around the logo so it reads clearly."""
    w, h = img.size
    m = Image.new("L", (w, h), 0)
    ImageDraw.Draw(m).ellipse([cx - radius, cy - radius, cx + radius, cy + radius], fill=alpha)
    m = m.filter(ImageFilter.GaussianBlur(radius * 0.35))
    img.paste(Image.new("RGB", (w, h), TOP), (0, 0), m)


def icon_with_glow(img, size, cx, cy):
    ic = Image.open(ICON).convert("RGBA").resize((size, size), Image.LANCZOS)
    halo = Image.new("RGBA", img.size, (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    r = size * 0.55
    hd.ellipse([cx - r, cy - r, cx + r, cy + r], fill=MINT + (90,))
    halo = halo.filter(ImageFilter.GaussianBlur(size * 0.18))
    img.paste(halo, (0, 0), halo)
    img.paste(ic, (int(cx - size / 2), int(cy - size / 2)), ic)


def neon_text(img, text, cx, cy, size, color):
    font = ImageFont.truetype(FONT, size)
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.text((cx, cy), text, font=font, fill=color + (255,), anchor="mm")
    glow = layer.filter(ImageFilter.GaussianBlur(size * 0.12))
    img.paste(glow, (0, 0), glow)
    img.paste(glow, (0, 0), glow)
    core = Image.new("RGBA", img.size, (0, 0, 0, 0))
    ImageDraw.Draw(core).text((cx, cy), text, font=font,
                              fill=tuple(min(255, c + 60) for c in color) + (255,), anchor="mm")
    img.paste(core, (0, 0), core)


def wizard():
    w, h = 164 * S, 314 * S
    img = gradient(w, h)
    maze(img, 26 * S, 7)
    vignette(img, w / 2, h * 0.40, w * 0.62, 200)
    icon_with_glow(img, int(104 * S), w / 2, h * 0.30)
    neon_text(img, "NUBBY", w / 2, h * 0.56, 27 * S, MINT)
    neon_text(img, "NIBBLES", w / 2, h * 0.655, 27 * S, GOLD)
    font = ImageFont.truetype(FONT, 9 * S)
    ImageDraw.Draw(img).text((w / 2, h * 0.75), "NEON MAZE-CHASE ARCADE", font=font,
                             fill=(190, 180, 235), anchor="mm")
    img.resize((164, 314), Image.LANCZOS).save(os.path.join(HERE, "wizard.bmp"))


def header():
    w, h = 150 * S, 57 * S
    img = gradient(w, h)
    maze(img, 16 * S, 3)
    vignette(img, w * 0.5, h / 2, w * 0.5, 210)
    icon_with_glow(img, int(42 * S), w * 0.17, h / 2)
    neon_text(img, "NUBBY", w * 0.62, h * 0.33, 15 * S, MINT)
    neon_text(img, "NIBBLES", w * 0.62, h * 0.70, 15 * S, GOLD)
    img.resize((150, 57), Image.LANCZOS).save(os.path.join(HERE, "header.bmp"))


if __name__ == "__main__":
    wizard()
    header()
