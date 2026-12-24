#!/usr/bin/env python3
"""Draw the whole front-loading NES, for the shelf picker to come (roadmap idea 30).

    tools/console_art/nes.py [--out DIR]

Writes assets/consoles/nes_shelf.png (for the shelf picker), nes_front.png (nearly
straight on) and nes_angle.png (from the front right and above), after the user's reference photographs (2026-12-12). Only the shelf
picker's is used yet.

The console is a box in millimetres. Each face that shows is painted flat as a texture
(moulded plastic with its grain, seams, recesses and lettering), then set in place in
perspective. The pale upper case carries the door; the darker base is tucked in under
it with POWER, RESET and the power light in their tray; the black panel runs over the
top and down the front, with the ribbed grille between its two blocks and the two
controller sockets at its foot. Where the maker's name was, the door says slotPlus in
red, with a tag line under it (the user).
"""

import argparse
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
T = 6      # texture pixels per millimetre
SS = 2     # supersampling of the finished picture
TAG_LINE = 'SLOT IN AND PLAY'

# The case, in millimetres: x across, y front to back, z up.
WIDE, DEEP, TALL = 256.0, 203.0, 89.0
BASE_Z = 34.0            # where the base meets the upper case
TUCK = 9.0               # how far the base's foot is tucked in under the front
SLOPE = math.hypot(BASE_Z, TUCK)
PANEL = (181.0, 217.0)   # the black panel, across
DOOR = (20.0, 176.0)     # the door, across
DOOR_DEEP = 70.0         # how far back the door's lid runs on the top
GRILLE = (50.0, 150.0)   # the grille, front to back, between the panel's blocks
PANEL_END = 176.0

PALE = (208, 206, 198)
BAND = (136, 135, 139)
BLACK = (42, 42, 46)
RED = (198, 50, 42)

FONTS = {
    'bold': ['/usr/share/fonts/opentype/inter/Inter-ExtraBold.otf', '/usr/share/fonts/opentype/inter/Inter-Bold.otf'],
    'caps': ['/usr/share/fonts/opentype/inter/Inter-SemiBold.otf', '/usr/share/fonts/opentype/inter/Inter-Bold.otf'],
}


def font(kind, mm):
    for path in FONTS[kind] + [str(ROOT / 'crates/slot-ui/assets/label.ttf')]:
        if Path(path).exists():
            return ImageFont.truetype(path, int(mm * T))
    raise SystemExit('no font')


class Face:
    """One face, painted flat: `w` by `h` millimetres, y down from its top edge."""

    def __init__(self, w, h, colour, seed, light=1.0, fall=0.06):
        self.w, self.h = w, h
        self.W, self.H = int(w * T), int(h * T)
        rng = np.random.default_rng(seed)
        ys = np.linspace(0, 1, self.H)[:, None]
        g = rng.normal(0, 1, (self.H // 2 + 1, self.W // 2 + 1))
        g = np.kron(g, np.ones((2, 2)))[: self.H, : self.W]
        g = np.asarray(Image.fromarray((g * 40 + 128).clip(0, 255).astype(np.uint8)).filter(
            ImageFilter.GaussianBlur(0.8)), float) / 128 - 1
        v = (1 + fall / 2 - fall * ys) * (1 + g * 0.035) * light
        self.rgb = np.clip(v[:, :, None] * np.array(colour, float), 0, 255)
        self.light = light

    def box(self, x0, y0, x1, y1):
        return (slice(max(0, int(y0 * T)), min(self.H, int(y1 * T))),
                slice(max(0, int(x0 * T)), min(self.W, int(x1 * T))))

    def mul(self, x0, y0, x1, y1, k):
        self.rgb[self.box(x0, y0, x1, y1)] *= k

    def fill(self, x0, y0, x1, y1, colour, k=1.0, grainy=True):
        b = self.box(x0, y0, x1, y1)
        if grainy:
            tone = self.rgb[b].mean(axis=2, keepdims=True) / max(self.rgb[b].mean(), 1)
            self.rgb[b] = np.clip(tone * np.array(colour, float) * k * self.light, 0, 255)
        else:
            self.rgb[b] = np.array(colour, float) * k

    def groove(self, x0, y0, x1, y1, w=0.45):
        """A seam: a dark line with a lit edge below and right of it."""
        if abs(y1 - y0) < 1e-6:
            self.mul(x0, y0, x1, y0 + w, 0.62)
            self.mul(x0, y0 + w, x1, y0 + w + 0.3, 1.08)
        else:
            self.mul(x0, y0, x0 + w, y1, 0.62)
            self.mul(x0 + w, y0, x0 + w + 0.3, y1, 1.08)

    def recess(self, x0, y0, x1, y1, depth=0.84, rim=0.9):
        """Pressed in: darker, shadowed under its top and left edges, lit along the others."""
        self.mul(x0, y0, x1, y1, depth)
        self.mul(x0, y0, x1, y0 + rim, 0.72)
        self.mul(x0, y0, x0 + rim * 0.7, y1, 0.82)
        self.mul(x0, y1 - 0.35, x1, y1, 1.16)
        self.mul(x1 - 0.35, y0, x1, y1, 1.1)

    def raised(self, x0, y0, x1, y1, lift=1.05, rim=0.7):
        self.mul(x0, y0, x1, y1, lift)
        self.mul(x0, y0, x1, y0 + rim, 1.16)
        self.mul(x0, y1 - rim, x1, y1, 0.74)
        self.mul(x0, y0, x0 + 0.3, y1, 1.08)
        self.mul(x1 - 0.4, y0, x1, y1, 0.82)

    def image(self):
        return Image.fromarray(self.rgb.astype(np.uint8), 'RGB')

    def text(self, x, y, words, kind, mm, colour, spacing=0.0, anchor='ls'):
        img = self.image()
        d = ImageDraw.Draw(img)
        f = font(kind, mm)
        if spacing:
            cx = x * T
            for ch in words:
                d.text((cx, y * T), ch, font=f, fill=colour, anchor=anchor)
                cx += d.textlength(ch, font=f) + spacing * T
        else:
            d.text((x * T, y * T), words, font=f, fill=colour, anchor=anchor)
        self.rgb = np.asarray(img, float)

    def shape(self, draw):
        img = self.image()
        draw(ImageDraw.Draw(img))
        self.rgb = np.asarray(img, float)


def top_face(light):
    """The top, its front edge at the texture's foot."""
    f = Face(WIDE, DEEP, PALE, 1, light, fall=-0.05)
    fy = lambda y: DEEP - y          # millimetres back from the front -> texture y
    px0, px1 = PANEL
    dx0, dx1 = DOOR
    # The door's lid, a hair proud, with its hinge line across the back.
    f.mul(dx0, fy(DOOR_DEEP), dx1, DEEP, 1.02)
    f.groove(dx0, fy(DOOR_DEEP), dx0, DEEP)
    f.groove(dx1, fy(DOOR_DEEP), dx1, DEEP)
    f.groove(dx0, fy(DOOR_DEEP), dx1, fy(DOOR_DEEP))
    f.groove(dx0, fy(DOOR_DEEP) + 2.2, dx1, fy(DOOR_DEEP) + 2.2, w=0.3)
    # The panel's two blocks and the grille between them.
    for y0, y1 in ((0, GRILLE[0]), (GRILLE[1], PANEL_END)):
        f.fill(px0, fy(y1), px1, fy(y0), BLACK, 1.12)
        f.mul(px0, fy(y1), px1, fy(y1) + 0.5, 1.5)
        f.mul(px0, fy(y0) - 0.5, px1, fy(y0), 0.6)
        f.mul(px0, fy(y1), px0 + 0.5, fy(y0), 0.6)
        f.mul(px1 - 0.5, fy(y1), px1, fy(y0), 1.4)
    f.groove(px0, fy(22), px1, fy(22), w=0.3)
    f.mul(px0, fy(GRILLE[1]), px1, fy(GRILLE[0]), 0.7)
    ribs = 16
    step = (GRILLE[1] - GRILLE[0]) / ribs
    for k in range(ribs):
        y = fy(GRILLE[1]) + step * k
        f.mul(px0 + 1, y + step * 0.12, px1 - 1, y + step * 0.62, 1.42)
        f.mul(px0 + 1, y + step * 0.12, px1 - 1, y + step * 0.22, 1.08)
        f.mul(px0 + 1, y + step * 0.62, px1 - 1, y + step * 0.82, 0.8)
    # The rounded edges: lit toward the front, shaded at the back and sides.
    f.mul(0, DEEP - 1.6, WIDE, DEEP, 1.07)
    f.mul(0, 0, WIDE, 1.4, 0.9)
    f.mul(0, 0, 1.2, DEEP, 0.94)
    f.mul(WIDE - 1.2, 0, WIDE, DEEP, 0.92)
    return f.image()


def upper_front(light):
    """The upper case's front, z from TALL at the top down to BASE_Z."""
    h = TALL - BASE_Z
    f = Face(WIDE, h, PALE, 2, light)
    fz = lambda z: TALL - z
    px0, px1 = PANEL
    dx0, dx1 = DOOR
    f.mul(0, 0, WIDE, 1.2, 1.08)
    # The door, a hair proud, with the thumb catch pressed into its foot.
    f.mul(dx0, 0, dx1, fz(BASE_Z + 4), 1.025)
    f.groove(dx0, 0, dx0, fz(BASE_Z + 4))
    f.groove(dx1, 0, dx1, fz(BASE_Z + 4))
    f.groove(dx0, fz(BASE_Z + 4), dx1 + 0.4, fz(BASE_Z + 4))
    mid = (dx0 + dx1) / 2
    f.recess(mid - 13, fz(BASE_Z + 8), mid + 13, fz(BASE_Z + 4.4), depth=0.86, rim=0.6)
    # The name in red, and its tag line.
    f.text(dx0 + 10, fz(57.5), 'slotPlus', 'bold', 11.5, RED)
    f.text(dx0 + 10.4, fz(50.5), TAG_LINE, 'caps', 3.6, RED, spacing=0.85)
    # The black panel, with the seam across it and a soft sheen down its left.
    f.fill(px0, 0, px1, h, BLACK, 1.0)
    f.mul(px0, 0, px1, 0.6, 1.6)
    f.mul(px0, 0, px0 + 0.5, h, 0.6)
    f.mul(px1 - 0.5, 0, px1, h, 1.35)
    f.mul(px0 + 2, 0, px0 + 9, h, 1.1)
    f.groove(px0, fz(BASE_Z + 22), px1, fz(BASE_Z + 22), w=0.4)
    # The lip over the base.
    f.mul(0, h - 1.0, WIDE, h, 0.8)
    return f.image()


def base_front(light):
    """The base's sloped front, from under the lip down to the foot."""
    h = SLOPE
    f = Face(WIDE, h, BAND, 3, light, fall=0.12)
    fz = lambda z: (BASE_Z - z) / BASE_Z * h
    px0, px1 = PANEL
    # The lip's shadow.
    for i in range(10):
        f.mul(0, i * 0.5, WIDE, (i + 1) * 0.5, 0.56 + 0.044 * i)
    # The tray with the power light, POWER and RESET.
    f.recess(21, fz(28), 105, fz(6), depth=0.9, rim=0.8)
    f.recess(26.5, fz(20), 31.5, fz(13.5), depth=0.5, rim=0.4)
    f.fill(27.3, fz(19.2), 30.7, fz(14.3), (214, 44, 34), grainy=False)
    f.fill(27.6, fz(18.9), 29.4, fz(17.6), (255, 150, 132), grainy=False)
    for x0, word in ((37, 'POWER'), (70, 'RESET')):
        f.mul(x0 - 0.8, fz(25.6), x0 + 29.8, fz(9.4), 0.7)
        f.fill(x0, fz(25), x0 + 29, fz(10), BAND, 1.04)
        f.raised(x0, fz(25), x0 + 29, fz(10), lift=1.0, rim=0.9)
        f.mul(x0, fz(25), x0 + 29, fz(19), 1.07)
        f.text(x0 + 14.5, fz(13.4), word, 'caps', 3.1, RED, anchor='mm')
    # The panel's foot, with the two controller sockets.
    f.fill(px0, 0, px1, h, BLACK, 0.92)
    f.mul(px0, 0, px0 + 0.5, h, 0.6)
    f.mul(px1 - 0.5, 0, px1, h, 1.35)
    for cx, n in ((px0 + 9.5, '1'), (px1 - 9.5, '2')):
        f.text(cx, fz(30.6), n, 'caps', 2.6, (150, 60, 52), anchor='mm')

        def socket(d, cx=cx):
            # The NES's controller socket: taller than wide, its right-hand corners cut off,
            # with seven pins in two columns, four on the left and three on the right.
            def outline(x0, y0, x1, y1, cut):
                return [(x0 * T, y0 * T), ((x1 - cut) * T, y0 * T), (x1 * T, (y0 + cut) * T),
                        (x1 * T, (y1 - cut) * T), ((x1 - cut) * T, y1 * T), (x0 * T, y1 * T)]
            x0, x1, y0, y1 = cx - 6.4, cx + 6.4, fz(27.5), fz(4.5)
            d.polygon(outline(x0 - 0.9, y0 - 0.9, x1 + 0.9, y1 + 0.9, 4.6), fill=(74, 74, 80))
            d.polygon(outline(x0 - 0.3, y0 - 0.3, x1 + 0.3, y1 + 0.3, 4.3), fill=(12, 12, 14))
            d.polygon(outline(x0 + 0.5, y0 + 1.1, x1 - 0.2, y1 - 0.2, 3.9), fill=(30, 30, 34))
            d.line([(x0 * T, y1 * T), ((x1 - 4.2) * T, y1 * T), (x1 * T, (y1 - 4.2) * T)], fill=(96, 96, 102),
                   width=max(1, T // 3))
            mid = (y0 + y1) / 2
            for x, count in ((cx - 2.6, 4), (cx + 2.5, 3)):
                for k in range(count):
                    y = mid + (k - (count - 1) / 2) * 4.6
                    d.ellipse([(x - 1.25) * T, (y - 1.25) * T, (x + 1.25) * T, (y + 1.25) * T], fill=(8, 8, 10))
                    d.ellipse([(x - 0.75) * T, (y - 0.75) * T, (x + 0.75) * T, (y + 0.75) * T], fill=(176, 172, 160))
                    d.ellipse([(x - 0.75) * T, (y - 0.75) * T, (x + 0.1) * T, (y + 0.1) * T], fill=(222, 218, 204))
        f.shape(socket)
    f.mul(0, h - 1.0, WIDE, h, 0.7)
    return f.image()


def side_faces(light):
    """The right side: the upper case with its vent slots, and the base with its sockets."""
    up = Face(DEEP, TALL - BASE_Z, PALE, 4, light)
    up.mul(0, 0, DEEP, 1.2, 1.07)
    for y in np.arange(118, 188, 8.5):
        up.recess(y, 9, y + 3.6, 30, depth=0.5, rim=0.5)
    up.mul(0, TALL - BASE_Z - 1.0, DEEP, TALL - BASE_Z, 0.8)
    base = Face(DEEP, SLOPE, BAND, 5, light, fall=0.12)
    for i in range(10):
        base.mul(0, i * 0.5, DEEP, (i + 1) * 0.5, 0.56 + 0.044 * i)
    # The sockets toward the back: a dark recess with its yellow and red jacks.
    base.recess(128, 8, 176, 26, depth=0.42, rim=0.7)

    def jacks(d):
        for x, colour in ((140, (222, 186, 52)), (152, (200, 52, 44)), (166, (60, 60, 64))):
            d.ellipse([(x - 3.2) * T, 13.5 * T, (x + 3.2) * T, 19.9 * T], fill=(26, 26, 28))
            d.ellipse([(x - 2.4) * T, 14.3 * T, (x + 2.4) * T, 19.1 * T], fill=colour)
            d.ellipse([(x - 0.9) * T, 15.8 * T, (x + 0.9) * T, 17.6 * T], fill=(24, 24, 26))
    base.shape(jacks)
    return up.image(), base.image()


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


def warp(canvas, texture, corners):
    """Set a texture on the canvas with its corners (top left, top right, bottom right,
    bottom left) at `corners`."""
    w, h = texture.size
    src = [(0, 0), (w, 0), (w, h), (0, h)]
    rows, rhs = [], []
    for (x, y), (u, v) in zip(corners, src):
        rows.append([x, y, 1, 0, 0, 0, -u * x, -u * y])
        rows.append([0, 0, 0, x, y, 1, -v * x, -v * y])
        rhs += [u, v]
    coeffs = np.linalg.solve(np.array(rows, float), np.array(rhs, float))
    # Under it, the face in its own middling colour, so no gap shows along an edge.
    mean = tuple(int(v) for v in np.asarray(texture.resize((1, 1), Image.Resampling.BOX))[0, 0])
    ImageDraw.Draw(canvas).polygon(corners, fill=mean + (255,))
    rgba = texture.convert('RGBA')
    out = rgba.transform(canvas.size, Image.Transform.PERSPECTIVE, tuple(coeffs), Image.Resampling.BICUBIC)
    canvas.paste(out, (0, 0), out.split()[3])


def paint(view, lights, drop):
    lt, lf, ls = lights
    w, h = view.size
    img = Image.new('RGBA', (w * SS, h * SS), (0, 0, 0, 0))
    q = lambda *pts: [view.at(p) for p in pts]
    foot_y = TUCK
    side_up, side_base = side_faces(ls)
    # The right side shows only from the right of the console.
    if view.yaw < -1e-3:
        warp(img, side_base, q((WIDE, 0, BASE_Z), (WIDE, DEEP, BASE_Z), (WIDE - 4, DEEP - 6, 0), (WIDE - 4, foot_y, 0)))
        warp(img, side_up, q((WIDE, 0, TALL), (WIDE, DEEP, TALL), (WIDE, DEEP, BASE_Z), (WIDE, 0, BASE_Z)))
    warp(img, base_front(lf), q((0, 0, BASE_Z), (WIDE, 0, BASE_Z), (WIDE - 4, foot_y, 0), (4, foot_y, 0)))
    warp(img, upper_front(lf), q((0, 0, TALL), (WIDE, 0, TALL), (WIDE, 0, BASE_Z), (0, 0, BASE_Z)))
    warp(img, top_face(lt), q((0, DEEP, TALL), (WIDE, DEEP, TALL), (WIDE, 0, TALL), (0, 0, TALL)))
    img = img.resize((w, h), Image.Resampling.LANCZOS)
    # The shadow on the ground under it.
    a = img.split()[3]
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 120), (0, drop), a)
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


def front_view():
    # Nearly straight on, from a little above so some of the top shows.
    return paint(View(0, 12, 2.5, (800, 420), (400, 318), 1600), (1.05, 1.0, 0.8), 6)


def shelf_view():
    # As it stands on the shelf picker's cabinet: all three consoles from the same height.
    return paint(View(0, 16, 2.5, (800, 640), (400, 440), 1600), (1.05, 1.0, 0.8), 6)


def angle_view():
    # From the front right and above, as the reference photographs sit.
    return paint(View(-30, 30, 2.3, (900, 680), (450, 440), 1300), (1.05, 0.94, 0.78), 9)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets' / 'consoles'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    shelf_view().save(out / 'nes_shelf.png')
    front_view().save(out / 'nes_front.png')
    angle_view().save(out / 'nes_angle.png')
    print(f'nes_shelf.png, nes_front.png and nes_angle.png in {out}')


if __name__ == '__main__':
    main()
