#!/usr/bin/env python3
"""Draw the N64's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/n64.py [--out DIR]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They draw the top of the N64 from
above, after the user's reference photographs (2026-12-14): the charcoal case,
the raised hump round the cartridge slot (its edge a curve that runs out
either side and round the front), the slot's lighter grey surround, the vent
slits in front of the slot, the POWER switch in its well on the left wing and
the RESET button on the right. slotPlus is pressed in between the slot and
RESET; POWER sits clear of the battery printed over the strip's left. The power light sits where the NES's and SNES's do, by the POWER switch
(the console's own is on its front, which this view from above doesn't show),
dark until a cart is in (the plugged strip). No maker's names or marks.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from strip import FONT, H, ROOT, W, embossed, grain, mouth, near, open_mouth, rgb, to_image  # noqa: F401

CASE = (66, 64, 70)        # the charcoal case
HUMP = (74, 72, 78)        # the raised hump catches a little more light
SURROUND = (150, 150, 156) # the slot's lighter grey
CART = (154, 156, 162)     # a Game Pak's grey
LED = (66, 49)             # the power light's centre, as the NES's (`NES_LIGHT`)
POWER = (112, 190)         # the POWER switch's well, across
RESET = (594, 672)         # the RESET button, across
HUMP_X = (198, 522)        # where the hump's edge leaves the top of the strip


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def hump_mask():
    """True inside the hump: between its two edges, which curve in toward the front."""
    ys, xs = np.mgrid[0:H, 0:W]
    x0, x1 = HUMP_X
    mid, half = (x0 + x1) / 2, (x1 - x0) / 2
    # A wide, flat-bottomed bowl: the edge is 0 at the strip's top and well below its foot
    # at the middle, so only its sides show.
    edge = 150.0 * (1 - (np.abs(xs - mid) / half) ** 4.0).clip(0, 1) ** 0.5
    return (np.abs(xs - mid) < half) & (ys < edge)


def back():
    """Seen through the mouth: the slot's dark throat behind its grey flaps."""
    left, right = bay_span()
    light = np.full((H, W), 0.9) * grain(51, 0.015)
    img = to_image(light, SURROUND)
    d = ImageDraw.Draw(img)
    d.rectangle([left + 8, 8, right - 8, H], fill=(22, 22, 26))
    d.rectangle([left + 8, 8, right - 8, 10], fill=(10, 10, 12))
    for y in (12, 13):
        d.line([left + 10, y, right - 10, y], fill=rgb(SURROUND, 0.6))
    d.line([left + 12, 30, right - 12, 30], fill=(60, 60, 66))
    return img


def body():
    """The N64's top, the mouth not yet opened and the light not yet drawn."""
    m = mouth()
    left, right = bay_span()
    ys = np.arange(H)[:, None]
    light = np.full((H, W), 1.0) * grain(52, 0.03)
    light *= 1.05 - 0.10 * ys / H
    hm = hump_mask()
    img = np.where(hm[:, :, None], light[:, :, None] * np.array(HUMP, float),
                   light[:, :, None] * np.array(CASE, float))
    # The hump's edge: lit on the hump's side, shadowed on the wing's.
    edge_in = near(~hm, 2) & hm
    edge_out = near(hm, 3)
    img[edge_in] *= 1.16
    img[edge_out] *= 0.72
    img[0] *= 1.08
    out = Image.fromarray(np.dstack([img.clip(0, 255), np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)
    # The slot's lighter grey surround, rounded at its front corners.
    sx0, sx1, sy1 = left - 16, right + 16, 47
    d.rounded_rectangle([sx0 - 2, -8, sx1 + 2, sy1 + 2], radius=9, fill=rgb(HUMP, 0.6))
    d.rounded_rectangle([sx0, -8, sx1, sy1], radius=8, fill=SURROUND)
    d.line([sx0 + 6, sy1 - 1, sx1 - 6, sy1 - 1], fill=rgb(SURROUND, 0.8))
    d.line([sx0 + 1, 0, sx0 + 1, sy1 - 8], fill=rgb(SURROUND, 1.1))
    # The flaps' seams either side.
    for x in (left - 6, right + 6):
        d.line([x, 0, x, sy1 - 3], fill=rgb(SURROUND, 0.74))
    # The vents in front of the slot: a row of slits.
    for x in range(sx0 + 14, sx1 - 12, 11):
        d.rounded_rectangle([x, sy1 + 4, x + 5, H + 2], radius=2, fill=(18, 18, 22))
        d.line([x + 6, sy1 + 5, x + 6, H], fill=rgb(HUMP, 1.25))
    # slotPlus pressed in, to the right of the slot (the battery and clock sit over the left).
    embossed(d, ((sx1 + RESET[0]) // 2 + 10, 22), 'slotPlus', 13, CASE)
    # POWER: a switch in a round-ended well on the left wing.
    x0, x1 = POWER
    d.rounded_rectangle([x0, 8, x1, 36], radius=14, fill=rgb(CASE, 0.55), outline=rgb(CASE, 1.3))
    d.rounded_rectangle([x0 + 30, 10, x1 - 6, 34], radius=8, fill=rgb(CASE, 0.95), outline=rgb(CASE, 0.5))
    for x in range(x0 + 38, x1 - 12, 6):
        d.line([x, 13, x, 31], fill=rgb(CASE, 0.6))
        d.line([x + 1, 13, x + 1, 31], fill=rgb(CASE, 1.35))
    embossed(d, (LED[0] + 28, LED[1]), 'POWER', 8, CASE)
    # RESET: a rounded button standing a little proud on the right wing.
    x0, x1 = RESET
    d.rounded_rectangle([x0 - 2, 8, x1 + 2, 40], radius=12, fill=rgb(CASE, 0.5))
    d.rounded_rectangle([x0, 9, x1, 37], radius=11, fill=rgb(CASE, 1.08), outline=rgb(CASE, 0.62))
    d.line([x0 + 10, 11, x1 - 10, 11], fill=rgb(CASE, 1.5))
    embossed(d, ((x0 + x1) // 2, 23), 'RESET', 9, rgb(CASE, 1.08))
    # The power light's little bezel, by the POWER switch.
    cx, cy = LED
    d.rounded_rectangle([cx - 7, cy - 5, cx + 7, cy + 5], radius=3, fill=rgb(CASE, 0.7),
                        outline=rgb(CASE, 0.5))
    arr = np.array(out)
    # The slot's edge: shaded inside its rim.
    rim = near(m, 2)
    arr[rim, :3] = (arr[rim, :3] * 0.72).astype(np.uint8)
    return Image.fromarray(arr, 'RGBA')


def with_light(img, lit):
    """The power light: a dark red lens, or lit with its glow on the case round it."""
    cx, cy = LED
    out = img.copy()
    if lit:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([cx - 10, cy - 8, cx + 10, cy + 8], fill=(255, 60, 40, 130))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(4)))
    d = ImageDraw.Draw(out)
    d.ellipse([cx - 4, cy - 3, cx + 4, cy + 3], fill=(26, 18, 18))
    lens = (255, 70, 48) if lit else (96, 26, 24)
    d.ellipse([cx - 3, cy - 2, cx + 3, cy + 2], fill=lens)
    if lit:
        d.rectangle([cx - 2, cy - 2, cx, cy - 1], fill=(255, 190, 170))
    return out


def front():
    return open_mouth(with_light(body(), False))


def plugged():
    """A Game Pak in the slot: its grey top from above, a seam either side of its raised
    middle, the light on."""
    left, right = bay_span()
    b = back()
    d = ImageDraw.Draw(b)
    x0, x1 = left + 6, right - 6
    d.rounded_rectangle([x0, 2, x1, 34], radius=5, fill=CART)
    d.line([x0 + 4, 3, x1 - 4, 3], fill=rgb(CART, 1.2))
    d.rectangle([x0 + 3, 32, x1 - 3, 35], fill=rgb(CART, 0.55))
    for x in (x0 + 58, x1 - 58):
        d.line([x, 3, x, 32], fill=rgb(CART, 0.66))
        d.line([x + 1, 3, x + 1, 32], fill=rgb(CART, 1.12))
    d.rectangle([x0 + 60, 3, x1 - 59, 5], fill=rgb(CART, 1.1))
    out = b.copy()
    out.alpha_composite(open_mouth(with_light(body(), True)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_n64_back.png', optimize=True)
    front().save(out / 'slot_n64_front.png', optimize=True)
    plugged().save(out / 'slot_n64_plugged.png', optimize=True)
    print(f'slot_n64_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
