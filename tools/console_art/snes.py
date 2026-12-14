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
the grey eject lever standing in its channel between them; a slope (slotPlus and the
tag line, where the maker's name was) up to the cartridge slot's block, the slot a thin
line between two flaps; the shoulders either side of it, lower; the high back. Each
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
LOW, SHOULDER, HIGH = 50.0, 64.0, 72.0
FRONT_TOP = 103.0        # the low front half's top, front to back
SLOPE_TOP = 131.0        # where the slope with the name meets the slot's block
PLATEAU = 179.0          # where the high back begins
SIDE = (29.0, 171.0)     # the shoulders end and the middle begins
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


def slope_middle(light):
    """The slope between the low front and the slot's block, with slotPlus and the tag line."""
    h = math.hypot(SLOPE_TOP - FRONT_TOP, HIGH - LOW)
    w = SIDE[1] - SIDE[0]
    f = Face(w, h, PALE, 12, light, fall=0.08)
    edges(f, w, h)
    f.text(7, h * 0.66, 'slotPlus', 'italic', 10.0, INK)
    f.text(7.6, h * 0.66 + 4.2, TAG_LINE, 'italic_caps', 2.7, INK, spacing=0.6)
    return f.image()


def slope_shoulder(light, seed):
    h = math.hypot(SLOPE_TOP - FRONT_TOP, SHOULDER - LOW)
    f = Face(SIDE[0], h, PALE, seed, light, fall=0.08)
    edges(f, SIDE[0], h)
    return f.image()


def slot_block(light):
    """The slot's block between the shoulders: two flaps, the slot a thin line between them."""
    d = PLATEAU - SLOPE_TOP
    w = SIDE[1] - SIDE[0]
    f = Face(w, d, PALE, 13, light, fall=-0.04)
    fy = lambda y: PLATEAU - y
    f.mul(0, fy(SLOT_LINE), w, d, 0.96)
    f.fill(0, fy(SLOT_LINE) - 0.5, w, fy(SLOT_LINE) + 0.9, (44, 42, 50), grainy=False)
    f.mul(0, fy(SLOT_LINE) + 0.9, w, fy(SLOT_LINE) + 1.4, 1.12)
    for x in FLAP_SEAMS:
        f.groove(x - SIDE[0], fy(SLOT_LINE) + 1, x - SIDE[0], d, w=0.3)
    f.mul(0, d - 1.0, w, d, 1.08)
    f.mul(0, 0, 0.8, d, 0.8)
    f.mul(w - 0.8, 0, w, d, 1.06)
    return f.image()


def shoulder_top(light, seed):
    d = PLATEAU - SLOPE_TOP
    f = Face(SIDE[0], d, PALE, seed, light, fall=-0.04)
    f.mul(0, d - 1.0, SIDE[0], d, 1.06)
    return f.image()


def plateau(light):
    d = DEEP - PLATEAU
    f = Face(WIDE, d, PALE, 14, light, fall=-0.04)
    f.mul(0, d - 1.4, WIDE, d, 1.07)
    f.mul(0, 0, WIDE, 1.2, 0.9)
    f.mul(0, 0, 1.2, d, 0.94)
    f.mul(WIDE - 1.2, 0, WIDE, d, 0.92)
    return f.image()


def riser(light, w, h, seed):
    """A small upright face where one level steps up to the next."""
    f = Face(w, h, PALE, seed, light * 0.9, fall=0.1)
    edges(f, w, h)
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
        x0, x1, y0, y1 = 6.0, w - 6.0, fz(27.5), fz(17.0)
        d.rounded_rectangle([(x0 - 0.8) * T, (y0 - 0.8) * T, (x1 + 0.8) * T, (y1 + 0.8) * T], radius=2.6 * T,
                            fill=(120, 118, 130))
        d.rounded_rectangle([x0 * T, y0 * T, x1 * T, y1 * T], radius=2.2 * T, fill=DARK)
        d.rounded_rectangle([(x0 + 2.2) * T, (y0 + 2.0) * T, (x1 - 2.2) * T, (y1 - 2.0) * T], radius=1.2 * T,
                            fill=(20, 20, 24))
        for k in range(7):
            x = x0 + 8 + k * (x1 - x0 - 16) / 6
            d.rectangle([(x - 1.0) * T, (y0 + 3.4) * T, (x + 1.0) * T, (y1 - 3.4) * T], fill=(48, 48, 54))
            d.rectangle([(x - 0.35) * T, (y0 + 3.8) * T, (x + 0.35) * T, (y1 - 3.8) * T], fill=(170, 160, 120))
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
    if right:
        # The right side, in four parts along its stepped top.
        warp(img, side_face(ls, FRONT_TOP, LOW, 30), q((WIDE, 0, LOW), (WIDE, FRONT_TOP, LOW), (WIDE, FRONT_TOP, 0), (WIDE, 0, 0)))
        warp(img, side_face(ls, SLOPE_TOP - FRONT_TOP, LOW, 31), q((WIDE, FRONT_TOP, LOW), (WIDE, SLOPE_TOP, SHOULDER), (WIDE, SLOPE_TOP, 0), (WIDE, FRONT_TOP, 0)))
        warp(img, side_face(ls, PLATEAU - SLOPE_TOP, SHOULDER, 32), q((WIDE, SLOPE_TOP, SHOULDER), (WIDE, PLATEAU, SHOULDER), (WIDE, PLATEAU, 0), (WIDE, SLOPE_TOP, 0)))
        warp(img, side_face(ls, DEEP - PLATEAU, HIGH, 33, vents=True), q((WIDE, PLATEAU, HIGH), (WIDE, DEEP, HIGH), (WIDE, DEEP, 0), (WIDE, PLATEAU, 0)))
    warp(img, plateau(lt), q((0, DEEP, HIGH), (WIDE, DEEP, HIGH), (WIDE, PLATEAU, HIGH), (0, PLATEAU, HIGH)))
    for x0, x1, seed in ((0, s0, 40), (s1, WIDE, 41)):
        warp(img, riser(lf, x1 - x0, HIGH - SHOULDER, seed), q((x0, PLATEAU, HIGH), (x1, PLATEAU, HIGH), (x1, PLATEAU, SHOULDER), (x0, PLATEAU, SHOULDER)))
        warp(img, shoulder_top(lt, seed + 2), q((x0, PLATEAU, SHOULDER), (x1, PLATEAU, SHOULDER), (x1, SLOPE_TOP, SHOULDER), (x0, SLOPE_TOP, SHOULDER)))
    warp(img, slot_block(lt), q((s0, PLATEAU, HIGH), (s1, PLATEAU, HIGH), (s1, SLOPE_TOP, HIGH), (s0, SLOPE_TOP, HIGH)))
    if right:
        warp(img, riser(ls, PLATEAU - SLOPE_TOP, HIGH - SHOULDER, 44), q((s1, SLOPE_TOP, HIGH), (s1, PLATEAU, HIGH), (s1, PLATEAU, SHOULDER), (s1, SLOPE_TOP, SHOULDER)))
    for x0, x1, seed in ((0, s0, 45), (s1, WIDE, 46)):
        warp(img, slope_shoulder(lf, seed), q((x0, SLOPE_TOP, SHOULDER), (x1, SLOPE_TOP, SHOULDER), (x1, FRONT_TOP, LOW), (x0, FRONT_TOP, LOW)))
    warp(img, slope_middle(lf), q((s0, SLOPE_TOP, HIGH), (s1, SLOPE_TOP, HIGH), (s1, FRONT_TOP, LOW), (s0, FRONT_TOP, LOW)))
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
