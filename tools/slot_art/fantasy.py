#!/usr/bin/env python3
"""Draw the PICO-8 shelf's cart slot for Cart Slot set to Bespoke.

    tools/slot_art/fantasy.py [colour] [--out DIR]

PICO-8 is a fantasy console, with no handheld of its own to take the back of, so its
slot is slotPlus's own: the back of a small made-up console its fantasy carts would go
in. Dark moulded plastic, the slot sunk into a raised block in the middle; along the top
of each end, a ribbed grip like the one across the top of the carts; and low on each
end, a short row of coloured pixels, the console's one bit of show. Kept clear of the
ends' middle, where the battery, wifi and clock are printed. No maker's names or marks,
and nothing of PICO-8's own logo.

The three strips are the size of Slot's (720x58) with its mouth cut out in the same
place, so a cart goes in the same way.

colour is one of the shells (charcoal, slate, cream), or a hex RGB.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from strip import H, ROOT, W, colour, grain, mouth, near, open_mouth, rgb, to_image

SHELLS = {
    'charcoal': (52, 52, 60),
    'slate': (70, 82, 104),
    'cream': (226, 218, 200),
}
# The raised block the slot sits in.
BLOCK = (206, 514)
# The ribbed grip along the top of each end: where it runs, its ribs' pitch.
GRIP = [(20, 186), (534, 700)]
GRIP_ROWS = (4, 12)
RIB = 6
# The row of pixels low on each end, square, a little apart, in fantasy-console colours
# (warm to cool), mirrored on the right.
PIXEL = 5
PIXELS = [(255, 0, 77), (255, 163, 0), (255, 236, 39), (0, 228, 54), (41, 173, 255),
          (131, 118, 156), (255, 119, 168), (255, 204, 170)]
PIXELS_Y = 47
# The plugged cart: the light grey of the shelf's carts.
CART = (176, 176, 182)


def back(base):
    """Seen through the mouth: the floor of the slot, and its contacts."""
    light = np.full((H, W), 0.6) * grain(41, 0.02)
    ys = np.arange(H)[:, None]
    light *= 0.78 + 0.22 * np.clip(ys / 26, 0, 1)
    m = mouth()
    xs = np.where(m[2])[0]
    left, right = xs.min(), xs.max()
    for i in range(10):
        f = 0.7 + 0.3 * i / 10
        light[:, left + i] *= f
        light[:, right - i] *= f
    img = to_image(light, base)
    d = ImageDraw.Draw(img)
    # The connector at the bottom of the slot: a dark block with gold springs.
    cx = (left + right) // 2
    d.rectangle([cx - 96, 3, cx + 96, 11], fill=(18, 18, 22))
    for x in range(cx - 90, cx + 91, 6):
        d.line([x, 5, x, 9], fill=(196, 160, 70))
    d.line([cx - 96, 12, cx + 96, 12], fill=rgb(base, 0.9))
    return img


def front(base):
    """The shell around the slot, open where the cart goes in."""
    m = mouth()
    light = np.full((H, W), 1.0) * grain(42, 0.015)
    ys = np.arange(H)[:, None].astype(float)
    xs = np.arange(W)[None, :].astype(float)
    # Rounded plastic: lit along the top, curving away below.
    light = light * (1.06 - 0.16 * (ys / H) ** 1.5)
    light *= 1.0 + 0.10 * np.exp(-((ys - 16) / 4.0) ** 2)
    x0, x1 = BLOCK
    # The raised block: a touch lighter, rounded ends, a lit top edge.
    inside = (xs >= x0) & (xs <= x1)
    light = np.where(inside, light * 1.08, light)
    for k in range(8):
        light[:, x0 + k] *= 1.0 - 0.05 * (8 - k)
        light[:, x1 - k] *= 1.0 - 0.03 * (8 - k)
    light[0:2, x0:x1] *= 1.18
    # The ribbed grip: raised ribs, each lit on its left and shadowed on its right.
    r0, r1 = GRIP_ROWS
    for g0, g1 in GRIP:
        light[r0 - 1, g0:g1] *= 0.82
        light[r1, g0:g1] *= 1.12
        for x in range(g0, g1 - 2, RIB):
            light[r0:r1, x] *= 1.28
            light[r0:r1, x + 1] *= 1.14
            light[r0:r1, x + 2] *= 0.74
    # The ends round off into the sides.
    for side in (0, 1):
        for i in range(18):
            f = 0.82 + 0.18 * (i / 18) ** 0.5
            col = i if side == 0 else W - 1 - i
            light[:, col] *= f
    light[near(m, 2)] *= 0.6
    light[near(m, 3) & ~near(m, 2)] *= 1.12
    img = to_image(light, base, np.where(m, 0.0, 255.0))
    d = ImageDraw.Draw(img)
    # The pixels, set into the plastic: each sits in a dark well a pixel wider.
    step = PIXEL + 3
    span = step * len(PIXELS) - 3
    for start, colours in ((x0 - 22 - span, PIXELS), (x1 + 23, PIXELS[::-1])):
        for i, c in enumerate(colours):
            x = start + i * step
            d.rectangle([x - 1, PIXELS_Y - 1, x + PIXEL, PIXELS_Y + PIXEL], fill=rgb(base, 0.55))
            d.rectangle([x, PIXELS_Y, x + PIXEL - 1, PIXELS_Y + PIXEL - 1], fill=c)
            d.point([(x, PIXELS_Y)], fill=tuple(min(255, int(v * 1.25) + 20) for v in c))
    # A small arrow on the block pointing into the slot.
    cx = (x0 + x1) // 2
    d.polygon([(cx - 6, 48), (cx + 6, 48), (cx, 54)], fill=rgb(base, 0.7))
    d.line([(cx - 6, 47), (cx + 6, 47)], fill=rgb(base, 1.25))
    return open_mouth(img)


def plugged(base):
    """A cart in the slot: the front over the back, the slot holding the foot of a light
    grey fantasy cart."""
    b = np.array(back(base)).astype(float)
    m = mouth()
    cart = np.array(to_image(np.full((H, W), 1.0) * grain(43, 0.03), CART)).astype(float)
    ys = np.arange(H)[:, None]
    lip = np.broadcast_to(((ys >= 2) & (ys < 8))[:, :, None], cart.shape)
    cart[lip] *= 1.06
    cart[(ys == 8).repeat(W, 1)] *= 0.72
    inner = m.copy()
    xs = np.where(m[2])[0]
    inner[:, :xs.min() + 10] = False
    inner[:, xs.max() - 9:] = False
    b[inner] = cart[inner]
    b[:, :, 3] = 255
    out = Image.fromarray(b.astype(np.uint8), 'RGBA')
    out.alpha_composite(front(base))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('colour', nargs='?', default='charcoal')
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    a = ap.parse_args()
    base = colour(a.colour, SHELLS)
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    back(base).save(out / 'slot_p8_back.png', optimize=True)
    front(base).save(out / 'slot_p8_front.png', optimize=True)
    plugged(base).save(out / 'slot_p8_plugged.png', optimize=True)
    print(f'slot_p8_back/front/plugged.png in {out}, colour {base}')


if __name__ == '__main__':
    main()
