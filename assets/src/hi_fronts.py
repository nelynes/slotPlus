#!/usr/bin/env python3
"""The fronts slotPlus kept, drawn at three times their size with a finer, fainter stipple, to
sit beside the fronts from slot. for Android: the N64 pak, the Satellaview memory pack and its
adapter cart, the 32X cart and its unit, and the DS card.

usage: python3 assets/src/hi_fronts.py [n64 pack bsx x32 x32_adapter nds]

Each mould's own drawing in carts.py is run with three pixels saved for each of the cart's
(S = 6, OUT = 3) into a scratch folder, and only its front (and clear front) is taken, stood
on the foot of its system's box. Outlines, insides and boards stay as carts.py draws them.
"""
import os, sys, tempfile
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.normpath(os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
# mould: (pictures to take, the box they stand on at 1x or None for their own)
FRONTS = {
    "n64": (["n64_neutral", "n64_clear"], None),
    "pack": (["pack_neutral", "pack_clear"], (304, 203)),
    "bsx": (["bsx_adapter"], None),
    "x32": (["x32_neutral", "x32_clear"], (274, 269)),
    "x32_adapter": (["x32_adapter"], None),
    "nds": (["nds_neutral", "nds_clear"], None),
    # Sharper only, as drawn: the carts kept as they were.
    "tg16": (["tg16_neutral", "tg16_clear", "tg16_decal"], None),
    "smscard": (["smscard_neutral", "smscard_clear", "smscard_decal"], (272, 314)),
    "disk": (["disk_neutral", "disk_clear"], (304, 343)),
    "lynx": (["lynx_neutral", "lynx_clear"], None),
    "pm": (["pm_neutral", "pm_clear"], None),
    "pico8": (["pico8_neutral", "pico8_clear"], None),
}
RESTYLED = ("n64", "pack", "x32", "nds")


def moulded(img):
    """Give a front the fuller, softer modelling of the fronts beside it: its relief a little
    stronger, a broad highlight rolling over its upper edges and a shadow under its lower
    ones, and a slight fall of light from top to foot."""
    import numpy as np
    from scipy import ndimage

    a = np.asarray(img, np.float32)
    grey, alpha = a[..., 0], a[..., 3] / 255.0
    g = 128.0 + (grey - 128.0) * 1.45
    wide = ndimage.gaussian_filter(alpha, 9.0)
    gy, gx = np.gradient(wide)
    g += (gx * 0.35 + gy * 0.94) * 420.0 * (alpha > 0)
    near = ndimage.gaussian_filter(alpha, 3.0)
    gy, gx = np.gradient(near)
    g += (gx * 0.35 + gy * 0.94) * 160.0 * (alpha > 0)
    ys = np.linspace(5.0, -7.0, a.shape[0], dtype=np.float32)[:, None]
    g += ys
    g = np.clip(g, 0, 255)
    out = np.dstack([g, g, g, a[..., 3]]).round().astype(np.uint8)
    return Image.fromarray(out, "RGBA")


def main():
    import carts as C

    C.S, C.OUT = 6, 3
    for mould in sys.argv[1:] or FRONTS:
        C.STIPPLE = 0.45 if mould in RESTYLED else 0.7
        names, box = FRONTS[mould]
        with tempfile.TemporaryDirectory() as tmp:
            C.ASSETS = tmp
            # What a drawing reads back in (the adapter cart's printed label).
            import shutil
            shutil.copy(os.path.join(ASSETS, "bsx_label.png"), tmp)
            try:
                import insides
                insides.ASSETS = tmp
            except Exception:
                pass
            C.MOULDS[mould]()
            for name in names:
                path = os.path.join(tmp, name + ".png")
                if not os.path.exists(path):
                    continue
                img = Image.open(path).convert("RGBA")
                if name.endswith("_neutral") and mould in RESTYLED:
                    img = moulded(img)
                if box is not None:
                    out = Image.new("RGBA", (box[0] * 3, box[1] * 3), (0, 0, 0, 0))
                    out.paste(img, ((out.width - img.width) // 2, out.height - img.height))
                    img = out
                img.save(os.path.join(ASSETS, name + ".png"))
                print("drew", name, img.size)


if __name__ == "__main__":
    main()
