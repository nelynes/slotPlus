#!/usr/bin/env python3
"""Draw the Splore cart's label picture: a 128x128 piece of pixel art in PICO-8's 16 colours,
a little planet with carts orbiting it. slotPlus's own; no maker's marks.

    python3 assets/src/splore_label.py   -> crates/slot-ui/assets/splore_label.png
"""
import math
import os

from PIL import Image

P = [(0, 0, 0), (29, 43, 83), (126, 37, 83), (0, 135, 81), (171, 82, 54), (95, 87, 79),
     (194, 195, 199), (255, 241, 232), (255, 0, 77), (255, 163, 0), (255, 236, 39),
     (0, 228, 54), (41, 173, 255), (131, 118, 156), (255, 119, 168), (255, 204, 170)]
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "..", "crates", "slot-ui", "assets", "splore_label.png")

img = Image.new("RGB", (128, 128), P[1])
px = img.load()


def put(x, y, c):
    if 0 <= x < 128 and 0 <= y < 128:
        px[x, y] = P[c]


# Stars.
for (x, y, c) in [(9, 12, 7), (30, 6, 6), (52, 18, 7), (88, 9, 6), (113, 22, 7), (120, 70, 6),
                  (6, 60, 6), (14, 104, 7), (60, 118, 6), (104, 112, 7), (96, 44, 6), (22, 38, 7)]:
    put(x, y, c)
for (x, y) in [(70, 10), (18, 84)]:
    for d in (-1, 1):
        put(x + d, y, 7)
        put(x, y + d, 7)
    put(x, y, 10)

# The planet: blue sea, green land, a shadow on its lower right, a rim of light top left.
cx, cy, r = 64, 66, 30
for y in range(cy - r, cy + r + 1):
    for x in range(cx - r, cx + r + 1):
        dx, dy = x - cx, y - cy
        if dx * dx + dy * dy > r * r:
            continue
        land = (math.sin(x * 0.21) + math.cos(y * 0.17 + x * 0.05) * 1.1) > 0.75
        c = 3 if land else 12
        if land and (math.sin(x * 0.4 + y * 0.3)) > 0.6:
            c = 11
        lit = (dx + dy) / r
        edge = dx * dx + dy * dy > (r - 2) ** 2
        if lit > 0.6:
            # The night side.
            c = 3 if land else 13
        if edge and lit < -0.4:
            c = 7
        put(x, y, c)

# The orbit, a tilted ellipse in front of and behind the planet.
def orbit(t):
    return cx + 52 * math.cos(t), cy + 14 * math.sin(t) - 8 * math.cos(t)


for k in range(360):
    t = math.radians(k)
    x, y = orbit(t)
    behind = math.sin(t) < 0 and (x - cx) ** 2 + (y - cy) ** 2 < r * r
    if not behind and k % 3 == 0:
        put(round(x), round(y), 13)

# Carts on the orbit: little 8x10 cartridges with coloured labels.
for k, label in [(200, 8), (300, 9), (20, 14), (110, 10)]:
    t = math.radians(k)
    x, y = orbit(t)
    x, y = round(x) - 4, round(y) - 5
    if math.sin(t) < 0 and (x + 4 - cx) ** 2 + (y + 5 - cy) ** 2 < r * r:
        continue
    for yy in range(10):
        for xx in range(8):
            edge = xx in (0, 7) or yy in (0, 9)
            c = 5 if edge else 6
            if 1 <= xx <= 6 and 2 <= yy <= 6:
                c = label
            put(x + xx, y + yy, c)
    for xx in range(1, 7, 2):
        put(x + xx, y, 13)

img.save(OUT)
print("drew", os.path.normpath(OUT))
