#!/usr/bin/env python3
"""Draw the whole front-loading NES, for the shelf picker to come (roadmap idea 30).

    tools/console_art/nes.py [--out DIR]

Writes assets/consoles/nes_front.png (straight on) and nes_angle.png (from the front
right and a little above), after the user's reference photographs (2026-12-12). Nothing
in slot uses them yet. The console is a box model in millimetres, projected and painted
face by face: the pale upper case with its door, the darker base tucked under it, the
black panel that runs over the top and down the front with the ribbed grille between
its two blocks, POWER and RESET with the power light, and the two controller sockets.
No maker's names or marks: the two red lines on the door stand where the name was.
"""

import argparse
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
SS = 4
# The case, in millimetres: x across, y front to back, z up.
WIDE, DEEP, TALL = 256.0, 203.0, 89.0
BASE_Z = 34.0          # where the base meets the upper case
TUCK = 9.0             # how far the base's foot is tucked in under the front
PANEL = (181.0, 217.0)  # the black panel, across
DOOR = (20.0, 176.0)   # the door, across
DOOR_DEEP = 70.0       # how far back the door runs on the top
GRILLE = (50.0, 150.0)  # the grille, front to back, between the panel's blocks
PANEL_END = 176.0

PALE = np.array([208, 206, 198], float)
BAND = np.array([134, 133, 137], float)
BLACK = np.array([40, 40, 44], float)
RED = (196, 52, 44)


class View:
    def __init__(self, yaw, pitch, scale, size, origin, distance=None):
        self.yaw, self.pitch = math.radians(yaw), math.radians(pitch)
        self.scale, self.size, self.origin, self.distance = scale, size, origin, distance

    def at(self, p):
        x, y, z = p[0] - WIDE / 2, p[1] - DEEP / 2, p[2]
        c, s = math.cos(self.yaw), math.sin(self.yaw)
        x, y = x * c - y * s, x * s + y * c
        c, s = math.cos(self.pitch), math.sin(self.pitch)
        depth = y * c - z * s
        up = z * c + y * s
        k = 1.0 if self.distance is None else self.distance / (self.distance + depth)
        return ((self.origin[0] + x * self.scale * k) * SS, (self.origin[1] - up * self.scale * k) * SS)


def shade(colour, k):
    return tuple(int(v) for v in np.clip(np.asarray(colour, float) * k, 0, 255))


class Painter:
    def __init__(self, view):
        self.v = view
        w, h = view.size
        self.img = Image.new('RGBA', (w * SS, h * SS), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.img)

    def quad(self, pts, colour):
        self.d.polygon([self.v.at(p) for p in pts], fill=colour)

    def line(self, a, b, colour, width=0.5):
        self.d.line([self.v.at(a), self.v.at(b)], fill=colour, width=max(1, int(width * self.v.scale * SS)))

    # Rectangles lying in each of the three faces that show.
    def top(self, x0, y0, x1, y1, colour, z=TALL):
        self.quad([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], colour)

    def front(self, x0, z0, x1, z1, colour, y=0.0):
        self.quad([(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)], colour)

    def side(self, y0, z0, y1, z1, colour, x=WIDE):
        self.quad([(x, y0, z0), (x, y1, z0), (x, y1, z1), (x, y0, z1)], colour)

    def done(self):
        w, h = self.v.size
        return self.img.resize((w, h), Image.Resampling.LANCZOS)


def base_y(z):
    """The base's front slopes back to its foot."""
    return TUCK * (1 - z / BASE_Z)


def paint(view, lights):
    """`lights` is the brightness of the top, front and right faces."""
    p = Painter(view)
    lt, lf, ls = lights
    px0, px1 = PANEL
    # The base: its sloped front, and its side, under the upper case.
    p.quad([(WIDE - 4, base_y(0), 0), (WIDE - 4, DEEP - 6, 0), (WIDE, DEEP, BASE_Z), (WIDE, 0, BASE_Z)],
           shade(BAND, ls * 0.96))
    p.quad([(4, base_y(0), 0), (WIDE - 4, base_y(0), 0), (WIDE, 0, BASE_Z), (0, 0, BASE_Z)], shade(BAND, lf * 0.96))
    # The upper case: side, front, top.
    p.side(0, BASE_Z, DEEP, TALL, shade(PALE, ls))
    p.front(0, BASE_Z, WIDE, TALL, shade(PALE, lf))
    p.top(0, 0, WIDE, DEEP, shade(PALE, lt))
    # The seam under the upper case's lip, and the side's vent slots.
    p.front(0, BASE_Z - 1.5, WIDE, BASE_Z, shade(BAND, lf * 0.55))
    p.side(0, BASE_Z - 1.5, DEEP, BASE_Z, shade(BAND, ls * 0.55))
    for y in np.arange(120, 186, 9):
        p.side(y, BASE_Z + 6, y + 4, BASE_Z + 22, shade(PALE, ls * 0.6))

    # The door: its face on the front, its lid on the top, and the two red lines.
    dx0, dx1 = DOOR
    p.front(dx0, BASE_Z + 4, dx1, TALL, shade(PALE, lf * 1.03))
    for a, b in (((dx0, 0, BASE_Z + 4), (dx0, 0, TALL)), ((dx1, 0, BASE_Z + 4), (dx1, 0, TALL)),
                 ((dx0, 0, BASE_Z + 4), (dx1, 0, BASE_Z + 4))):
        p.line(a, b, shade(PALE, lf * 0.72), 0.45)
    p.top(dx0, 0, dx1, DOOR_DEEP, shade(PALE, lt * 1.02))
    for a, b in (((dx0, 0, TALL), (dx0, DOOR_DEEP, TALL)), ((dx1, 0, TALL), (dx1, DOOR_DEEP, TALL)),
                 ((dx0, DOOR_DEEP, TALL), (dx1, DOOR_DEEP, TALL))):
        p.line(a, b, shade(PALE, lt * 0.74), 0.45)
    p.front(30, 54, 86, 60, RED)
    p.front(30, 46, 118, 50, RED)
    # The thumb catch in the middle of the door's foot.
    p.front((dx0 + dx1) / 2 - 12, BASE_Z + 4, (dx0 + dx1) / 2 + 12, BASE_Z + 7, shade(PALE, lf * 0.8))

    # The black panel: down the front, over the top, with the grille between its blocks.
    p.front(px0, 0, px1, TALL, shade(BLACK, lf))
    p.quad([(px0, base_y(0), 0), (px1, base_y(0), 0), (px1, 0, BASE_Z), (px0, 0, BASE_Z)], shade(BLACK, lf * 0.9))
    p.top(px0, 0, px1, GRILLE[0], shade(BLACK, lt * 1.15))
    p.top(px0, GRILLE[1], px1, PANEL_END, shade(BLACK, lt * 1.15))
    p.top(px0, GRILLE[0], px1, GRILLE[1], shade(PALE, lt * 0.84))
    ribs = 14
    step = (GRILLE[1] - GRILLE[0]) / ribs
    for k in range(ribs):
        y = GRILLE[0] + step * k
        p.top(px0 + 1, y + step * 0.18, px1 - 1, y + step * 0.72, shade(PALE, lt * 1.0))
        p.top(px0 + 1, y + step * 0.72, px1 - 1, y + step, shade(PALE, lt * 0.58))
    p.line((px0, 0, TALL), (px1, 0, TALL), shade(BLACK, 1.9), 0.4)
    p.line((px0, 0, BASE_Z + 22), (px1, 0, BASE_Z + 22), shade(BLACK, 0.5), 0.4)
    # The two controller sockets, on the panel's sloped foot.
    for cx in (px0 + 10, px1 - 10):
        socket = lambda x0, z0, x1, z1: [(x0, base_y(z0), z0), (x1, base_y(z0), z0), (x1, base_y(z1), z1),
                                         (x0, base_y(z1), z1)]
        p.quad(socket(cx - 7, 7, cx + 7, 27), shade(BLACK, 0.45))
        p.quad(socket(cx - 6, 8, cx + 6, 26), shade(BLACK, 0.72))
        for row, n in ((20, 4), (13, 3)):
            for k in range(n):
                x = cx - (n - 1) * 1.6 + k * 3.2
                p.quad(socket(x - 0.8, row - 0.9, x + 0.8, row + 0.9), (104, 104, 110))

    # POWER and RESET in their tray on the base, and the power light.
    tray = lambda x0, z0, x1, z1: [(x0, base_y(z0), z0), (x1, base_y(z0), z0), (x1, base_y(z1), z1),
                                   (x0, base_y(z1), z1)]
    p.quad(tray(22, 7, 104, 27), shade(BAND, lf * 0.86))
    p.quad(tray(27, 14, 31, 19), (60, 24, 22))
    p.quad(tray(27.6, 14.6, 30.4, 18.4), (220, 54, 40))
    for x0 in (38, 70):
        p.quad(tray(x0, 10, x0 + 28, 24), shade(BAND, lf * 0.62))
        p.quad(tray(x0 + 1, 11, x0 + 27, 23), shade(BAND, lf * 1.02))
        p.quad(tray(x0 + 6, 13, x0 + 22, 15), RED)
    return p.done()


def with_shadow(img, drop):
    """A soft shadow on the ground under the console."""
    a = img.split()[3]
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 110), (0, drop), a.transform(img.size, Image.Transform.AFFINE, (1, 0, 0, 0, 1, 0)))
    shadow = shadow.filter(ImageFilter.GaussianBlur(6))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


def front_view():
    # Straight on, from a touch above so a sliver of the top shows.
    return with_shadow(paint(View(0, 7, 2.4, (640, 300), (320, 262)), (1.05, 1.0, 0.8)), 5)


def angle_view():
    # From the front right and above, as the reference photographs sit.
    return with_shadow(paint(View(30, 30, 2.0, (800, 600), (400, 380), distance=1500), (1.04, 0.93, 0.8)), 8)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    front_view().save(out / 'nes_front.png', optimize=True)
    angle_view().save(out / 'nes_angle.png', optimize=True)
    print(f'nes_front.png and nes_angle.png in {out}')


if __name__ == '__main__':
    main()
