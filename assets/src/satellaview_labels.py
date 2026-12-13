#!/usr/bin/env python3
"""Draw slotPlus's own Satellaview labels, after the real ones but with our own marks.

- `pack_label.png`, 120x28: the memory pack's label (`PACK_LABEL_*` in slot-ui). A white
  label with a satellite emblem, a slotPlus+ box and サテラビュー along the top, a ruled
  line where slot writes the game's title by hand (`PACK_TITLE_*` in board.rs follows
  this), and a small code at the foot.
- `bsx_label.png`, 246x87: the adapter cart's label (`BSX_LABEL` in carts.py). White
  above, a yellow skyline below, two emblems on the left, スロットプラス and
  衛星放送専用カセット, a slotPlus+ box, SP-X in sunset letters with SATELLAVIEW under it, and
  St.PLUS where the broadcaster's mark was.

No maker's name or logo. Needs the Inter fonts (Debian: fonts-inter) and Noto Sans CJK
(fonts-noto-cjk).

usage: python3 assets/src/satellaview_labels.py
"""

import os
import random

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.dirname(HERE)
INTER = "/usr/share/fonts/opentype/inter/"
CJK = "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc"
CJK_BLACK = "/usr/share/fonts/opentype/noto/NotoSansCJK-Black.ttc"
K = 8

PAPER = (250, 250, 246, 255)
INK = (24, 24, 30, 255)
NAVY = (30, 40, 96, 255)
GREY_INK = (90, 90, 96, 255)
YELLOW = (250, 236, 104, 255)
SKY_YELLOW = (252, 244, 160, 255)


def inter(name, px):
    return ImageFont.truetype(INTER + name, round(px * K))


def cjk(px, black=False):
    # Index 0 of the collection is Japanese.
    return ImageFont.truetype(CJK_BLACK if black else CJK, round(px * K), index=0)


def satellite(d, cx, cy, s, fill):
    """A little satellite: a body, two panels out on arms, and a dish. `s` across."""
    u = s / 10.0
    def box(x0, y0, x1, y1):
        d.rectangle(((cx + x0 * u) * K, (cy + y0 * u) * K, (cx + x1 * u) * K, (cy + y1 * u) * K), fill=fill)
    box(-1.4, -1.6, 1.4, 1.6)  # body
    box(-4.9, -1.0, -2.0, 1.0)  # panels
    box(2.0, -1.0, 4.9, 1.0)
    box(-2.0, -0.2, -1.4, 0.2)  # arms
    box(1.4, -0.2, 2.0, 0.2)
    r = 1.3 * u
    d.ellipse(((cx - r) * K, (cy - 1.6 * u - 2 * r) * K, (cx + r) * K, (cy - 1.6 * u) * K), fill=fill)


def pill(d, x0, y0, x1, y1, words, font, ink=INK, paper=PAPER):
    r = (y1 - y0) / 2
    d.rounded_rectangle((x0 * K, y0 * K, x1 * K, y1 * K), radius=r * K, fill=ink)
    w = 0.45
    d.rounded_rectangle(((x0 + w) * K, (y0 + w) * K, (x1 - w) * K, (y1 - w) * K), radius=(r - w) * K, fill=paper)
    d.text(((x0 + x1) / 2 * K, (y0 + y1) / 2 * K + 0.2 * K), words, font=font, fill=ink, anchor="mm")


def pack_label():
    W, H = 120, 28
    img = Image.new("RGBA", (W * K, H * K), PAPER)
    d = ImageDraw.Draw(img)
    # The emblem: a navy disc with the satellite in it, where the console's mark was.
    d.ellipse((2.5 * K, 3.5 * K, 20.5 * K, 21.5 * K), fill=NAVY)
    d.arc((4.5 * K, 9.5 * K, 18.5 * K, 15.5 * K), 190, 350, fill=(250, 210, 70, 255), width=int(0.9 * K))
    satellite(d, 11.5, 12.5, 11, PAPER)
    # Along the top: slotPlus+ in its box, then サテラビュー.
    pill(d, 24, 2.4, 47, 8.2, "slotPlus+", inter("Inter-Bold.otf", 4.2))
    d.text((50 * K, 5.3 * K), "サテラビュー", font=cjk(5.6), fill=INK, anchor="lm")
    d.text((86.5 * K, 5.3 * K), "8M PACK", font=inter("Inter-Black.otf", 4.6), fill=INK, anchor="lm")
    # The line the title is written on.
    d.rectangle((24 * K, 21.2 * K, 116 * K, 21.6 * K), fill=(40, 40, 48, 140))
    d.text((70 * K, 24.9 * K), "BSMC-SP-2026", font=inter("Inter-SemiBold.otf", 2.9), fill=GREY_INK, anchor="mm")
    d.text((11.5 * K, 24.9 * K), "8M", font=inter("Inter-Black.otf", 3.2), fill=NAVY, anchor="mm")
    return img.resize((W, H), Image.LANCZOS)


def gradient_text(img, x, y, words, font, stops, shadow=(2.0, 2.2)):
    """Sunset lettering with a black block shadow, as on the real cart's title."""
    W, H = img.size
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).text((x * K, y * K), words, font=font, fill=255, anchor="mm")
    bbox = mask.getbbox()
    # The block shadow, stepped out down and right.
    black = Image.new("RGBA", (W, H), INK)
    steps = 8
    for k in range(1, steps + 1):
        off = Image.new("L", (W, H), 0)
        off.paste(mask, (int(shadow[0] * K * k / steps), int(shadow[1] * K * k / steps)))
        img.paste(black, (0, 0), off)
    top, bottom = bbox[1], bbox[3]
    grad = Image.new("RGBA", (W, H))
    gd = ImageDraw.Draw(grad)
    for row in range(top, bottom + 1):
        t = (row - top) / max(1, bottom - top)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t0 <= t <= t1:
                u = (t - t0) / (t1 - t0)
                c = tuple(int(c0[i] + (c1[i] - c0[i]) * u) for i in range(3)) + (255,)
                gd.line(((0, row), (W, row)), fill=c)
                break
    img.paste(grad, (0, 0), mask)
    return bbox


def bsx_label():
    W, H = 246, 87
    img = Image.new("RGBA", (W * K, H * K), PAPER)
    d = ImageDraw.Draw(img)
    # The skyline: a yellow foot with buildings standing up into the white.
    rnd = random.Random(7)
    x = 26.0
    while x < W:
        bw = rnd.uniform(6, 14)
        top = rnd.uniform(30, 52)
        d.rectangle((x * K, top * K, (x + bw) * K, H * K), fill=SKY_YELLOW)
        if rnd.random() < 0.4:
            d.rectangle(((x + bw * 0.3) * K, (top - rnd.uniform(3, 7)) * K, (x + bw * 0.7) * K, top * K), fill=SKY_YELLOW)
        x += bw + rnd.uniform(-1, 3)
    d.rectangle((0, 56 * K, W * K, H * K), fill=YELLOW)
    d.rectangle((0, 0, 26 * K, H * K), fill=PAPER)
    d.rectangle((0, 58 * K, 26 * K, H * K), fill=YELLOW)

    # Two emblems down the left.
    d.rounded_rectangle((5 * K, 5 * K, 22 * K, 22 * K), radius=2 * K, fill=NAVY)
    satellite(d, 13.5, 14.2, 12, PAPER)
    d.text((13.5 * K, 24.6 * K), "SATELLITE", font=inter("Inter-Bold.otf", 2.4), fill=INK, anchor="mm")
    d.ellipse((6 * K, 28 * K, 21 * K, 43 * K), fill=NAVY)
    d.arc((4 * K, 32.5 * K, 23 * K, 38.5 * K), 0, 360, fill=(250, 210, 70, 255), width=int(1.0 * K))
    d.ellipse((11 * K, 33 * K, 16 * K, 38 * K), fill=(240, 96, 70, 255))
    # The words along the top, and slotPlus+ in its box at the right.
    d.text((27 * K, 8.4 * K), "スロットプラス", font=cjk(8.4), fill=INK, anchor="lm")
    d.text((27 * K, 18.0 * K), "衛星放送専用カセット", font=cjk(7.6), fill=INK, anchor="lm")
    pill(d, 199, 4.5, 240, 13.5, "slotPlus+", inter("Inter-Bold.otf", 6.4))
    # The title, in sunset colours, and its tag line.
    sunset = [(0.0, (70, 40, 150)), (0.35, (200, 40, 110)), (0.6, (236, 60, 40)), (0.82, (250, 150, 40)), (1.0, (255, 226, 80))]
    bbox = gradient_text(img, 124, 47, "SP-X", inter("Inter-Black.otf", 36), sunset)
    d = ImageDraw.Draw(img)
    for (fx, fy, c) in ((0.14, 0.3, (240, 60, 60)), (0.38, 0.62, (60, 180, 90)), (0.63, 0.25, (250, 210, 60)), (0.86, 0.55, (60, 150, 230))):
        px = bbox[0] + (bbox[2] - bbox[0]) * fx
        py = bbox[1] + (bbox[3] - bbox[1]) * fy
        r = 1.5 * K
        d.ellipse((px - r, py - r, px + r, py + r), fill=c + (255,))
    d.text((124 * K, 72.5 * K), "SATELLAVIEW", font=inter("Inter-Black.otf", 7.0), fill=INK, anchor="mm")
    # The broadcaster's place: our own.
    d.text((222 * K, 52 * K), "St.PLUS", font=inter("Inter-BlackItalic.otf", 8.6), fill=INK, anchor="mm")
    d.text((222 * K, 66 * K), "© 2026 slotPlus+", font=inter("Inter-Bold.otf", 4.4), fill=INK, anchor="mm")
    # The codes at the foot on the left.
    small = inter("Inter-SemiBold.otf", 4.2)
    for k, words in enumerate(("G-2026SP", "SHVC-ZSPJ-JPN", "MADE IN JAPAN")):
        d.text((5 * K, (61 + k * 5.4) * K), words, font=small, fill=INK, anchor="lm")
    return img.resize((W, H), Image.LANCZOS)


if __name__ == "__main__":
    for name, draw in (("pack_label.png", pack_label), ("bsx_label.png", bsx_label)):
        out = os.path.join(ASSETS, name)
        draw().save(out)
        print("wrote", out)
