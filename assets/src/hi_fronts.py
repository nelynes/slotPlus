#!/usr/bin/env python3
"""The fronts slotPlus kept, drawn at three times their size to sit beside the fronts from
slot. for Android. The N64 pak, the Satellaview memory pack and its adapter cart, the 32X cart
and its unit, and the DS card are also shaded as those are (`smooth_style`); the rest keep
their stipple, finer.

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
    # Tengen's NES cart, which slot. for Android has no front for.
    "tengen": (["tengen_neutral"], None),
    # Nor for Bandai's Famicom cassette.
    "fc_bandai": (["fc_bandai_neutral"], None),
    "fc_tall": (["fc_tall_neutral"], None),
    "camerica": (["camerica_neutral"], None),
    # Sharper only, as drawn: the carts kept as they were.
    "tg16": (["tg16_neutral", "tg16_clear", "tg16_decal"], None),
    "smscard": (["smscard_neutral", "smscard_clear", "smscard_decal"], (272, 314)),
    "disk": (["disk_neutral", "disk_clear"], (304, 343)),
    "lynx": (["lynx_neutral", "lynx_clear"], None),
    "pm": (["pm_neutral", "pm_clear"], None),
    "pico8": (["pico8_neutral", "pico8_clear"], None),
}
RESTYLED = ("n64", "pack", "bsx", "x32", "x32_adapter", "nds", "tengen", "fc_bandai",
            "fc_tall", "camerica")


def smooth_style(C):
    """Shade as the fronts beside these are: smooth plastic with hardly a stipple, shoulders
    that roll over twice as far, stronger light across softer forms, a broad rolled edge
    with a fine bright line along the top, and deeper shadow in the recesses."""
    import numpy as np
    from scipy import ndimage

    S = C.S
    first = C.bevel

    def bevel(mask, width):
        return first(mask, width * 2.0)

    def rim(body):
        # Worked on a margin, so an edge on the picture's own border is rolled like the rest.
        m = 8 * S
        wide = np.pad(body, m)
        dist = ndimage.distance_transform_edt(wide > 0.5) / S
        smooth = ndimage.gaussian_filter(wide, 3.0 * S)
        gy, gx = np.gradient(smooth)
        norm = np.hypot(gx, gy) + 1e-6
        nx, ny = -gx / norm, -gy / norm
        up, down, left = np.clip(-ny, 0, 1), np.clip(ny, 0, 1), np.clip(-nx, 0, 1)
        side = np.clip(nx, 0, 1)
        broad = np.clip(1 - dist / 5.5, 0, 1) ** 1.6
        fine = np.clip(1.3 - np.abs(dist - 1.0), 0, 1)
        g = broad * (26 * up + 12 * left - 34 * down - 20 * side)
        g += fine * (34 * up + 14 * left - 10 * down)
        g = ndimage.gaussian_filter(g, 0.3 * S)
        return g[m:-m, m:-m]

    def shade(height, body, well, seed, gain=26.0, occlusion=None, smooth=None):
        h = ndimage.gaussian_filter(height, 0.3 * S)
        lit = C.light(h, gain * 1.75)
        # Edges that face the light catch it harder than those that turn away lose it.
        g = C.NEUTRAL + np.where(lit > 0, lit * 1.15, lit)
        if occlusion is not None:
            g -= ndimage.gaussian_filter(occlusion, 0.4 * S) * 1.35
        g += rim(body)
        g += C.grain(height.shape, seed)
        g = np.where(well > 0.5, C.WELL, g)
        return np.clip(g, 0, 255) * body

    C.bevel, C.rim, C.shade = bevel, rim, shade
    return first


def main():
    import carts as C

    C.S, C.OUT = 6, 3
    for mould in sys.argv[1:] or FRONTS:
        C.STIPPLE = 0.14 if mould in RESTYLED else 0.7
        plain = (C.bevel, C.rim, C.shade)
        if mould in RESTYLED:
            smooth_style(C)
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
                if box is not None:
                    out = Image.new("RGBA", (box[0] * 3, box[1] * 3), (0, 0, 0, 0))
                    out.paste(img, ((out.width - img.width) // 2, out.height - img.height))
                    img = out
                img.save(os.path.join(ASSETS, name + ".png"))
                print("drew", name, img.size)
        C.bevel, C.rim, C.shade = plain


if __name__ == "__main__":
    main()
