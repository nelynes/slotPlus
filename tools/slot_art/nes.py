#!/usr/bin/env python3
"""Draw the NES's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/nes.py [--out DIR]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They draw the front of the
front-loading NES, after the user's reference photographs (2026-12-12), with
its door up: the pale upper case with the cartridge bay open in the middle,
the darker band along the foot with the power light and the POWER and RESET
buttons on the left, and the black panel on the right with the two controller
sockets. The power light is dark until a cart is in (the plugged strip), when
it glows red (the user). No maker's names or marks are drawn.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from strip import H, ROOT, W, embossed, grain, mouth, near, open_mouth, rgb, to_image  # noqa: F401

PALE = (205, 203, 196)   # the upper case
BAND = (140, 139, 142)   # the band along the foot
BLACK = (38, 38, 42)     # the panel on the right
SEAM_Y = 40              # where the pale case meets the band
PANEL = (560, 660)       # the black panel's left and right
LED = (66, 49)           # the power light's centre
BUTTONS = ((84, 138), (146, 200))


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def back():
    """Seen through the mouth: the cartridge bay. Pale walls, and the dark tray the pak
    slides into along its floor."""
    left, right = bay_span()
    light = np.full((H, W), 0.80) * grain(21, 0.015)
    ys = np.arange(H)[:, None]
    light *= 0.86 + 0.14 * np.clip(ys / 22, 0, 1)
    for i in range(12):
        f = 0.62 + 0.016 * i
        light[:, left + i] = f
        light[:, right - i] = f
    img = to_image(light, PALE)
    d = ImageDraw.Draw(img)
    # The tray's dark opening, with the rail's lip lit along its top.
    d.rectangle([left + 14, 22, right - 14, H], fill=(26, 26, 30))
    d.rectangle([left + 14, 22, right - 14, 24], fill=(12, 12, 14))
    d.line([left + 16, 34, right - 16, 34], fill=(58, 58, 64))
    d.line([left + 16, 35, right - 16, 35], fill=(40, 40, 46))
    return img


def body():
    """The NES's front, the mouth not yet opened and the light not yet drawn."""
    m = mouth()
    left, right = bay_span()
    ys = np.arange(H)[:, None]
    light = np.full((H, W), 1.0) * grain(22, 0.02)
    light *= 1.03 - 0.06 * ys / H
    upper = np.clip(light[:, :, None] * np.array(PALE, float), 0, 255)
    lower = np.clip((light * 0.98)[:, :, None] * np.array(BAND, float), 0, 255)
    img = np.where((ys >= SEAM_Y)[:, :, None], lower, upper)
    # The seam: a shadow under the pale case's lip.
    img[SEAM_Y] *= 0.62
    img[SEAM_Y + 1] *= 0.84
    img[SEAM_Y - 1] *= 1.05
    img[0] *= 1.06
    # The bay's edge: shaded inside its rim, lit just outside.
    rim = near(m, 2)
    img[rim] *= 0.72
    img[near(m, 3) & ~rim] *= 1.05
    out = Image.fromarray(np.dstack([img, np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)
    # The door's hinge blocks either side of the bay.
    for x0, x1 in ((left - 16, left - 4), (right + 4, right + 16)):
        d.rectangle([x0, 0, x1, 9], fill=rgb(PALE, 0.9), outline=rgb(PALE, 0.66))
    # The black panel, top to bottom, with its two controller sockets in the band.
    px0, px1 = PANEL
    d.rectangle([px0, 0, px1, H], fill=BLACK)
    d.line([px0, 0, px0, H], fill=(18, 18, 20))
    d.line([px1, 0, px1, H], fill=(64, 64, 70))
    d.line([px0, SEAM_Y, px1, SEAM_Y], fill=(14, 14, 16))
    d.line([px0, 13, px1, 13], fill=(22, 22, 24))
    d.line([px0, 14, px1, 14], fill=(58, 58, 64))
    for cx in (px0 + 28, px1 - 28):
        d.rounded_rectangle([cx - 15, SEAM_Y + 4, cx + 15, H + 4], radius=3, fill=(16, 16, 18),
                            outline=(70, 70, 76))
        for row, n in ((SEAM_Y + 9, 4), (SEAM_Y + 14, 3)):
            for k in range(n):
                x = cx - (n - 1) * 3.5 + k * 7
                d.ellipse([x - 1.5, row - 1.5, x + 1.5, row + 1.5], fill=(92, 92, 98))
    # POWER and RESET, in their shallow tray.
    (a0, _), (_, b1) = BUTTONS
    d.rounded_rectangle([a0 - 30, SEAM_Y + 3, b1 + 8, H + 4], radius=2, outline=rgb(BAND, 0.7))
    for (x0, x1), word in zip(BUTTONS, ('POWER', 'RESET')):
        d.rounded_rectangle([x0, SEAM_Y + 5, x1, H - 2], radius=2, fill=rgb(BAND, 0.93),
                            outline=rgb(BAND, 0.6))
        d.line([x0 + 2, SEAM_Y + 6, x1 - 2, SEAM_Y + 6], fill=rgb(BAND, 1.22))
        embossed(d, ((x0 + x1) // 2, SEAM_Y + 12), word, 7, (176, 66, 58))
    return out


def with_light(img, lit):
    """The power light: a dark red lens, or lit with its glow on the band round it."""
    cx, cy = LED
    out = img.copy()
    if lit:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([cx - 10, cy - 8, cx + 10, cy + 8], fill=(255, 60, 40, 120))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(4)))
    d = ImageDraw.Draw(out)
    d.rectangle([cx - 4, cy - 3, cx + 4, cy + 3], fill=(30, 22, 22))
    lens = (255, 70, 48) if lit else (104, 30, 28)
    d.rectangle([cx - 3, cy - 2, cx + 3, cy + 2], fill=lens)
    if lit:
        d.rectangle([cx - 2, cy - 2, cx, cy - 1], fill=(255, 190, 170))
    return out


def front():
    return open_mouth(with_light(body(), False))


def plugged():
    """A pak in the bay: its grey end with the title strip, the light on."""
    left, right = bay_span()
    b = back()
    d = ImageDraw.Draw(b)
    grey = (142, 142, 146)
    x0, x1 = left + 18, right - 18
    d.rectangle([x0, 4, x1, 30], fill=grey)
    d.line([x0, 4, x1, 4], fill=rgb(grey, 1.2))
    d.line([x0, 18, x1, 18], fill=rgb(grey, 0.72))
    d.rectangle([x0, 30, x1, 33], fill=rgb(grey, 0.6))
    # The catches at each end, and the black title strip between them.
    for cx in (x0 + 16, x1 - 16):
        d.rectangle([cx - 7, 8, cx + 7, 15], fill=rgb(grey, 1.1), outline=rgb(grey, 0.62))
    d.rounded_rectangle([x0 + 40, 6, x1 - 60, 17], radius=2, fill=(24, 24, 28))
    out = b.copy()
    out.alpha_composite(open_mouth(with_light(body(), True)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_nes_back.png', optimize=True)
    front().save(out / 'slot_nes_front.png', optimize=True)
    plugged().save(out / 'slot_nes_plugged.png', optimize=True)
    print(f'slot_nes_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
