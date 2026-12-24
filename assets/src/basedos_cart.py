#!/usr/bin/env python3
"""Draw `basedos_cart.png`, 360x212: BasedOS's cart in Check for Updates on the GKD.

`baseos_cart.png` with its label changed to the wordmark of BasedOS's boot screen: "> BasedOS"
and a block cursor, in its green (tools/boot-ui/basedos-splash.c in theycallmeboxy/BasedOS).

The letters are Terminus Font, bold 16x32, Copyright (c) 2010 Dimitar Toshkov Zhekov, under the
SIL Open Font License 1.1.

usage: python3 assets/src/basedos_cart.py
"""

import os

from PIL import Image, ImageDraw

ASSETS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W, H = 16, 32
GREEN, DIM = (0x39, 0xFF, 0x7A), (0x1F, 0x7F, 0x3A)
# The old lettering, inside the label, and the label's own colour.
WORDS = (70, 95, 292, 140)
GROUND = (12, 15, 18)
# The wordmark's size: 5/4 of the font's.
UP, DOWN = 5, 4

GLYPHS = {
    ">": "00000000000000000000000038001c000e000700038001c000e000700038001c001c0038007000e001c0038007000e001c003800000000000000000000000000",
    "B": "0000000000000000000000007ff07ff8703c701c701c701c701c70387ff07ff07038701c701c701c701c701c701c703c7ff87ff0000000000000000000000000",
    "a": "0000000000000000000000000000000000000000000000003ff03ff8003c001c001c1ffc3ffc781c701c701c701c781c3ffc1ffc000000000000000000000000",
    "s": "0000000000000000000000000000000000000000000000001ff03ff8783c7000700078003ff01ff8003c001c001c783c3ff81ff0000000000000000000000000",
    "e": "0000000000000000000000000000000000000000000000001ff03ff8783c701c701c701c7ffc7ffc700070007000781c3ffc1ff8000000000000000000000000",
    "d": "000000000000000000000000001c001c001c001c001c001c1ffc3ffc781c701c701c701c701c701c701c701c701c781c3ffc1ffc000000000000000000000000",
    "O": "0000000000000000000000001ff03ff8783c701c701c701c701c701c701c701c701c701c701c701c701c701c701c783c3ff81ff0000000000000000000000000",
    "S": "0000000000000000000000001ff03ff8783c701c701c70007000700078003ff01ff8003c001c001c001c701c701c783c3ff81ff0000000000000000000000000",
}


def wordmark():
    im = Image.new("RGB", (W * 10, H), GROUND)
    for i, c in enumerate("> BasedOS"):
        if c == " ":
            continue
        rows = bytes.fromhex(GLYPHS[c])
        for y in range(H):
            bits = rows[y * 2] << 8 | rows[y * 2 + 1]
            for x in range(W):
                if bits & (0x8000 >> x):
                    im.putpixel((i * W + x, y), DIM if c == ">" else GREEN)
    ImageDraw.Draw(im).rectangle((9 * W + 1, 4, 10 * W - 2, 4 + H - 7), fill=GREEN)
    big = im.resize((im.width * UP, im.height * UP), Image.NEAREST)
    return big.resize((big.width // DOWN, big.height // DOWN), Image.BOX)


def main():
    cart = Image.open(os.path.join(ASSETS, "baseos_cart.png")).convert("RGBA")
    ImageDraw.Draw(cart).rectangle(WORDS, fill=GROUND + (255,))
    mark = wordmark()
    x0, y0, x1, y1 = WORDS
    cart.paste(mark, ((x0 + x1 - mark.width) // 2, (y0 + y1 - mark.height) // 2))
    cart.save(os.path.join(ASSETS, "basedos_cart.png"))


if __name__ == "__main__":
    main()
