#!/usr/bin/env python3
"""Every icon and the TV banner, from two pictures the game draws of itself:

    neon-chomp --size 1024x1024 --art icon --screenshot icon.png
    neon-chomp --size 1920x1080 --art banner --screenshot banner.png
    packaging/icons/make_icons.py icon.png banner.png

then packaging/windows/make_art.py for the Windows installer's pictures.
"""
import os
import sys
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, "..", "..")
N = 1024


def tile(path):
    art = Image.open(path).convert("RGB").resize((N, N), Image.LANCZOS)
    art = ImageEnhance.Color(ImageEnhance.Brightness(art).enhance(1.06)).enhance(1.10)
    big = Image.new("L", (N * 2, N * 2), 0)
    ImageDraw.Draw(big).rounded_rectangle((8, 8, N * 2 - 9, N * 2 - 9), radius=440, fill=255)
    mask = big.resize((N, N), Image.LANCZOS)
    # a tube of violet neon just inside the edge
    edge = Image.new("L", (N * 2, N * 2), 0)
    ImageDraw.Draw(edge).rounded_rectangle((44, 44, N * 2 - 45, N * 2 - 45), radius=408, outline=255, width=34)
    edge = edge.resize((N, N), Image.LANCZOS)
    glow = edge.filter(ImageFilter.GaussianBlur(26))
    core = edge.filter(ImageFilter.GaussianBlur(3))
    for m, c, k in ((glow, (150, 50, 255), 1.0), (edge, (178, 84, 255), 1.0), (core, (60, 50, 40), 0.7)):
        layer = Image.composite(Image.new("RGB", (N, N), tuple(int(v * k) for v in c)), Image.new("RGB", (N, N)), m)
        art = ImageChops.screen(art, layer)
    art.putalpha(mask)
    return art


def main(icon, banner):
    big = tile(icon)
    big.resize((512, 512), Image.LANCZOS).save(os.path.join(HERE, "nubby-nibbles.png"), optimize=True)
    for s in (16, 32, 48, 64, 128, 256):
        small = big.resize((s, s), Image.LANCZOS)
        if s <= 48:
            small = small.filter(ImageFilter.UnsharpMask(0.6, 70, 0))
        small.save(os.path.join(HERE, f"nubby-nibbles-{s}.png"), optimize=True)
        if s <= 64 and s != 48:
            with open(os.path.join(APP, "assets", f"icon_{s}.rgba"), "wb") as f:
                f.write(small.tobytes())
    big.resize((256, 256), Image.LANCZOS).save(
        os.path.join(HERE, "nubby-nibbles.ico"), sizes=[(s, s) for s in (16, 32, 48, 64, 128, 256)])
    b = Image.open(banner).convert("RGB").resize((640, 360), Image.LANCZOS)
    b.filter(ImageFilter.UnsharpMask(0.8, 60, 0)).save(os.path.join(HERE, "..", "android", "banner.png"), optimize=True)


if __name__ == "__main__":
    main(*sys.argv[1:3])
