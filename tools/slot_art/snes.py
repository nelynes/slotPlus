#!/usr/bin/env python3
"""Draw the SNES's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/snes.py [--out DIR]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They draw the top of the US SNES,
after the user's reference photographs (2026-12-13): the pale grey case with
the cartridge slot in its raised middle, a moulded line either side of it,
slotPlus pressed in to the right of the slot, the two purple sliders
(POWER on the left, RESET on the right) on the step in front, the grey EJECT
lever between them under the slot, and the red power light at the front left.
The light is dark until a cart is in (the plugged strip), as the NES's. No
maker's names or marks are drawn.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from strip import FONT, H, ROOT, W, embossed, grain, mouth, near, open_mouth, rgb, to_image  # noqa: F401

CASE = (204, 202, 210)     # the case's pale grey, a little blue
DECK = (190, 188, 197)     # the step in front, a shade darker
LEVER = (150, 148, 156)    # EJECT's darker grey
PURPLE = (92, 74, 168)     # POWER and RESET
STEP_Y = 34                # where the raised middle meets the step
LED = (66, 49)             # the power light's centre, as the NES's (`NES_LIGHT`)
SLIDERS = ((96, 196), (524, 624))
LEVER_X = (318, 402)


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def back():
    """Seen through the mouth: the slot. The flap's two halves pushed down into a dark
    throat, lit along their edges."""
    left, right = bay_span()
    light = np.full((H, W), 0.70) * grain(31, 0.015)
    img = to_image(light, CASE)
    d = ImageDraw.Draw(img)
    d.rectangle([left + 10, 8, right - 10, H], fill=(30, 30, 36))
    d.rectangle([left + 10, 8, right - 10, 10], fill=(14, 14, 18))
    # The dust flaps, folded down either side of the throat.
    for y in (12, 13):
        d.line([left + 12, y, right - 12, y], fill=rgb(CASE, 0.55))
    d.line([left + 14, 30, right - 14, 30], fill=(70, 70, 78))
    return img


def body():
    """The SNES's top, the mouth not yet opened and the light not yet drawn."""
    m = mouth()
    left, right = bay_span()
    ys = np.arange(H)[:, None]
    light = np.full((H, W), 1.0) * grain(32, 0.018)
    light *= 1.04 - 0.07 * ys / H
    upper = np.clip(light[:, :, None] * np.array(CASE, float), 0, 255)
    lower = np.clip(light[:, :, None] * np.array(DECK, float), 0, 255)
    img = np.where((ys >= STEP_Y)[:, :, None], lower, upper)
    # The step down to the deck: lit edge, then the shadow under it.
    img[STEP_Y - 1] *= 1.06
    img[STEP_Y] *= 0.70
    img[STEP_Y + 1] *= 0.86
    img[0] *= 1.05
    # The slot's edge: shaded inside its rim, lit just outside.
    rim = near(m, 2)
    img[rim] *= 0.70
    img[near(m, 3) & ~rim] *= 1.06
    out = Image.fromarray(np.dstack([img, np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)
    # The raised middle's moulded lines either side of the slot.
    for x in (left - 22, right + 22):
        d.line([x, 0, x, STEP_Y - 2], fill=rgb(CASE, 0.78))
        d.line([x + 1, 0, x + 1, STEP_Y - 2], fill=rgb(CASE, 1.08))
    for x0, x1 in ((left - 90, left - 22), (right + 22, right + 90)):
        d.line([x0, 6, x1, 6], fill=rgb(CASE, 0.82))
        d.line([x0, 7, x1, 7], fill=rgb(CASE, 1.07))
    # slotPlus pressed in, slanted, as the console's name was; on the right of the slot, as the
    # battery and clock sit over the strip's left.
    font = ImageFont.truetype(str(FONT), 15)
    word = Image.new('RGBA', (140, 30), (0, 0, 0, 0))
    wd = ImageDraw.Draw(word)
    wd.text((11, 6), 'slotPlus', font=font, fill=rgb(CASE, 1.12) + (255,))
    wd.text((10, 5), 'slotPlus', font=font, fill=rgb(CASE, 0.68) + (255,))
    word = word.transform(word.size, Image.AFFINE, (1, 0.22, -4, 0, 1, 0), Image.BICUBIC)
    out.alpha_composite(word, (right + 34, 6))
    # The EJECT lever under the slot, sunk into the deck.
    lx0, lx1 = LEVER_X
    d.rectangle([lx0 - 4, STEP_Y + 2, lx1 + 4, H], fill=rgb(DECK, 0.80))
    d.rectangle([lx0, STEP_Y + 4, lx1, H], fill=LEVER, outline=rgb(LEVER, 0.7))
    d.line([lx0 + 1, STEP_Y + 5, lx1 - 1, STEP_Y + 5], fill=rgb(LEVER, 1.2))
    embossed(d, ((lx0 + lx1) // 2, STEP_Y + 15), 'EJECT', 8, LEVER)
    # POWER and RESET: purple sliders in their channels, lit along the top, shadowed under.
    for (x0, x1), word_ in zip(SLIDERS, ('POWER', 'RESET')):
        d.rectangle([x0 - 3, STEP_Y + 2, x1 + 3, H], fill=rgb(DECK, 0.82))
        d.rounded_rectangle([x0, STEP_Y + 3, x1, STEP_Y + 19], radius=3, fill=PURPLE,
                            outline=rgb(PURPLE, 0.62))
        d.line([x0 + 3, STEP_Y + 4, x1 - 3, STEP_Y + 4], fill=rgb(PURPLE, 1.45))
        d.rectangle([x0 + 1, STEP_Y + 20, x1 - 1, STEP_Y + 22], fill=rgb(DECK, 0.62))
        embossed(d, ((x0 + x1) // 2, STEP_Y + 11), word_, 8, (196, 188, 236))
    # The power light's little bezel, front left.
    cx, cy = LED
    d.rounded_rectangle([cx - 7, cy - 5, cx + 7, cy + 5], radius=3, fill=rgb(DECK, 0.88),
                        outline=rgb(DECK, 0.7))
    return out


def with_light(img, lit):
    """The power light: a dark red lens, or lit with its glow on the deck round it."""
    cx, cy = LED
    out = img.copy()
    if lit:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([cx - 10, cy - 8, cx + 10, cy + 8], fill=(255, 60, 40, 120))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(4)))
    d = ImageDraw.Draw(out)
    d.ellipse([cx - 4, cy - 3, cx + 4, cy + 3], fill=(30, 22, 22))
    lens = (255, 70, 48) if lit else (104, 30, 28)
    d.ellipse([cx - 3, cy - 2, cx + 3, cy + 2], fill=lens)
    if lit:
        d.rectangle([cx - 2, cy - 2, cx, cy - 1], fill=(255, 190, 170))
    return out


def front():
    return open_mouth(with_light(body(), False))


def plugged():
    """A cart in the slot: its grey top with the ridged grips at each end, the light on."""
    left, right = bay_span()
    b = back()
    d = ImageDraw.Draw(b)
    grey = (150, 146, 158)
    x0, x1 = left + 12, right - 12
    d.rectangle([x0, 2, x1, 32], fill=grey)
    d.line([x0, 2, x1, 2], fill=rgb(grey, 1.22))
    d.rectangle([x0, 32, x1, 35], fill=rgb(grey, 0.58))
    # The grips: three steps either end, and the label's black edge between them.
    for gx0, gx1 in ((x0, x0 + 46), (x1 - 46, x1)):
        for k, y in enumerate((6, 14, 22)):
            d.rectangle([gx0 + 2, y, gx1 - 2, y + 6], fill=rgb(grey, 1.08 - 0.04 * k),
                        outline=rgb(grey, 0.7))
    d.rectangle([x0 + 54, 6, x1 - 54, 28], fill=(26, 26, 30))
    d.line([x0 + 54, 6, x1 - 54, 6], fill=(60, 60, 66))
    out = b.copy()
    out.alpha_composite(open_mouth(with_light(body(), True)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_snes_back.png', optimize=True)
    front().save(out / 'slot_snes_front.png', optimize=True)
    plugged().save(out / 'slot_snes_plugged.png', optimize=True)
    print(f'slot_snes_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
