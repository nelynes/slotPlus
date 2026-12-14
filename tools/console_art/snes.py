#!/usr/bin/env python3
"""Draw the whole US SNES, beside the NES (tools/console_art/nes.py), for the shelf picker to
come (roadmap idea 30).

    tools/console_art/snes.py [--out DIR]

Writes assets/consoles/snes_front.png (from the front and above) and snes_angle.png (from
the front right and above), after the user's reference photographs (2026-12-13). Nothing in
slot uses them yet.

The console is boxes in millimetres, each face painted flat and set in perspective with
nes.py's tools. Measured from the user's straight-down photograph: the low front half with
the big purple POWER and RESET sliders on the two blocks that stand out at the front,
the grey eject lever standing in its channel between them. The back half rises straight
up from it, its top sunk in a channel across the middle where the cartridge goes: slotPlus
and the tag line at the channel's front (where the maker's name was), then the two flaps
with the slot a thin line between them. Each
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
LOW, HIGH = 50.0, 72.0
FRONT_TOP = 103.0        # the low front half's top, front to back; the back half rises
                         # straight up from here
CHANNEL_BACK = 179.0     # the back of the channel the cartridge goes into
CHANNEL_DEEP = 4.0       # how far its floor is below the top
SIDE = (29.0, 171.0)     # the channel, across
BUMPS = ((29.0, 83.0), (117.0, 171.0))  # the blocks under POWER and RESET, across
BUMP_OUT = 5.0           # how far they stand out at the front
EJECT = (83.0, 117.0)    # the eject lever's channel between them
SLOT_LINE = 152.0        # the cartridge slot, a thin line between its two flaps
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


def channel_floor(light):
    """The channel's floor: slotPlus and the tag line at its front, then the two flaps with
    the slot a thin line between them."""
    d = CHANNEL_BACK - FRONT_TOP
    w = SIDE[1] - SIDE[0]
    f = Face(w, d, PALE, 13, light * 0.96, fall=-0.04)
    fy = lambda y: CHANNEL_BACK - y
    f.text(7, fy(FRONT_TOP + 11), 'slotPlus', 'italic', 10.0, INK)
    f.text(7.6, fy(FRONT_TOP + 6.6), TAG_LINE, 'italic_caps', 2.7, INK, spacing=0.6)
    # The front flap's edge, the slot, and the back flap.
    f.groove(0, fy(FRONT_TOP + 22), w, fy(FRONT_TOP + 22), w=0.5)
    f.mul(0, fy(SLOT_LINE), w, fy(FRONT_TOP + 22), 1.02)
    f.fill(0, fy(SLOT_LINE) - 0.5, w, fy(SLOT_LINE) + 0.9, (44, 42, 50), grainy=False)
    f.mul(0, fy(SLOT_LINE) + 0.9, w, fy(SLOT_LINE) + 1.4, 1.12)
    for x in FLAP_SEAMS:
        f.groove(x - SIDE[0], fy(SLOT_LINE) + 1, x - SIDE[0], fy(FRONT_TOP + 22), w=0.3)
    # In shadow under the walls at the back and the left.
    f.mul(0, 0, w, 2.5, 0.8)
    f.mul(0, 0, 2.0, d, 0.86)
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


def step_front(light, w, seed):
    """The back half's front, rising straight up from the low half."""
    h = HIGH - LOW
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


def paint(view, lights, drop):
    lt, lf, ls = lights
    w, h = view.size
    img = Image.new('RGBA', (w * SS, h * SS), (0, 0, 0, 0))
    q = lambda *pts: [view.at(p) for p in pts]
    s0, s1 = SIDE
    right = view.yaw < -1e-3
    c = HIGH - CHANNEL_DEEP
    if right:
        # The right side: low along the front half, then up to the full height.
        warp(img, side_face(ls, FRONT_TOP, LOW, 30), q((WIDE, 0, LOW), (WIDE, FRONT_TOP, LOW), (WIDE, FRONT_TOP, 0), (WIDE, 0, 0)))
        warp(img, side_face(ls, DEEP - FRONT_TOP, HIGH, 33, vents=True), q((WIDE, FRONT_TOP, HIGH), (WIDE, DEEP, HIGH), (WIDE, DEEP, 0), (WIDE, FRONT_TOP, 0)))
    # The channel: its floor, its back wall, and the wall on the side the view sees.
    warp(img, channel_floor(lt), q((s0, CHANNEL_BACK, c), (s1, CHANNEL_BACK, c), (s1, FRONT_TOP, c), (s0, FRONT_TOP, c)))
    warp(img, wall(lf, s1 - s0, CHANNEL_DEEP, 40, 0.92), q((s0, CHANNEL_BACK, HIGH), (s1, CHANNEL_BACK, HIGH), (s1, CHANNEL_BACK, c), (s0, CHANNEL_BACK, c)))
    if right:
        warp(img, wall(ls, CHANNEL_BACK - FRONT_TOP, CHANNEL_DEEP, 41, 1.1), q((s0, FRONT_TOP, HIGH), (s0, CHANNEL_BACK, HIGH), (s0, CHANNEL_BACK, c), (s0, FRONT_TOP, c)))
    # The top round the channel, and behind it.
    for x0, x1, seed in ((0, s0, 42), (s1, WIDE, 43)):
        warp(img, top_part(lt, x1 - x0, CHANNEL_BACK - FRONT_TOP, seed), q((x0, CHANNEL_BACK, HIGH), (x1, CHANNEL_BACK, HIGH), (x1, FRONT_TOP, HIGH), (x0, FRONT_TOP, HIGH)))
    warp(img, top_part(lt, WIDE, DEEP - CHANNEL_BACK, 44, back=True), q((0, DEEP, HIGH), (WIDE, DEEP, HIGH), (WIDE, CHANNEL_BACK, HIGH), (0, CHANNEL_BACK, HIGH)))
    # The back half's front, straight up from the low half: full height either side, up
    # to the channel's floor in the middle.
    for x0, x1, top, seed in ((0, s0, HIGH, 45), (s0, s1, c, 46), (s1, WIDE, HIGH, 47)):
        warp(img, step_front(lf, x1 - x0, seed), q((x0, FRONT_TOP, top), (x1, FRONT_TOP, top), (x1, FRONT_TOP, LOW), (x0, FRONT_TOP, LOW)))
    warp(img, front_top(lt), q((0, FRONT_TOP, LOW), (WIDE, FRONT_TOP, LOW), (WIDE, 0, LOW), (0, 0, LOW)))
    warp(img, main_front(lf), q((0, 0, LOW), (WIDE, 0, LOW), (WIDE, 0, 0), (0, 0, 0)))
    for n, (x0, x1) in enumerate(BUMPS, 1):
        y = -BUMP_OUT
        if right:
            warp(img, side_face(ls, BUMP_OUT, LOW, 50 + n), q((x1, y, LOW), (x1, 0, LOW), (x1, 0, 0), (x1, y, 0)))
        warp(img, bump_front(lf, str(n)), q((x0, y, LOW), (x1, y, LOW), (x1, y, 0), (x0, y, 0)))
        warp(img, bump_top(lt), q((x0, 0, LOW), (x1, 0, LOW), (x1, y, LOW), (x0, y, LOW)))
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
    return paint(View(0, 34, 2.6, (800, 640), (400, 400), 1600), (1.05, 0.9, 0.8), 6)


def angle_view():
    # From the front right and above, as the reference photographs sit.
    return paint(View(-30, 30, 2.4, (900, 720), (450, 470), 1300), (1.05, 0.9, 0.76), 9)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    front_view().save(out / 'snes_front.png')
    angle_view().save(out / 'snes_angle.png')
    print(f'snes_front.png and snes_angle.png in {out}')


if __name__ == '__main__':
    main()
