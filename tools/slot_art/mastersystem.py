#!/usr/bin/env python3
"""Draw the Master System's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/mastersystem.py [--out DIR]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They draw the top of the Master
System from above, after the user's reference photographs (2026-12-15): the
black case with its sloped, lighter ends; the vent slits along its back edge;
the cartridge slot in its raised black frame; and in front of the slot the red
panel, with the RESET bar on the left and the PAUSE bar on the right (each a
black bar with its button at the outer end) and CARTRIDGE INPUT under the slot.
The red pinstripe runs along the front edge. slotPlus is printed in white where
the maker's name was, on the right as the battery and clock sit over the
strip's left. The console has no power light. No maker's names or marks.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from strip import FONT, H, ROOT, W, grain, mouth, near, open_mouth, rgb

CASE = (40, 40, 44)        # the black case
FACET = (78, 78, 84)       # the sloped ends, catching the light
RED = (198, 36, 40)        # the red panel
INK = (232, 232, 228)      # the white printing
PANEL = (178, 28, 542)     # the red panel's left, top and right; it runs to the front
RESET = (184, 266)         # the RESET bar
PAUSE = (452, 536)         # the PAUSE bar
BAR_Y = (32, 46)
STRIPE_Y = 54              # the red pinstripe along the front


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def back():
    """Seen through the mouth: the slot's dark throat in the black case, the connector's
    edge at the bottom of it."""
    left, right = bay_span()
    light = np.full((H, W), 0.9) * grain(41, 0.02)
    img = Image.fromarray(
        np.dstack([np.clip(light[:, :, None] * np.array(CASE, float), 0, 255),
                   np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(img)
    d.rectangle([left + 10, 6, right - 10, H], fill=(14, 14, 16))
    d.line([left + 10, 6, right - 10, 6], fill=(6, 6, 8))
    d.line([left + 16, 30, right - 16, 30], fill=(48, 48, 54))
    d.line([left + 16, 31, right - 16, 31], fill=(24, 24, 28))
    return img


def ends(img):
    """The sloped ends of the case, lighter, meeting the flat top along a slanting edge."""
    ys = np.arange(H)[:, None]
    xs = np.arange(W)[None, :]
    edge_l = 72 - ys * 0.55
    edge_r = W - 72 + ys * 0.55
    facet = (xs < edge_l) | (xs > edge_r)
    t = np.where(xs < W / 2, (edge_l - xs) / 72, (xs - edge_r) / 72).clip(0, 1)
    tone = np.array(FACET, float) * (1.0 - 0.18 * t)[:, :, None]
    out = np.where(facet[:, :, None], tone, img)
    # The ridge between the top and the slope catches a thin line of light.
    ridge = (np.abs(xs - edge_l) < 1.0) | (np.abs(xs - edge_r) < 1.0)
    out = np.where(ridge[:, :, None], out * 1.5, out)
    return out


def body():
    """The Master System's top, the mouth not yet opened."""
    m = mouth()
    left, right = bay_span()
    ys = np.arange(H)[:, None]
    light = np.full((H, W), 1.0) * grain(42, 0.03)
    light *= 1.06 - 0.10 * ys / H
    img = np.clip(light[:, :, None] * np.array(CASE, float), 0, 255)
    # The slot's raised frame: a lit edge just outside the mouth, its shadow inside.
    frame = near(m, 7)
    img[frame] *= 1.25
    img[near(m, 2)] *= 0.55
    img[near(m, 8) & ~frame] *= 0.7
    img = ends(img)
    # The front edge, rolling away.
    img[H - 2:] *= 0.7
    img[H - 1:] *= 0.7
    out = Image.fromarray(np.dstack([np.clip(img, 0, 255), np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)

    # The vent slits along the back edge, either side of the slot.
    for x0, x1 in ((96, left - 18), (right + 18, W - 96)):
        for x in range(x0, x1, 5):
            d.line([x, 1, x, 4], fill=(18, 18, 20))
            d.line([x + 1, 1, x + 1, 4], fill=rgb(CASE, 1.35))

    # The red pinstripe along the front, broken by the panel.
    px0, py0, px1 = PANEL
    d.line([60, STRIPE_Y, px0 - 1, STRIPE_Y], fill=rgb(RED, 0.85))
    d.line([px1 + 1, STRIPE_Y, W - 60, STRIPE_Y], fill=rgb(RED, 0.85))

    # The red panel in front of the slot, under a glossy film: a fine white rule round it.
    red = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    rd = ImageDraw.Draw(red)
    rd.rectangle([px0, py0, px1, H - 3], fill=RED)
    for y in range(py0, H - 3):
        k = 1.06 - 0.12 * (y - py0) / (H - 3 - py0)
        rd.line([px0, y, px1, y], fill=rgb(RED, k))
    rd.rectangle([px0 + 3, py0 + 2, px1 - 3, H - 5], outline=rgb(RED, 1.28))
    # The hatching along the panel's foot, either side.
    for x in list(range(px0 + 6, RESET[1] - 4, 4)) + list(range(PAUSE[0] + 4, px1 - 6, 4)):
        rd.line([x, H - 6, x + 3, H - 9], fill=(40, 12, 14))
    out.alpha_composite(red)
    d = ImageDraw.Draw(out)

    # RESET and PAUSE: black bars, each with its button at the outer end.
    font = ImageFont.truetype(str(FONT), 8)
    by0, by1 = BAR_Y
    for (x0, x1), word, at_left in ((RESET, 'RESET', True), (PAUSE, 'PAUSE', False)):
        d.rectangle([x0, by0, x1, by1], fill=(18, 18, 20), outline=rgb(INK, 0.9))
        bx0, bx1 = (x0 + 3, x0 + 30) if at_left else (x1 - 30, x1 - 3)
        d.rectangle([bx0, by0 + 3, bx1, by1 - 3], fill=(34, 34, 38))
        d.line([bx0, by0 + 3, bx1, by0 + 3], fill=(84, 84, 92))
        d.line([bx0, by1 - 3, bx1, by1 - 3], fill=(8, 8, 10))
        tx = (x1 + bx1) // 2 + 2 if at_left else (x0 + bx0) // 2 - 2
        d.text((tx, (by0 + by1) // 2 + 1), word, font=font, fill=INK, anchor='mm')

    # CARTRIDGE INPUT under the slot, and its little arrow.
    d.text(((left + right) // 2 - 6, 50), 'CARTRIDGE INPUT', font=font, fill=INK, anchor='mm')
    ax = (left + right) // 2 + 42
    d.polygon([(ax - 3, 53), (ax + 3, 53), (ax, 47)], fill=INK)

    # slotPlus, printed in white where the maker's name was.
    word_font = ImageFont.truetype(str(FONT), 14)
    d.text((PANEL[2] + 18, 14), 'slotPlus', font=word_font, fill=rgb(INK, 0.92))
    return out


def front():
    return open_mouth(body())


def plugged():
    """A cart in the slot: its black top, a little lighter than the case, the red of its
    label just showing along the front."""
    left, right = bay_span()
    b = back()
    d = ImageDraw.Draw(b)
    cart = (30, 30, 34)
    x0, x1 = left + 12, right - 12
    d.rectangle([x0, 2, x1, 30], fill=cart)
    d.line([x0, 2, x1, 2], fill=rgb(cart, 2.2))
    d.line([x0, 3, x1, 3], fill=rgb(cart, 1.5))
    d.rectangle([x0, 28, x1, 30], fill=rgb(RED, 0.8))
    d.rectangle([x0, 31, x1, 34], fill=(10, 10, 12))
    out = b.copy()
    out.alpha_composite(front())
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_sms_back.png', optimize=True)
    front().save(out / 'slot_sms_front.png', optimize=True)
    plugged().save(out / 'slot_sms_plugged.png', optimize=True)
    print(f'slot_sms_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
