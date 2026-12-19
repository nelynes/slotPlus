#!/usr/bin/env python3
"""Cart fronts from slot. for Android (Baggio94/slot-for-android, GPL-3), placed on slotPlus's
cart boxes.

usage: python3 assets/src/android_fronts.py <slot-for-android checkout> [mould ...]

Their fronts are drawn 936 wide (three times a 312 box). Each is resized to three times its
width on our shelf and stood on the foot of its system's box, which is as tall as the system's
tallest cart. For each front this writes <mould>_neutral.png (at three times the box),
<mould>_cart.png (its outline at the box's size) and, with our own insides drawn to the new
outline, <mould>_interior.png and <mould>_board.png. The carts we keep on those boxes are moved
down to the new foot. It prints the Rust constants for crates/slot-ui (boxes and label wells).
"""
import io, os, subprocess, sys
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.normpath(os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
BEFORE = "b46b35b"  # our art before the switch: the old boxes and outlines
K3 = 3

# system box: width, new height, old height
BOX = {
    "nes": (304, 343, 338), "snes": (304, 203, 192), "md": (274, 269, 172),
    "sms": (272, 314, 178), "gg": (352, 414, 329), "ngp": (312, 280, 268), "ws": (352, 211, 211),
}
# ours: (theirs, box, width on our shelf, their label well in their 312-wide units, stretch)
FRONTS = {
    "nes": ("nes", "nes", 304, (126, 0, 145, 239)),
    "fc": ("fc", "nes", 274, (22, 22, 269, 133)),
    "fc_namco": ("fc_namco", "nes", 274, (14, 33, 280, 138)),
    "fc_konami": ("fc_konami", "nes", 274, (27, 25, 214, 159)),
    "snes": ("snes_us", "snes", 304, (63, 0, 185, 84)),
    "sfc": ("snes", "snes", 294, (22, 11, 269, 92)),
    "md": ("md", "md", 274, (48, 0, 216, 179)),
    "mdj": ("md_jp", "md", 274, (39, 0, 232, 175)),
    "md_ea": ("md_ea", "md", 274, (62, 0, 218, 240)),
    "md_accolade": ("md_accolade", "md", 274, (42, 0, 229, 221)),
    "md_codemasters": ("md_codemasters", "md", 274, (52, 0, 214, 211)),
    "md_vr": ("md_vr", "md", 274, (34, 48, 248, 118)),
    "md_sk": ("md_sk", "md", 274, (17, 52, 276, 29)),
    "sms": ("sms", "sms", 272, (8, 4, 296, 42)),
    "sms_jp": ("sms_jp", "sms", 272, (29, 2, 254, 209)),
    "gg": ("gg", "gg", 352, (28, 58, 256, 185)),
    "gg_codemasters": ("gg_codemasters", "gg", 352, (41, 17, 231, 295)),
    "ngp": ("ngp", "ngp", 312, (31, 66, 252, 138)),
    "ws": ("ws", "ws", 352, (10, 26, 293, 108)),
}
# Their decal over a front (kept in its own colours), where it has one.
DECALS = {"ws": "ws_decal", "md_ea": "md_ea_decal"}
OUTLINES = {"ws": "ws_silhouette"}
# The carts we keep, by box: every picture of theirs moves down with the box's foot.
KEPT = {"nes": ["disk"], "snes": ["pack"], "md": ["x32"], "sms": ["smscard"]}
# Our insides, drawn to the new outline: (function's module, name).
INSIDES = {"nes": "nes", "fc": "fc", "snes": "snes", "sfc": "sfc", "sms": "sms", "md": "md", "mdj": "mdj"}
# The other shapes keep their system's board, in an inside drawn to their own outline.
INSIDES.update({"fc_namco": "fc", "fc_konami": "fc", "md_ea": "md", "md_accolade": "md", "md_codemasters": "md",
                "md_vr": "md", "md_sk": "md", "sms_jp": "sms"})
VARIANTS = {"fc_namco": "fc", "fc_konami": "fc", "md_ea": "md", "md_accolade": "md", "md_codemasters": "md",
            "md_vr": "md", "md_sk": "md", "sms_jp": "sms", "gg_codemasters": "gg"}
# The handhelds' plainer insides: seed and screw bosses as carts.py draws them (w, h the old box).
PLAIN = {
    "ws": (13, lambda w, h: [(w * 0.5, h * 0.42, 9), (w * 0.12, h * 0.55, 6), (w * 0.88, h * 0.55, 6)]),
    "gg": (33, lambda w, h: [(w * 0.5, h * 0.2, 9), (w * 0.14, h * 0.6, 6), (w * 0.86, h * 0.6, 6)]),
    "ngp": (43, lambda w, h: [(w * 0.5, h * 0.16, 8), (w * 0.12, h * 0.6, 6), (w * 0.88, h * 0.6, 6)]),
}


def before(name):
    """One of our pictures as it was before the switch, or None."""
    got = subprocess.run(["git", "-C", ASSETS, "show", f"{BEFORE}:assets/{name}.png"], capture_output=True)
    return Image.open(io.BytesIO(got.stdout)).convert("RGBA") if got.returncode == 0 else None


def place(src, box, aw):
    """Their picture at three times `aw` wide, standing on the foot of the box, and where."""
    bw, bh, _ = BOX[box]
    ah = round(src.height / K3 * aw / 312) if box != "ws" else bh
    x0, y0 = (bw - aw) // 2, bh - ah
    out = Image.new("RGBA", (bw * K3, bh * K3), (0, 0, 0, 0))
    out.paste(src.resize((aw * K3, ah * K3), Image.LANCZOS), (x0 * K3, y0 * K3))
    return out, (x0, y0, aw, ah)


def lowered(img, box):
    """A picture on the old box, on the new one: its foot on the new foot."""
    bw, bh, old = BOX[box]
    out = Image.new("RGBA", (bw, bh), (0, 0, 0, 0))
    out.paste(img, ((bw - img.width) // 2, bh - img.height))
    return out


def main():
    theirs = sys.argv[1]
    only = sys.argv[2:]
    import carts as C
    import insides as I

    S = C.S
    consts = []
    for box, (bw, bh, old) in BOX.items():
        consts.append(f"{box.upper()}_BOX: ({bw}, {bh}), top {bh - old}")
        for kept in KEPT.get(box, []):
            for part in ("neutral", "clear", "cart", "interior", "board", "decal"):
                img = before(f"{kept}_{part}")
                if img is not None and bh != old and not only:
                    lowered(img, box).save(os.path.join(ASSETS, f"{kept}_{part}.png"))
    for ours, (name, box, aw, well) in FRONTS.items():
        if only and ours not in only:
            continue
        bw, bh, old = BOX[box]
        src = Image.open(os.path.join(theirs, "assets", "home", f"{name}_neutral.png")).convert("RGBA")
        big, (x0, y0, aw, ah) = place(src, box, aw)
        big.save(os.path.join(ASSETS, f"{ours}_neutral.png"))
        f = aw / 312
        fy = ah / (src.height / K3)
        lx, ly, lw, lh = well
        consts.append(f"{ours.upper()}_LABEL: ({x0 + round(lx * f)}, {y0 + round(ly * fy)}, "
                      f"{round(lw * f)}, {round(lh * fy)})  art ({x0}, {y0}, {aw}, {ah})")
        if ours in DECALS:
            d = Image.open(os.path.join(theirs, "assets", "home", f"{DECALS[ours]}.png")).convert("RGBA")
            place(d, box, aw)[0].save(os.path.join(ASSETS, f"{ours}_decal.png"))
        # The outline at the box's size: the front's own alpha, or their outline where the
        # front leaves part of the cart open (the WonderSwan's contacts).
        alpha = big.getchannel("A")
        if ours in OUTLINES:
            o = Image.open(os.path.join(theirs, "assets", "home", f"{OUTLINES[ours]}.png")).convert("RGBA")
            alpha = place(o, box, aw)[0].getchannel("A")
        mask = alpha.resize((bw, bh), Image.BOX)
        white = Image.new("RGBA", (bw, bh), (255, 255, 255, 0))
        white.putalpha(mask)
        white.save(os.path.join(ASSETS, f"{ours}_cart.png"))
        body_s = np.asarray(alpha.resize((bw * S, bh * S), Image.BILINEAR), np.float32) / 255.0

        if ours in INSIDES:
            orig = I.moulded
            old_full = before(f"{VARIANTS.get(ours, ours)}_cart")

            def patched(c, body, seed, **kw):
                # Where this drawing's canvas sits on the old box and on the new.
                xo = (bw - c.w) // 2
                d = (bh - old) if c.h == old else (ah - c.h)
                c2 = C.Canvas(c.w, c.h + d)
                top = bh - c2.h

                def moved(a):
                    a = np.asarray(a, np.float32)
                    if d >= 0:
                        return np.pad(a, ((d * S, 0), (0, 0)))
                    return a[-d * S:]

                was = np.asarray(old_full.getchannel("A").crop((xo, old - c.h, xo + c.w, old))
                                 .resize((c.W, c.H), Image.BILINEAR), np.float32) / 255.0
                both = ((body > 0.5) & (was > 0.5)).sum() / max(1, ((body > 0.5) | (was > 0.5)).sum())
                new = body_s[top * S:(top + c2.h) * S, xo * S:(xo + c.w) * S]
                kw2 = dict(kw)
                for key in ("bosses", "posts", "pins"):
                    kw2[key] = [(x, y + d, r) for (x, y, r) in kw.get(key, ())]
                kw2["ribs"] = [((ax, ay + d), (bx, by + d), w) for ((ax, ay), (bx, by), w) in kw.get("ribs", ())]
                kw2["ledges"] = [(ax, ay + d, bx, by + d) for (ax, ay, bx, by) in kw.get("ledges", ())]
                if kw.get("code"):
                    kw2["code"] = [((cx, cy + d), words, px) for ((cx, cy), words, px) in kw["code"]]
                if kw.get("board") is not None:
                    kw2["board"] = moved(kw["board"])
                return orig(c2, new if both > 0.9 or ours in VARIANTS else moved(body), seed, **kw2)


            I.moulded = patched
            try:
                inside, board = getattr(I, INSIDES[ours])()
            finally:
                I.moulded = orig
            lowered(inside, box).save(os.path.join(ASSETS, f"{ours}_interior.png"))
            if ours not in VARIANTS:
                lowered(board, box).save(os.path.join(ASSETS, f"{ours}_board.png"))
        elif VARIANTS.get(ours, ours) in PLAIN:
            seed, bosses = PLAIN[VARIANTS.get(ours, ours)]
            c = C.Canvas(bw, bh)
            d = bh - old
            C.interior(c, body_s, seed, [(x, y + d, r) for (x, y, r) in bosses(bw, old)]).save(
                os.path.join(ASSETS, f"{ours}_interior.png"))
            b = before(f"{ours}_board")
            if b is not None and ours not in VARIANTS:
                lowered(b, box).save(os.path.join(ASSETS, f"{ours}_board.png"))
        print("placed", ours, (x0, y0, aw, ah))
    print("\n".join(consts))


if __name__ == "__main__":
    main()
