#!/usr/bin/env python3
"""Draws the app icon, a tuning fork still ringing, for all three apps. Run it after changing it: python3 app-icon.py (needs Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw

SIZE, SCALE = 1024, 4
APPS = Path(__file__).parent.parent / "apps"
OUT = APPS / "ios/OpenPianoTuner/Assets.xcassets/AppIcon.appiconset"
MIDDLE, TINE, HALF, BEND = 512, 62, 122, 540  # the fork's centre, its tines' thickness, how far out they stand, where they meet the curve
TOP, FOOT, STEM = 208, 838, 68
TOP_BLUE, LOW_BLUE = (44, 116, 214), (18, 66, 146)
INK, RING = (255, 255, 255, 255), (190, 218, 255, 255)


def waves():
    """The sound going out from the tips, fainter as it goes: how far out, from where to where, and how strong."""
    return [(HALF + TINE / 2 + reach, 236 + 34 * (1 - i), 470 - 34 * (1 - i), 0.95 - 0.45 * i) for i, reach in enumerate((96, 176))]


def fork(ink, ring, ground=None):
    big = SIZE * SCALE
    image = Image.new("RGBA", (big, big), ground or (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    s = lambda *v: [x * SCALE for x in v]
    for side in (-1, 1):
        x = MIDDLE + side * HALF
        pen.rounded_rectangle(s(x - TINE / 2, TOP, x + TINE / 2, BEND + 20), radius=14 * SCALE, fill=ink)
    outer = HALF + TINE / 2
    pen.arc(s(MIDDLE - outer, BEND - outer, MIDDLE + outer, BEND + outer), 0, 180, fill=ink, width=TINE * SCALE)
    pen.rounded_rectangle(s(MIDDLE - STEM / 2, BEND + HALF - 10, MIDDLE + STEM / 2, FOOT), radius=STEM / 2 * SCALE, fill=ink)
    for reach, top, bottom, strength in waves():
        layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
        side_pen = ImageDraw.Draw(layer)
        for side in (-1, 1):
            x = MIDDLE + side * reach
            side_pen.rounded_rectangle(s(x - 17, top, x + 17, bottom), radius=17 * SCALE, fill=ring[:3] + (round(ring[3] * strength),))
        image = Image.alpha_composite(image, layer)
    return image.resize((SIZE, SIZE), Image.LANCZOS)


def ground(top, bottom):
    strip = Image.new("RGB", (1, SIZE))
    for y in range(SIZE):
        strip.putpixel((0, y), tuple(round(a + (b - a) * y / (SIZE - 1)) for a, b in zip(top, bottom)))
    return strip.resize((SIZE, SIZE))


def outline(scale=1.0, shift=0.0):
    """The same drawing as paths: the fork, then each pair of waves with its strength."""
    p = lambda v: f"{v * scale + shift:.4g}"
    r = lambda v: f"{v * scale:.4g}"
    outer, inner, c, stem = HALF + TINE / 2, HALF - TINE / 2, 14, STEM / 2
    tine = lambda x: f"M{p(x - TINE / 2)},{p(BEND)}V{p(TOP + c)}a{r(c)},{r(c)} 0 0 1 {r(c)},{r(-c)}h{r(TINE - 2 * c)}a{r(c)},{r(c)} 0 0 1 {r(c)},{r(c)}V{p(BEND)}"
    left = tine(MIDDLE - HALF) + f"a{r(inner)},{r(inner)} 0 0 0 {r(2 * inner)},0"
    right = tine(MIDDLE + HALF)[1:].split("V", 1)[1]
    # Drawn the same way round as the tines, or the part they share would be a hole.
    foot = f"M{p(MIDDLE - stem)},{p(BEND + HALF - 10)}H{p(MIDDLE + stem)}V{p(FOOT - stem)}a{r(stem)},{r(stem)} 0 0 1 {r(-2 * stem)},0z"
    fork = f"{left}V{right}a{r(outer)},{r(outer)} 0 0 1 {r(-2 * outer)},0z{foot}"
    bar = lambda x, top, bottom: f"M{p(x - 17)},{p(top + 17)}a{r(17)},{r(17)} 0 0 1 {r(34)},0V{p(bottom - 17)}a{r(17)},{r(17)} 0 0 1 {r(-34)},0z"
    return fork, [("".join(bar(MIDDLE + side * reach, top, bottom) for side in (-1, 1)), strength) for reach, top, bottom, strength in waves()]


def hexed(colour, strength=1.0):
    return "#" + (f"{round(255 * strength):02X}" if strength < 1 else "") + "".join(f"{v:02X}" for v in colour[:3])


light = ground(TOP_BLUE, LOW_BLUE)
light.paste(*(lambda f: (f, (0, 0), f))(fork(INK, RING)))
light.save(OUT / "light.png", optimize=True)
fork((241, 241, 238, 255), (111, 168, 255, 255)).save(OUT / "dark.png", optimize=True)
grey = Image.new("RGB", (SIZE, SIZE), (0, 0, 0))
grey.paste(*(lambda f: (f, (0, 0), f))(fork((255, 255, 255, 255), (150, 150, 150, 255))))
grey.convert("L").save(OUT / "tinted.png", optimize=True)

for size in (180, 192, 512):
    light.resize((size, size), Image.LANCZOS).save(APPS / f"web/public/icon-{size}.png", optimize=True)
shape, rings = outline()
(APPS / "web/public/icon.svg").write_text(f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}">
  <linearGradient id="g" x2="0" y2="1"><stop stop-color="{hexed(TOP_BLUE)}"/><stop offset="1" stop-color="{hexed(LOW_BLUE)}"/></linearGradient>
  <rect width="{SIZE}" height="{SIZE}" fill="url(#g)"/>
  <path fill="{hexed(INK)}" d="{shape}"/>
""" + "".join(f'  <path fill="{hexed(RING)}" fill-opacity="{strength:.2g}" d="{d}"/>\n' for d, strength in rings) + "</svg>\n")

# Android shows the middle 72 of a drawing of 108, cut to the phone's own shape.
shape, rings = outline(72 / SIZE, 18)
for name, ring in (("icon_fork", RING), ("icon_fork_plain", INK)):
    paths = [(shape, hexed(INK))] + [(d, hexed(ring, strength)) for d, strength in rings]
    (APPS / f"android/app/src/main/res/drawable/{name}.xml").write_text("""<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp"
    android:height="108dp"
    android:viewportWidth="108"
    android:viewportHeight="108">
""" + "".join(f"""    <path
        android:fillColor="{colour}"
        android:pathData="{d}" />
""" for d, colour in paths) + "</vector>\n")
# The colours run on past the part that shows, so that it looks as it does on the iPhone.
past = lambda a, b: tuple(round(v - (w - v) / 4) for v, w in zip(a, b))
(APPS / "android/app/src/main/res/drawable/icon_ground.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<shape xmlns:android="http://schemas.android.com/apk/res/android" android:shape="rectangle">
    <gradient android:angle="270" android:startColor="{hexed(past(TOP_BLUE, LOW_BLUE))}" android:endColor="{hexed(past(LOW_BLUE, TOP_BLUE))}" />
</shape>
""")
