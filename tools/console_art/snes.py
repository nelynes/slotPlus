#!/usr/bin/env python3
"""Draw the whole US SNES, beside the NES (tools/console_art/nes.py), for the shelf picker to
come (roadmap idea 30).

    tools/console_art/snes.py [--out DIR]

Writes assets/consoles/snes_front.png (from the front and above) and snes_angle.png (from
the front right and above), after the user's reference photographs (2026-12-13). Nothing in
slot uses them yet.

The console is boxes in millimetres, each face painted flat and set in perspective with
nes.py's tools. The front half is low, with POWER and RESET in purple either side of the
grey eject lever's channel; a step rises across the middle to the high back half, which
holds the cartridge slot's flaps. Where the maker's name was, the step says slotPlus over
the tag line, and the two controller sockets sit low in the front.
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

# The case, in millimetres: x across, y front to back, z up.
WIDE, DEEP = 200.0, 242.0
LOW, HIGH = 52.0, 70.0   # the front half's top, and the back half's
STEP = (112.0, 128.0)    # the rise between them, front to back
TRAY = (44.0, 156.0)     # POWER, the eject channel and RESET, across
EJECT = (94.0, 106.0)    # the eject lever's channel
SLOT = (56.0, 144.0)     # the cartridge slot's flaps, across
SLOT_Y = (150.0, 214.0)  # and front to back

PALE = (198, 196, 208)
GREY = (150, 148, 160)
PURPLE = (102, 84, 172)
INK = (92, 90, 104)
DARK = (54, 52, 60)


def low_top(light):
    """The front half's top, its front edge at the texture's foot."""
    y1 = STEP[0]
    f = Face(WIDE, y1, PALE, 11, light, fall=-0.05)
    fy = lambda y: y1 - y
    t0, t1 = TRAY
    e0, e1 = EJECT
    # The tray between the side ridges, a little low, with its seams.
    f.mul(t0, 0, t1, y1, 0.97)
    f.groove(t0, 0, t0, y1)
    f.groove(t1, 0, t1, y1)
    # The eject lever's channel from the step to the front, and the lever at its back.
    f.recess(e0, 0, e1, y1, depth=0.78, rim=0.6)
    f.fill(e0 + 1, fy(y1 - 2), e1 - 1, fy(y1 - 30), GREY, 1.0)
    f.raised(e0 + 1, fy(y1 - 2), e1 - 1, fy(y1 - 30), lift=1.0, rim=0.6)
    f.text((e0 + e1) / 2, fy(8), 'EJECT', 'caps', 2.4, INK, anchor='mm')
    # POWER and RESET: purple, near the step, each in its slot.
    for x0, x1, word in ((t0 + 6, e0 - 6, 'POWER'), (e1 + 6, t1 - 6, 'RESET')):
        f.recess(x0 - 1.2, fy(y1 - 6), x1 + 1.2, fy(y1 - 26), depth=0.7, rim=0.6)
        f.fill(x0, fy(y1 - 7), x1, fy(y1 - 25), PURPLE, 1.0)
        f.raised(x0, fy(y1 - 7), x1, fy(y1 - 25), lift=1.02, rim=0.9)
        f.mul(x0, fy(y1 - 7), x1, fy(y1 - 13), 1.08)
        f.text((x0 + x1) / 2, fy(y1 - 20), word, 'caps', 3.0, (232, 228, 246), anchor='mm')
    # Rounded edges: lit to the front, shaded to the sides.
    f.mul(0, y1 - 1.6, WIDE, y1, 1.07)
    f.mul(0, 0, 1.2, y1, 0.94)
    f.mul(WIDE - 1.2, 0, WIDE, y1, 0.92)
    return f.image()


def step_face(light):
    """The rise between the halves, slanted, with slotPlus and the tag line on it."""
    h = math.hypot(STEP[1] - STEP[0], HIGH - LOW)
    f = Face(WIDE, h, PALE, 12, light, fall=0.1)
    e0, e1 = EJECT
    f.recess(e0, 0, e1, h, depth=0.8, rim=0.5)
    f.mul(0, 0, WIDE, 0.8, 1.1)
    f.mul(0, h - 0.8, WIDE, h, 0.8)
    f.text(TRAY[0] + 2, h * 0.62, 'slotPlus', 'bold', 9.0, INK)
    f.text(TRAY[0] + 2.4, h * 0.62 + 4.6, TAG_LINE, 'caps', 2.6, INK, spacing=0.55)
    return f.image()


def high_top(light):
    """The back half's top, its front edge at the texture's foot, with the slot's flaps."""
    d = DEEP - STEP[1]
    f = Face(WIDE, d, PALE, 13, light, fall=-0.04)
    fy = lambda y: DEEP - y
    s0, s1 = SLOT
    y0, y1 = SLOT_Y
    f.mul(s0, fy(y1), s1, fy(y0), 0.88)
    # The slot: a raised frame, the two flaps meeting along its middle, and its lines.
    f.raised(s0 - 3, fy(y1 + 3), s1 + 3, fy(y0 - 3), lift=1.02, rim=0.8)
    f.recess(s0, fy(y1), s1, fy(y0), depth=0.93, rim=0.7)
    mid = (y0 + y1) / 2
    f.groove(s0, fy(mid), s1, fy(mid), w=0.6)
    for k in (0.22, 0.78):
        f.groove(s0 + 2, fy(y0 + (y1 - y0) * k), s1 - 2, fy(y0 + (y1 - y0) * k), w=0.35)
    for x in (s0 + 20, s1 - 20):
        f.groove(x, fy(y1), x, fy(y0), w=0.35)
    # The eject channel runs back to the slot.
    e0, e1 = EJECT
    f.recess(e0, fy(y0 - 3), e1, d, depth=0.8, rim=0.5)
    f.mul(0, d - 1.6, WIDE, d, 1.07)
    f.mul(0, 0, WIDE, 1.4, 0.9)
    f.mul(0, 0, 1.2, d, 0.94)
    f.mul(WIDE - 1.2, 0, WIDE, d, 0.92)
    return f.image()


def front_face(light):
    """The front, from the low top down to the floor: the power light and two sockets."""
    f = Face(WIDE, LOW, PALE, 14, light, fall=0.1)
    fz = lambda z: LOW - z
    f.mul(0, 0, WIDE, 1.2, 1.08)
    # A seam a little above the foot, where the case's halves meet.
    f.groove(0, fz(16), WIDE, fz(16), w=0.5)
    f.mul(0, fz(16), WIDE, LOW, 0.94)
    # The power light.
    f.recess(18, fz(32), 23, fz(27), depth=0.5, rim=0.4)
    f.fill(18.6, fz(31.4), 22.4, fz(27.6), (200, 40, 34), grainy=False)
    f.fill(19.0, fz(31.0), 20.4, fz(29.8), (255, 150, 132), grainy=False)
    # The controller sockets: flat on top, rounded below, seven pins in a row.
    for cx, n in ((70.0, '1'), (130.0, '2')):
        f.text(cx, fz(21), n, 'caps', 2.4, INK, anchor='mm')

        def socket(d, cx=cx):
            x0, x1, y0, y1 = cx - 11, cx + 11, fz(17), fz(5)
            d.rounded_rectangle([(x0 - 0.8) * T, (y0 - 0.8) * T, (x1 + 0.8) * T, (y1 + 0.8) * T], radius=4.5 * T,
                                fill=(128, 126, 138))
            d.rounded_rectangle([x0 * T, y0 * T, x1 * T, y1 * T], radius=4 * T, fill=DARK)
            d.rounded_rectangle([(x0 + 1.6) * T, (y0 + 2.2) * T, (x1 - 1.6) * T, (y1 - 2.6) * T], radius=2 * T,
                                fill=(22, 22, 26))
            for k in range(7):
                x = x0 + 4.0 + k * (x1 - x0 - 8) / 6
                d.rectangle([(x - 0.55) * T, (y0 + 3.4) * T, (x + 0.55) * T, (y1 - 3.8) * T], fill=(150, 142, 110))
        f.shape(socket)
    f.mul(0, LOW - 1.0, WIDE, LOW, 0.7)
    return f.image()


def side_faces(light):
    """The right side: the low part the whole depth, and the high part over the back."""
    low = Face(DEEP, LOW, PALE, 15, light)
    low.mul(0, 0, DEEP, 1.2, 1.07)
    low.groove(0, LOW - 16, DEEP, LOW - 16, w=0.5)
    low.mul(0, LOW - 16, DEEP, LOW, 0.94)
    for y in np.arange(150, 225, 7.0):
        low.recess(y, 22, y + 3.0, 34, depth=0.55, rim=0.5)
    high = Face(DEEP - STEP[0], HIGH - LOW, PALE, 16, light)
    high.mul(0, 0, DEEP, 1.2, 1.07)
    return low.image(), high.image()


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
    s0, s1 = STEP
    if view.yaw < -1e-3:
        side_low, side_high = side_faces(ls)
        warp(img, side_low, q((WIDE, 0, LOW), (WIDE, DEEP, LOW), (WIDE, DEEP, 0), (WIDE, 0, 0)))
        warp(img, side_high, q((WIDE, s1, HIGH), (WIDE, DEEP, HIGH), (WIDE, DEEP, LOW), (WIDE, s0, LOW)))
    warp(img, front_face(lf), q((0, 0, LOW), (WIDE, 0, LOW), (WIDE, 0, 0), (0, 0, 0)))
    warp(img, low_top(lt), q((0, s0, LOW), (WIDE, s0, LOW), (WIDE, 0, LOW), (0, 0, LOW)))
    warp(img, step_face(lf), q((0, s1, HIGH), (WIDE, s1, HIGH), (WIDE, s0, LOW), (0, s0, LOW)))
    warp(img, high_top(lt), q((0, DEEP, HIGH), (WIDE, DEEP, HIGH), (WIDE, s1, HIGH), (0, s1, HIGH)))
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
