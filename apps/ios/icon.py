#!/usr/bin/env python3
"""Draws the app icon: a tuning fork, still ringing. Run it after changing it: python3 icon.py (needs Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw

SIZE, SCALE = 1024, 4
OUT = Path(__file__).parent / "OpenTuner/Assets.xcassets/AppIcon.appiconset"


def fork(ink, ring, ground=None):
    big = SIZE * SCALE
    image = Image.new("RGBA", (big, big), ground or (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    s = lambda *v: [x * SCALE for x in v]
    middle, tine, half = 512, 62, 122  # the fork's centre, how thick its tines are, and how far out they stand
    bend = 540  # where the tines meet the curve
    for side in (-1, 1):
        x = middle + side * half
        pen.rounded_rectangle(s(x - tine / 2, 208, x + tine / 2, bend + 20), radius=14 * SCALE, fill=ink)
    outer = half + tine / 2
    pen.arc(s(middle - outer, bend - outer, middle + outer, bend + outer), 0, 180, fill=ink, width=tine * SCALE)
    pen.rounded_rectangle(s(middle - 34, bend + half - 10, middle + 34, 838), radius=34 * SCALE, fill=ink)
    # The sound going out from the tips, fainter as it goes.
    for i, reach in enumerate((96, 176)):
        colour = ring[:3] + (round(ring[3] * (0.95 - 0.45 * i)),)
        layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
        side_pen = ImageDraw.Draw(layer)
        for side in (-1, 1):
            x = middle + side * (half + tine / 2 + reach)
            top, bottom = 236 + 34 * (1 - i), 470 - 34 * (1 - i)
            side_pen.rounded_rectangle(s(x - 17, top, x + 17, bottom), radius=17 * SCALE, fill=colour)
        image = Image.alpha_composite(image, layer)
        pen = ImageDraw.Draw(image)
    return image.resize((SIZE, SIZE), Image.LANCZOS)


def ground(top, bottom):
    strip = Image.new("RGB", (1, SIZE))
    for y in range(SIZE):
        strip.putpixel((0, y), tuple(round(a + (b - a) * y / (SIZE - 1)) for a, b in zip(top, bottom)))
    return strip.resize((SIZE, SIZE))


light = ground((44, 116, 214), (18, 66, 146))
light.paste(*(lambda f: (f, (0, 0), f))(fork((255, 255, 255, 255), (190, 218, 255, 255))))
light.save(OUT / "light.png", optimize=True)
fork((241, 241, 238, 255), (111, 168, 255, 255)).save(OUT / "dark.png", optimize=True)
grey = Image.new("RGB", (SIZE, SIZE), (0, 0, 0))
grey.paste(*(lambda f: (f, (0, 0), f))(fork((255, 255, 255, 255), (150, 150, 150, 255))))
grey.convert("L").save(OUT / "tinted.png", optimize=True)
