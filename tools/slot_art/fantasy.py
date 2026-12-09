#!/usr/bin/env python3
"""Draw the PICO-8 shelf's cart slot for Cart Slot set to Bespoke.

    tools/slot_art/fantasy.py [--out DIR]

PICO-8 is a fantasy console, with no handheld of its own to take the back of, so its
slot is slotPlus's own: the back of a small made-up console its fantasy carts would go
in, drawn as pixel art, in big 4x4 pixels and a few flat colours from PICO-8's sixteen,
as a PICO-8 game would draw it. A dark blue shell, lit along its top edge and shaded
below with dithering; the slot sunk into a raised block in the middle, its opening
stepped in whole pixels with a black rim; along the top of each end a ribbed grip like
the carts'; and low on each end a row of coloured squares. Kept clear of the ends'
middle, where the battery, wifi and clock are printed. No maker's names or marks, and
nothing of PICO-8's own logo.

The three strips are the size of Slot's (720x58) with its mouth cut out in the same
place, so a cart goes in the same way.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image

from strip import H, ROOT, W, mouth

# One pixel of the drawing is P screen pixels square.
P = 4
CW, CH = W // P, -(-H // P)

# Colours from PICO-8's palette (and two of its darker extras).
BLACK = (0, 0, 0)
INK = (17, 29, 53)
NAVY = (29, 43, 83)
SLATE = (66, 72, 112)
LAVENDER = (131, 118, 156)
PEACH = (255, 204, 170)
LIGHT_GREY = (194, 195, 199)
DARK_GREY = (95, 87, 79)
WHITE = (255, 241, 232)
ORANGE = (255, 163, 0)
SQUARES = [(255, 0, 77), ORANGE, (255, 236, 39), (0, 228, 54), (41, 173, 255),
           LAVENDER, (255, 119, 168), PEACH]

# The raised block the slot sits in, in drawing pixels (screen 204 to 516).
BLOCK = (51, 129)
# The ribbed grip along the top of each end, and the row of squares low on each end.
GRIPS = [(5, 45), (135, 175)]
SQUARES_ROW = 11


def blank(colour):
    cells = np.zeros((CH, CW, 3), np.uint8)
    cells[:] = colour
    return cells


def dither(cells, row, a, b, x0=0, x1=CW):
    """A row of the two colours in a checkerboard."""
    for x in range(x0, x1):
        cells[row, x] = a if (x + row) % 2 == 0 else b


def opening():
    """The drawing pixels Slot's mouth touches: the slot's opening, in whole pixels, a
    little over the mouth's own smooth edge."""
    pad = np.zeros((CH * P, CW * P), bool)
    pad[:H, :W] = mouth()
    return pad.reshape(CH, P, CW, P).any(axis=(1, 3))


def open_pixels():
    """The opening on the screen."""
    return np.repeat(np.repeat(opening(), P, axis=0), P, axis=1)[:H, :W]


def to_strip(cells):
    img = np.repeat(np.repeat(cells, P, axis=0), P, axis=1)[:H, :W]
    alpha = np.full((H, W, 1), 255, np.uint8)
    return np.concatenate([img, alpha], axis=2)


def back():
    """Seen through the mouth: the floor of the slot, and its contacts."""
    c = blank(INK)
    dither(c, 6, INK, NAVY)
    c[7:] = NAVY
    # The connector: a black bar with orange springs, every other pixel.
    c[0:3, 70:110] = BLACK
    for x in range(71, 109, 2):
        c[1, x] = ORANGE
    c[3, 70:110] = DARK_GREY
    return Image.fromarray(to_strip(c), 'RGBA')


def front():
    """The shell around the slot, open where the cart goes in."""
    c = blank(NAVY)
    # Lit along the top, shaded below.
    c[0] = SLATE
    dither(c, 1, SLATE, NAVY)
    dither(c, CH - 3, NAVY, INK)
    c[CH - 2:] = INK
    # The ends round off: a darker pixel down each side.
    c[:, 0] = INK
    c[:, CW - 1] = INK
    c[0, 0] = c[0, CW - 1] = BLACK
    # The raised block: a pixel lighter, outlined, lit on top.
    x0, x1 = BLOCK
    c[1:CH - 2, x0:x1] = SLATE
    c[0, x0:x1] = LAVENDER
    dither(c, CH - 3, SLATE, NAVY, x0, x1)
    c[:CH - 2, x0 - 1] = INK
    c[:CH - 2, x1] = BLACK
    # The ribbed grip: light ribs on dark, two rows deep.
    for g0, g1 in GRIPS:
        c[1:4, g0:g1] = INK
        for x in range(g0, g1, 2):
            c[1:3, x] = SLATE
            c[1, x] = LAVENDER
    # The coloured squares, one pixel apart in a dark well, mirrored on the right.
    span = len(SQUARES) * 2 - 1
    for start, colours in ((x0 - 4 - span, SQUARES), (x1 + 4, SQUARES[::-1])):
        c[SQUARES_ROW - 1:SQUARES_ROW + 2, start - 1:start + span + 1] = INK
        for i, colour in enumerate(colours):
            c[SQUARES_ROW, start + 2 * i] = colour
    # The slot: open over every pixel the mouth touches, so its edge steps in whole
    # pixels, with a black rim a pixel wide round it and a lit row under that.
    hole = opening()
    rim = hole.copy()
    rim[:, 1:] |= hole[:, :-1]
    rim[:, :-1] |= hole[:, 1:]
    rim[1:] |= hole[:-1]
    rim &= ~hole
    c[rim] = BLACK
    lit = np.zeros_like(rim)
    lit[1:] = rim[:-1] & ~rim[1:] & ~hole[1:]
    c[lit] = LAVENDER
    rgba = to_strip(c)
    rgba[:, :, 3] = np.where(open_pixels(), 0, 255)
    return Image.fromarray(rgba, 'RGBA')


def plugged():
    """A cart in the slot: the front over the back, the slot holding the foot of a light
    grey fantasy cart."""
    c = np.array(back())[:, :, :3].copy()
    cart = blank(LIGHT_GREY)
    cart[0] = WHITE
    dither(cart, 1, WHITE, LIGHT_GREY)
    cart[9] = DARK_GREY
    cart[10:] = BLACK
    m = open_pixels()
    xs = np.where(m[2])[0]
    inner = m.copy()
    inner[:, :xs.min() + 8] = False
    inner[:, xs.max() - 7:] = False
    strip = to_strip(cart)[:, :, :3]
    c[inner] = strip[inner]
    alpha = np.full((H, W, 1), 255, np.uint8)
    out = Image.fromarray(np.concatenate([c, alpha], axis=2), 'RGBA')
    out.alpha_composite(front())
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_p8_back.png', optimize=True)
    front().save(out / 'slot_p8_front.png', optimize=True)
    plugged().save(out / 'slot_p8_plugged.png', optimize=True)
    print(f'slot_p8_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
