"""slotPlus 3.3: the Game Boy board with three core sockets along its foot.

Made from Slot's own empty Game Boy board (assets/gb_board_empty.png): the band along the foot
is cleared to board green, and the board's own socket (outline, body and pads) is laid three
times, at x 42, 123 and 204, over where the two sockets and the post hole were. The chips sit
4 px in from each socket's corner (slot-ui's GB_THREE_U).

    python3 assets/src/gb_board_three.py
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ASSETS = Path(__file__).resolve().parents[1]
SOCKETS_X = [42, 123, 204]
SOCKET = (65, 164, 135, 267)  # the left socket of the two, outline included


def green(w, h, rng):
    n = rng.normal(0, 1, (h, w)).astype(np.float32)
    n = Image.fromarray(((n * 40) + 128).clip(0, 255).astype(np.uint8))
    n = np.array(n.filter(ImageFilter.GaussianBlur(0.8))).astype(np.float32) - 128
    px = np.zeros((h, w, 4), np.float32)
    px[..., 0] = 6 + n * 0.15
    px[..., 1] = 79 + n * 0.45
    px[..., 2] = 44 + n * 0.3
    px[..., 3] = 255
    return Image.fromarray(px.clip(0, 255).astype(np.uint8))


def main():
    src = Image.open(ASSETS / "gb_board_empty.png").convert("RGBA")
    socket = src.crop(SOCKET)
    out = src.copy()
    x0, x1 = SOCKETS_X[0] - 1, SOCKETS_X[-1] + 70
    out.paste(green(x1 - x0, 268 - 163, np.random.default_rng(7)), (x0, 163))
    for x in SOCKETS_X:
        out.alpha_composite(socket, (x - 1, 164))
    out.save(ASSETS / "gb_board_three.png", optimize=True)


if __name__ == "__main__":
    main()
