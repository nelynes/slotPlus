#!/usr/bin/env python3
"""Draw the whole N64, beside the NES and SNES (tools/console_art), for the shelf picker to
come (roadmap idea 30).

    tools/console_art/n64.py [--out DIR] [--draft]

Writes assets/consoles/n64_shelf.png (for the shelf picker), n64_front.png (from the
front and above), n64_angle.png (from the front right and above) and n64_back.png (from behind and above), after the user's reference
photographs (2026-12-14). Only the shelf picker's is used yet.

The N64 is all curves, so it isn't boxes as the NES and SNES are: n64_render.c (beside
this file, built with gcc as this runs) ray-marches the case as one smooth solid: the
charcoal shell under its curved top, the dome over its front half, its back scooped out round the vents, and the low deck behind, the two round feet
at the front, the four controller sockets, POWER's well and the RESET button. This file
paints the details as two flat pictures that the renderer lays on from above and from the
front: the slot's lighter grey flaps, the vents in front of it, the expansion lid between
POWER and RESET, the four light grey sockets, the black plate (slotPlus on it, where the
maker's name and mark were, over four dots in the buttons' colours) and the power light
under it. No maker's names or marks are drawn.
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
ROOT, TAG_LINE = nes.ROOT, nes.TAG_LINE

# Millimetres: x across from the middle, y from the front to the back, z up. The sizes the
# renderer shares with the painted details; they go to n64_render.c as -D flags.
WIDE, DEEP = 260.0, 190.0
SHAPE = dict(
    DECK=51.0,                               # the shoulders and the flat deck at the back
    DISH_A=57.0, DISH_B=47.0, DISH_Y=141.0,   # the scoop in the dome's back: half its width, its depth, where it ends
    SLOT_HX=60.0, SLOT_Y=154.0, SLOT_HY=10.0,
    POWER_X=-56.0, POWER_Y=52.0, RESET_X=56.0, RESET_Y=52.0, SWITCH=0.8,
    FOOT_X=104.0, FOOT_Y=28.0, FOOT_R=26.0,
    PORT_IN=38.0, PORT_OUT=67.0, PORT_Z=28.0, PORT_R=10.5,
    PLATE_HX=25.0, PLATE_Z0=28.5, PLATE_Z1=46.5,
)
P = 8                 # the painted details' pixels per millimetre
FRONT_TALL = 72.0     # how much of the front its picture covers, from the ground up

FLAP = (142, 142, 148)
SOCKET = (160, 160, 166)
DARK = (16, 16, 20)
INK = (24, 24, 28)


def font(kind, mm):
    for path in nes.FONTS[kind] + [str(ROOT / 'crates/slot-ui/assets/label.ttf')]:
        if Path(path).exists():
            return ImageFont.truetype(path, max(4, int(mm * P)))
    raise SystemExit('no font')


def pressed(d, xy, word, kind, mm, anchor='mm'):
    """A word moulded into the charcoal: its shadow, and the lit edge under it."""
    x, y = xy
    f = font(kind, mm)
    d.text((x + P * 0.18, y + P * 0.18), word, font=f, fill=(110, 108, 116, 150), anchor=anchor)
    d.text((x, y), word, font=f, fill=INK + (215,), anchor=anchor)


def top_details():
    """Seen from straight above, the back at the picture's top."""
    s = SHAPE
    img = Image.new('RGBA', (int(WIDE * P), int(DEEP * P)), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    X = lambda x: (x + WIDE / 2) * P
    Y = lambda y: (DEEP - y) * P
    box = lambda x0, y0, x1, y1: [X(x0), Y(y1), X(x1), Y(y0)]
    # The cartridge slot: two lighter grey flaps, the slot a dark line between them.
    hx, sy, hy = s['SLOT_HX'], s['SLOT_Y'], s['SLOT_HY']
    d.rounded_rectangle(box(-hx, sy - hy, hx, sy + hy), radius=2.0 * P, fill=FLAP)
    d.rectangle(box(-hx + 1, sy + hy - 1.6, hx - 1, sy + hy - 0.6), fill=(170, 170, 176))
    d.rectangle(box(-hx + 1, sy - hy + 0.5, hx - 1, sy - hy + 1.6), fill=(128, 128, 134))
    d.rectangle(box(-hx + 2, sy - 1.0, hx - 2, sy + 1.0), fill=(34, 34, 40))
    d.rectangle(box(-hx + 2, sy - 1.6, hx - 2, sy - 1.0), fill=(172, 172, 178))
    for x in (-32.0, 32.0):
        d.rectangle(box(x - 0.3, sy - hy + 1, x + 0.3, sy + hy - 1), fill=(120, 120, 126))
    # The vents in front of the slot: slits whose near ends follow the hump's curve.
    a, b = s['DISH_A'] * 0.84, s['DISH_B'] * 0.84
    for x in np.linspace(-41.6, 41.6, 14):
        y0 = s['DISH_Y'] - b * math.sqrt(max(0.0, 1 - (x / a) ** 2))
        y1 = s['DISH_Y'] - 3.0
        if y1 - y0 < 3.0:
            continue
        d.rounded_rectangle(box(x - 1.3, y0, x + 1.3, y1), radius=1.2 * P, fill=DARK)
        d.line([X(x + 1.5), Y(y0 + 1), X(x + 1.5), Y(y1 - 1)], fill=(96, 94, 102, 200), width=max(1, P // 4))
    # The expansion lid between POWER and RESET, a rectangle: its seam, the latch at its back, four dots.
    lid = [(-24, 30), (24, 30), (24, 62), (-24, 62)]
    pts = [(X(x), Y(y)) for x, y in lid]
    seam = Image.new('L', img.size, 0)
    ImageDraw.Draw(seam).polygon(pts, fill=255)
    seam = seam.filter(ImageFilter.GaussianBlur(1.5 * P)).point(lambda v: 255 if v > 128 else 0)
    edge = seam.filter(ImageFilter.MaxFilter(2 * (P // 2) + 1))
    line = Image.composite(Image.new('L', img.size, 255), Image.new('L', img.size, 0), edge)
    line = Image.fromarray(np.where(np.array(seam) > 0, 0, np.array(line)).astype(np.uint8))
    img.paste(Image.new('RGBA', img.size, DARK + (235,)), (0, 0), line)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(box(-4.4, 59.2, 4.4, 64.0), radius=1.2 * P, fill=(30, 30, 34), outline=DARK)
    d.rounded_rectangle(box(-3.4, 60.1, 3.4, 63.1), radius=0.9 * P, fill=(74, 72, 78))
    for x in (-7.2, -2.4, 2.4, 7.2):
        d.ellipse(box(x - 0.5, 55.0, x + 0.5, 56.0), fill=DARK)
    pressed(d, (X(0), Y(34.8)), 'EXPANSION', 'caps', 2.1)
    # POWER's and RESET's words.
    # POWER: the ridged track behind the slider, its word on the slider's front, and ON and
    # OFF with their dots beside the well. RESET's word on its button.
    px, py, k = s['POWER_X'], s['POWER_Y'], s['SWITCH']
    for j in np.arange(-6.0, 6.1, 1.5):
        d.rectangle(box(px + (j - 0.25) * k, py + 3.5 * k, px + (j + 0.25) * k, py + 17.0 * k), fill=(20, 20, 24, 170))
    pressed(d, (X(px), Y(py - 9.5 * k)), 'POWER', 'caps', 3.0 * k)
    for word, y in (('ON', py + 3.0 * k), ('OFF', py - 2.0 * k)):
        pressed(d, (X(px - 16.5 * k), Y(y)), word, 'caps', 2.2 * k, anchor='rm')
        d.ellipse(box(px - 15.4 * k, y - 0.7 * k, px - 14.0 * k, y + 0.7 * k), fill=INK + (215,))
    pressed(d, (X(s['RESET_X']), Y(s['RESET_Y'])), 'RESET', 'caps', 3.0 * k)
    # slotPlus in an oval behind the slot, where the maker's name was.
    d.rounded_rectangle(box(-19, 172.5, 19, 181.5), radius=4.5 * P, outline=INK + (215,), width=int(0.6 * P))
    pressed(d, (X(0), Y(177.0)), 'slotPlus', 'bold', 4.6)
    return img


def front_details():
    """Seen from straight in front, the ground at the picture's foot."""
    s = SHAPE
    img = Image.new('RGBA', (int(WIDE * P), int(FRONT_TALL * P)), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    X = lambda x: (x + WIDE / 2) * P
    Z = lambda z: (FRONT_TALL - z) * P
    box = lambda x0, z0, x1, z1: [X(x0), Z(z1), X(x1), Z(z0)]
    # The four controller sockets: a light grey ring and face, the mouth with its three
    # pins, and the player's dots under it.
    r, pz = s['PORT_R'], s['PORT_Z']
    k = r / 13.0
    for n, px in enumerate((-s['PORT_OUT'], -s['PORT_IN'], s['PORT_IN'], s['PORT_OUT']), 1):
        d.ellipse(box(px - r - 0.4, pz - r - 0.4, px + r + 0.4, pz + r + 0.4), fill=SOCKET)
        d.ellipse(box(px - r + 2.5, pz - r + 2.5, px + r - 2.5, pz + r - 2.5), fill=(142, 142, 148))
        d.rounded_rectangle(box(px - 7.2 * k, pz - 2.4 * k, px + 7.2 * k, pz + 5.0 * k), radius=2.4 * k * P, fill=(26, 26, 30))
        d.rounded_rectangle(box(px - 6.2 * k, pz - 1.6 * k, px + 6.2 * k, pz + 1.2 * k), radius=1.2 * k * P, fill=(60, 60, 66))
        for j in (-3.6 * k, 0.0, 3.6 * k):
            d.ellipse(box(px + j - 1.1 * k, pz - 1.3 * k, px + j + 1.1 * k, pz + 0.9 * k), fill=(18, 18, 22))
        for j in range(n):
            x = px + (j - (n - 1) / 2) * 1.9
            d.ellipse(box(x - 0.5, pz - 6.6 * k, x + 0.5, pz - 6.6 * k + 1.0), fill=(70, 70, 76))
    # The gloss black panel, all of it on the front, a band of the case above it: wider at its top than its foot, its
    # top edge arched as the dome over it, its lower corners well rounded. slotPlus where
    # the maker's name was, and four dots in the buttons' colours where its mark was.
    hx, z0, z1 = s['PLATE_HX'], s['PLATE_Z0'], s['PLATE_Z1']
    top = [(x, z1 + 2.0 * (1 - (x / hx) ** 2)) for x in np.linspace(-hx, hx, 40)]
    shape = top + [(hx - 2.5, z0), (-hx + 2.5, z0)]
    mask = Image.new('L', img.size, 0)
    ImageDraw.Draw(mask).polygon([(X(x), Z(z)) for x, z in shape], fill=255)
    mask = mask.filter(ImageFilter.GaussianBlur(2.2 * P)).point(lambda v: 255 if v > 128 else 0)
    mask = mask.filter(ImageFilter.GaussianBlur(P / 6))
    img.paste(Image.new('RGBA', img.size, (10, 10, 13, 255)), (0, 0), mask)
    d = ImageDraw.Draw(img)
    d.text((X(0), Z(z1 - 4.6)), 'slotPlus', font=font('bold', 6.6), fill=(232, 232, 236), anchor='mm')
    for j, c in enumerate(((214, 48, 44), (40, 150, 70), (44, 84, 200), (236, 190, 40))):
        x = (j - 1.5) * 7.0
        d.ellipse(box(x - 2.0, z0 + 3.2, x + 2.0, z0 + 7.2), fill=c)
    # The power light, under the plate.
    d.rounded_rectangle(box(-3.4, 21.0, 3.4, 23.6), radius=1.3 * P, fill=(40, 10, 10))
    d.rounded_rectangle(box(-2.8, 21.4, 2.8, 23.2), radius=1.0 * P, fill=(226, 44, 36))
    d.rectangle(box(-2.0, 22.6, 0.4, 23.0), fill=(255, 170, 150))
    return img


class View:
    def __init__(self, yaw, pitch, scale, size, origin, distance):
        self.yaw, self.pitch, self.scale = yaw, pitch, scale
        self.size, self.origin, self.distance = size, origin, distance


def build(tmp):
    exe = tmp / 'n64_render'
    flags = [f'-D{k}={v}f' for k, v in SHAPE.items()]
    subprocess.run(['gcc', '-O3', '-march=native', '-ffast-math', '-fopenmp', *flags,
                    str(HERE / 'n64_render.c'), '-o', str(exe), '-lm'], check=True)
    return exe


def paint(exe, tmp, view, light, drop, ss):
    w, h = view.size
    raw = tmp / 'out.rgba'
    top, front = top_details(), front_details()
    (tmp / 'top.rgba').write_bytes(top.tobytes())
    (tmp / 'front.rgba').write_bytes(front.tobytes())
    args = [w, h, ss, view.yaw, view.pitch, view.scale, *view.origin, view.distance, *light,
            tmp / 'top.rgba', *top.size, tmp / 'front.rgba', *front.size, raw]
    subprocess.run([str(exe)] + [str(a) for a in args], check=True)
    img = Image.frombytes('RGBA', (w * ss, h * ss), raw.read_bytes())
    img = img.resize((w, h), Image.Resampling.LANCZOS)
    a = img.split()[3]
    shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 120), (0, drop), a)
    shadow = shadow.filter(ImageFilter.GaussianBlur(7))
    out = Image.new('RGBA', img.size, (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(img)
    return out


# The same scales and distances as the SNES's, so the consoles sit together.
VIEWS = {
    # As it stands on the shelf picker's cabinet: all three consoles from the same height.
    'shelf': (View(0, 16, 2.6, (800, 640), (400, 440), 1600), (0.3, -0.6, 1.0), 6),
    # Straight on, as the user's photograph from the front: to check the outline against.
    'level': (View(0, 4, 2.6, (800, 420), (400, 300), 1600), (0.3, -0.6, 1.0), 6),
    'front': (View(0, 34, 2.6, (800, 640), (400, 400), 1600), (0.3, -0.6, 1.0), 6),
    'angle': (View(-30, 30, 2.4, (900, 720), (450, 450), 1300), (0.5, -0.6, 1.0), 9),
    'back': (View(180, 28, 2.6, (800, 640), (400, 400), 1600), (-0.3, 0.6, 1.0), 6),
}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets' / 'consoles'))
    ap.add_argument('--draft', action='store_true', help='quick and rough, to look at a change')
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        exe = build(tmp)
        for name, (view, light, drop) in VIEWS.items():
            paint(exe, tmp, view, light, drop, 1 if args.draft else 3).save(out / f'n64_{name}.png')
    print(f'n64_shelf.png, n64_level.png, n64_front.png, n64_angle.png and n64_back.png in {out}')


if __name__ == '__main__':
    main()
