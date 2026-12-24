#!/usr/bin/env python3
"""Draw the whole US SNES, beside the NES (tools/console_art/nes.py), for the shelf picker to
come (roadmap idea 30).

    tools/console_art/snes.py [--out DIR]

Writes assets/consoles/snes_shelf.png (for the shelf picker), snes_front.png (from the
front and above), snes_angle.png (from the front right and above) and snes_back.png (from behind and above), after the user's reference photographs (2026-12-13). Only the shelf
picker's is used yet.

The console is boxes in millimetres, each face painted flat and set in perspective with
nes.py's tools. Measured from the user's straight-down photograph: the low front half with
the big purple POWER and RESET sliders on the two blocks that stand out at the front,
the grey eject lever standing in its channel between them. Behind it (the user's side
photograph and sketch, 2026-12-14) a short step rises to a gently curved hump, the
cartridge's block standing a little over it across the middle: slotPlus and the tag line
at its front (where the maker's name was), then the two flaps with the slot a thin line
between them. The hump drops to a flat shelf at the back, which has its vents, a
slotPlus+ sticker, and the picture, aerial and power sockets in a recess. Each
block's front carries a long, low controller socket; the power light is at the left, and
a ribbed foot runs round the bottom.
"""

import argparse
import importlib.util
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('nes_art', HERE / 'nes.py')
nes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(nes)
Face, warp, T, SS, ROOT, TAG_LINE = nes.Face, nes.warp, nes.T, nes.SS, nes.ROOT, nes.TAG_LINE

nes.FONTS['italic'] = ['/usr/share/fonts/opentype/inter/Inter-BlackItalic.otf',
                       '/usr/share/fonts/opentype/inter/Inter-ExtraBoldItalic.otf']
nes.FONTS['italic_caps'] = ['/usr/share/fonts/opentype/inter/Inter-BoldItalic.otf',
                            '/usr/share/fonts/opentype/inter/Inter-SemiBold.otf']

# The case, in millimetres: x across, y front to back (from the front of the main case;
# the two blocks under POWER and RESET stand out past it), z up. Measured from the user's
# straight-down photograph (2026-12-13), 200 mm across.
WIDE, DEEP = 200.0, 242.0
LOW = 50.0               # the front half's top
STEP, CROWN = 7.0, 5.0   # the back half's short step up, and how far its curved top crowns
BLOCK_UP = 3.0           # the cartridge's block stands this far over the curve
SHELF = 52.0             # the flat shelf behind the hump
BACK_TOP = SHELF
FRONT_TOP = 103.0        # where the hump begins, front to back
HUMP_BACK = 181.0        # and where it drops to the shelf
BLOCK_BACK = HUMP_BACK
SEGS = 10                # the curve, in flat strips
SIDE = (29.0, 171.0)     # the block, across
BUMPS = ((29.0, 83.0), (117.0, 171.0))  # the blocks under POWER and RESET, across
BUMP_OUT = 5.0           # how far they stand out at the front
EJECT = (83.0, 117.0)    # the eject lever's channel between them
SLOT_LINE = 150.0        # the cartridge slot, a thin line between its two flaps
FLAP_SEAMS = (55.0, 145.0)

PALE = (196, 194, 204)
LEVER = (150, 146, 158)
PURPLE = (88, 70, 168)
INK = (96, 94, 108)
DARK = (58, 58, 64)


def edges(f, w, h):
    f.mul(0, 0, w, 1.0, 1.07)
    f.mul(0, h - 1.0, w, h, 0.86)


def pill(f, x0, y0, x1, y1, word):
    """POWER or RESET: a wide purple slider, squared off with softened corners, its top
    lit along the back and shaded at the front edge."""
    r = 3.2

    def draw(d):
        d.rounded_rectangle([(x0 - 1.2) * T, (y0 - 1.0) * T, (x1 + 1.2) * T, (y1 + 1.6) * T], radius=(r + 1) * T,
                            fill=(70, 66, 80))
        d.rounded_rectangle([x0 * T, y0 * T, x1 * T, y1 * T], radius=r * T, fill=PURPLE)
        d.rounded_rectangle([(x0 + 1.5) * T, (y0 + 1.2) * T, (x1 - 1.5) * T, (y0 + 7.5) * T], radius=2.2 * T,
                            fill=(104, 86, 188))
        d.rounded_rectangle([(x0 + 3) * T, (y0 + 1.8) * T, (x1 - 3) * T, (y0 + 3.4) * T], radius=1 * T,
                            fill=(150, 136, 222))
        d.rounded_rectangle([(x0 + 1) * T, (y1 - 2.4) * T, (x1 - 1) * T, (y1 - 0.4) * T], radius=1.2 * T,
                            fill=(66, 50, 132))
    f.shape(draw)
    f.text((x0 + x1) / 2, (y0 + y1) / 2 + 1.4, word, 'italic_caps', 3.6, (226, 220, 246), anchor='mm')


def front_top(light):
    """The low front half's top, its front edge at the texture's foot."""
    h = FRONT_TOP
    f = Face(WIDE, h, PALE, 11, light, fall=-0.05)
    fy = lambda y: h - y
    for x in SIDE + (EJECT[0], EJECT[1]):
        f.groove(x, 0, x, h, w=0.4)
    # The eject lever's channel, and the lever: grey, standing up out of it.
    e0, e1 = EJECT
    f.recess(e0, 0, e1, h, depth=0.86, rim=0.7)
    f.fill(e0 + 1.5, fy(87), e1 - 1.5, fy(26), LEVER, 1.0)
    f.raised(e0 + 1.5, fy(87), e1 - 1.5, fy(26), lift=1.0, rim=1.0)
    f.mul(e0 + 1.5, fy(87), e1 - 1.5, fy(80), 1.08)
    f.text((e0 + e1) / 2, fy(31), 'EJECT', 'italic_caps', 3.6, (214, 210, 226), anchor='mm')
    # POWER and RESET, big, across the blocks.
    pill(f, 26, fy(87), 85, fy(64), 'POWER')
    pill(f, 115, fy(87), 174, fy(64), 'RESET')
    f.mul(0, 0, WIDE, 1.2, 0.9)
    f.mul(0, h - 1.4, WIDE, h, 1.07)
    return f.image()


def bump_top(light):
    f = Face(BUMPS[0][1] - BUMPS[0][0], BUMP_OUT, PALE, 17, light)
    f.mul(0, BUMP_OUT - 1.2, f.w, BUMP_OUT, 1.08)
    return f.image()


def block_top(light):
    """The raised block's top: slotPlus and the tag line at its front, then the two flaps
    with the slot a thin line between them."""
    d = BLOCK_BACK - FRONT_TOP
    w = SIDE[1] - SIDE[0]
    f = Face(w, d, PALE, 13, light, fall=-0.04)
    fy = lambda y: BLOCK_BACK - y
    f.text(7, fy(FRONT_TOP + 11), 'slotPlus', 'italic', 10.0, INK)
    f.text(7.6, fy(FRONT_TOP + 6.6), TAG_LINE, 'italic_caps', 2.7, INK, spacing=0.6)
    f.groove(0, fy(FRONT_TOP + 22), w, fy(FRONT_TOP + 22), w=0.5)
    f.fill(0, fy(SLOT_LINE) - 0.5, w, fy(SLOT_LINE) + 0.9, (44, 42, 50), grainy=False)
    f.mul(0, fy(SLOT_LINE) + 0.9, w, fy(SLOT_LINE) + 1.4, 1.12)
    for x in FLAP_SEAMS:
        f.groove(x - SIDE[0], fy(SLOT_LINE) + 1, x - SIDE[0], fy(FRONT_TOP + 22), w=0.3)
    f.mul(0, d - 1.6, w, d, 1.08)
    f.mul(0, 0, 0.8, d, 1.06)
    f.mul(w - 0.8, 0, w, d, 0.9)
    return f.image()


def rear_slope(light):
    """The top running down to the back, seen from behind, with slotPlus in an oval at the
    left (where the maker's name was), reading from the front."""
    d = DEEP - HUMP_BACK
    f = Face(WIDE, d, PALE, 18, light, fall=-0.03)
    f.mul(0, d - 1.6, WIDE, d, 1.08)

    def oval(dr):
        x0, x1, y0, y1 = 14.0, 50.0, d * 0.42, d * 0.42 + 8.0
        dr.rounded_rectangle([x0 * T, y0 * T, x1 * T, y1 * T], radius=4 * T, outline=(150, 148, 160), width=int(0.6 * T))
    f.shape(oval)
    f.text(32, d * 0.42 + 4.2, 'slotPlus', 'bold', 4.6, (150, 148, 160), anchor='mm')
    # It reads from the front, as the maker's did: turned round in place.
    y0, y1, x0, x1 = int((d * 0.42 - 1) * T), int((d * 0.42 + 9) * T), int(13 * T), int(51 * T)
    f.rgb[y0:y1, x0:x1] = f.rgb[y0:y1, x0:x1][::-1, ::-1]
    return f.image()


def back_face(light):
    """The back, seen from behind: its vents, a sticker, and the sockets for the picture,
    the aerial and the power, in a recess low on the right."""
    f = Face(WIDE, BACK_TOP, PALE, 19, light, fall=0.08)
    fz = lambda z: BACK_TOP - z
    f.mul(0, 0, WIDE, 1.2, 1.08)
    for x in np.linspace(30, 152, 15):
        f.recess(x, fz(46), x + 2.4, fz(25), depth=0.32, rim=0.5)
    # The lower band, set in a little.
    f.groove(0, fz(21), WIDE, fz(21), w=0.7)
    f.mul(0, fz(21), WIDE, BACK_TOP, 0.95)
    # Our sticker, on the left.
    f.fill(4, fz(18), 54, fz(8), (176, 176, 182), grainy=False)
    f.mul(4, fz(18), 54, fz(17.2), 1.12)
    f.text(14, fz(14.4), 'slotPlus+', 'bold', 4.4, (40, 40, 48))
    f.text(14.2, fz(10.6), TAG_LINE, 'caps', 1.9, (40, 40, 48), spacing=0.4)
    f.fill(6.5, fz(16.5), 12.0, fz(9.5), (40, 40, 48), grainy=False)
    f.fill(7.5, fz(15.0), 11.0, fz(12.0), (176, 176, 182), grainy=False)
    # The sockets' recess, and in it the picture socket, the aerial, the switch, the power.
    f.recess(86, fz(18), 172, fz(1.5), depth=0.78, rim=0.8)
    f.fill(92, fz(14), 112, fz(6.5), (30, 30, 34), grainy=False)
    f.fill(94, fz(12.6), 110, fz(8.0), (70, 70, 76), grainy=False)
    f.fill(96, fz(11.4), 108, fz(9.2), (24, 24, 28), grainy=False)

    def jacks(dr):
        for cx, r0, r1 in ((126.0, 3.0, 1.2), (158.0, 3.2, 1.4)):
            cy = fz(10.5)
            dr.ellipse([(cx - r0) * T, (cy - r0) * T, (cx + r0) * T, (cy + r0) * T], fill=(178, 170, 150))
            dr.ellipse([(cx - r0 + 0.7) * T, (cy - r0 + 0.7) * T, (cx + r0 - 0.7) * T, (cy + r0 - 0.7) * T], fill=(90, 86, 80))
            dr.ellipse([(cx - r1) * T, (cy - r1) * T, (cx + r1) * T, (cy + r1) * T], fill=(20, 20, 22))
        dr.rectangle([136 * T, fz(13) * T, 140 * T, fz(10) * T], fill=(26, 26, 30))
    f.shape(jacks)
    for x, word in ((102, 'MULTI OUT'), (126, 'RF OUT'), (138, 'CH 3 4'), (158, 'DC IN')):
        f.text(x, fz(4.2), word, 'caps', 1.6, (110, 108, 120), anchor='mm')
    ribs(f, 84.0, BACK_TOP)
    return f.image()


def top_part(light, w, d, seed, back=False):
    """A piece of the back half's top: rounded at the front edge, shaded at the back."""
    f = Face(w, d, PALE, seed, light, fall=-0.04)
    f.mul(0, d - 1.6, w, d, 1.08)
    if back:
        f.mul(0, 0, w, 1.4, 0.9)
    return f.image()


def wall(light, w, h, seed, lit=1.0):
    """An upright face: a step's front, or a wall of the channel."""
    f = Face(w, h, PALE, seed, light * lit, fall=0.12)
    edges(f, w, h)
    return f.image()


def step_front(light, w, seed, h):
    """The back half's front, rising straight up from the low half."""
    f = Face(w, h, PALE, seed, light, fall=0.12)
    f.mul(0, 0, w, 1.4, 1.1)
    f.mul(0, h - 1.4, w, h, 0.72)
    return f.image()


def ribs(f, w, h):
    """The ribbed foot along the bottom, under the seam."""
    f.groove(0, h - 13, w, h - 13, w=0.6)
    f.mul(0, h - 13, w, h, 0.92)
    for x in np.arange(1.5, w - 1.0, 3.2):
        f.mul(x, h - 7.5, x + 1.6, h, 0.78)
        f.mul(x + 1.6, h - 7.5, x + 2.0, h, 1.08)
    f.mul(0, h - 8.0, w, h - 7.5, 0.7)


def main_front(light):
    """The case's front, behind the blocks: the power light, and the ribbed foot."""
    f = Face(WIDE, LOW, PALE, 15, light, fall=0.1)
    fz = lambda z: LOW - z
    f.mul(0, 0, WIDE, 1.2, 1.08)
    f.groove(0, fz(30), WIDE, fz(30), w=0.4)
    f.recess(13, fz(23.5), 17.5, fz(19), depth=0.5, rim=0.4)
    f.fill(13.5, fz(23), 17, fz(19.5), (200, 40, 34), grainy=False)
    f.fill(13.9, fz(22.6), 15.2, fz(21.4), (255, 150, 132), grainy=False)
    ribs(f, WIDE, LOW)
    return f.image()


def bump_front(light, n):
    """A block's front: a long, low controller socket across it."""
    w = BUMPS[0][1] - BUMPS[0][0]
    f = Face(w, LOW, PALE, 20 + int(n), light, fall=0.1)
    fz = lambda z: LOW - z
    f.mul(0, 0, w, 1.2, 1.08)
    f.groove(0, fz(30), w, fz(30), w=0.4)
    f.mul(0, 0, 0.6, LOW, 0.85)
    f.mul(w - 0.6, 0, w, LOW, 1.08)

    def socket(d):
        # The SNES's socket: long and low, square at its left end and round at its right,
        # a light frame round a dark mouth parted into four pins and three.
        x0, x1, y0, y1 = 9.0, w - 9.0, fz(25.5), fz(16.5)
        r = (y1 - y0) / 2

        def stadium(a0, b0, a1, b1, rr, fill):
            d.rounded_rectangle([a0 * T, b0 * T, a1 * T, b1 * T], radius=rr * T, fill=fill)
            d.rectangle([a0 * T, b0 * T, (a0 + rr) * T, b1 * T], fill=fill)
        stadium(x0 - 1.4, y0 - 1.4, x1 + 1.4, y1 + 1.4, r + 1.4, (150, 148, 160))
        stadium(x0 - 0.5, y0 - 0.5, x1 + 0.5, y1 + 0.5, r + 0.5, (120, 118, 130))
        stadium(x0, y0, x1, y1, r, (16, 16, 20))
        split = x0 + (x1 - x0) * 0.56
        d.rectangle([(split - 0.8) * T, y0 * T, (split + 0.8) * T, y1 * T], fill=(96, 94, 104))
        for k, x in enumerate(np.linspace(x0 + 3.0, split - 3.0, 4)):
            d.rounded_rectangle([(x - 1.1) * T, (y0 + 1.6) * T, (x + 1.1) * T, (y1 - 1.6) * T], radius=0.5 * T,
                                fill=(44, 44, 50))
            d.rectangle([(x - 0.35) * T, (y0 + 2.2) * T, (x + 0.35) * T, (y1 - 2.2) * T], fill=(190, 176, 120))
        for x in np.linspace(split + 3.0, x1 - r - 0.6, 3):
            d.rounded_rectangle([(x - 1.1) * T, (y0 + 1.6) * T, (x + 1.1) * T, (y1 - 1.6) * T], radius=0.5 * T,
                                fill=(44, 44, 50))
            d.rectangle([(x - 0.35) * T, (y0 + 2.2) * T, (x + 0.35) * T, (y1 - 2.2) * T], fill=(190, 176, 120))
        d.line([(x0 * T, y1 * T), ((x1 - r) * T, y1 * T)], fill=(214, 212, 222), width=max(1, T // 3))
    f.shape(socket)
    f.text(w / 2, fz(33), n, 'caps', 2.4, INK, anchor='mm')
    ribs(f, w, LOW)
    return f.image()


def side_face(light, w, h, seed, vents=False):
    f = Face(w, h, PALE, seed, light)
    f.mul(0, 0, w, 1.2, 1.07)
    if h > 20:
        ribs(f, w, h)
    if vents:
        for y in np.arange(4, w - 4, 6.5):
            f.recess(y, 6, y + 2.6, h - 18, depth=0.55, rim=0.5)
    return f.image()


class View:
    def __init__(self, yaw, pitch, scale, size, origin, distance):
        self.yaw, self.pitch = math.radians(yaw), math.radians(pitch)
        self.scale, self.size, self.origin, self.distance = scale, size, origin, distance

    def at(self, p):
        x, y, z = p[0] - WIDE / 2, p[1] - DEEP / 2, p[2]
        c, s = math.cos(self.yaw), math.sin(self.yaw)
        x, y = x * c - y * s, x * s + y * c
        c, s = math.cos(self.pitch), math.sin(self.pitch)
        depth = y * c - z * s
        up = z * c + y * s
        k = self.distance / (self.distance + depth)
        return ((self.origin[0] + x * self.scale * k) * SS, (self.origin[1] - up * self.scale * k) * SS)

    def depth(self, p):
        x, y, z = p[0] - WIDE / 2, p[1] - DEEP / 2, p[2]
        c, s = math.cos(self.yaw), math.sin(self.yaw)
        y = x * s + y * c
        return y * math.cos(self.pitch) - z * math.sin(self.pitch)

    def facing(self, n):
        """How a face with outward normal `n` points along the view: negative toward us."""
        c, s = math.cos(self.yaw), math.sin(self.yaw)
        y = n[0] * s + n[1] * c
        return y * math.cos(self.pitch) - n[2] * math.sin(self.pitch)


def hump_z(y):
    """The hump's top along the side: up the step, over the crown, down to the step again."""
    t = (y - FRONT_TOP) / (HUMP_BACK - FRONT_TOP)
    return LOW + STEP + CROWN * (1 - (2 * t - 1) ** 2)


def strip(tex, depth, ya, yb, lit):
    """The rows of a top texture (its back edge at its top) between ya and yb, lit."""
    hh = tex.size[1]
    r0 = int(round((HUMP_BACK - yb) / depth * hh))
    r1 = max(r0 + 1, int(round((HUMP_BACK - ya) / depth * hh)))
    a = np.asarray(tex.crop((0, r0, tex.size[0], r1)), float) * lit
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), 'RGB')


def plain(light, w, h, seed):
    return Face(max(w, 0.5), max(h, 0.5), PALE, seed, light, fall=0.0).image()


def faces():
    """Every face: its texture (given the light on it), its corners (top left, top right,
    bottom right, bottom left, as seen from outside) and its outward normal."""
    s0, s1 = SIDE
    out = []
    add = lambda fn, pts, n: out.append((fn, pts, n))
    # The low front half.
    add(lambda l: front_top(l), [(0, FRONT_TOP, LOW), (WIDE, FRONT_TOP, LOW), (WIDE, 0, LOW), (0, 0, LOW)], (0, 0, 1))
    # The front in pieces between the blocks, so each sorts against its neighbours.
    cuts = [0.0, BUMPS[0][0], BUMPS[0][1], BUMPS[1][0], BUMPS[1][1], WIDE]
    for x0, x1 in zip(cuts, cuts[1:]):
        add(lambda l, x0=x0, x1=x1: main_front(l).crop((int(x0 * T), 0, int(x1 * T), int(LOW * T))),
            [(x0, 0, LOW), (x1, 0, LOW), (x1, 0, 0), (x0, 0, 0)], (0, -1, 0))
    for n, (x0, x1) in enumerate(BUMPS, 1):
        y = -BUMP_OUT
        add(lambda l, n=n: bump_front(l, str(n)), [(x0, y, LOW), (x1, y, LOW), (x1, y, 0), (x0, y, 0)], (0, -1, 0))
        add(lambda l: bump_top(l), [(x0, 0, LOW), (x1, 0, LOW), (x1, y, LOW), (x0, y, LOW)], (0, 0, 1))
        add(lambda l, n=n: side_face(l, BUMP_OUT, LOW, 50 + n), [(x1, y, LOW), (x1, 0, LOW), (x1, 0, 0), (x1, y, 0)], (1, 0, 0))
        add(lambda l, n=n: side_face(l, BUMP_OUT, LOW, 60 + n), [(x0, 0, LOW), (x0, y, LOW), (x0, y, 0), (x0, 0, 0)], (-1, 0, 0))
    # The hump: a short step up, a curved top in strips, and a drop to the shelf behind.
    depth = HUMP_BACK - FRONT_TOP
    z0, z1 = hump_z(FRONT_TOP), hump_z(HUMP_BACK)
    for x0, x1, up, seed in ((0, s0, 0, 45), (s0, s1, BLOCK_UP, 46), (s1, WIDE, 0, 47)):
        add(lambda l, w=x1 - x0, h=z0 + up - LOW, sd=seed: step_front(l, w, sd, h),
            [(x0, FRONT_TOP, z0 + up), (x1, FRONT_TOP, z0 + up), (x1, FRONT_TOP, LOW), (x0, FRONT_TOP, LOW)], (0, -1, 0))
        add(lambda l, w=x1 - x0, h=z1 + up - SHELF, sd=seed + 10: wall(l, w, h, sd),
            [(x1, HUMP_BACK, z1 + up), (x0, HUMP_BACK, z1 + up), (x0, HUMP_BACK, SHELF), (x1, HUMP_BACK, SHELF)], (0, 1, 0))
    texs = {'l': top_part(1.0, s0, depth, 42), 'm': block_top(1.0), 'r': top_part(1.0, WIDE - s1, depth, 43)}
    ys = np.linspace(FRONT_TOP, HUMP_BACK, SEGS + 1)
    for ya, yb in zip(ys, ys[1:]):
        za, zb = hump_z(ya), hump_z(yb)
        k = math.hypot(yb - ya, zb - za)
        n = (0, -(zb - za) / k, (yb - ya) / k)
        for key, x0, x1, up in (('l', 0, s0, 0), ('m', s0, s1, BLOCK_UP), ('r', s1, WIDE, 0)):
            add(lambda l, key=key, ya=ya, yb=yb: strip(texs[key], depth, ya, yb, l),
                [(x0, yb, zb + up), (x1, yb, zb + up), (x1, ya, za + up), (x0, ya, za + up)], n)
        u = BLOCK_UP
        add(lambda l, w=yb - ya: plain(l, w, u, 48), [(s1, ya, za + u), (s1, yb, zb + u), (s1, yb, zb), (s1, ya, za)], (1, 0, 0))
        add(lambda l, w=yb - ya: plain(l, w, u, 49), [(s0, yb, zb + u), (s0, ya, za + u), (s0, ya, za), (s0, yb, zb)], (-1, 0, 0))
        add(lambda l, w=yb - ya, h=max(za, zb) - LOW: plain(l, w, h, 31),
            [(WIDE, ya, za), (WIDE, yb, zb), (WIDE, yb, LOW), (WIDE, ya, LOW)], (1, 0, 0))
        add(lambda l, w=yb - ya, h=max(za, zb) - LOW: plain(l, w, h, 32),
            [(0, yb, zb), (0, ya, za), (0, ya, LOW), (0, yb, LOW)], (-1, 0, 0))
    # The flat shelf behind, and the back.
    add(lambda l: rear_slope(l), [(WIDE, HUMP_BACK, SHELF), (0, HUMP_BACK, SHELF), (0, DEEP, SHELF), (WIDE, DEEP, SHELF)], (0, 0, 1))
    add(lambda l: back_face(l), [(WIDE, DEEP, SHELF), (0, DEEP, SHELF), (0, DEEP, 0), (WIDE, DEEP, 0)], (0, 1, 0))
    # The sides: one band the whole length, and the sliver beside the shelf.
    add(lambda l: side_face(l, DEEP, LOW, 30), [(WIDE, 0, LOW), (WIDE, DEEP, LOW), (WIDE, DEEP, 0), (WIDE, 0, 0)], (1, 0, 0))
    add(lambda l: side_face(l, DEEP, LOW, 40), [(0, DEEP, LOW), (0, 0, LOW), (0, 0, 0), (0, DEEP, 0)], (-1, 0, 0))
    h = SHELF - LOW
    add(lambda l: plain(l, DEEP - HUMP_BACK, h, 33), [(WIDE, HUMP_BACK, SHELF), (WIDE, DEEP, SHELF), (WIDE, DEEP, LOW), (WIDE, HUMP_BACK, LOW)], (1, 0, 0))
    add(lambda l: plain(l, DEEP - HUMP_BACK, h, 34), [(0, DEEP, SHELF), (0, HUMP_BACK, SHELF), (0, HUMP_BACK, LOW), (0, DEEP, LOW)], (-1, 0, 0))
    return out


def paint(view, light, drop):
    w, h = view.size
    img = Image.new('RGBA', (w * SS, h * SS), (0, 0, 0, 0))
    L = np.array(light, float)
    L /= np.linalg.norm(L)
    drawn = []
    for fn, pts, n in faces():
        if view.facing(n) >= -1e-6:
            continue
        lit = 0.7 + 0.35 * max(0.0, float(np.dot(np.array(n, float), L)))
        depth = sum(view.depth(p) for p in pts) / 4
        drawn.append((depth, fn, pts, lit))
    for depth, fn, pts, lit in sorted(drawn, key=lambda d: -d[0]):
        warp(img, fn(lit), [view.at(p) for p in pts])
    img = img.resize((w, h), Image.Resampling.LANCZOS)
    a = img.split()[3]
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 120), (0, drop), a)
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


def front_view():
    # From the front and well above: the SNES shows its face on its top.
    return paint(View(0, 34, 2.6, (800, 640), (400, 400), 1600), (0.3, -0.6, 1.0), 6)


def shelf_view():
    # As it stands on the shelf picker's cabinet: all three consoles from the same height.
    return paint(View(0, 16, 2.6, (800, 640), (400, 440), 1600), (0.3, -0.6, 1.0), 6)


def angle_view():
    # From the front right and above, as the reference photographs sit.
    return paint(View(-30, 30, 2.4, (900, 720), (450, 470), 1300), (0.5, -0.6, 1.0), 9)


def back_view():
    # From behind and above, as the user's photographs of the back sit.
    return paint(View(180, 28, 2.6, (800, 640), (400, 430), 1600), (-0.3, 0.6, 1.0), 6)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    shelf_view().save(out / 'snes_shelf.png')
    front_view().save(out / 'snes_front.png')
    angle_view().save(out / 'snes_angle.png')
    back_view().save(out / 'snes_back.png')
    print(f'snes_shelf.png, snes_front.png, snes_angle.png and snes_back.png in {out}')


if __name__ == '__main__':
    main()
