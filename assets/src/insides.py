"""slotPlus (GKD): the insides of the NES, SNES and N64 carts, redrawn (2026-12-15).

The user found the first boards much plainer than the GBA's and Game Boy's, and the shell
around them flat and empty. These boards follow the Game Boy board's look: a dark green
solder mask with a mottle, darker traces routed square with chamfered corners, pale tinned
vias, navy chips with silver gull-wing legs in white silkscreen boxes, plated mounting
holes, and gold contacts shaded like the real ones. The shell's inside is moulded plastic:
a wall round the edge with a lit lip, a floor below it, ribs, screw bosses and the posts
that come up through the board's holes, ejector-pin rings, a resin code and cavity number,
and the board's shadow.

Used by carts.py (`python3 assets/src/carts.py snes` and so on); `python3
assets/src/insides.py snes` draws only the inside, for trying it out.
"""
import os
import sys

import numpy as np
from PIL import ImageDraw
from scipy import ndimage

import carts as K
from carts import Canvas, S, f, soft, grain, paint, down

MASK = np.array([5, 70, 36], np.float32)
MASK_DARK = np.array([1, 38, 17], np.float32)
TINNED = np.array([182, 188, 128], np.float32)
SILK = np.array([222, 230, 224], np.float32)
NAVY = np.array([6, 18, 36], np.float32)
SILVER = np.array([214, 216, 212], np.float32)
GOLD = np.array([196, 150, 64], np.float32)


# --------------------------------------------------------------------------
# The board.

class Board:
    """A board being painted: its region (a supersampled mask), its colour, and the holes
    that go through it (cut from its alpha, so the shell's posts show)."""

    def __init__(self, c, region, seed, mask=None, mask_dark=None):
        self.c = c
        self.mask = np.array(mask if mask is not None else MASK, np.float32)
        self.mask_dark = np.array(mask_dark if mask_dark is not None else MASK_DARK, np.float32)
        self.seed = seed
        self.rng = np.random.default_rng(seed)
        self.region = region
        self.holes = c.layer()
        h, w = c.H, c.W
        rgb = np.ones((h, w, 3), np.float32) * self.mask
        # A mottle in the mask, a fine grain, and a faint sheen from the top left.
        n = self.rng.normal(0, 1, (h // 12 + 1, w // 12 + 1))
        n = ndimage.gaussian_filter(n, 1.6)
        n = np.kron(n / max(n.std(), 1e-6), np.ones((12, 12)))[:h, :w]
        rgb += n[..., None].astype(np.float32) * np.array([0.6, 5.0, 2.4], np.float32)
        rgb += grain((h, w), seed + 1, 2.6)[..., None] * np.array([0.3, 1.0, 0.6], np.float32)
        ys, xs = np.mgrid[0:h, 0:w].astype(np.float32)
        sheen = 1.0 - (xs / w * 0.5 + ys / h * 0.5)
        rgb *= (0.92 + 0.16 * sheen)[..., None]
        self.rgb = rgb
        self.traces = c.layer()
        self.d = ImageDraw.Draw(self.traces)
        self.via_at = []
        self.pads = c.layer()

    # Traces: square runs with their corners cut at 45 degrees, as boards are routed.
    def run(self, pts, width=1.0):
        out = [pts[0]]
        for a, b, cc in zip(pts, pts[1:], pts[2:]):
            ax, ay = a
            bx, by = b
            cx, cy = cc
            l1 = max(abs(bx - ax), abs(by - ay), 1e-6)
            l2 = max(abs(cx - bx), abs(cy - by), 1e-6)
            k = min(3.0, l1 / 2, l2 / 2)
            out.append((bx - (bx - ax) / l1 * k, by - (by - ay) / l1 * k))
            out.append((bx + (cx - bx) / l2 * k, by + (cy - by) / l2 * k))
        out.append(pts[-1])
        self.d.line([(x * S, y * S) for x, y in out], fill=255, width=max(1, int(width * 1.5 * S)), joint="curve")

    def wander(self, count, area, keep, width=0.6, seed=0):
        """Traces through the free space, as a real board's fill the room between its parts:
        square runs with a corner or two, a via at each end. `area` is (x0, y0, x1, y1);
        `keep` lists rectangles to stay out of."""
        rng = np.random.default_rng(self.seed * 7 + seed)
        ax0, ay0, ax1, ay1 = area
        inside = down(self.region) > 0.99

        def free(x, y):
            xi, yi = int(x), int(y)
            if not (0 <= xi < self.c.w and 0 <= yi < self.c.h) or not inside[yi, xi]:
                return False
            return not any(k0 - 2 <= x <= k2 + 2 and k1 - 2 <= y <= k3 + 2 for (k0, k1, k2, k3) in keep)

        def clear(a, b):
            n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1])) / 1.5) + 2
            return all(free(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for t in np.linspace(0, 1, n))

        made = 0
        for _ in range(count * 30):
            if made >= count:
                break
            x, y = rng.uniform(ax0, ax1), rng.uniform(ay0, ay1)
            x, y = round(x / 2.5) * 2.5, round(y / 2.5) * 2.5
            if not free(x, y):
                continue
            pts = [(x, y)]
            horizontal = rng.random() < 0.5
            for leg in range(int(rng.integers(1, 4))):
                L = rng.uniform(10, 46) * rng.choice([-1, 1])
                nx, ny = (x + L, y) if horizontal else (x, y + L)
                nx, ny = round(nx / 2.5) * 2.5, round(ny / 2.5) * 2.5
                if not clear((x, y), (nx, ny)):
                    break
                pts.append((nx, ny))
                x, y = nx, ny
                horizontal = not horizontal
            if len(pts) < 2:
                continue
            self.run(pts, width)
            self.via(*pts[0], 1.3)
            self.via(*pts[-1], 1.3)
            made += 1

    def via(self, x, y, r=1.6):
        self.via_at.append((x, y, r))

    def hole(self, x, y, r, gold=False):
        """A plated mounting hole: a tinned (or gold) ring and nothing in the middle."""
        c = self.c
        c.ellipse(self.holes, x - r, y - r, x + r, y + r)
        if gold:
            self.gold_at = getattr(self, "gold_at", []) + [(x, y, r + 2.6)]
        else:
            self.via_at.append((x, y, r + 1.8))

    def fill_traces(self):
        t = soft(f(self.traces), 0.15)
        # The copper under the mask is a shade darker, with a faint lit edge on its top.
        self.rgb = paint(self.rgb, t, self.mask_dark, 0.95)
        edge = np.clip(t - np.roll(t, S // 2, axis=0), 0, 1)
        self.rgb = paint(self.rgb, edge, [30, 104, 60], 0.35)

    def fill_vias(self):
        c = self.c
        ring, hole, glint = c.layer(), c.layer(), c.layer()
        for (x, y, r) in self.via_at:
            c.ellipse(ring, x - r, y - r, x + r, y + r)
            c.ellipse(hole, x - r * 0.42, y - r * 0.42, x + r * 0.42, y + r * 0.42)
            c.ellipse(glint, x - r * 0.75, y - r * 0.8, x - r * 0.1, y - r * 0.2)
        rr = f(ring)
        shadow = np.roll(np.roll(soft(rr, 0.5), S // 2, 0), S // 2, 1)
        self.rgb = paint(self.rgb, shadow, [0, 26, 12], 0.4)
        self.rgb = paint(self.rgb, rr, TINNED)
        self.rgb = paint(self.rgb, f(glint) * rr, [236, 238, 210], 0.55)
        self.rgb = paint(self.rgb, f(hole), [40, 52, 30], 0.85)
        for (x, y, r) in getattr(self, "gold_at", []):
            pad = f(c.rrect(c.layer(), x - r, y - r, x + r, y + r, 1.0))
            self.rgb = paint(self.rgb, pad, GOLD * 0.95)
            self.rgb = paint(self.rgb, pad * f(c.ellipse(c.layer(), x - r, y - r, x, y)), [236, 204, 120], 0.45)

    def silk(self, x0, y0, x1, y1, width=0.6, r=1.0):
        c = self.c
        outer = f(c.rrect(c.layer(), x0, y0, x1, y1, r))
        inner = f(c.rrect(c.layer(), x0 + width, y0 + width, x1 - width, y1 - width, max(r - width, 0.2)))
        self.rgb = paint(self.rgb, np.clip(outer - inner, 0, 1), SILK, 0.85)

    def text(self, cx, cy, words, px, weight=0):
        self.rgb = K.silk_text(self.c, self.rgb, cx, cy, words, px, weight=weight)

    def mark(self, right, cy, year_px=8, name_px=10):
        self.rgb = K.silk_mark(self.c, self.rgb, right, cy, year_px=year_px, name_px=name_px)

    def chip(self, x0, y0, x1, y1, sides, pitch, leg=3.2, box=True, seed=0):
        """A chip in the Game Boy board's look: a navy body lit on its top edge, a soft
        shadow, silver gull-wing legs on tinned pads, and a silkscreen box round it."""
        c = self.c
        if box:
            self.silk(x0 - leg - 1.6, y0 - leg - 1.6, x1 + leg + 1.6, y1 + leg + 1.6)
        legs, pads, bends = c.layer(), c.layer(), c.layer()

        def row(a0, a1, f0, f1, along_x, out_at):
            n = max(1, int(round((a1 - a0) / pitch)))
            step = (a1 - a0) / n
            for k in range(n):
                a = a0 + step * (k + 0.5) - step * 0.26
                b = a + step * 0.52
                if along_x:
                    c.rrect(pads, a - 0.2, f0 - (0.6 if out_at < 0 else 0), b + 0.2, f1 + (0.6 if out_at > 0 else 0), 0.2)
                    c.rrect(legs, a, f0, b, f1, 0.2)
                    mid = (f0 + f1) / 2
                    c.rrect(bends, a, mid - 0.45, b, mid + 0.45, 0.1)
                else:
                    c.rrect(pads, f0 - (0.6 if out_at < 0 else 0), a - 0.2, f1 + (0.6 if out_at > 0 else 0), b + 0.2, 0.2)
                    c.rrect(legs, f0, a, f1, b, 0.2)
                    mid = (f0 + f1) / 2
                    c.rrect(bends, mid - 0.45, a, mid + 0.45, b, 0.1)

        if "l" in sides:
            row(y0, y1, x0 - leg, x0 + 0.4, False, -1)
        if "r" in sides:
            row(y0, y1, x1 - 0.4, x1 + leg, False, 1)
        if "t" in sides:
            row(x0, x1, y0 - leg, y0 + 0.4, True, -1)
        if "b" in sides:
            row(x0, x1, y1 - 0.4, y1 + leg, True, 1)
        self.rgb = paint(self.rgb, f(pads), TINNED, 0.8)
        lg = f(legs)
        shine = np.linspace(1.06, 0.82, c.H)[:, None, None]
        self.rgb = self.rgb * (1 - lg[..., None]) + (SILVER * shine) * lg[..., None]
        self.rgb = paint(self.rgb, f(bends) * lg, [120, 122, 124], 0.6)
        shadow = soft(f(c.rrect(c.layer(), x0 + 1.0, y0 + 1.4, x1 + 1.4, y1 + 1.8, 1.4)), 1.0)
        self.rgb = self.rgb * (1 - 0.5 * shadow[..., None])
        body = f(c.rrect(c.layer(), x0, y0, x1, y1, 1.0))
        tone = NAVY + grain(body.shape, seed + self.seed, 1.6)[..., None]
        self.rgb = self.rgb * (1 - body[..., None]) + tone * body[..., None]
        # Lit along the top and left, a darker bottom edge, the faint sheen of the mould.
        lit = np.clip(body - np.roll(np.roll(body, int(1.2 * S), 0), int(1.2 * S), 1), 0, 1)
        self.rgb = paint(self.rgb, lit, [44, 62, 92], 0.7)
        dark = np.clip(body - np.roll(np.roll(body, -int(1.0 * S), 0), -int(0.6 * S), 1), 0, 1)
        self.rgb = paint(self.rgb, dark, [0, 4, 12], 0.7)
        ys = np.linspace(0, 1, c.H)[:, None]
        band = np.exp(-((ys - (y0 + (y1 - y0) * 0.3) / c.h) * c.h / max((y1 - y0) * 0.35, 1)) ** 2)
        self.rgb = paint(self.rgb, body * band * 0.35, [40, 56, 84], 1.0)
        r = min(x1 - x0, y1 - y0) * 0.06 + 1.1
        self.rgb = paint(self.rgb, f(c.ellipse(c.layer(), x0 + 2.4, y1 - 2.4 - 2 * r, x0 + 2.4 + 2 * r, y1 - 2.4)) * body, [0, 6, 16], 0.9)

    def smd(self, x, y, vertical=False, label=None, label_at=None, kind="r"):
        """A resistor (black top) or capacitor (tan) with silver ends, in a silk box."""
        c = self.c
        w, h = (3.4, 6.4) if vertical else (6.4, 3.4)
        self.silk(x - 1.4, y - 1.4, x + w + 1.4, y + h + 1.4, 0.5, 0.6)
        self.rgb = paint(self.rgb, soft(f(c.rrect(c.layer(), x + 0.6, y + 0.8, x + w + 0.6, y + h + 0.8, 0.4)), 0.5), [0, 20, 8], 0.5)
        body = f(c.rrect(c.layer(), x, y, x + w, y + h, 0.4))
        self.rgb = paint(self.rgb, body, [24, 24, 26] if kind == "r" else [168, 130, 88])
        ends = c.layer()
        if vertical:
            c.rrect(ends, x, y, x + w, y + 1.5, 0.3)
            c.rrect(ends, x, y + h - 1.5, x + w, y + h, 0.3)
        else:
            c.rrect(ends, x, y, x + 1.5, y + h, 0.3)
            c.rrect(ends, x + w - 1.5, y, x + w, y + h, 0.3)
        self.rgb = paint(self.rgb, f(ends), [206, 208, 204])
        if label:
            lx, ly = label_at or (x + w / 2, y - 5)
            self.text(lx, ly, label, 6)

    def diode(self, x, y, length=9.0, vertical=False, label=None, label_at=None):
        """A small glass diode on its pads: orange glass, a dark band, silver leads."""
        c = self.c
        w, h = (2.6, length) if vertical else (length, 2.6)
        leads = c.layer()
        if vertical:
            c.rrect(leads, x + 0.9, y - 2.4, x + 1.7, y + h + 2.4, 0.3)
        else:
            c.rrect(leads, x - 2.4, y + 0.9, x + w + 2.4, y + 1.7, 0.3)
        self.rgb = paint(self.rgb, f(leads), SILVER * 0.9)
        self.rgb = paint(self.rgb, soft(f(c.rrect(c.layer(), x + 0.5, y + 0.7, x + w + 0.5, y + h + 0.7, 1.2)), 0.5), [0, 20, 8], 0.5)
        body = f(c.rrect(c.layer(), x, y, x + w, y + h, 1.2))
        self.rgb = paint(self.rgb, body, [214, 104, 52])
        band = f(c.rrect(c.layer(), *((x, y + h - 2.2, x + w, y + h - 1.2) if vertical else (x + w - 2.2, y, x + w - 1.2, y + h)), 0)) * body
        self.rgb = paint(self.rgb, band, [40, 24, 20])
        glint = f(c.rrect(c.layer(), *((x + 0.4, y + 1, x + 1.1, y + h - 1) if vertical else (x + 1, y + 0.4, x + w - 1, y + 1.1)), 0.3)) * body
        self.rgb = paint(self.rgb, glint, [250, 210, 170], 0.6)
        if label:
            self.text(*(label_at or (x + w / 2, y - 4)), label, 6)

    def can(self, cx, cy, r, colour=(30, 30, 38), stripe=(150, 150, 160)):
        """An electrolytic capacitor seen from above: a can with its vent cross."""
        c = self.c
        self.silk(cx - r - 2, cy - r - 2, cx + r + 2, cy + r + 2, 0.5, r)
        self.rgb = paint(self.rgb, soft(f(c.ellipse(c.layer(), cx - r + 1.2, cy - r + 1.6, cx + r + 1.2, cy + r + 1.6)), 1.0), [0, 18, 8], 0.6)
        body = f(c.ellipse(c.layer(), cx - r, cy - r, cx + r, cy + r))
        self.rgb = paint(self.rgb, body, colour)
        top = f(c.ellipse(c.layer(), cx - r * 0.8, cy - r * 0.8, cx + r * 0.8, cy + r * 0.8))
        self.rgb = paint(self.rgb, top, [176, 178, 184])
        glint = f(c.ellipse(c.layer(), cx - r * 0.7, cy - r * 0.7, cx, cy)) * top
        self.rgb = paint(self.rgb, soft(glint, 1.0), [236, 238, 242], 0.5)
        cross = c.layer()
        dd = ImageDraw.Draw(cross)
        k = r * 0.55
        dd.line([((cx - k) * S, cy * S), ((cx + k) * S, cy * S)], fill=255, width=int(0.6 * S))
        dd.line([(cx * S, (cy - k) * S), (cx * S, (cy + k) * S)], fill=255, width=int(0.6 * S))
        self.rgb = paint(self.rgb, f(cross), [110, 112, 120], 0.8)
        arc = np.clip(body - f(c.ellipse(c.layer(), cx - r, cy - r + 0.0, cx + r, cy + r)) , 0, 1)
        band = body * (1 - top) * f(c.rrect(c.layer(), cx - r, cy - r, cx - r * 0.35, cy + r, 0))
        self.rgb = paint(self.rgb, band, stripe, 0.8)

    def fingers(self, xs, pitch, y0, y1, width=0.62):
        """Gold contacts with a shaded face and a lighter middle, a band of solder mask
        stopping just above them."""
        c = self.c
        gold = c.layer()
        for x in xs:
            c.rrect(gold, x - pitch * width / 2, y0, x + pitch * width / 2, y1 + 2, 0.6)
        g = f(gold) * self.region
        across = np.zeros((c.H, c.W), np.float32)
        half = pitch * width / 2
        cols = np.arange(c.W) / S
        idx = np.clip(np.searchsorted(np.array(xs) - pitch / 2, cols) - 1, 0, len(xs) - 1)
        rel = (cols - np.array(xs)[idx]) / max(half, 0.1)
        prof = 1.0 - 0.28 * rel ** 2 + 0.12 * np.clip(-rel, 0, 1)
        across[:] = prof[None, :]
        down_ = np.linspace(1.08, 0.82, c.H)[:, None]
        colour = GOLD[None, None, :] * (across * down_)[..., None]
        shadow = np.roll(soft(g, 0.5), S // 2, 0)
        self.rgb = paint(self.rgb, shadow, [0, 26, 10], 0.35)
        self.rgb = self.rgb * (1 - g[..., None]) + colour * g[..., None]
        # The plated edge along the foot.
        foot = f(c.rrect(c.layer(), 0, y1 - 1.4, c.w, y1 + 3, 0)) * g
        self.rgb = paint(self.rgb, foot, [150, 110, 44], 0.6)

    def finish(self):
        """The board's alpha (holes cut), its edge, and its colour."""
        c = self.c
        alpha = np.clip(self.region - f(self.holes), 0, 1)
        dist = ndimage.distance_transform_edt(alpha > 0.5) / S
        edge = np.clip(1.4 - dist, 0, 1)
        lit = np.clip(edge * (1 - np.roll(alpha, -S, 0)) , 0, 1)
        rgb = self.rgb * (1 - 0.35 * edge)[..., None]
        rgb = paint(rgb, lit, [60, 132, 84], 0.5)
        return rgb * alpha[..., None], alpha


# --------------------------------------------------------------------------
# The shell's inside.

def moulded(c, body, seed, wall=4.0, bosses=(), posts=(), ribs=(), ledges=(), pins=(),
            code=None, board=None, tone=0.0, soft_wall=False, deep=False):
    """The back half's inside, in grey to be tinted as the shell is. `body` is the shell's
    outline; a wall `wall` wide runs round it, lit on its lip and shaded down its inner
    face to the floor. `bosses` are screw posts (x, y, r), `posts` the thinner pins the
    board sits over (x, y, r), `ribs` straight ribs ((x0, y0), (x1, y1), width), `ledges`
    the rails a board edge rests on (x0, y0, x1, y1), `pins` ejector-pin rings (x, y, r),
    `code` moulded text ((x, y), words, px), and `board` the board's alpha, for the shadow
    it casts."""
    # Padded, so a shell that fills its picture to the edge still has walls there.
    dist = ndimage.distance_transform_edt(np.pad(body > 0.5, 1))[1:-1, 1:-1] / S
    inside = np.clip((dist - wall) * 1.5, 0, 1)
    # Height: the wall stands up from the floor with a rounded lip.
    lip = np.clip(dist / 1.4, 0, 1)
    height = (3.0 if soft_wall else 6.0) * lip * (1 - inside)
    height += 0.3 * K.bevel(body, 1.5)
    occl = np.zeros_like(height)

    def stamp(mask, h, occlude=0.0, spread=2.0):
        nonlocal height, occl
        height = height + h * mask
        if occlude:
            ring = np.clip(soft(mask, spread) - mask, 0, 1)
            occl = occl + occlude * ring

    for ((x0, y0), (x1, y1), w) in ribs:
        layer = c.layer()
        ImageDraw.Draw(layer).line([(x0 * S, y0 * S), (x1 * S, y1 * S)], fill=255, width=int(w * S))
        stamp(soft(f(layer), 0.5), 4.0, occlude=7.0, spread=1.4)
    for (x0, y0, x1, y1) in ledges:
        stamp(soft(f(c.rrect(c.layer(), x0, y0, x1, y1, 0.8)), 0.3), 2.2, occlude=10.0, spread=1.2)
    for (x, y, r) in bosses:
        cyl = soft(f(c.ellipse(c.layer(), x - r, y - r, x + r, y + r)), 0.3)
        stamp(cyl, 7.0, occlude=34.0, spread=2.6)
        inner = soft(f(c.ellipse(c.layer(), x - r * 0.48, y - r * 0.48, x + r * 0.48, y + r * 0.48)), 0.25)
        height = height - 9.0 * inner
        occl = occl + 70.0 * inner
    for (x, y, r) in posts:
        cyl = soft(f(c.ellipse(c.layer(), x - r, y - r, x + r, y + r)), 0.3)
        stamp(cyl, 6.0, occlude=26.0, spread=2.0)
    for (x, y, r) in pins:
        ring = np.clip(f(c.ellipse(c.layer(), x - r, y - r, x + r, y + r))
                       - f(c.ellipse(c.layer(), x - r + 0.7, y - r + 0.7, x + r - 0.7, y + r - 0.7)), 0, 1)
        height = height - 0.6 * soft(ring, 0.2)
    if code:
        for ((x, y), words, px) in code:
            t = soft(f(c.text(c.layer(), x, y, words, px)), 0.15)
            height = height + 2.0 * t
    # The wall's inner face darkens toward the floor, and the floor in the wall's lee.
    lee = 3.0 if soft_wall else 7.0
    floor_lee = np.clip(1 - (dist - wall) / lee, 0, 1) * inside
    occl = occl + (8.0 if soft_wall else 22.0) * floor_lee
    g = K.NEUTRAL - 14 + tone + K.light(height, 22.0) - occl
    # The lip catches the light, the floor is matte.
    lip_band = np.clip(1 - np.abs(dist - wall * 0.45) / (wall * 0.45), 0, 1) * (1 - inside)
    g = g + (7 if soft_wall else 16) * lip_band
    g = g + K.rim(body)
    if deep:
        # A wall that stands up (the user, 2026-12-15): a thin lit top edge, then its inner
        # face dropping to the floor, lit where it faces the light (top left) and dark
        # where it faces away, and the shadow it casts on the floor below and right of it.
        top = 1.6
        gy, gx = np.gradient(ndimage.gaussian_filter(dist, S * 0.8))
        norm = np.hypot(gx, gy) + 1e-6
        facing = (-(gx + gy) / norm) / np.sqrt(2)  # 1: the face looks up-left, into the light
        face = np.clip((dist - top) / 0.6, 0, 1) * (1 - inside)
        down_face = np.clip((dist - top) / max(wall - top, 0.1), 0, 1)
        g = g + 26 * np.clip(1 - dist / top, 0, 1) * (dist > 0.2)
        g = g + face * (-12 - 30 * down_face + 26 * facing)
        cast = np.clip(1 - (dist - wall) / 8.0, 0, 1) * inside * np.clip(0.45 - facing, 0, 1.45)
        g = g - 30 * cast
    g = g + grain(height.shape, seed, 2.0 if soft_wall else 3.2) * (0.6 + 0.4 * inside)
    if board is not None:
        shadow = soft(np.roll(np.roll(board, int(2.0 * S), 0), int(1.6 * S), 1), 2.4)
        g = g - 46 * np.clip(shadow - board, 0, 1) * inside
    return K.rgba(np.clip(g, 0, 255) * body, body)


# --------------------------------------------------------------------------
# SNES.

def snes_pcb(c, wide=False):
    x0, y0, x1, y1 = K.SNES_BOARD
    fx0, fx1 = K.SNES_FINGER
    shoulder = K.SNES_SHOULDER_Y
    outline = c.layer()
    if wide:
        # B: the board reaches the shell's walls, stepping in round the screw posts.
        c.rrect(outline, 6, 10, K.SNES_W - 6, shoulder + 6, 3)
        cut = c.layer()
        for (sx, sy) in K.SNES_SCREWS:
            c.ellipse(cut, sx - 12, sy - 40, sx + 12, sy + 14)
        region = np.clip(f(outline) - f(cut), 0, 1)
        region = np.maximum(region, f(c.rrect(c.layer(), fx0, shoulder - 4, fx1, y1, 2)))
    else:
        c.rrect(outline, x0, y0, x1, shoulder + 6, 3)
        c.rrect(outline, fx0, shoulder - 4, fx1, y1, 2)
        region = f(outline)
    b = Board(c, region, 124)
    holes = [(50, 68), (254, 160)] if not wide else [(50, 68), (254, 160), (28, 30), (K.SNES_W - 28, 30)]
    for (hx, hy) in holes:
        b.hole(hx, hy, 3.2)

    count = 46
    pitch = (fx1 - fx0 - 12) / count
    fxs = [fx0 + 6 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 174, 189
    rx0, ry0, rx1, ry1 = K.SNES_ROM
    legs = 18
    lp = (rx1 - rx0) / legs
    # The ROM's lower legs, past the sockets' right, down to the contacts.
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        k = int(np.clip(count - 1 - (legs - 1 - i) * 2 - 1, 0, count - 1))
        lane = 96 + i * 0.0
        if lx > 252:
            b.run([(lx, ry1 + 3), (lx, 150), (fxs[k], 162), (fxs[k], gy0)], 0.8)
        else:
            b.run([(lx, ry1 + 3), (lx, ry1 + 5 + (i % 4) * 1.4), (256 + (i % 6) * 1.6, ry1 + 5 + (i % 4) * 1.4),
                   (256 + (i % 6) * 1.6, 158), (fxs[k], 164), (fxs[k], gy0)], 0.7)
        vy = ry0 - 6 - (i % 3) * 3
        b.run([(lx, ry0 - 3), (lx, vy)], 0.7)
        b.via(lx, vy - 1.4, 1.4)
    # The upper bus: from the ROM's top vias left across to the small chips.
    for n in range(5):
        y = 58.5 + n * 0.0 + n * 2.2 if not wide else 54 + n * 2.6
        b.run([(rx0 + 2 + n * 7, ry0 - 9 - (n % 3) * 3), (rx0 + 2 + n * 7, y), (110 - n * 2, y), (110 - n * 2, 72)], 0.6)
    # The small chips' lines down the left edge, round the can, to the first contacts.
    for n, ly in enumerate((74, 79, 84, 89, 114, 119, 124, 129)):
        x = 58 - n * 1.6
        b.run([(66, ly), (x, ly), (x, 150 + n * 1.2), (fxs[1 + n * 2], 160 + n * 0.6), (fxs[1 + n * 2], gy0)], 0.7)
    # The sockets' bus, under them and across, and their ground pins.
    for n in range(4):
        y = 158 + n * 2.0
        b.run([(104, y), (252, y)], 0.6)
        b.run([(104 + n * 3, y), (104 + n * 3, 162), (fxs[14 + n * 2], 166), (fxs[14 + n * 2], gy0)], 0.7)
    for sx in (108, 186):
        for k in range(6):
            b.via(sx + 6 + k * 10.4, 100, 1.2)
            b.via(sx + 6 + k * 10.4, 150, 1.2)
    keep = [(rx0 - 6, ry0 - 18, rx1 + 6, ry1 + 6), (60, 62, 108, 96), (60, 102, 108, 136),
            (62, 138, 82, 160), (106, 100, 252, 162), (fx0, 166, fx1, 192), (108, 68, 126, 82)]
    if wide:
        keep += [(24, 40, 70, 62), (K.SNES_W - 40, 50, K.SNES_W - 20, 70), (226, 34, 242, 46),
                 (120, 34, 160, 46)]
    b.wander(70 if wide else 34, (8, 8, K.SNES_W - 8, 168), keep)
    b.fill_traces()
    if wide:
        # More of the board to fill: a second bank of traces and a few parts over the top.
        for n in range(10):
            b.run([(20 + n * 2.4, 20), (20 + n * 2.4, 140), (fxs[n], 160), (fxs[n], gy0)], 0.6)
        b.fill_traces()

    b.fingers(fxs, pitch, gy0, gy1)
    b.chip(*K.SNES_ROM, "tb", lp, leg=3.4, seed=126)
    b.chip(66, 70, 102, 90, "tb", 5.0, leg=2.8, seed=127)
    b.chip(66, 110, 102, 130, "tb", 5.0, leg=2.8, seed=128)
    b.can(71, 147, 6.6, colour=(26, 40, 108), stripe=(140, 160, 214))
    b.smd(112, 72, True, label="R1", label_at=(113.7, 84))
    b.smd(120, 72, True, kind="c")
    b.smd(256, 104, True, label="C2", label_at=(257.7, 116))
    b.smd(86, 156, False, kind="c")
    for (sx, sy) in ((108, 102), (186, 102)):
        b.silk(sx - 1, sy - 1, sx + 65, sy + 47, 0.6, 2.0)
    if wide:
        b.chip(30, 46, 52, 58, "tb", 4.0, leg=2.4, seed=129)
        b.smd(60, 46, False, label="R3", label_at=(63, 42))
        b.smd(60, 54, False, kind="c")
        b.can(K.SNES_W - 30, 60, 5.6)
        b.smd(230, 40, False, label="R4", label_at=(233, 36))
        b.text(140, 40, "SP-2026S", 7)
        b.text(K.SNES_W - 34, 92, "C3", 6)
    b.text(rx0 + 14, ry0 - 15, "U1", 6)
    b.text(84, 63, "U3", 6)
    b.text(84, 103, "U4 CIC", 6)
    b.text(72, 158.5, "C1", 6)
    b.text(140, 153, "CORE 1", 6)
    b.text(218, 153, "CORE 2", 6)
    b.mark(258, 168, year_px=8, name_px=10)
    b.via(92, 150)
    b.via(100, 140)
    b.via(262, 132)
    b.fill_vias()
    return b.finish()


def snes_inside(c, board_alpha, wide=False):
    """After the user's photograph of a shell's back half (2026-12-15): a smooth floor, a
    thin wall, and only a few short tabs and stubs off the wall, not a grid of ribs."""
    body = K.snes_body(c)
    w, h = K.SNES_W, K.SNES_H
    wall = 8.0
    ribs = []
    # Short stubs off the top wall, and the tabs that hold the board's sides, as in the photo.
    for x in (70, 118, 186, 234):
        ribs.append(((x, wall), (x, wall + 6), 1.6))
    for y in (62, 120):
        ribs.append(((wall, y), (wall + 10, y), 1.6))
        ribs.append(((w - wall, y), (w - wall - 10, y), 1.6))
    # The corner gussets either side of the top, where the shell steps in.
    ribs.append(((K.SNES_PLATE[0] - 2, wall), (K.SNES_PLATE[0] - 2, 14), 1.6))
    ribs.append(((K.SNES_PLATE[1] + 2, wall), (K.SNES_PLATE[1] + 2, 14), 1.6))
    ledges = []
    bosses = [(sx, sy, 7.0) for (sx, sy) in K.SNES_SCREWS]
    posts = [(50, 68, 2.4), (254, 160, 2.4)]
    if wide:
        posts += [(28, 30, 2.4), (w - 28, 30, 2.4)]
    pins = [(70, 26, 2.6), (234, 26, 2.6), (152, 34, 2.6)]
    code = [((152, 16), ">ABS<   2", 6)]
    return moulded(c, body, 123, wall=wall, bosses=bosses, posts=posts, ribs=ribs, ledges=ledges,
                   pins=pins, code=code, board=board_alpha, soft_wall=True, deep=True)


def snes(choice="a"):
    wide = choice == "b"
    c = Canvas(K.SNES_W, K.SNES_H)
    rgb, alpha = snes_pcb(c, wide)
    inside = snes_inside(c, alpha, wide)
    board = K.rgba_colour(rgb, alpha)
    return inside, board


# --------------------------------------------------------------------------
# N64, after the user's photograph of one opened (2026-12-15): a teal-green board over the
# lower part of the shell, gold-plated holes at its corners, the program ROM wide across
# it, the lockout chip and a small chip at the left, glass diodes and small resistors, a
# row of vias; the shell's inside smooth under the arch with one screw post, a moulded
# cavity code, a few tabs off the walls.

N64_MASK = (16, 112, 84)
N64_MASK_DARK = (6, 74, 54)


def n64_pcb(c, wide=False):
    x0, y0, x1, y1 = K.N64_BOARD
    fx0, fx1 = K.N64_FINGER
    shoulder = K.N64_SHOULDER_Y
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, shoulder + 6, 3)
    c.rrect(outline, fx0, shoulder - 4, fx1, y1, 2)
    region = f(outline) * K.n64_body(c)
    b = Board(c, region, 144, mask=N64_MASK, mask_dark=N64_MASK_DARK)
    for (hx, hy) in ((x1 - 9, y0 + 9), (x0 + 9, shoulder - 2), (x1 - 9, shoulder - 2)):
        b.hole(hx, hy, 2.8, gold=True)

    count = 50
    pitch = (fx1 - fx0 - 12) / count
    fxs = [fx0 + 6 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 178, 194
    rx0, ry0, rx1, ry1 = K.N64_ROM
    legs = 18
    lp = (rx1 - rx0) / legs
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        k = int(np.clip(count - 2 - (legs - 1 - i) * 2, 0, count - 1))
        b.run([(lx, ry1 + 3), (lx, ry1 + 7 + (i % 3)), (fxs[k], 166), (fxs[k], gy0)], 0.7)
        vy = ry0 - 6 - (i % 3) * 3
        b.run([(lx, ry0 - 3), (lx, vy)], 0.7)
        b.via(lx, vy - 1.4, 1.4)
    cx0, cy0, cx1, cy1 = K.N64_CIC
    for n in range(6):
        lx = cx0 + 4 + n * 7
        b.run([(lx, cy1 + 3), (lx, 112 + n * 2), (fxs[2 + n * 2], 160), (fxs[2 + n * 2], gy0)], 0.7)
    # The second small chip's lines, and the bus under the ROM.
    for n in range(4):
        lx = 58 + n * 6
        b.run([(lx, 154), (lx, 162), (fxs[16 + n * 2], 168), (fxs[16 + n * 2], gy0)], 0.6)
    b.run([(40, 104 + 0.0), (40, 150), (52, 150)], 0.6)
    # The row of vias down the board's left, as in the photo.
    for k in range(7):
        b.via(36, 92 + k * 8, 1.6)
        b.via(108, 120 + k * 6, 1.3)
    keep = [(rx0 - 6, ry0 - 18, rx1 + 6, ry1 + 10), (cx0 - 6, cy0 - 10, cx1 + 6, cy1 + 6),
            (52, 126, 96, 160), (fx0, 166, fx1, 196), (100, 90, 160, 108), (200, 78, 262, 96), (250, 96, 268, 116),
            (240, 150, 280, 170)]
    b.wander(30, (28, 76, 276, 170), keep, width=0.6)
    b.fill_traces()

    b.fingers(fxs, pitch, gy0, gy1)
    b.chip(*K.N64_ROM, "tb", lp, leg=3.4, seed=146)
    b.chip(*K.N64_CIC, "tb", 5.0, leg=2.8, seed=147)
    b.chip(58, 134, 92, 150, "tb", 5.0, leg=2.6, seed=148)
    b.diode(104, 96, 10, label="D1", label_at=(109, 92))
    b.diode(254, 100, 10, vertical=True, label="D2", label_at=(259, 95))
    b.smd(146, 96, False, label="R1", label_at=(149, 92))
    b.smd(98, 154, False, kind="c", label="C5", label_at=(101, 150))
    b.smd(250, 154, False, kind="c", label="C2", label_at=(253, 150))
    b.text(rx0 + 14, ry0 - 15, "U1", 6)
    b.text(cx0 + 8, cy0 - 7, "U2 CIC", 6)
    b.text(75, 155.5, "U3", 6)
    b.text(160, 160, "SP-01A-26", 7)
    b.mark(256, 86, year_px=8, name_px=10)
    b.fill_vias()
    return b.finish()


def n64_inside(c, board_alpha):
    body = K.n64_body(c)
    w, h = K.N64_W, K.N64_H
    wall = 8.0
    ribs = []
    # Thin tabs off the side walls, and two stubs where the arch meets the sides.
    for y in (70, 112, 150):
        ribs.append(((wall, y), (wall + 9, y), 1.6))
        ribs.append(((w - wall, y), (w - wall - 9, y), 1.6))
    ribs.append(((K.N64_PLATE[0] - 30, 30), (K.N64_PLATE[0] - 30, 40), 1.6))
    ribs.append(((K.N64_PLATE[1] + 30, 30), (K.N64_PLATE[1] + 30, 40), 1.6))
    # The screw post under the middle of the arch, with its web to the wall.
    ribs.append(((w / 2, 4), (w / 2, 18), 2.0))
    bosses = [(w / 2, 24, 6.5)]
    posts = [(K.N64_BOARD[0] + 9, K.N64_SHOULDER_Y - 2, 2.2), (K.N64_BOARD[2] - 9, K.N64_SHOULDER_Y - 2, 2.2),
             (K.N64_BOARD[2] - 9, K.N64_BOARD[1] + 9, 2.2)]
    pins = [(92, 46, 2.6), (212, 46, 2.6)]
    code = [((118, 52), "12F-4", 9), ((206, 40), "F", 8)]
    return moulded(c, body, 143, wall=wall, bosses=bosses, posts=posts, ribs=ribs, pins=pins,
                   code=code, board=board_alpha, soft_wall=True, deep=True)


def n64(choice="a"):
    c = Canvas(K.N64_W, K.N64_H)
    rgb, alpha = n64_pcb(c)
    inside = n64_inside(c, alpha)
    return inside, K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# Super Famicom: the same board as the SNES (one design), in its own rounder shell.

def sfc(choice="a"):
    c = Canvas(K.SNES_W, K.SNES_H)
    body = K.sfc_body(c)
    rgb, alpha = snes_pcb(c)
    alpha = alpha * body
    w = K.SNES_W
    wall = 8.0
    ribs = []
    for x in (70, 118, 186, 234):
        ribs.append(((x, wall), (x, wall + 6), 1.6))
    for y in (62, 120):
        ribs.append(((K.SFC_X0 + wall, y), (K.SFC_X0 + wall + 10, y), 1.6))
        ribs.append(((K.SFC_X1 - wall, y), (K.SFC_X1 - wall - 10, y), 1.6))
    bosses = [(sx, sy, 7.0) for (sx, sy) in K.SFC_SCREWS]
    posts = [(50, 68, 2.4), (254, 160, 2.4)]
    pins = [(70, 26, 2.6), (234, 26, 2.6), (152, 34, 2.6)]
    code = [((152, 18), ">ABS<   5", 6)]
    inside = moulded(c, body, 133, wall=wall, bosses=bosses, posts=posts, ribs=ribs, pins=pins,
                     code=code, board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb * body[..., None], alpha)


# --------------------------------------------------------------------------
# NES: the board over the lower 60% of the tall shell (the user, 2026-12-12), a tab at
# its top right for the mapper, bites at the shoulders of the foot; PRG and CHR side by
# side (the game's name goes on PRG), the lockout chip on its side at the left.

def nes_pcb(c, turned=False):
    """The NES board; `turned`, with its contacts at the top, as Tengen's cart holds it. Its
    writing is put on after it turns, so it still reads."""
    x0, y0, x1, y1 = K.NES_BOARD
    tab_y = y0 + 34
    outline = c.layer()
    c.rrect(outline, x0, tab_y, x1, y1, 3)
    c.rrect(outline, 150, y0, x1, tab_y + 8, 3)
    bites = c.layer()
    for bx in (x0, x1):
        c.ellipse(bites, bx - 6, 262 - 6, bx + 6, 262 + 6)
    region = np.clip(f(outline) - f(bites), 0, 1)
    b = Board(c, region, 94)
    b.hole(x0 + 10, tab_y + 10, 3.0)
    b.hole(x1 - 10, y0 + 10, 3.0)

    count = 36
    fx0, fx1 = x0 + 12, x1 - 12
    pitch = (fx1 - fx0) / count
    fxs = [fx0 + pitch * (k + 0.5) for k in range(count)]
    fy0, fy1 = 304, 331
    legs = 14
    for (cx0, cy0, cx1, cy1) in (K.NES_ROM, K.NES_CHR):
        lp = (cx1 - cx0) / legs
        for i in range(legs):
            lx = cx0 + lp * (i + 0.5)
            k = round((lx - fx0) / pitch - 0.5)
            k = int(np.clip(k + (-2 if cx0 < 150 else 2), 0, count - 1))
            b.run([(lx, cy1 + 3), (lx, cy1 + 14), (fxs[k], cy1 + 30), (fxs[k], fy0)], 0.8)
            vy = cy0 - 10 - (i % 3) * 4
            b.run([(lx, cy0 - 3), (lx, vy)], 0.7)
            b.via(lx, vy - 1.4, 1.4)
    for n in range(3):
        y = 190 + n * 2.6
        b.run([(56, y), (262, y)], 0.6)
    b.run([(52, 192), (52, 280), (fxs[0], 292), (fxs[0], fy0)], 0.7)
    b.run([(262, 190), (262, 150)], 0.7)
    for n, ly in enumerate((224, 236, 248, 260)):
        b.run([(30, ly), (36, ly), (36, 282 + n * 3), (fxs[1 + n], 296), (fxs[1 + n], fy0)], 0.7)
    keep = [(K.NES_ROM[0] - 6, K.NES_ROM[1] - 26, K.NES_ROM[2] + 6, K.NES_ROM[3] + 18),
            (K.NES_CHR[0] - 6, K.NES_CHR[1] - 26, K.NES_CHR[2] + 6, K.NES_CHR[3] + 18),
            (28, 210, 56, 274), (190, 146, 256, 176), (fx0, 296, fx1, 334), (60, 168, 140, 186),
            (230, 270, 282, 300)]
    b.wander(40, (x0 + 4, y0 + 4, x1 - 4, 296), keep, width=0.6)
    b.fill_traces()

    b.fingers(fxs, pitch, fy0, fy1)
    for (cx0, cy0, cx1, cy1), seed in ((K.NES_ROM, 96), (K.NES_CHR, 97)):
        b.chip(cx0, cy0, cx1, cy1, "tb", (cx1 - cx0) / legs, leg=3.8, seed=seed)
    b.chip(34, 216, 50, 268, "lr", 6.5, leg=3.0, seed=98)
    b.chip(196, 152, 250, 170, "tb", 6.75, leg=3.0, seed=99)
    b.smd(96, 176, False, label=None if turned else "R1", label_at=(99, 172))
    b.smd(128, 176, False, kind="c", label=None if turned else "C1", label_at=(131, 172))
    b.smd(258, 196, True, kind="c")
    b.can(240, 284, 6.0)
    if turned:
        b.fill_vias()
        b.rgb = b.rgb[::-1, ::-1].copy()
        b.region = b.region[::-1, ::-1].copy()
        b.holes = b.holes.rotate(180)
        w, h = c.w, c.h
        b.text(w - K.NES_ROM[2] + 12, h - K.NES_ROM[1] + 20, "PRG", 7)
        b.text(w - K.NES_CHR[2] + 12, h - K.NES_CHR[1] + 20, "CHR", 7)
        b.text(w - 80, h - 162, "SP-2026T", 7)
        b.mark(152, h - 290, year_px=9, name_px=11)
        return b.finish()
    b.text(K.NES_ROM[0] + 12, K.NES_ROM[1] - 22, "PRG", 7)
    b.text(K.NES_CHR[0] + 12, K.NES_CHR[1] - 22, "CHR", 7)
    b.text(42, 208, "U3", 6)
    b.text(186, 146, "U4", 6)
    b.text(80, 162, "SP-2026N", 7)
    b.mark(226, 290, year_px=9, name_px=11)
    b.fill_vias()
    return b.finish()


def nes(choice="a"):
    c = Canvas(K.NES_W, K.NES_H)
    body = K.nes_body(c)
    rgb, alpha = nes_pcb(c)
    w, h = K.NES_W, K.NES_H
    wall = 8.0
    ribs = []
    for x in (60, 120, 184, 244):
        ribs.append(((x, wall), (x, wall + 7), 1.8))
    for y in (60, 120, 190):
        ribs.append(((wall, y), (wall + 11, y), 1.8))
        ribs.append(((w - wall, y), (w - wall - 11, y), 1.8))
    # The middle post the front half screws to, with its webs.
    ribs.append(((w / 2 - 16, 96), (w / 2 + 16, 96), 1.8))
    bosses = [(w / 2, 96, 8.0)]
    posts = [(K.NES_BOARD[0] + 10, K.NES_BOARD[1] + 44, 2.6), (K.NES_BOARD[2] - 10, K.NES_BOARD[1] + 10, 2.6),
             (28, 26, 4.5), (w - 28, 26, 4.5)]
    pins = [(90, 40, 2.8), (214, 40, 2.8), (100, 150, 2.6)]
    code = [((152, 60), ">ABS<   7", 7)]
    inside = moulded(c, body, 93, wall=wall, bosses=bosses, posts=posts, ribs=ribs, pins=pins,
                     code=code, board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb, alpha)


def tengen(choice="a"):
    """Tengen's cart, open: the NES board turned over, contacts in the narrow top."""
    return turned_pak(K.tengen_body)


def camerica(choice="a"):
    """Camerica's cart, open: as Tengen's, in its own shell."""
    return turned_pak(K.camerica_body)


def turned_pak(shape):
    c = Canvas(K.TENGEN_W, K.TENGEN_H)
    body = shape(c)
    rgb, alpha = nes_pcb(Canvas(K.NES_W, K.NES_H), turned=True)
    below = ((0, (K.TENGEN_H - K.NES_H) * S), (0, 0))
    rgb, alpha = np.pad(rgb, below + ((0, 0),)), np.pad(alpha, below)
    w, h = K.TENGEN_W, K.TENGEN_H
    wall = 8.0
    ribs = [((x, h - wall), (x, h - wall - 7), 1.8) for x in (60, 120, 184, 244)]
    for y in (226, 280):
        ribs.append(((wall, y), (wall + 11, y), 1.8))
        ribs.append(((w - wall, y), (w - wall - 11, y), 1.8))
    ribs.append(((w / 2 - 16, 242), (w / 2 + 16, 242), 1.8))
    posts = [(34, 193, 2.6), (270, 159, 2.6), (28, h - 26, 4.5), (w - 28, h - 26, 4.5)]
    inside = moulded(c, body, 193, wall=wall, bosses=[(w / 2, 242, 8.0)], posts=posts, ribs=ribs,
                     pins=[(90, 262, 2.8), (214, 262, 2.8)], board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# Famicom: the board fills 90% of the small cassette (the user, 2026-12-12); PRG and CHR
# side by side with the post hole between them, 30 contacts in the foot.

def fc_pcb(c):
    x0, y0, x1, y1 = K.FC_BOARD
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, K.FC_FOOT_Y + 2, 3)
    c.rrect(outline, K.FC_FOOT_IN + 6, K.FC_FOOT_Y - 4, K.FC_W - K.FC_FOOT_IN - 6, y1, 2)
    region = f(outline)
    b = Board(c, region, 104)
    hx, hy, hr = K.FC_HOLE
    b.hole(hx, hy, hr)
    count = 30
    fx0, fx1 = K.FC_FOOT_IN + 12, K.FC_W - K.FC_FOOT_IN - 12
    pitch = (fx1 - fx0) / count
    fxs = [fx0 + pitch * (k + 0.5) for k in range(count)]
    fy0, fy1 = 146, 168
    legs = 14
    for n, (cx0, cy0, cx1, cy1) in enumerate((K.FC_ROM, K.FC_CHR)):
        lp = (cx1 - cx0) / legs
        for i in range(legs):
            lx = cx0 + lp * (i + 0.5)
            k = n * 15 + i + (0 if n == 0 else 1)
            b.run([(lx, cy1 + 3), (lx, cy1 + 10), (fxs[k], cy1 + 28), (fxs[k], fy0)], 0.8)
            vy = cy0 - 8 - (i % 3) * 4
            b.run([(lx, cy0 - 3), (lx, vy)], 0.7)
            b.via(lx, vy - 1.4, 1.4)
    for n in range(2):
        y = 36 + n * 2.6
        b.run([(20, y), (254, y)], 0.6)
    b.run([(20, 36), (20, 120), (fxs[14], 132), (fxs[14], fy0)], 0.7)
    b.run([(254, 36), (254, 120), (fxs[29], 134), (fxs[29], fy0)], 0.7)
    b.fill_traces()
    b.fingers(fxs, pitch, fy0, fy1)
    b.chip(*K.FC_ROM, "tb", (K.FC_ROM[2] - K.FC_ROM[0]) / legs, leg=3.8, seed=106)
    b.chip(*K.FC_CHR, "tb", (K.FC_CHR[2] - K.FC_CHR[0]) / legs, leg=3.8, seed=107)
    b.smd(126, 110, False, label="C1", label_at=(129, 120.5), kind="c")
    b.smd(40, 122, False, label="R1", label_at=(43, 118))
    b.text(K.FC_ROM[0] + 10, 26, "PRG", 7)
    b.text(K.FC_CHR[0] + 2, 26, "CHR", 7)
    b.text(110, 26, "SP-2026F", 7)
    b.mark(250, 24, year_px=9, name_px=11)
    b.fill_vias()
    return b.finish()


def fc(choice="a"):
    c = Canvas(K.FC_W, K.FC_H)
    body = K.fc_body(c)
    rgb, alpha = fc_pcb(c)
    alpha = alpha * body
    w = K.FC_W
    hx, hy, hr = K.FC_HOLE
    inside = moulded(c, body, 103, wall=7.0, bosses=[(hx, hy, hr - 0.5)],
                     ribs=[((w / 2, 4), (w / 2, 12), 1.6)], pins=[(60, 130, 2.4), (214, 130, 2.4)],
                     board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb * body[..., None], alpha)


def fc_bandai():
    """Bandai's cassette, open: the Famicom board (its own picture, fc_board.png) at its foot."""
    c = Canvas(K.BANDAI_W, K.BANDAI_H)
    body = K.bandai_body(c)
    d = K.BANDAI_H - K.FC_H
    _, alpha = fc_pcb(Canvas(K.FC_W, K.FC_H))
    alpha = np.pad(alpha, ((d * S, 0), (0, 0))) * body
    w = K.BANDAI_W
    hx, hy, hr = K.FC_HOLE
    return moulded(c, body, 198, wall=7.0, bosses=[(hx, hy + d, hr - 0.5)],
                   ribs=[((w / 2, 4), (w / 2, 12), 1.6)],
                   pins=[(60, 130 + d, 2.4), (214, 130 + d, 2.4)],
                   board=alpha, soft_wall=True, deep=True)


def fc_tall():
    """Bandai's tall cassette, open: the Famicom board at its foot, plain shell above."""
    c = Canvas(K.TALL_W, K.TALL_H)
    body = K.tall_body(c)
    d = K.TALL_H - K.FC_H
    _, alpha = fc_pcb(Canvas(K.FC_W, K.FC_H))
    alpha = np.pad(alpha, ((d * S, 0), (0, 0))) * body
    w = K.TALL_W
    hx, hy, hr = K.FC_HOLE
    return moulded(c, body, 222, wall=7.0, bosses=[(hx, hy + d, hr - 0.5), (w / 2, 34, 7.0)],
                   ribs=[((w / 2, 7), (w / 2, 26), 1.6), ((60, 7), (60, 60), 1.6),
                         ((w - 60, 7), (w - 60, 60), 1.6)],
                   pins=[(60, 130 + d, 2.4), (214, 130 + d, 2.4)],
                   board=alpha, soft_wall=True, deep=True)


# --------------------------------------------------------------------------
# Master System, after the user's photograph of one opened (2026-12-15): a plain board
# across the lower part of the shell, the shell's two posts through its top corners, one
# row of contacts along the whole foot; the shell a tray with a thin wall and a few tabs.

def sms_pcb(c):
    x0, y0, x1, y1 = K.SMS_BOARD
    region = f(c.rrect(c.layer(), x0, y0, x1, y1 + 4, 2)) * K.sms_body(c)
    b = Board(c, region, 164)
    for (hx, hy) in K.SMS_HOLES:
        b.hole(hx, hy, 5.0)

    count = 25
    pitch = (x1 - x0 - 10) / count
    fxs = [x0 + 5 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 158, 176
    rx0, ry0, rx1, ry1 = K.SMS_ROM
    legs = 16
    lp = (rx1 - rx0) / legs
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        vy = ry0 - 5 - (i % 2) * 2.5
        b.run([(lx, ry0 - 3), (lx, vy)], 0.7)
        b.via(lx, vy - 1.0, 1.2)
        b.run([(lx, ry1 + 3), (lx, ry1 + 6 + (i % 2) * 1.6)], 0.7)
    # The ROM's outer legs, round the sockets and down to the contacts.
    for n in range(5):
        x = 62 - n * 2.6
        b.run([(rx0 - 4 - n * 0.0, ry1 + 5.5 + n * 0.0), (x, ry1 + 5.5), (x, 146), (fxs[n + 1], 152), (fxs[n + 1], gy0)], 0.6)
        x = 210 + n * 2.6
        b.run([(rx1 + 4, ry1 + 5.5), (x, ry1 + 5.5), (x, 146), (fxs[count - 2 - n], 152), (fxs[count - 2 - n], gy0)], 0.6)
    # The sockets' pins, and their lines down to the contacts.
    for (sx, sy) in K.SMS_SOCKETS:
        for k in range(6):
            px = sx + 6 + k * 10.4
            b.via(px, sy - 3.0, 1.1)
            kf = int(np.clip(round((px - x0 - 5) / pitch - 0.5), 0, count - 1))
            b.run([(px, sy + 48), (px, 150), (fxs[kf], 153), (fxs[kf], gy0)], 0.6)
    # The ground rail round the top, as in the photo, and the small chip's lines.
    b.run([(35, 150), (35, 74), (62, 74), (62, 60)], 0.9)
    b.run([(237, 150), (237, 74), (210, 74), (210, 60)], 0.9)
    for n in range(3):
        b.run([(40 + n * 4, 120), (40 + n * 4, 140 + n * 2), (fxs[0], 150 + n), (fxs[0], gy0)], 0.6)
    keep = [(rx0 - 6, ry0 - 12, rx1 + 6, ry1 + 9), (64, 90, 208, 156), (x0, 150, x1, 180),
            (34, 50, 56, 72), (216, 50, 238, 72), (38, 96, 60, 122), (214, 96, 234, 112),
            (60, 44, 226, 54), (214, 122, 230, 140), (56, 54, 76, 92), (196, 54, 216, 92)]
    b.wander(26, (32, 46, 240, 150), keep, width=0.6)
    b.fill_traces()

    b.fingers(fxs, pitch, gy0, gy1)
    b.chip(*K.SMS_ROM, "tb", lp, leg=3.2, seed=166)
    b.chip(41, 100, 57, 120, "lr", 5.0, leg=2.6, seed=167)
    b.smd(218, 100, False, kind="c", label="C1", label_at=(221, 96))
    b.smd(220, 126, True, label="R1", label_at=(221.7, 138))
    for (sx, sy) in K.SMS_SOCKETS:
        b.silk(sx - 1, sy - 1, sx + 65, sy + 47, 0.6, 2.0)
    b.text(rx1 + 11, ry0 + 12, "U1", 6)
    b.text(49, 92, "U2", 6)
    b.text(98, 145.5, "CORE 1", 6)
    b.text(174, 145.5, "CORE 2", 6)
    b.text(92, 49, "SP-2026M", 7)
    b.mark(222, 48.5, year_px=7, name_px=9)
    b.fill_vias()
    return b.finish()


def sms(choice="a"):
    c = Canvas(K.SMS_W, K.SMS_H)
    body = K.sms_body(c)
    rgb, alpha = sms_pcb(c)
    w, h = K.SMS_W, K.SMS_H
    wall = 7.0
    ribs = []
    # The short tabs off the walls that hold the board and the lid, as in the photo.
    for x in (30, 136, 242):
        ribs.append(((x, wall), (x, wall + 7), 1.6))
    for y in (78, 132):
        ribs.append(((K.SMS_HEAD_OUT + wall, y), (K.SMS_HEAD_OUT + wall + 9, y), 1.6))
        ribs.append(((w - K.SMS_HEAD_OUT - wall, y), (w - K.SMS_HEAD_OUT - wall - 9, y), 1.6))
    bosses = [(hx, hy, 4.6) for (hx, hy) in K.SMS_HOLES]
    # The back plastic above the board is left plain: the stickers go there.
    pins = [(136, 27, 2.6)]
    inside = moulded(c, body, 163, wall=wall, bosses=bosses, ribs=ribs, pins=pins,
                     board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# Sega Card (slotPlus, GKD): its board fills the card: a small ROM across the top, the two
# cores' sockets one above the other under it (the card is too narrow for them side by
# side), and two rows of contacts along the foot. Drawn on the card's own canvas; carts.py
# stands it in the Master System canvas.

SMSCARD_W, SMSCARD_H = 112, 176
SMSCARD_ROM = (24, 6, 88, 18)
SMSCARD_SOCKETS = ((8, 24), (8, 72))  # top left corners on the card, as SMSCARD_SOCKET_* in board.rs
SMSCARD_ROWS = ((150, 157.5), (160.5, 168))


def smscard_pcb(c, body):
    w, h = SMSCARD_W, SMSCARD_H
    region = f(c.rrect(c.layer(), 2.5, 2.5, w - 2.5, h - 2.5, 4)) * body
    b = Board(c, region, 216)
    rows = []
    for k, (gy0, gy1) in enumerate(SMSCARD_ROWS):
        count = 22 - k
        inset = 8 if k == 0 else 6
        pitch = (w - 2 * inset) / count
        rows.append(([inset + pitch * (n + 0.5) for n in range(count)], pitch, gy0, gy1))
    fxs = rows[0][0]
    rx0, ry0, rx1, ry1 = SMSCARD_ROM
    legs = 12
    lp = (rx1 - rx0) / legs
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        b.run([(lx, ry1 + 2), (lx, ry1 + 4 + (i % 2) * 1.2)], 0.5)
    # The ROM's outer legs, down the right-hand edge to the contacts.
    for n in range(4):
        x = 78 + n * 2.2
        b.run([(rx1 + 2, ry0 + 3 + n * 2.4), (x + 12, ry0 + 3 + n * 2.4), (x + 12, 140), (fxs[-1 - n], 146), (fxs[-1 - n], 150)], 0.5)
    # The sockets' pins: the lower's straight down to the contacts; the upper's lines leave
    # by its right side and run down the edge past the lower one.
    for k in range(6):
        px = 14 + k * 10.4
        sx, sy = SMSCARD_SOCKETS[0]
        b.via(px, sy - 2.2, 0.9)
        sx, sy = SMSCARD_SOCKETS[1]
        b.via(px, sy - 2.2, 0.9)
        kf = int(np.clip(round((px - fxs[0]) / rows[0][1]), 0, len(fxs) - 6))
        b.run([(px, sy + 47), (px, 142), (fxs[kf], 146), (fxs[kf], 150)], 0.5)
    for k in range(5):
        y = 30 + k * 7
        b.run([(73, y), (76 + k * 1.8, y), (76 + k * 1.8, 138), (fxs[12 + k], 146), (fxs[12 + k], 150)], 0.5)
    keep = [(rx0 - 4, ry0 - 4, rx1 + 4, ry1 + 7), (4, 20, 76, 122), (2, 144, w - 2, h - 2),
            (76, 20, 110, 140)]
    b.wander(10, (4, 120, 108, 144), keep, width=0.5)
    b.fill_traces()

    for (xs, pitch, gy0, gy1) in rows:
        b.fingers(xs, pitch, gy0, gy1)
    b.chip(*SMSCARD_ROM, "b", lp, leg=2.2, seed=217)
    for (sx, sy) in SMSCARD_SOCKETS:
        b.silk(sx - 1, sy - 1, sx + 65, sy + 47, 0.5, 1.6)
    b.text(98, 47, "CORE 1", 5)
    b.text(98, 95, "CORE 2", 5)
    b.mark(108, 130, year_px=5, name_px=7)
    b.fill_vias()
    return b.finish()


def smscard():
    c = Canvas(SMSCARD_W, SMSCARD_H)
    body = f(c.rrect(c.layer(), 0, 0, SMSCARD_W, SMSCARD_H, 5))
    rgb, alpha = smscard_pcb(c, body)
    # A card has no back half to speak of: a thin plastic floor under the board.
    inside = moulded(c, body, 218, wall=2.0, board=alpha)
    return inside, K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# Genesis / Mega Drive, after the user's photograph of one opened (2026-12-15): a plain
# board across the lower part of the shell, the shell's posts through the upper hole at
# each end and an open hole under each, one long ROM, a capacitor in each lower corner,
# contacts along the foot; the shell a tray with a thin wall, a tab at the top and a few
# short ribs down its sides.

def md_pcb(c):
    x0, y0, x1, y1 = K.MD_BOARD
    region = f(c.rrect(c.layer(), x0, y0, x1, y1 + 4, 2)) * K.md_body(c)
    b = Board(c, region, 174)
    for (hx, hy) in K.MD_POSTS:
        b.hole(hx, hy, 5.0)
    for (hx, hy) in K.MD_HOLES:
        b.hole(hx, hy, 4.0)

    count = 32
    pitch = (x1 - x0 - 16) / count
    fxs = [x0 + 8 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 154, 170
    rx0, ry0, rx1, ry1 = K.MD_ROM
    legs = 20
    lp = (rx1 - rx0) / legs
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        vy = ry0 - 5 - (i % 2) * 2.5
        b.run([(lx, ry0 - 3), (lx, vy)], 0.7)
        b.via(lx, vy - 1.0, 1.2)
        k = 6 + i
        b.run([(lx, ry1 + 3), (lx, ry1 + 8 + (i % 3) * 1.5), (fxs[k], 147), (fxs[k], gy0)], 0.7)
    # The outer contacts: up to the capacitors and the rail round the board's edge.
    for n in range(6):
        b.run([(fxs[n], gy0), (fxs[n], 149 - (n % 3) * 2.0)], 0.7)
        b.via(fxs[n], 148 - (n % 3) * 2.0, 1.1)
        m = count - 1 - n
        b.run([(fxs[m], gy0), (fxs[m], 149 - (n % 3) * 2.0)], 0.7)
        b.via(fxs[m], 148 - (n % 3) * 2.0, 1.1)
    b.run([(33.5, 148), (33.5, 83.5), (240.5, 83.5), (240.5, 148)], 0.9)
    keep = [(rx0 - 6, ry0 - 12, rx1 + 6, ry1 + 22), (x0, 140, x1, 176), (36, 94, 54, 138),
            (220, 94, 238, 138), (60, 85, 230, 93)]
    b.wander(12, (36, 86, 238, 146), keep, width=0.6)
    b.fill_traces()

    b.fingers(fxs, pitch, gy0, gy1)
    b.chip(*K.MD_ROM, "tb", lp, leg=3.2, seed=176)
    b.smd(54, 138, False, kind="c", label="C1", label_at=(57, 134))
    b.smd(214, 138, False, kind="c", label="C2", label_at=(217, 134))
    b.text(96, 89, "SP-2026G", 7)
    b.mark(226, 88.5, year_px=7, name_px=9)
    b.fill_vias()
    return b.finish()


def md(choice="a"):
    c = Canvas(K.MD_W, K.MD_H)
    body = K.md_body(c)
    rgb, alpha = md_pcb(c)
    w, h = K.MD_W, K.MD_H
    wall = 7.0
    ribs = []
    # The tab at the top, the stubs either side of it, and the short ribs down each side.
    ribs.append(((w / 2, wall), (w / 2, wall + 9), 2.0))
    for x in (92, 182):
        ribs.append(((x, wall), (x, wall + 5), 1.6))
    for y in (62, 74, 118):
        ribs.append(((wall, y), (wall + 9, y), 1.6))
        ribs.append(((w - wall, y), (w - wall - 9, y), 1.6))
    bosses = [(hx, hy, 4.6) for (hx, hy) in K.MD_POSTS]
    # The back plastic above the board is left plain: the stickers go there.
    pins = [(137, 66, 2.6)]
    inside = moulded(c, body, 173, wall=wall, bosses=bosses, ribs=ribs, pins=pins,
                     board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# Japan's Mega Drive: the Genesis board (the user, 2026-12-15) in its own shell.

def mdj(choice="a"):
    from PIL import Image
    c = Canvas(K.MD_W, K.MD_H)
    body = K.mdj_body(c)
    rgb, alpha = md_pcb(c)
    alpha = alpha * body
    w, h = K.MD_W, K.MD_H
    e = K.MDJ_EAR
    # The tray is the body between the ears; the ears are solid.
    tray = f(c.rrect(c.layer(), e - 2, 0, w - e + 2, h, 6)) * body
    wall = 7.0
    ribs = [((w / 2, wall), (w / 2, wall + 9), 2.0)]
    for x in (92, 182):
        ribs.append(((x, wall), (x, wall + 5), 1.6))
    for y in (62, 74, 118):
        ribs.append(((e - 2 + wall, y), (e + 7 + wall, y), 1.6))
        ribs.append(((w - e + 2 - wall, y), (w - e - 7 - wall, y), 1.6))
    bosses = [(hx, hy, 4.6) for (hx, hy) in K.MD_POSTS]
    pins = [(137, 66, 2.6)]
    inside = moulded(c, tray, 183, wall=wall, bosses=bosses, ribs=ribs, pins=pins,
                     board=alpha, soft_wall=True, deep=True)
    # The ears, flat on their backs, round the tray.
    flat = moulded(c, body, 184, wall=3.0, soft_wall=True)
    return Image.alpha_composite(flat, inside), K.rgba_colour(rgb, alpha)


# --------------------------------------------------------------------------
# 32X, after the user's photograph of one opened (2026-12-15): a wide board over most of
# the shell, notched in near its foot, the shell's two screw posts through its sides, one
# long ROM, a blue capacitor standing beside it, vias clustered in the top corners.

def x32_pcb(c):
    x0, y0, x1, y1 = K.X32_BOARD
    fx0, fx1 = K.X32_FOOT
    ny = K.X32_NOTCH_Y
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, ny + 4, 2)
    c.rrect(outline, fx0, ny - 4, fx1, y1 + 4, 2)
    # The little steps in each side, above the notch, as in the photo.
    cut = c.layer()
    c.rrect(cut, x0 - 2, ny - 14, x0 + 3, ny - 8, 0.6)
    c.rrect(cut, x1 - 3, ny - 14, x1 + 2, ny - 8, 0.6)
    region = np.clip(f(outline) - f(cut), 0, 1) * K.x32_body(c)
    b = Board(c, region, 194)
    for (hx, hy) in K.X32_POSTS:
        b.hole(hx, hy, 5.0)

    count = 32
    pitch = (fx1 - fx0 - 10) / count
    fxs = [fx0 + 5 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 154, 170
    rx0, ry0, rx1, ry1 = K.X32_ROM
    legs = 20
    lp = (rx1 - rx0) / legs
    for i in range(legs):
        lx = rx0 + lp * (i + 0.5)
        vy = ry0 - 5 - (i % 2) * 2.5
        b.run([(lx, ry0 - 3), (lx, vy)], 0.7)
        b.via(lx, vy - 1.0, 1.2)
        k = 10 + i
        b.run([(lx, ry1 + 3), (lx, ry1 + 7 + (i % 3) * 1.5), (fxs[k], 148), (fxs[k], gy0)], 0.7)
    # The left contacts' lines, up under the capacitor, and the jumper pads over the ROM.
    for n in range(8):
        b.run([(fxs[n + 1], gy0), (fxs[n + 1], 146 - n * 0.8), (58 + n * 2.6, 138 - n * 0.8), (58 + n * 2.6, 132)], 0.6)
        b.via(58 + n * 2.6, 131 - (n % 2) * 2.4, 1.1)
    b.run([(100, 92), (150, 92), (150, 97)], 0.7)
    b.run([(112, 92), (112, 86), (134, 86)], 0.7)
    for (vx, vy) in ((100, 92), (134, 86), (120, 86)):
        b.via(vx, vy, 1.4)
    # The clusters of vias in the top corners.
    for cx in (36, 222):
        for i in range(3):
            for j in range(2):
                b.via(cx + i * 8, 62 + j * 8, 1.5)
    keep = [(rx0 - 6, ry0 - 22, rx1 + 6, ry1 + 22), (fx0, 140, fx1, 176), (30, 86, 50, 106),
            (224, 86, 244, 106), (30, 56, 60, 76), (216, 56, 246, 76), (50, 106, 84, 150),
            (80, 54, 200, 64), (220, 110, 240, 132)]
    b.wander(26, (26, 56, 248, 144), keep, width=0.6)
    b.fill_traces()

    b.fingers(fxs, pitch, gy0, gy1)
    b.chip(*K.X32_ROM, "tb", lp, leg=3.2, seed=196)
    b.can(64, 118, 6.0, colour=(40, 110, 190), stripe=(150, 200, 240))
    b.smd(228, 116, True, kind="c", label="C2", label_at=(229.7, 128))
    b.text(64, 108, "C1", 6)
    b.text(rx0 + 10, ry1 + 9, "IC1", 6)
    b.text(110, 59, "SP-2026X", 7)
    b.mark(196, 58.5, year_px=7, name_px=9)
    b.fill_vias()
    return b.finish()


def x32(choice="a"):
    c = Canvas(K.MD_W, K.MD_H)
    body = K.x32_body(c)
    rgb, alpha = x32_pcb(c)
    alpha = alpha * body
    w, h = K.MD_W, K.MD_H
    wall = 7.0
    ribs = [((w / 2, wall), (w / 2, wall + 8), 2.0)]
    for x in (80, 194):
        ribs.append(((x, wall), (x, wall + 5), 1.6))
    for y in (70, 124):
        ribs.append(((wall, y), (wall + 9, y), 1.6))
        ribs.append(((w - wall, y), (w - wall - 9, y), 1.6))
    bosses = [(hx, hy, 4.6) for (hx, hy) in K.X32_POSTS]
    inside = moulded(c, body, 193, wall=wall, bosses=bosses, ribs=ribs,
                     board=alpha, soft_wall=True, deep=True)
    return inside, K.rgba_colour(rgb, alpha)


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "snes"
    out = sys.argv[2] if len(sys.argv) > 2 else "/tmp"
    for choice in (("a", "b") if what == "snes" else ("a",)):
        inside, board = {"snes": snes, "n64": n64, "sfc": sfc, "nes": nes, "fc": fc, "sms": sms, "md": md, "mdj": mdj, "x32": x32}[what](choice)
        inside.save(os.path.join(out, f"{what}_{choice}_interior.png"))
        board.save(os.path.join(out, f"{what}_{choice}_board.png"))
        print("drew", what, choice)
