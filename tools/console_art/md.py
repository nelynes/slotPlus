#!/usr/bin/env python3
"""Draw the whole Genesis (the first model), after nes.py, for the shelf picker.

    tools/console_art/md.py [--out DIR]

Writes assets/consoles/md_shelf.png (for the shelf picker), md32x_shelf.png (the same with
the 32X standing behind it, for a shelf with 32X games on) and md_front.png (from the front
and well above), after the user's reference photographs (2026-12-24).

Its shape is one that fits the photographs at once, 280 mm across, and what's on it was
measured with them laid flat on it. This makes the console's height map and paints it from
above and from the front; relief_render.c, built with gcc as this runs, draws it. Where the
maker's name was, it says slotPlus.
"""

import argparse
import importlib.util
import math
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('nes_art', HERE / 'nes.py')
nes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(nes)

NAME, NAME_MM = 'slotPlus', 5.4
INTER = '/usr/share/fonts/opentype/inter/Inter-'
LABEL = str(nes.ROOT / 'crates/slot-ui/assets/label.ttf')
NAME_FONTS = [INTER + 'BlackItalic.otf', INTER + 'ExtraBoldItalic.otf', LABEL]
SMALL_FONTS = [INTER + 'Medium.otf', INTER + 'SemiBold.otf', LABEL]
HEAVY_FONTS = [INTER + 'Black.otf', INTER + 'ExtraBold.otf', LABEL]

# The case, in millimetres: x across, y front to back, z up.
WIDE, DEEP = 280.0, 212.0
SEAM = 18.9              # the seam round it, and the widest it gets
FLOOR, FOOT, TUCK = 6.0, 8.8, 7.0  # what it stands on, and the base, tucked in under the case
LEAN = 12.0              # how far the sides lean in by the deck's height
DECK = 49.0
STEP = 67.5              # where the deck steps down to the front, y
FRONT = (39.2, 43.2)     # the front half, from its front edge to the step
CX, CY = 169.5, 115.5    # the round top
RING, TOP, GROOVE = 83.4, 56.0, 73.0
PANEL = (18.5, 88.0)     # the panel with the controls, across

BODY = (62, 62, 67)
RINGS = (25, 25, 29)
HUB = (44, 44, 49)
DARK = (9, 9, 11)
WHITE = (232, 232, 234)
RED = (196, 32, 28)
PALE = (206, 205, 200)
MATTE, SATIN, GLOSSY = 26, 90, 235

PER, MARGIN = 4, 6       # the height map's
X32_WIDE, X32_GAP = 210.0, 14.0  # the 32X, and how far behind the console it stands
T = 8                    # the pictures' pixels to the millimetre


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def box(x, y, x0, y0, x1, y1, soft=0.25):
    """1 inside a box, 0 outside, with a slightly soft edge."""
    return np.clip(np.minimum(np.minimum(x - x0, x1 - x), np.minimum(y - y0, y1 - y)) / soft + 0.5, 0, 1)


# The cartridge's opening: a lens, its back edge the more curved.
def slot_back(x):
    return CY + 45.5 - 13.0 * ((x - CX) / 64) ** 2


def slot_front(x):
    return CY + 28.0 - 4.0 * ((x - CX) / 64) ** 2


def slot_flap(x):
    return CY + 34.5 - 1.0 * ((x - CX) / 64) ** 2


SLOT_HALF = 66.0
DOOR = 28.8              # the door's half width
WINDOW = (64.5, 79.0)    # the red window, out from the middle


def slot_mask(x, y, back):
    """The cartridge's opening, round at its two ends."""
    u = np.abs(x - CX)
    mid = (slot_back(x) + slot_front(x)) / 2
    half = (slot_back(x) - slot_front(x)) / 2
    end = np.sqrt(np.clip((SLOT_HALF - u) / 6.0, 0, 1) * (2 - np.clip((SLOT_HALF - u) / 6.0, 0, 1)))
    lo, hi = mid - half * end, mid + half * end
    if back:
        lo = np.maximum(lo, slot_flap(x))
        lo = np.where(u > 53, 1e3, lo)
    return np.clip(np.minimum(y - lo, hi - y) / 0.3 + 0.5, 0, 1)


def heights():
    x = (np.arange(int((WIDE + 2 * MARGIN) * PER)) + 0.5) / PER - MARGIN
    y = (np.arange(int((DEEP + 2 * MARGIN) * PER)) + 0.5) / PER - MARGIN
    x, y = np.meshgrid(x, y)
    r = np.hypot(x - CX, y - CY)
    # The deck, and the front half below it, the step between running round the round top.
    up = (y - CY) / np.maximum(r, 1)
    hug = r - 91 + 28 * smooth(0.30, 0.95, -up)
    d = smin(STEP - y, hug, 30)
    slope = FRONT[0] + (FRONT[1] - FRONT[0]) * np.clip((y - 6) / (STEP - 12), 0, 1.2)
    ramp = np.clip(0.5 - d / 8.5, -1, 2)
    ramp = smin(np.maximum(ramp, 0) + 0.04 * np.exp(-np.abs(ramp) * 12), 1.0, 0.12)
    h = slope + (DECK - slope) * np.clip(ramp, 0, 1)
    # The panel is level right back to the step, which stands straight up behind it.
    panel = box(x, y, PANEL[0], 9, PANEL[1], STEP + 5.5, 0.8)
    h = h * (1 - panel) + (slope - 1.0) * panel
    # Vents, at the back on the left.
    for k in range(18):
        vy = 99.5 + k * 5.5
        h -= 5 * box(x, y, 10, vy, 44.5, vy + 3.5, 0.5)
    # The front edge turns over; the sides lean in; the front corners are cut off.
    edge = np.minimum(np.minimum(y, DEEP - y), 10.0)
    h -= 0.8 * (10.0 - np.sqrt(np.clip(100 - (10 - edge) ** 2, 0, None)))
    side = np.minimum(x, WIDE - x)
    side = np.minimum(side, (side + np.maximum(y, 0) - 5) / 1.2)
    lean = SEAM + side / LEAN * (DECK - SEAM)
    h = smin(h, lean, 3.0)
    h = np.where((side <= 0) | (y <= 0) | (y >= DEEP), -9, h)

    # The controls' wells and what stands in them.
    def well(x0, y0, x1, y1, deep):
        nonlocal h
        h = h - deep * box(x, y, x0, y0, x1, y1)

    well(28.0, 20.0, 41.5, 74.0, 6)
    slide = box(x, y, 28.6, 23.0, 41.0, 47.5)
    h = np.maximum(h, (slope + 1.0 + 3.2 * np.clip((y - 24) / 23, 0, 1) ** 2) * slide)
    well(52.5, 57.5, 79.0, 73.5, 5)
    t = np.clip((x - 59) / 15, 0, 1)
    knob = box(x, y, 59.0, 58.2, 74.0, 73.0)
    h = np.maximum(h, (slope + 5.5 - 9 * t ** 0.6) * knob)
    well(53.0, 19.0, 79.0, 34.0, 3)
    h = np.maximum(h, (slope - 0.2) * box(x, y, 55.0, 19.6, 78.0, 29.6))

    # The round top.
    top = TOP + 3.2 * np.clip(1 - (r / GROOVE) ** 2, 0, 1)
    top -= 2.5 - np.sqrt(np.clip(6.25 - np.clip(r - RING + 2.5, 0, 2.5) ** 2, 0, None))
    door = box(x, y, CX - DOOR, 20, CX + DOOR, CY - 2.5, 0.6) * (r < WINDOW[1] + 0.3)
    for g in (GROOVE, 80.0):
        top -= 0.8 * np.clip(1 - np.abs(r - g) / 0.6, 0, 1) * (1 - door)
    top -= 5.0 * slot_mask(x, y, True) + 1.3 * slot_mask(x, y, False) * (1 - slot_mask(x, y, True))
    top -= 0.9 * door
    # Its skirt spreads a little on the way down.
    top -= np.clip(r - RING, 0, None) * 9
    h = np.where(r < RING + 4, np.maximum(h, top), h)
    return h.astype(np.float32)


class Paint:
    """A picture in millimetres, x across and y up from its bottom edge; alpha is gloss."""

    def __init__(self, wide, tall, colour, gloss, seed):
        self.w, self.h = wide, tall
        self.size = int(wide * T), int(tall * T)
        self.img = Image.new('RGBA', self.size, (*colour, gloss))
        self.seed = seed

    def pts(self, pts):
        return [(x * T, (self.h - y) * T) for x, y in pts]

    def poly(self, pts, colour, gloss):
        ImageDraw.Draw(self.img).polygon(self.pts(pts), fill=(*colour, gloss))

    def box(self, x0, y0, x1, y1, colour, gloss):
        self.poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], colour, gloss)

    def disc(self, cx, cy, r, colour, gloss):
        (x0, y0), (x1, y1) = self.pts([(cx - r, cy + r), (cx + r, cy - r)])
        ImageDraw.Draw(self.img).ellipse([x0, y0, x1, y1], fill=(*colour, gloss))

    def line(self, pts, colour, gloss, mm):
        ImageDraw.Draw(self.img).line(self.pts(pts), fill=(*colour, gloss), width=max(1, round(mm * T)), joint='curve')

    def where(self, mask, colour, gloss):
        """Lays a colour on by a mask as big as the picture."""
        m = Image.fromarray((np.clip(mask, 0, 1) * 255).astype(np.uint8))
        self.img.paste((*colour, gloss), (0, 0), m)

    def text(self, x, y, word, fonts, mm, colour, gloss=SATIN, spacing=0.0, turn=0.0, squash=1.0):
        """A word with its middle at (x, y); `mm` is the height of its capitals."""
        path = next(p for p in fonts if Path(p).exists())
        font = ImageFont.truetype(path, 200)
        cap = font.getbbox('H', anchor='ls')
        k = mm * T / (cap[3] - cap[1])
        gap = spacing * 200
        wide = sum(font.getlength(c) + gap for c in word) - gap
        tile = Image.new('L', (int(wide) + 80, 360), 0)
        d, at = ImageDraw.Draw(tile), 40
        for c in word:
            d.text((at, 180 - (cap[1] + cap[3]) / 2), c, font=font, fill=255, anchor='ls')
            at += font.getlength(c) + gap
        tile = tile.resize((max(1, int(tile.width * k * squash)), max(1, int(tile.height * k))), Image.Resampling.LANCZOS)
        if turn:
            tile = tile.rotate(turn, Image.Resampling.BICUBIC, expand=True)
        cx, cy = self.pts([(x, y)])[0]
        self.img.paste((*colour, gloss), (int(cx - tile.width / 2), int(cy - tile.height / 2)), tile)

    def grid(self):
        x = (np.arange(self.size[0]) + 0.5) / T
        y = self.h - (np.arange(self.size[1]) + 0.5) / T
        return np.meshgrid(x, y)

    def bytes(self, grain):
        """The moulded case's fine grain, on whatever isn't glossy."""
        a = np.asarray(self.img).astype(np.float32)
        noise = np.random.default_rng(self.seed).normal(0, 1, (self.size[1] // 2 + 1, self.size[0] // 2 + 1))
        noise = noise.repeat(2, 0).repeat(2, 1)[:self.size[1], :self.size[0], None]
        rough = np.clip(1 - a[..., 3:] / 120, 0, 1)
        a[..., :3] *= 1 + noise * grain * rough
        return np.clip(a, 0, 255).astype(np.uint8).tobytes()


# GENESIS, each letter in a unit square with y up: heavy, and cut on the slant.
LETTERS = {
    'G': (1.06, [(0, 0), (0, 0.72), (0.24, 1), (1, 1), (0.84, 0.77), (0.38, 0.77), (0.38, 0.23), (0.64, 0.23),
                 (0.64, 0.36), (0.46, 0.36), (0.58, 0.57), (1, 0.57), (1, 0)]),
    'E': (0.96, [(0, 0), (0, 1), (1, 1), (0.83, 0.77), (0.40, 0.77), (0.40, 0.61), (0.88, 0.61), (0.72, 0.40),
                 (0.40, 0.40), (0.40, 0.23), (1, 0.23), (0.84, 0)]),
    'N': (1.04, [(0, 0), (0, 1), (0.40, 1), (0.65, 0.52), (0.65, 1), (1, 1), (1, 0), (0.62, 0), (0.36, 0.50), (0.36, 0)]),
    'S': (1.04, [(0, 0), (0.17, 0.23), (0.62, 0.23), (0.62, 0.39), (0, 0.39), (0, 0.78), (0.22, 1), (1, 1),
                 (0.84, 0.77), (0.38, 0.77), (0.38, 0.62), (1, 0.62), (1, 0.22), (0.78, 0)]),
    'I': (0.42, [(0, 0), (0, 1), (1, 1), (1, 0)]),
}


def bent(pts, k=0.0021, steps=14):
    """A shape about the round top's middle, bent down toward its two sides."""
    out = []
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        for s in range(steps):
            u, w = x0 + (x1 - x0) * s / steps, y0 + (y1 - y0) * s / steps
            out.append((CX + u, CY + w - k * u * u))
    return out


def badge(f):
    lo, hi = 2.2, 18.8
    f.poly(bent([(-51, lo + 2.6), (-46.5, lo - 0.6), (46.5, lo - 0.6), (51, lo + 2.6), (51, hi - 5), (46, hi), (17.5, hi),
                 (11.5, hi + 9.2), (-11.5, hi + 9.2), (-17.5, hi), (-46, hi), (-51, hi - 5)]), WHITE, SATIN)
    word, tall, gap = 'GENESIS', 10.6, 2.0
    unit = (93.0 - gap * (len(word) - 1)) / sum(LETTERS[c][0] for c in word)
    x = -46.5
    for c in word:
        w, shape = LETTERS[c]
        f.poly(bent([(x + px * w * unit, 5.0 + py * tall) for px, py in shape]), (20, 20, 24), SATIN)
        x += w * unit + gap
    f.text(CX, CY + hi + 4.0, NAME, NAME_FONTS, NAME_MM * 0.72, (40, 40, 46))


def round_top(f):
    x, y = f.grid()
    r = np.hypot(x - CX, y - CY)
    f.where((RING + 1.9 - r) * T, RINGS, GLOSSY)
    f.where((GROOVE - r) * T, HUB, SATIN)
    for g in (GROOVE, 80.0):
        f.where((0.35 - np.abs(r - g)) * T, (6, 6, 7), 0)
    # The cartridge's opening, its flap and the two ends of that.
    f.where(slot_mask(x, y, False), (36, 36, 41), 130)
    f.where(slot_mask(x, y - 0.4, True), DARK, 0)
    for side in (-1, 1):
        u = CX + side * 53
        f.line([(u, slot_flap(u)), (u, CY + 28.6), (u + side * 5, CY + 28.6), (u + side * 5, CY + 24.4)], (6, 6, 7), 0, 0.5)
    # The door in the middle, and the red window at its foot.
    door = (np.abs(x - CX) < DOOR) & (y < CY - 2.5) & (r < WINDOW[1])
    f.where(door, (34, 34, 39), 215)
    rim = (np.abs(x - CX) < DOOR + 0.9) & (y < CY - 1.6) & (r < WINDOW[1]) & ~door
    f.where(rim, (6, 6, 7), 0)
    f.where(door & (r > WINDOW[0]), RED, 170)
    f.where(door & (np.abs(r - WINDOW[0]) < 0.25), (120, 20, 18), 60)
    f.text(CX, CY - 36.0, '16-BIT', HEAVY_FONTS, 8.2, WHITE, spacing=0.03, squash=1.0)
    ly = CY - 72.0
    f.disc(CX, ly, 2.7, (60, 10, 10), 60)
    f.disc(CX, ly, 2.0, (255, 120, 96), 200)
    f.text(CX - 11.2, ly, 'POWER', SMALL_FONTS, 2.4, (70, 10, 10))
    f.line([(CX + 5, ly), (CX + 10.5, ly)], (70, 10, 10), 60, 0.4)
    f.text(CX + 14.4, ly, 'ON', SMALL_FONTS, 2.4, (70, 10, 10))
    badge(f)
    words = 'HIGH DEFINITION GRAPHICS'
    for k, c in enumerate(words):
        if c != ' ':
            a = math.radians(90 + (len(words) / 2 - 0.5 - k) * 3.55)
            f.text(CX + 77 * math.cos(a), CY + 77 * math.sin(a), c, HEAVY_FONTS, 3.0, WHITE, turn=math.degrees(a) - 90)


def controls(f):
    f.box(28, 20, 41.5, 74, DARK, 40)
    f.box(28.6, 23, 41, 47.5, (30, 30, 34), 200)
    f.box(28.6, 46.6, 41, 48.6, (226, 74, 56), 60)
    for k in range(11):
        y = 44.0 + k * 2.4
        f.line([(24.6 if k % 5 else 23.6, y), (26.6, y)], WHITE, 60, 0.45)
    for n, y in (('0', 44.0), ('5', 56.0), ('10', 68.0)):
        f.text(20.9, y, n, SMALL_FONTS, 2.4, WHITE, squash=0.85)
    f.box(52.5, 57.5, 79, 73.5, DARK, 40)
    f.box(59, 58.2, 74, 73, (30, 30, 34), 200)
    f.box(62.2, 58.2, 64.0, 73, (226, 74, 56), 60)
    f.text(55, 54.2, 'ON', SMALL_FONTS, 2.6, WHITE)
    f.text(76, 54.2, 'OFF', SMALL_FONTS, 2.6, WHITE)
    f.box(53, 19, 79, 34, (18, 18, 21), 60)
    f.box(55, 19.6, 78, 29.6, PALE, 60)
    f.text(66.5, 14.6, 'RESET', SMALL_FONTS, 2.6, WHITE)
    # Headphones, for the volume.
    arc = [(34.6 + 3.3 * math.cos(a), 12.6 + 3.3 * math.sin(a)) for a in np.linspace(-0.5, math.pi + 0.5, 24)]
    f.line(arc, WHITE, 60, 0.55)
    for x in (31.6, 37.6):
        f.box(x - 0.8, 9.4, x + 0.8, 12.2, WHITE, 60)
    f.text(34.6, 6.4, 'VOLUME', SMALL_FONTS, 2.4, WHITE)


def from_above():
    f = Paint(WIDE, DEEP, BODY, MATTE, 81)
    f.box(PANEL[0], 9, PANEL[1], STEP + 5.5, (54, 54, 59), MATTE)
    for k in range(18):
        vy = 99.5 + k * 5.5
        f.box(10, vy, 44.5, vy + 3.5, (8, 8, 10), 0)
    controls(f)
    round_top(f)
    return f


WALL = 34.0


def from_front():
    f = Paint(WIDE, WALL, BODY, MATTE, 82)
    f.box(0, 0, WIDE, FOOT, (24, 24, 27), 0)
    f.box(0, SEAM - 0.35, WIDE, SEAM + 0.35, (12, 12, 14), 0)
    f.box(0, SEAM - 0.8, WIDE, SEAM - 0.35, (88, 88, 94), MATTE)
    # The headphones' socket.
    f.disc(48.8, SEAM, 3.9, (24, 24, 27), 60)
    f.disc(48.8, SEAM, 3.1, (186, 184, 176), 200)
    f.disc(48.8, SEAM, 1.8, (8, 8, 9), 0)
    # The bay with the two sockets for controllers.
    bay = [(179, 11.2), (177, 13.4), (177, 23.6), (179.2, 25.8), (238.2, 25.8), (240.4, 23.6), (240.4, 13.4), (238.4, 11.2)]
    f.poly(bay, (52, 52, 57), MATTE)
    f.line(bay[:5], (24, 24, 27), 0, 0.7)
    f.line([*bay[4:], bay[0]], (92, 92, 98), MATTE, 0.5)
    for cx in (192.0, 225.0):
        hood = [(cx - 10.4, 24.2), (cx + 10.4, 24.2), (cx + 8.6, 13.4), (cx - 8.6, 13.4)]
        f.poly(hood, (10, 10, 12), 60)
        f.line([*hood, hood[0]], (46, 46, 51), 60, 0.6)
        f.poly([(cx - 7.8, 22.6), (cx + 7.8, 22.6), (cx + 6.4, 15.2), (cx - 6.4, 15.2)], (28, 28, 31), 60)
        for row, count in ((20.7, 5), (17.3, 4)):
            for k in range(count):
                f.disc(cx + (k - (count - 1) / 2) * 2.7, row, 0.65, (200, 198, 188), 160)
    # Moulded in the case, so only a little paler than it.
    for x, word in ((33.0, 'PHONES'), (164.0, 'CONTROL 1'), (253.0, 'CONTROL 2')):
        f.text(x + 0.25, 13.0 - 0.25, word, SMALL_FONTS, 2.7, (26, 26, 29), MATTE)
        f.text(x, 13.0, word, SMALL_FONTS, 2.7, (112, 112, 119), MATTE)
    return f


class View:
    def __init__(self, yaw, pitch, scale, size, origin, distance):
        self.yaw, self.pitch, self.scale = yaw, pitch, scale
        self.size, self.origin, self.distance = size, origin, distance


# The Master System's scale and distance, near enough, so the consoles sit together.
VIEWS = {
    # As it stands on the shelf picker's cabinet: every console from the same height.
    'shelf': View(0, 16, 2.6, (800, 640), (400, 440), 1600),
    'front': View(0, 34, 2.6, (800, 640), (400, 400), 1600),
}


def the_32x(view):
    """The 32X that its carts dock in (assets/x32_adapter.png), standing behind the console."""
    pic = Image.open(nes.ROOT / 'assets' / 'x32_adapter.png').convert('RGBA')
    pitch = math.radians(view.pitch)
    back, up = DEEP / 2 + X32_GAP, (FLOOR, FLOOR + X32_WIDE * pic.height / pic.width)

    def at(x, z):
        k = view.scale * view.distance / (view.distance + back * math.cos(pitch) - z * math.sin(pitch))
        return view.origin[0] + (x - WIDE / 2) * k, view.origin[1] - (z * math.cos(pitch) + back * math.sin(pitch)) * k

    (x0, y1), (x1, y0) = at(CX - X32_WIDE / 2, up[0]), at(CX + X32_WIDE / 2, up[1])
    pic = pic.resize((round(x1 - x0), round(y1 - y0)), Image.Resampling.LANCZOS)
    # In the greys of this console, which is drawn paler than it is to show in the dark.
    a = np.asarray(pic).astype(np.float32)
    a[..., :3] = 255 * (a[..., :3] / 255) ** 0.78
    out = Image.new('RGBA', view.size, (0, 0, 0, 0))
    out.paste(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), 'RGBA'), (round(x0), round(y0)))
    return out


def paint(exe, tmp, view, drop=6, ss=3):
    w, h = view.size
    raw, high = tmp / 'out.rgba', heights()
    top, front = from_above(), from_front()
    (tmp / 'height.f32').write_bytes(high.tobytes())
    (tmp / 'top.rgba').write_bytes(top.bytes(0.05))
    (tmp / 'front.rgba').write_bytes(front.bytes(0.05))
    args = [w, h, ss, view.yaw, view.pitch, view.scale, *view.origin, view.distance, 0.3, -0.6, 1.0, WIDE, DEEP,
            tmp / 'height.f32', high.shape[1], high.shape[0], PER, MARGIN, tmp / 'top.rgba', *top.size,
            tmp / 'front.rgba', *front.size, FLOOR, FOOT, TUCK, raw]
    subprocess.run([str(exe)] + [str(a) for a in args], check=True)
    img = Image.frombytes('RGBA', (w * ss, h * ss), raw.read_bytes())
    img = img.resize((w, h), Image.Resampling.LANCZOS)
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 120), (0, drop), img.split()[3])
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(nes.ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        exe = tmp / 'relief_render'
        subprocess.run(['gcc', '-O3', '-march=native', '-ffast-math', '-fopenmp',
                        str(HERE / 'relief_render.c'), '-o', str(exe), '-lm'], check=True)
        for name, view in VIEWS.items():
            console = paint(exe, tmp, view)
            console.save(out / f'md_{name}.png')
            if name == 'shelf':
                both = the_32x(view)
                both.alpha_composite(console)
                both.save(out / 'md32x_shelf.png')
    print(f'md_shelf.png, md32x_shelf.png and md_front.png in {out}')


if __name__ == '__main__':
    main()
