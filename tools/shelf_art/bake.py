"""Bake the shelf picker's pictures (assets/shelf) from the layered art.

    python3 tools/shelf_art/bake.py <layers dir> [<layers dir> ...] [--consoles assets/consoles]

Each system is kept in layers (a grey layer per part that takes a colour, and fixed ones), one
JSON manifest per system. A system is looked for in each folder in turn, so a folder holding only
some of them goes first. For each it writes `<key>.png`, the system switched off, and
`<key>_lit.png`, what goes over the picture on its screen when it's on (the window's shadow and
reflection, the power light), and `shelf.tsv`, their sizes and where their screens are.

Needs Pillow and numpy.
"""
import argparse
import json
import pathlib

import numpy as np
from PIL import Image

LONG = 640  # px of the longest side: the size it's held up at on the way to its shelf

# key: (manifest, colours, optional layers wanted, width and height in mm, stands on a stand)
SYSTEMS = {
    'gba': ('gba', 'indigo', (), 144, 86),
    'pokedaisy': ('gba', 'pokedaisy', ('gba_print_pokedaisy.png',), 144, 86),
    'gb': ('gb', 'grey', (), 90, 150),
    'gbc': ('gbc', 'teal', (), 78, 133),
    'nds': ('nds', 'white', (), 114.4, 119.5),
    'tg16': ('tg16', 'black', (), 108, 187),
    'ngp': ('ngp', 'blue', (), 130, 79.5),
    'gg': ('gg', 'black', (), 210, 115.5),
    'lynx': ('lynx', 'grey', (), 235, 108),
    'ws': ('ws', 'blue', (), 128, 74),
    'pm': ('pm', 'blue', (), 74, 58),
    'pico8': ('pico8_tray', 'cream', (), 82, 127),
    'recents': ('stacks', 'carts', (), 158, 100),
    'favorites': ('wood', 'walnut', (), 120, 96),
    'box': ('box', 'kraft', (), 120, 96),
}
# The box's paper label, in its own picture's pixels: the handheld writes the name on it.
BOX_LABEL = (146, 312, 442, 440)
CONSOLES = {'nes': ('nes_shelf', 256), 'snes': ('snes_shelf', 242), 'n64': ('n64_shelf', 260),
            'sms': ('sms_shelf', 268), 'md': ('md_shelf', 262),
            'md32x': ('md32x_shelf', 262)}


def rgb(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255


def tinted(im, colour):
    """The carts' own blend (`overlay` in cart.rs): 50% grey is the colour itself."""
    a = np.asarray(im, np.float32) / 255
    g, c = a[..., :3], rgb(colour)[None, None, :]
    a[..., :3] = np.where(g < 0.5, 2 * g * c, c + (1 - c) * (2 * g - 1))
    return Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8), 'RGBA')


def shrunk(im, size):
    """Resized with its edges' colours kept (alpha-weighted)."""
    a = np.asarray(im, np.float32)
    al = a[..., 3:] / 255
    pre = [Image.fromarray((a[..., i:i + 1] * al)[..., 0], 'F').resize(size, Image.LANCZOS) for i in range(3)]
    alpha = np.asarray(Image.fromarray(al[..., 0], 'F').resize(size, Image.LANCZOS))
    out = np.dstack([np.asarray(p) / np.maximum(alpha, 1e-3) for p in pre] + [alpha * 255])
    out[alpha < 1 / 255] = 0
    return Image.fromarray(np.clip(out + 0.5, 0, 255).astype(np.uint8), 'RGBA')


def bbox(im):
    return im.getchannel('A').point(lambda v: 255 if v > 24 else 0).getbbox()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('layers', nargs='+', type=pathlib.Path)
    ap.add_argument('--consoles', type=pathlib.Path, default=pathlib.Path('assets/consoles'))
    ap.add_argument('--out', type=pathlib.Path, default=pathlib.Path('assets/shelf'))
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    rows = ['# key\twidth on the shelf\tstand\tscreens (x y w h, parts of the picture)\tlabel']

    def put(key, off, lit, wmm, hmm, stand, rects, label):
        x0, y0, x1, y1 = bbox(off)
        s = min(1, LONG / max(x1 - x0, y1 - y0))
        size = (round((x1 - x0) * s), round((y1 - y0) * s))
        shrunk(off.crop((x0, y0, x1, y1)), size).save(args.out / f'{key}.png', optimize=True)
        if lit is not None:
            shrunk(lit.crop((x0, y0, x1, y1)), size).save(args.out / f'{key}_lit.png', optimize=True)
        part = lambda r: ' '.join(f'{v:.4f}' for v in ((r[0] - x0) / (x1 - x0), (r[1] - y0) / (y1 - y0), (r[2] - r[0]) / (x1 - x0), (r[3] - r[1]) / (y1 - y0)))
        # Big ones are shrunk a little and small ones grown, so all of them read at this size.
        width = wmm * (150 / max(wmm, hmm)) ** 0.3
        rows.append('\t'.join([key, f'{width:.1f}', str(int(stand)), ','.join(part(r) for r in rects) or '-', part(label) if label else '-']))
        print(key, size)

    for key, (name, colours, extra, wmm, hmm) in SYSTEMS.items():
        folder = next(d for d in args.layers if (d / f'{name}.json').exists())
        man = json.loads((folder / f'{name}.json').read_text())
        colour = man['colours'][colours]
        off = Image.new('RGBA', tuple(man['size']), (0, 0, 0, 0))
        lit = off.copy()
        for layer in man['layers']:
            f = layer.get('file')
            if not f or f == 'box_label.png':
                continue
            if f == 'gba_print.png':
                if not extra:
                    continue
                f = extra[0]
            if not (folder / f).exists():  # a part this drawing of it hasn't got
                continue
            im = Image.open(folder / f).convert('RGBA')
            if layer.get('tint'):
                im = tinted(im, colour[layer['tint']])
            if f.endswith(('_glass.png', '_on.png')):
                lit.alpha_composite(im)
            if not f.endswith('_on.png'):
                off.alpha_composite(im)
        rects = [man[k] for k in ('lcd', 'lcd2') if k in man]
        put(key, off, lit if rects else None, wmm, hmm, True, rects, BOX_LABEL if key == 'box' else None)
    for key, (name, wmm) in CONSOLES.items():
        im = Image.open(args.consoles / f'{name}.png').convert('RGBA')
        x0, y0, x1, y1 = bbox(im)
        w = wmm * 0.74
        put(key, im, None, w, w * (y1 - y0) / (x1 - x0), False, [], None)
    (args.out / 'shelf.tsv').write_text('\n'.join(rows) + '\n')


main()
