#!/usr/bin/env python3
"""Draw the Famicom Disk System drive that rises over the NES slot (slotPlus, GKD).

    tools/slot_art/diskdrive.py [--out DIR]

When a disk card is under the hand on the NES shelf, the drive slides up from the foot
of the screen until it covers the NES's cartridge bay, and disks go into it (the user,
2026-12-12). It is a little wider than the bay and is drawn in the middle of a strip
the size of Slot's (720x58), clear either side, after the user's reference photographs:
the dark red case's lip along the top and its foot along the bottom, and between them
the black face with the disk slot, the yellow eject button, the lamp on the right, a
blank plate on the left and the ribbed grilles in the lower corners. Where the maker's
name was it says slotPlus.

Writes slot_fds_back.png (the slot's inside, behind the disk), slot_fds_front.png (the
face, open where the disk goes in) and slot_fds_plugged.png (the whole strip a menu
shows with a disk in: the NES behind, its light on, and the drive with its lamp on).
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from strip import FONT, H, ROOT, W, grain

import nes

RED = (150, 28, 36)       # the case
FACE = (34, 34, 38)       # the black face
YELLOW = (240, 190, 40)   # the eject button
WIDE = 320                # the drive, a little wider than the NES's bay (256)
X0 = (W - WIDE) // 2
X1 = X0 + WIDE
LIP, FOOT = 6, 45         # the lip's foot, and where the case's foot begins
SLOT = (X0 + 75, X0 + 245, 34)   # the disk slot: left, right, and its floor
LAMP = (X1 - 46, 21)      # the lamp's centre


def shaded(colour, seed, top=1.08, bottom=0.9):
    ys = np.linspace(top, bottom, H)[:, None]
    v = ys * grain(seed, 0.02)
    return np.clip(v[:, :, None] * np.array(colour, float), 0, 255)


def outline():
    """The drive's silhouette: square shoulders, the foot's corners cut in."""
    m = Image.new('L', (W, H), 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle([X0, 0, X1 - 1, H + 6], radius=3, fill=255)
    d.polygon([(X0, FOOT + 3), (X0 + 7, H), (X0, H)], fill=0)
    d.polygon([(X1, FOOT + 3), (X1 - 8, H), (X1, H)], fill=0)
    return np.array(m)


def back():
    """Inside the slot: dark, with the tray's brass shim catching the light."""
    sx0, sx1, floor = SLOT
    img = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rectangle([sx0, 0, sx1, floor + 6], fill=(14, 14, 16, 255))
    d.rectangle([sx0 + 6, floor - 6, sx1 - 6, floor - 4], fill=(46, 46, 52, 255))
    cx = (sx0 + sx1) // 2
    d.rectangle([cx - 22, floor - 11, cx + 22, floor - 7], fill=(150, 118, 52, 255))
    d.line([cx - 22, floor - 11, cx + 22, floor - 11], fill=(214, 180, 96, 255))
    return img


def face(lamp_on):
    sx0, sx1, floor = SLOT
    red = shaded(RED, 31)
    black = shaded(FACE, 32, 1.1, 0.92)
    ys = np.arange(H)[:, None] * np.ones((1, W))
    img = np.where(((ys < LIP) | (ys >= FOOT))[:, :, None], red, black)
    # The lip's lit top edge and the shadow it throws; the foot's lit shoulder.
    img[0] *= 1.35
    img[LIP - 1] *= 0.7
    img[LIP] *= 0.6
    img[FOOT] *= 1.3
    img[FOOT + 1] *= 1.12
    img[H - 2:] *= 0.75
    out = Image.fromarray(np.dstack([img, outline().astype(float)]).astype(np.uint8), 'RGBA')
    d = ImageDraw.Draw(out)
    edge, lit = (12, 12, 14), (78, 78, 86)
    # The blank plate on the left and the lamp's plate on the right.
    for x0, x1 in ((X0 + 8, X0 + 62), (X1 - 62, X1 - 8)):
        d.rectangle([x0, LIP + 4, x1, 31], outline=edge)
        d.line([x0 + 1, 31, x1, 31], fill=lit)
        d.line([x1, LIP + 5, x1, 31], fill=lit)
    # The grilles in the lower corners.
    for x0, x1 in ((X0 + 8, X0 + 66), (X1 - 66, X1 - 8)):
        for y in (35, 38, 41):
            d.line([x0, y, x1, y], fill=edge)
            d.line([x0, y + 1, x1, y + 1], fill=(58, 58, 64))
    # The slot's frame, and the thumb notch under its middle.
    d.rectangle([sx0 - 5, LIP + 2, sx1 + 5, floor + 5], outline=edge)
    d.line([sx0 - 4, floor + 5, sx1 + 5, floor + 5], fill=lit)
    cx = (sx0 + sx1) // 2
    d.polygon([(cx - 24, floor), (cx + 24, floor), (cx + 19, floor + 8), (cx - 19, floor + 8)], fill=(20, 20, 22))
    # The yellow eject button, and the name.
    bx = sx1 - 44
    d.rounded_rectangle([bx, floor + 2, bx + 26, floor + 9], radius=1, fill=YELLOW, outline=(120, 90, 10))
    d.line([bx + 2, floor + 3, bx + 24, floor + 3], fill=(255, 228, 130))
    font = ImageFont.truetype(str(FONT), 9)
    d.text((sx0 + 2, floor + 6), 'slotPlus', font=font, fill=(226, 226, 220), anchor='lm')
    # The lamp: dark, or lit with its glow on the plate.
    lx, ly = LAMP
    if lamp_on:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([lx - 8, ly - 7, lx + 8, ly + 7], fill=(255, 50, 40, 130))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(3)))
        d = ImageDraw.Draw(out)
    d.ellipse([lx - 3, ly - 3, lx + 3, ly + 3], fill=(60, 14, 16))
    d.ellipse([lx - 2, ly - 2, lx + 2, ly + 2], fill=(255, 64, 48) if lamp_on else (112, 24, 26))
    if lamp_on:
        d.point((lx - 1, ly - 1), fill=(255, 200, 180))
    d.polygon([(lx + 8, ly), (lx + 12, ly - 3), (lx + 12, ly + 3)], fill=(190, 190, 184))
    # Open where the disk goes in, down from the top edge.
    a = np.array(out)
    a[: floor, sx0:sx1, 3] = 0
    return Image.fromarray(a, 'RGBA')


def front():
    return face(False)


def plugged():
    """What a menu shows with a disk in: the NES behind with its light on, and the drive
    with a yellow disk card's foot in its slot and its lamp on."""
    sx0, sx1, floor = SLOT
    out = nes.back()
    out.alpha_composite(nes.open_mouth(nes.with_light(nes.body(), True)))
    out.alpha_composite(back())
    d = ImageDraw.Draw(out)
    disk = (240, 180, 30)
    x0, x1 = sx0 + 9, sx1 - 9
    d.rectangle([x0, 4, x1, floor - 2], fill=disk)
    d.line([x0, 4, x1, 4], fill=(255, 220, 110))
    d.rectangle([x0 + 8, 9, x1 - 8, 22], fill=(206, 150, 18))
    out.alpha_composite(face(True))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    out = Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    back().save(out / 'slot_fds_back.png', optimize=True)
    front().save(out / 'slot_fds_front.png', optimize=True)
    plugged().save(out / 'slot_fds_plugged.png', optimize=True)
    print(f'slot_fds_back/front/plugged.png in {out}')


if __name__ == '__main__':
    main()
