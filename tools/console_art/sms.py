#!/usr/bin/env python3
"""Draw the whole Master System (the first model), after nes.py, for the shelf picker.

    tools/console_art/sms.py [--out DIR]

Writes assets/consoles/sms_shelf.png (for the shelf picker) and sms_front.png (from the
front and well above), after the user's reference photographs (2026-12-24).

The console is a low pyramid with its top cut off: a wall at the front, a black strip
sloping up from it, then the long top sloping up to a ridge, with a slope down on either
side. Its shape is one that fits both photographs at once, 365 mm across, and what's on
each face was measured with the photographs laid flat on it. Where the maker's name was,
it says slotPlus.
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
Face, T = nes.Face, nes.T

NAME, NAME_FONT, NAME_MM = 'slotPlus', 'name', 5.7
INTER = '/usr/share/fonts/opentype/inter/Inter-'
nes.FONTS['name'] = [INTER + 'BlackItalic.otf', INTER + 'ExtraBoldItalic.otf']
nes.FONTS['small'] = [INTER + 'Medium.otf', INTER + 'SemiBold.otf']
nes.FONTS['serif'] = [str(HERE / 'fonts' / 'Besley-SemiBold.ttf')]

# The case, in millimetres: x across, y front to back, z up.
WIDE, DEEP = 365.0, 174.0
nes.WIDE, nes.DEEP = WIDE, DEEP
WALL = (8.0, 29.0)       # the front wall, over the base tucked in under it
STRIP = (26.3, 36.2)     # the black strip's back edge: how far back, how high
RIDGE = (109.8, 58.9)    # the ridge at the top of the long slope
RIDGE_IN = 50.0          # and how far in from either side it ends
BACK = (141.9, 57.7)     # the back edge of the flat top
SIDE_BACK = (173.8, 30.6)  # the back end of a side's lower edge
STRIP_H = math.hypot(STRIP[0], STRIP[1] - WALL[1])
MAIN_H = math.hypot(RIDGE[0] - STRIP[0], RIDGE[1] - STRIP[1])
TOP_H = BACK[0] - RIDGE[0]

LABEL = (186.0, 304.6)   # the red label and the cartridge bay above it, across
CARD = (236.5, 295.0)    # the card slot, across
CARD_BACK = 20.0         # how far in it goes
CARD_FLOOR = WALL[1] - 15.5
POWER = (28.0, 57.0)     # the power button, across
POWER_OUT = 5.0

BODY = (58, 58, 63)
GLOSS = (27, 27, 31)
GREY = (76, 76, 82)
RED = (208, 46, 42)
WHITE = (232, 232, 234)
GREEN = (52, 190, 92)

SS = 3


def px(*pts):
    return [(x * T, y * T) for x, y in pts]


def outline(d, pts, colour, mm):
    d.line(px(*pts, pts[0], pts[1]), fill=colour, width=max(1, round(mm * T)), joint='curve')


def arrow(d, tail, tip, colour=WHITE):
    d.line(px(tail, tip), fill=colour, width=round(0.35 * T))
    a = math.atan2(tip[1] - tail[1], tip[0] - tail[0])
    back = [(tip[0] - 1.7 * math.cos(a + s), tip[1] - 1.7 * math.sin(a + s)) for s in (0.42, -0.42)]
    d.polygon(px(tip, *back), fill=colour)


def leaning(x0, y0, x1, y1, lean):
    """A box whose sides lean right toward the top, as the label's do."""
    return [(x0 + lean, y0), (x1, y0), (x1 - lean, y1), (x0, y1)]


def key(f, x0, x1, y0=14.6, y1=23.6):
    """RESET or PAUSE: a wide key standing up out of the panel."""
    f.fill(x0 - 0.6, y0 - 0.4, x1 + 1.4, y1 + 0.6, (8, 8, 10), grainy=False)
    f.fill(x0, y0, x1, y0 + 4.6, BODY, 1.25)
    f.fill(x0, y0 + 4.6, x1, y1, BODY, 0.72)
    f.mul(x0, y0 + 4.3, x1, y0 + 4.8, 1.7)
    f.mul(x0, y0, x1, y0 + 0.4, 1.25)


def label(f):
    """The red label: the cartridge's name, the two keys and the way it all joins up."""
    x0, x1 = LABEL
    f.fill(x0 - 0.8, 0.8, x1 + 0.8, 83.6, (30, 30, 33), grainy=False)
    f.fill(x0, 1.8, x1, 83.0, RED, 1.0)
    f.mul(x0, 82.5, x1, 83.0, 1.25)
    f.fill(x0, 12.3, x1, 27.5, (22, 25, 31), grainy=False)
    f.text(225.2, 9.2, 'CARTRIDGE INPUT', 'small', 3.4, WHITE, spacing=0.05)
    f.text(222.4, 22.0, 'RESET', 'small', 3.4, WHITE, spacing=0.1)
    f.text(257.8, 21.6, 'PAUSE', 'small', 3.4, WHITE, spacing=0.1)

    def lines(d):
        for k in range(8):
            y = 5.6 + k * 0.52
            d.line(px((260.4 - 0.22 * (k + 1), y), (260.4 + 0.22 * (k + 1), y)), fill=WHITE, width=max(1, T // 5))
        outline(d, [(187.8, 15.6), (244.6, 15.6), (243.0, 25.4), (187.8, 25.4)], WHITE, 0.35)
        outline(d, [(246.8, 15.6), (302.5, 15.6), (302.5, 25.0), (245.4, 25.0)], WHITE, 0.35)
        # Where a cartridge and a card come in.
        d.line(px((203, 38.6), (200.1, 38.6), (197.7, 52.8), (207, 52.8)), fill=WHITE, width=round(0.35 * T), joint='curve')
        d.line(px((218, 66.9), (199.4, 66.9), (201.9, 52.8)), fill=WHITE, width=round(0.35 * T), joint='curve')
        arrow(d, (203, 52.8), (207.8, 52.8))
        d.polygon(px(*leaning(202.0, 36.3, 222.3, 40.6, 0.7)), fill=WHITE)
        d.polygon(px(*leaning(217.1, 64.7, 237.6, 69.0, 0.7)), fill=WHITE)
        for box in (leaning(233.7, 36.0, 256.4, 44.2, 1.4), leaning(245.5, 60.6, 268.2, 68.8, 1.4)):
            outline(d, box, WHITE, 0.35)
        arrow(d, (246.0, 44.4), (244.7, 52.2))
        arrow(d, (257.4, 60.4), (258.8, 52.8))
        arrow(d, (241.0, 52.5), (270.2, 52.5))
        d.polygon(px((209.6, 43.8), (242.6, 52.5), (206.2, 62.6)), fill=WHITE)
        d.polygon(px((210.6, 45.4), (238.6, 52.5), (207.7, 61.0)), fill=(18, 20, 24))
        d.polygon(px((224.0, 50.4), (232.3, 52.4), (223.3, 54.8)), fill=GREEN)
        d.polygon(px(*leaning(269.2, 46.6, 293.4, 57.8, 1.9)), fill=WHITE)
        d.polygon(px(*leaning(270.4, 47.7, 291.9, 56.7, 1.6)), fill=(18, 20, 24))
        for k in range(48):
            x = 188.2 + k * 2.32
            d.polygon(px((x + 3.4, 74.2), (x + 4.5, 74.2), (x + 1.2, 78.3), (x + 0.1, 78.3)), fill=(64, 14, 16))
    f.shape(lines)
    key(f, 191.0, 211.0)
    key(f, 278.0, 298.0)
    dark = (60, 40, 50)
    for x, y, word, mm, colour in ((212.2, 38.6, 'CARTRIDGE', 2.3, dark), (226.8, 66.9, 'CARD', 2.3, dark),
                                   (244.8, 40.2, 'CONTROL 1', 2.5, WHITE), (256.8, 64.8, 'CONTROL 2', 2.5, WHITE),
                                   (216.2, 52.8, 'POWER ON', 2.5, WHITE), (281.2, 52.2, 'TV SYSTEM', 2.6, WHITE)):
        f.text(x, y, word, 'small', mm, colour, anchor='mm')


def main_face(light):
    """The long slope, its ridge at the texture's top, to be cut to its shape."""
    f = Face(WIDE, MAIN_H, BODY, 71, light, fall=0.1)
    f.text(48.8, 21.8, NAME, NAME_FONT, NAME_MM, WHITE)
    f.text(74.4, 21.8, 'MASTER SYSTEM/Power Base', 'serif', 5.5, WHITE, spacing=-0.07)
    label(f)
    f.mul(0, 0, WIDE, 0.6, 1.3)
    f.mul(0, MAIN_H - 0.7, WIDE, MAIN_H, 1.3)
    return f.image()


def top_face(light):
    """The flat top behind the ridge, with the cartridge bay and its silver flap."""
    w = WIDE - 2 * RIDGE_IN
    f = Face(w, TOP_H, BODY, 72, light, fall=0.0)
    x0, x1 = (x - RIDGE_IN for x in LABEL)
    f.groove(x0, 0, x0, TOP_H)
    f.groove(x1, 0, x1, TOP_H)
    f.mul(x0, 4.0, x1, 5.0, 0.55)
    f.fill(x0 + 2.4, 7.4, x1 - 2, TOP_H, GLOSS, 1.0)
    f.fill(x0 + 11, 7.6, x1 - 10, 16.2, (134, 135, 140), 1.0)
    f.mul(x0 + 11, 7.6, x1 - 10, 9.6, 1.15)
    for k in range(24):
        f.mul(x0 + 11 + k * 4, 7.6, min(x0 + 15 + k * 4, x1 - 10), 16.2, 1.08 - 0.3 * abs(k / 23 - 0.35))
    f.mul(x0 + 2.4, 20, x1 - 2, TOP_H, 1.7)
    for x in (x0 + 19, x1 - 14):
        f.groove(x, 20, x, TOP_H, w=0.3)
    f.mul(0, 0, w, 0.8, 1.15)
    f.mul(0, TOP_H - 0.5, w, TOP_H, 0.8)
    return f.image()


def side_slope(light):
    """The slope at the left, from its lower edge at the texture's left: vents cut into that."""
    f = Face(60, 130, BODY, 73, light, fall=-0.12)
    for y in np.arange(7, 108, 3.1):
        f.mul(0, y, 1.6, y + 1.5, 0.25)
    f.mul(59.2, 0, 60, 130, 1.12)
    return f.image()


def strip_face(light):
    """The glossy black strip along the front, with its red line."""
    f = Face(WIDE, STRIP_H, GLOSS, 74, light, fall=0.1)
    f.fill(0, 1.6, WIDE, 2.9, (196, 48, 44), grainy=False)
    f.fill(0, 23.2, WIDE, STRIP_H, BODY, 0.95)
    f.mul(0, 23.0, WIDE, 23.4, 1.5)
    f.mul(0, STRIP_H - 0.6, WIDE, STRIP_H, 1.45)

    def boxes(d):
        d.polygon(px((27.6, 14.0), (58.2, 14.0), (57.6, 19.6), (27.0, 19.6)), fill=WHITE)
        d.polygon(px((28.2, 14.6), (57.6, 14.6), (57.0, 19.0), (27.6, 19.0)), fill=RED)
        for x0, x1 in ((149.8, 181.0), (182.8, 214.0), (307.2, 338.2)):
            outline(d, [(x0, 14.1), (x1, 14.1), (x1, 19.5), (x0, 19.5)], WHITE, 0.45)
        for x in (42.6, 165.8, 198.2):
            d.polygon(px((x - 0.9, 20.5), (x + 0.9, 20.5), (x, 22.4)), fill=WHITE)
        for k in range(7):
            x = 301.4 + k * 0.66
            d.line(px((x, 16.8 - 0.31 * (k + 0.5)), (x, 16.8 + 0.31 * (k + 0.5))), fill=WHITE, width=max(1, T // 4))
    f.shape(boxes)
    for x, word in ((42.6, 'POWER'), (165.4, 'CONTROL  1'), (198.4, 'CONTROL  2'), (322.7, 'CARD   INPUT')):
        f.text(x, 16.85, word, 'small', 3.5, WHITE, anchor='mm')
    return f.image()


def wall_face(light):
    """The front wall, with the two sockets for controllers in their shallow bay."""
    h = WALL[1] - WALL[0]
    f = Face(WIDE, h, GREY, 75, light, fall=0.2)
    f.mul(0, 0, WIDE, 0.7, 1.2)
    f.recess(150.4, 1.2, 213.6, 15.4, depth=0.93, rim=0.5)

    def sockets(d):
        for cx in (165.6, 198.0):
            hood = [(cx - 9.0, 3.4), (cx + 9.0, 3.4), (cx + 7.4, 13.4), (cx - 7.4, 13.4)]
            d.polygon(px(*hood), fill=(13, 13, 15))
            d.line(px(*hood, hood[0]), fill=(44, 44, 48), width=round(0.5 * T))
            d.polygon(px((cx - 6.6, 5.0), (cx + 6.6, 5.0), (cx + 5.4, 11.4), (cx - 5.4, 11.4)), fill=(30, 30, 33))
            for row, count in ((6.8, 5), (9.6, 4)):
                for k in range(count):
                    x = cx + (k - (count - 1) / 2) * 2.4
                    d.ellipse([(x - 0.55) * T, (row - 0.55) * T, (x + 0.55) * T, (row + 0.55) * T], fill=(196, 194, 184))
    f.shape(sockets)
    f.mul(0, h - 0.8, WIDE, h, 0.7)
    return f.image()


def base_face(light):
    return Face(WIDE - 12, WALL[0], (46, 46, 50), 76, light, fall=0.5).image()


def plain(w, h, colour, light, seed=77, fall=0.0):
    f = Face(w, h, colour, seed, light, fall=fall)
    f.mul(0, 0, w, 0.5, 1.25)
    return f.image()


def faces():
    """Every face that shows from the front, farthest first: its texture, its corners (top
    left, top right, bottom right, bottom left) and the shape it's cut to, if another."""
    (sy, sz), (ry, rz), (by, bz), (ey, ez) = STRIP, RIDGE, BACK, SIDE_BACK
    foot, top = WALL
    out = [(top_face(1.32), [(RIDGE_IN, by, bz), (WIDE - RIDGE_IN, by, bz), (WIDE - RIDGE_IN, ry, rz), (RIDGE_IN, ry, rz)], None)]
    slope = side_slope(1.75)
    left = [(1.8, ey, ez), (RIDGE_IN, by, bz), (RIDGE_IN, ry, rz), (0.9, sy, sz)]
    out.append((slope, left, None))
    flip = [(WIDE - x, y, z) for x, y, z in left]
    out.append((slope.transpose(Image.Transpose.FLIP_LEFT_RIGHT), [flip[1], flip[0], flip[3], flip[2]], None))
    out.append((main_face(1.0), [(0, ry, rz), (WIDE, ry, rz), (WIDE, sy, sz), (0, sy, sz)],
                [(RIDGE_IN, ry, rz), (WIDE - RIDGE_IN, ry, rz), (WIDE - 0.9, sy, sz), (0.9, sy, sz)]))
    out.append((strip_face(1.0), [(0, sy, sz), (WIDE, sy, sz), (WIDE, 0, top), (0, 0, top)],
                [(0.9, sy, sz), (WIDE - 0.9, sy, sz), (WIDE, 0, top), (0, 0, top)]))
    out.append((base_face(0.8), [(6, 3, foot), (WIDE - 6, 3, foot), (WIDE - 14, 9, 0), (14, 9, 0)], None))
    out.append((wall_face(1.0), [(0, 0, top), (WIDE, 0, top), (WIDE, 0, foot), (0, 0, foot)], None))
    # The card slot, cut into the strip and the wall: its back, its floor and its right side.
    x0, x1 = CARD
    lip = top + (sz - top) * CARD_BACK / sy
    back = Face(x1 - x0, lip - CARD_FLOOR, BODY, 78, 0.86, fall=-0.3)
    h = lip - CARD_FLOOR
    back.mul(0, 0, x1 - x0, 0.5, 1.5)
    back.fill(0, h - 2.4, x1 - x0, h, (6, 6, 7), grainy=False)
    back.fill(4, h - 1.0, x1 - x0 - 8, h - 0.5, (40, 78, 56), grainy=False)
    out.append((back.image(), [(x0, CARD_BACK, lip), (x1, CARD_BACK, lip), (x1, CARD_BACK, CARD_FLOOR), (x0, CARD_BACK, CARD_FLOOR)], None))
    out.append((plain(x1 - x0, CARD_BACK, GLOSS, 1.35, fall=-0.3),
                [(x0, CARD_BACK, CARD_FLOOR), (x1, CARD_BACK, CARD_FLOOR), (x1, 0, CARD_FLOOR), (x0, 0, CARD_FLOOR)], None))
    out.append((plain(CARD_BACK, h, GLOSS, 1.15),
                [(x1, CARD_BACK, lip), (x1, 0, top), (x1, 0, CARD_FLOOR), (x1, CARD_BACK, CARD_FLOOR)], None))
    # The power button, standing out from the wall down to the base's foot.
    p0, p1, up, down, o = POWER[0], POWER[1], top - 3.0, foot + 0.5, -POWER_OUT
    out.append((plain(p1 - p0, POWER_OUT, GLOSS, 1.2), [(p0, 0, up), (p1, 0, up), (p1, o, up), (p0, o, up)], None))
    out.append((plain(POWER_OUT, up - down, GLOSS, 0.8), [(p1, o, up), (p1, 0, up), (p1, 0, down), (p1, o, down)], None))
    out.append((plain(p1 - p0, up - down, GREY, 0.96, fall=0.25), [(p0, o, up), (p1, o, up), (p1, o, down), (p0, o, down)], None))
    return out


def paint(view, drop):
    nes.SS = SS
    w, h = view.size
    img = Image.new('RGBA', (w * SS, h * SS), (0, 0, 0, 0))
    for texture, corners, cut in faces():
        at = [view.at(p) for p in corners]
        # Its back is to us: the corners run the other way round.
        turn = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(at, at[1:] + at[:1]))
        if turn <= 0:
            continue
        layer = Image.new('RGBA', img.size, (0, 0, 0, 0))
        nes.warp(layer, texture, at)
        if cut:
            mask = Image.new('L', img.size, 0)
            ImageDraw.Draw(mask).polygon([view.at(p) for p in cut], fill=255)
            layer = Image.composite(layer, Image.new('RGBA', img.size, (0, 0, 0, 0)), mask)
        img.alpha_composite(layer)
    img = img.resize((w, h), Image.Resampling.LANCZOS)
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 120), (0, drop), img.split()[3])
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


def shelf_view():
    # As it stands on the shelf picker's cabinet: every console from the same height.
    return paint(nes.View(0, 16, 2.05, (800, 640), (400, 440), 1600), 6)


def front_view():
    return paint(nes.View(0, 34, 2.05, (800, 640), (400, 400), 1600), 6)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(nes.ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    shelf_view().save(out / 'sms_shelf.png')
    front_view().save(out / 'sms_front.png')
    print(f'sms_shelf.png and sms_front.png in {out}')


if __name__ == '__main__':
    main()
