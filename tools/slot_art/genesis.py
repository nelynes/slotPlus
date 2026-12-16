#!/usr/bin/env python3
"""Draw the Genesis's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/genesis.py [--out DIR]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They draw the top of the first
model of the Genesis from above, after the user's reference photographs
(2026-12-15; the user chose the first model for its red strip and its gloss):
the matt black case; the great glossy disc the cartridge slot sits in, with its
raised glossy ring round it; in front of the slot the red strip with POWER, the
power light and ON; on the left the vent grille at the back and, in front of
it, the white RESET button and the ON/OFF slide switch; slotPlus printed in
white on the right, as the battery and clock sit over the strip's ends. The
power light is dark until a cart is in (the plugged strip). No maker's names
or marks are drawn.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from strip import FONT, H, ROOT, W, grain, mouth, near, open_mouth, rgb

CASE = (42, 42, 46)        # the matt case
GLOSS = (20, 20, 23)       # the glossy disc and ring
RED = (176, 30, 34)        # the red strip
INK = (232, 232, 228)      # the white printing
CENTRE = (360, 16)         # the disc's centre on the strip
RING = (170, 153)          # the ring's outer and inner radius
RED_BOX = (292, 46, 428, 57)
LED = (360, 51)            # the power light's centre, as `MD_LIGHT` in slot-ui
GRILLE = (120, 2, 186, 22)
RESET = (122, 34, 148, 46)
SWITCH = (156, 34, 186, 46)


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def back():
    """Seen through the mouth: the slot's dark throat in the glossy disc, its two dust
    flaps folded down."""
    left, right = bay_span()
    img = Image.new('RGBA', (W, H), GLOSS + (255,))
    d = ImageDraw.Draw(img)
    d.rectangle([left + 10, 6, right - 10, H], fill=(8, 8, 10))
    d.line([left + 10, 6, right - 10, 6], fill=(4, 4, 5))
    for y, c in ((11, 52), (12, 30), (30, 44), (31, 22)):
        d.line([left + 14, y, right - 14, y], fill=(c, c, c + 3))
    return img


def body():
    """The Genesis's top, the mouth not yet opened and the light not yet drawn."""
    m = mouth()
    ys = np.arange(H)[:, None].astype(float)
    xs = np.arange(W)[None, :].astype(float)
    light = np.full((H, W), 1.0) * grain(51, 0.035)
    light *= 1.05 - 0.10 * ys / H
    img = np.clip(light[:, :, None] * np.array(CASE, float), 0, 255)

    # The glossy disc and its ring: smooth, darker, with soft streaks of light sweeping
    # round them, and a fine lit edge where the ring stands up from the case.
    r = np.hypot(xs - CENTRE[0], (ys - CENTRE[1]) * 1.0)
    outer, inner = RING
    gloss = r < outer
    ang = np.arctan2(ys - CENTRE[1], xs - CENTRE[0])
    sheen = 0.5 + 0.5 * np.cos((ang - 2.2) * 2.0)
    tone = np.array(GLOSS, float)[None, None, :] + (52.0 * sheen ** 5)[:, :, None]
    # The ring is a touch lighter than the disc inside it.
    ring = gloss & (r >= inner)
    tone = np.where(ring[:, :, None], tone * 1.3 + 6, tone)
    img = np.where(gloss[:, :, None], tone, img)
    for radius, k in ((outer, 1.9), (inner, 0.45), (inner - 1.5, 1.6)):
        edge = np.abs(r - radius) < 0.8
        img = np.where(edge[:, :, None], img * k + (6 if k > 1 else 0), img)
    # The case's shadow just outside the ring.
    shadow = (r >= outer + 1) & (r < outer + 4)
    img = np.where(shadow[:, :, None], img * 0.72, img)

    # The slot's edge: shaded inside its rim, a glint just outside.
    # (near() wraps round the strip's edges, so keep to the rows the mouth is in.)
    rows = np.broadcast_to(ys < 47, (H, W))
    rim = near(m, 2) & rows
    glint = near(m, 3) & ~rim & rows
    img[rim] *= 0.5
    img[glint] = np.clip(img[glint] * 1.8 + 14, 0, 255)
    img[H - 1:] *= 0.6
    out = Image.fromarray(np.dstack([np.clip(img, 0, 255), np.full((H, W), 255.0)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)
    font = ImageFont.truetype(str(FONT), 8)

    # The red strip in front of the slot: POWER, the light's seat, a rule, ON.
    x0, y0, x1, y1 = RED_BOX
    d.rectangle([x0, y0, x1, y1], fill=RED)
    d.line([x0, y0, x1, y0], fill=rgb(RED, 1.3))
    d.text((x0 + 30, LED[1]), 'POWER', font=font, fill=(24, 8, 8), anchor='mm')
    d.line([LED[0] + 9, LED[1], x1 - 30, LED[1]], fill=(24, 8, 8))
    d.text((x1 - 16, LED[1]), 'ON', font=font, fill=(24, 8, 8), anchor='mm')

    # The vent grille at the back left: slats across, lit along their tops.
    gx0, gy0, gx1, gy1 = GRILLE
    d.rectangle([gx0 - 2, gy0 - 1, gx1 + 2, gy1 + 1], fill=rgb(CASE, 0.7))
    for y in range(gy0, gy1, 3):
        d.line([gx0, y, gx1, y], fill=rgb(CASE, 1.5))
        d.line([gx0, y + 1, gx1, y + 1], fill=(10, 10, 12))

    # RESET: the white button in its well, and its name under it.
    rx0, ry0, rx1, ry1 = RESET
    d.rectangle([rx0 - 3, ry0 - 3, rx1 + 3, ry1 + 3], fill=rgb(CASE, 0.6))
    d.rectangle([rx0, ry0, rx1, ry1], fill=(226, 226, 222), outline=(150, 150, 150))
    d.line([rx0 + 1, ry0 + 1, rx1 - 1, ry0 + 1], fill=(255, 255, 255))
    d.text(((rx0 + rx1) // 2, ry1 + 7), 'RESET', font=font, fill=INK, anchor='mm')
    # The power switch: a slider in its channel, a red line on it, ON and OFF under it.
    sx0, sy0, sx1, sy1 = SWITCH
    d.rectangle([sx0 - 2, sy0 - 2, sx1 + 2, sy1 + 2], fill=(12, 12, 14))
    d.rectangle([sx0 + 2, sy0, sx0 + 18, sy1], fill=rgb(CASE, 1.25), outline=(8, 8, 10))
    d.line([sx0 + 10, sy0 + 1, sx0 + 10, sy1 - 1], fill=RED)
    d.text((sx0 + 4, sy1 + 7), 'ON', font=font, fill=INK, anchor='mm')
    d.text((sx1 - 6, sy1 + 7), 'OFF', font=font, fill=INK, anchor='mm')

    # slotPlus, printed in white on the right of the disc.
    word = ImageFont.truetype(str(FONT), 14)
    d.text((556, 22), 'slotPlus', font=word, fill=rgb(INK, 0.92))
    return out


def with_light(img, lit):
    """The power light in the red strip: a dark lens, or lit with its glow."""
    cx, cy = LED
    out = img.copy()
    if lit:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([cx - 9, cy - 6, cx + 9, cy + 6], fill=(255, 90, 60, 130))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(3)))
    d = ImageDraw.Draw(out)
    d.ellipse([cx - 4, cy - 3, cx + 4, cy + 3], fill=(40, 10, 10))
    d.ellipse([cx - 3, cy - 2, cx + 3, cy + 2], fill=(255, 80, 56) if lit else (92, 20, 20))
    if lit:
        d.rectangle([cx - 2, cy - 2, cx, cy - 1], fill=(255, 200, 180))
    return out


def front():
    return open_mouth(with_light(body(), False))


def plugged():
    """A cart in the slot: its black top with the curved grips at each end, the light on."""
    left, right = bay_span()
    b = back()
    d = ImageDraw.Draw(b)
    cart = (34, 34, 38)
    x0, x1 = left + 12, right - 12
    d.rectangle([x0, 2, x1, 30], fill=cart)
    d.line([x0, 2, x1, 2], fill=rgb(cart, 2.2))
    d.line([x0, 3, x1, 3], fill=rgb(cart, 1.5))
    for gx0, gx1 in ((x0, x0 + 30), (x1 - 30, x1)):
        d.rectangle([gx0 + 2, 6, gx1 - 2, 26], fill=rgb(cart, 1.25), outline=rgb(cart, 0.6))
    d.rectangle([x0, 31, x1, 34], fill=(8, 8, 10))
    out = b.copy()
    out.alpha_composite(open_mouth(with_light(body(), True)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_md_back.png', optimize=True)
    front().save(out / 'slot_md_front.png', optimize=True)
    plugged().save(out / 'slot_md_plugged.png', optimize=True)
    print(f'slot_md_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
