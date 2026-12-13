#!/usr/bin/env python3
"""Draw the label on the back of a slotPlus disk card: its B side.

A disk card has the same plastic on both sides, so START turns it over (as a HuCard
turns) to a label of slotPlus's own in place of the game's: a black band along the top
with a yellow meeple and FAMICOM DISK SYSTEM, a SIDE B box on the left, "This disk
belongs to" with room under it for the player's name, and "2026 SlotPlus+" and MADE IN
JAPAN along the foot. Laid out after the real cards' labels; no maker's name or logo.

It writes `assets/disk_side_b.png`, 150x60: the label well of `disk_cart.png`
(`DISK_LABEL_*` in slot-ui). Slot writes the Nickname on it by hand
(`slot_ui::disk_back_face`; the spot is `DISK_OWNER_*` in board.rs and follows this).

Needs the Inter fonts (Debian: fonts-inter).

usage: python3 assets/src/disk_side_b.py
"""

import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.dirname(HERE)
INTER = "/usr/share/fonts/opentype/inter/"

W, H = 150, 60
K = 8  # drawn this many times over, then scaled down
PAPER = (240, 232, 214, 255)
INK = (22, 22, 24, 255)
WHITE = (255, 255, 255, 255)
YELLOW = (247, 197, 40, 255)
BAND_H = 12.5


def inter(name, px):
    return ImageFont.truetype(INTER + name, round(px * K))


def meeple(d, cx, top, h, fill):
    """A game-piece figure: round head, arms out, legs apart. `h` tall, centred on cx."""
    u = h / 10.0
    pts = [
        (-1.5, 3.0), (-4.6, 4.4), (-4.6, 6.2), (-2.6, 6.4), (-4.2, 10.0), (-1.3, 10.0),
        (0.0, 7.9), (1.3, 10.0), (4.2, 10.0), (2.6, 6.4), (4.6, 6.2), (4.6, 4.4), (1.5, 3.0),
    ]
    d.polygon([((cx + x * u) * K, (top + y * u) * K) for x, y in pts], fill=fill)
    r = 2.1 * u
    d.ellipse(((cx - r) * K, top * K, (cx + r) * K, (top + 2 * r) * K), fill=fill)


def draw():
    img = Image.new("RGBA", (W * K, H * K), PAPER)
    d = ImageDraw.Draw(img)

    def text(x, y, s, font, fill=INK, anchor="la"):
        d.text((x * K, y * K), s, font=font, fill=fill, anchor=anchor)

    # The band along the top: the meeple where the mascot was, then the system's name.
    d.rectangle((0, 0, W * K, BAND_H * K), fill=INK)
    meeple(d, 10.5, 1.6, 9.4, YELLOW)
    text(19, BAND_H / 2 + 0.2, "FAMICOM DISK SYSTEM", inter("Inter-Bold.otf", 7.6), WHITE, "lm")

    # SIDE B, boxed, on the left.
    d.rounded_rectangle((5 * K, 17 * K, 29 * K, 45 * K), radius=2 * K, fill=INK)
    d.rounded_rectangle((6 * K, 18 * K, 28 * K, 44 * K), radius=1.2 * K, fill=PAPER)
    text(17, 23.4, "SIDE", inter("Inter-Bold.otf", 6.4), anchor="mm")
    text(17, 34.6, "B", inter("Inter-Black.otf", 14.5), anchor="mm")

    # Whose disk it is: the name is written under this by hand, on the rule.
    text(90, 19.6, "This disk belongs to", inter("Inter-SemiBold.otf", 5.6), anchor="mm")
    d.rectangle((36 * K, 43.4 * K, 144 * K, 43.9 * K), fill=(22, 22, 24, 150))

    text(5, 53.4, "2026 SlotPlus+", inter("Inter-Bold.otf", 6.2), anchor="lm")
    text(145, 53.4, "MADE IN JAPAN", inter("Inter-Bold.otf", 5.8), anchor="rm")
    return img.resize((W, H), Image.LANCZOS)


if __name__ == "__main__":
    out = os.path.join(ASSETS, "disk_side_b.png")
    draw().save(out)
    print("wrote", out)
