#!/usr/bin/env python3
"""Draw the N64's cart slot for Cart Slot set to Bespoke (slotPlus, GKD).

    tools/slot_art/n64.py [--out DIR] [--choice a|b|c]

The three strips are the size of Slot's (720x58) with its mouth cut out in the
same place, so a cart goes in the same way. They are the N64's top from
straight above, taken from the same model as the console art
(tools/console_art/n64.py and n64_render.c), the console's whole width across
the strip: the low deck at the back with the cartridge slot's lighter grey
flaps in it, and in front of the slot (drawn in closer together, as the strip
is short) the round arch scooped out of the dome with the vents on its slope.
slotPlus is pressed into the deck on the right. No maker's names or marks.

The user chose b (2026-12-14) of:
  a  as the console is: the deck, the slot, the arch and its vents.
  b  the same, with POWER and RESET brought back onto the deck either side
     (they are really at the front, beside the lid), and the power light.
  c  the deck and the slot alone.
"""

import argparse
import importlib.util
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from strip import FONT, H, ROOT, W, embossed, mouth, near, open_mouth, rgb  # noqa: F401

spec = importlib.util.spec_from_file_location('n64_art', ROOT / 'tools/console_art/n64.py')
art = importlib.util.module_from_spec(spec)
spec.loader.exec_module(art)

CASE = (62, 60, 66)
CART = (154, 156, 162)
LED = (66, 49)             # the power light's centre, as the NES's (`NES_LIGHT`)
SS = 4
# Rows 0..SPLIT show the deck from behind the slot to its front edge; the rest, the arch.
ROWS = {'a': (166.0, 143.0, 41, 98.0), 'b': (166.0, 143.0, 41, 98.0), 'c': (168.0, 142.5, 58, 142.0)}


def bay_span():
    xs = np.where(mouth()[2])[0]
    return int(xs.min()), int(xs.max())


def top(choice):
    """The console's top from straight above, as the strip."""
    shape = dict(art.SHAPE)
    if choice == 'b':
        # POWER and RESET on the deck either side of the slot, small, clear of the battery
        # and clock printed over the strip's ends.
        shape.update(POWER_X=-68.0, POWER_Y=155.0, RESET_X=68.0, RESET_Y=155.0, SWITCH=0.5)
    saved = dict(art.SHAPE)
    art.SHAPE.update(shape)
    try:
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            exe = art.build(tmp)
            t, f = art.top_details(), art.front_details()
            (tmp / 'top.rgba').write_bytes(t.tobytes())
            (tmp / 'front.rgba').write_bytes(f.tobytes())
            y0, ys, split, y1 = ROWS[choice]
            args = [W, H, SS, 0, 0, 1, 0, 0, 1000, -0.35, 0.45, 1.0, tmp / 'top.rgba', *t.size,
                    tmp / 'front.rgba', *f.size, tmp / 'out.rgba', y0, ys, split, y1]
            subprocess.run([str(exe)] + [str(a) for a in args], check=True)
            img = Image.frombytes('RGBA', (W * SS, H * SS), (tmp / 'out.rgba').read_bytes())
    finally:
        art.SHAPE.clear()
        art.SHAPE.update(saved)
    img = img.resize((W, H), Image.Resampling.LANCZOS)
    # Seen from straight above everything is lit full on: brought down to the charcoal it is.
    a = np.array(img).astype(float)
    a[:, :, :3] *= 0.74
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), 'RGBA')


def back():
    """Seen through the mouth: the slot's dark throat behind its grey flaps."""
    left, right = bay_span()
    img = Image.new('RGBA', (W, H), art.FLAP + (255,))
    d = ImageDraw.Draw(img)
    d.rectangle([left + 8, 8, right - 8, H], fill=(22, 22, 26))
    d.rectangle([left + 8, 8, right - 8, 10], fill=(10, 10, 12))
    for y in (12, 13):
        d.line([left + 10, y, right - 10, y], fill=rgb(art.FLAP, 0.6))
    d.line([left + 12, 30, right - 12, 30], fill=(60, 60, 66))
    return img


def body(choice):
    img = top(choice)
    d = ImageDraw.Draw(img)
    left, right = bay_span()
    # slotPlus pressed into the deck, on the right (the battery and clock sit over the ends).
    x = 596 if choice != 'b' else 634
    embossed(d, (x, 24), 'slotPlus', 14, CASE)
    if choice == 'b':
        cx, cy = LED
        d.rounded_rectangle([cx - 7, cy - 5, cx + 7, cy + 5], radius=3, fill=rgb(CASE, 0.7), outline=rgb(CASE, 0.5))
    arr = np.array(img)
    rim = near(mouth(), 2)
    arr[rim, :3] = (arr[rim, :3] * 0.72).astype(np.uint8)
    return Image.fromarray(arr, 'RGBA')


def with_light(img, lit, choice):
    """The power light (choice b): a dark red lens, or lit with its glow round it."""
    if choice != 'b':
        return img
    cx, cy = LED
    out = img.copy()
    if lit:
        glow = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        ImageDraw.Draw(glow).ellipse([cx - 10, cy - 8, cx + 10, cy + 8], fill=(255, 60, 40, 130))
        out.alpha_composite(glow.filter(ImageFilter.GaussianBlur(4)))
    d = ImageDraw.Draw(out)
    d.ellipse([cx - 4, cy - 3, cx + 4, cy + 3], fill=(26, 18, 18))
    d.ellipse([cx - 3, cy - 2, cx + 3, cy + 2], fill=(255, 70, 48) if lit else (96, 26, 24))
    if lit:
        d.rectangle([cx - 2, cy - 2, cx, cy - 1], fill=(255, 190, 170))
    return out


def strips(choice):
    b = body(choice)
    front = open_mouth(with_light(b, False, choice))
    # A Game Pak in the slot: its grey top from above, a seam either side of its raised middle.
    left, right = bay_span()
    plugged = back()
    d = ImageDraw.Draw(plugged)
    x0, x1 = left + 6, right - 6
    d.rounded_rectangle([x0, 2, x1, 34], radius=5, fill=CART)
    d.line([x0 + 4, 3, x1 - 4, 3], fill=rgb(CART, 1.2))
    d.rectangle([x0 + 3, 32, x1 - 3, 35], fill=rgb(CART, 0.55))
    for x in (x0 + 58, x1 - 58):
        d.line([x, 3, x, 32], fill=rgb(CART, 0.66))
        d.line([x + 1, 3, x + 1, 32], fill=rgb(CART, 1.12))
    plugged.alpha_composite(open_mouth(with_light(b, True, choice)))
    return back(), front, plugged


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out', default=str(ROOT / 'assets'))
    ap.add_argument('--choice', default='b', choices=sorted(ROWS))
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for name, img in zip(('back', 'front', 'plugged'), strips(args.choice)):
        img.save(out / f'slot_n64_{name}.png', optimize=True)
    print(f'slot_n64_back/front/plugged.png (choice {args.choice}) in {out}')


if __name__ == '__main__':
    main()
