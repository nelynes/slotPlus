#!/usr/bin/env python3
"""Draw the slotPlus cart moulds in the style of Slot's hand drawn ones.

Slot's GBA and Game Boy carts are hand drawn as 50% grey plastic that the game's
shell colour is blended onto. This draws the moulds slotPlus adds the same way:
a height map of the plastic is lit from the top left and given a fine stipple,
the label well is left flat grey, and anything that must keep its own colour
(the gold contacts) goes in a separate decal that is drawn on top untinted.

For each mould it writes, into the repository's `assets/`:

    <mould>_cart.png      the outline: white, its alpha the cart's silhouette
    <mould>_neutral.png   the opaque shell
    <mould>_clear.png     the see-through shell, with a rim and a sheen
    <mould>_interior.png  the back plastic a clear cart shows
    <mould>_board.png     the board a clear cart shows
    <mould>_decal.png     drawn over the shell untinted (contacts, PCB)

usage: python3 assets/src/carts.py [ws|lynx|pm|gg|gg_board|ngp|ngp_board|tg16|nds|nds_board|pico8|pico8_board|nes|nes_board|tengen|camerica|fc|fc_bandai|fc_tall|fc_board|disk|disk_board|snes|snes_board|sfc|n64|n64_board|sms|sms_board|md|md_board|mdj|mdj_board|x32|x32_board ...]

(pm, gg_board, ngp_board and nds_board draw only the board; the Pokémon mini's other layers come from
tools/cart_art/pokemini.py.)
"""

import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.dirname(HERE)
FONT = os.path.join(ASSETS, "..", "crates", "slot-ui", "assets", "label.ttf")

S = 4  # supersampling
# slotPlus (GKD): how many pixels are saved for each of a cart's. hi_fronts.py draws the fronts
# we kept at 3 (with S = 6), with a finer and fainter stipple, to sit beside the fronts from
# slot. for Android.
OUT = 1
STIPPLE = 1.0
NEUTRAL = 128.0
WELL = 119
LIGHT = np.array([-0.62, -0.78])  # from the top left


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.W, self.H = w * S, h * S

    def layer(self):
        return Image.new("L", (self.W, self.H), 0)

    def rrect(self, img, x0, y0, x1, y1, r, fill=255, corners=None):
        d = ImageDraw.Draw(img)
        box = [x0 * S, y0 * S, x1 * S - 1, y1 * S - 1]
        if corners is None:
            d.rounded_rectangle(box, radius=r * S, fill=fill)
        else:
            d.rounded_rectangle(box, radius=r * S, fill=fill, corners=corners)
        return img

    def poly(self, img, pts, fill=255):
        ImageDraw.Draw(img).polygon([(x * S, y * S) for x, y in pts], fill=fill)
        return img

    def ellipse(self, img, x0, y0, x1, y1, fill=255, width=0):
        d = ImageDraw.Draw(img)
        if width:
            d.ellipse([x0 * S, y0 * S, x1 * S, y1 * S], outline=fill, width=width * S)
        else:
            d.ellipse([x0 * S, y0 * S, x1 * S, y1 * S], fill=fill)
        return img

    def text(self, img, cx, cy, words, px, italic=0.0, weight=0):
        font = ImageFont.truetype(FONT, int(px * S))
        d = ImageDraw.Draw(img)
        l, t, r, b = d.textbbox((0, 0), words, font=font, stroke_width=int(weight * S))
        tw, th = r - l, b - t
        tile = Image.new("L", (tw + 8 * S, th + 8 * S), 0)
        ImageDraw.Draw(tile).text(
            (4 * S - l, 4 * S - t), words, font=font, fill=255,
            stroke_width=int(weight * S), stroke_fill=255,
        )
        if italic:
            tile = tile.transform(
                tile.size, Image.AFFINE, (1, italic, -italic * tile.size[1] / 2, 0, 1, 0),
                resample=Image.BICUBIC,
            )
        img.paste(tile, (int(cx * S - tile.size[0] / 2), int(cy * S - tile.size[1] / 2)), tile)
        return img


def f(img):
    return np.asarray(img, dtype=np.float32) / 255.0


def soft(mask, px):
    return ndimage.gaussian_filter(mask, px * S) if px else mask


def down(a):
    """Box-filter a supersampled array back to 1x."""
    k = S // OUT
    h, w = a.shape[0] // k, a.shape[1] // k
    return a.reshape(h, k, w, k, *a.shape[2:]).mean(axis=(1, 3))


def bevel(mask, width):
    """A rounded shoulder rising `width` pixels in from the mask's edge."""
    dist = ndimage.distance_transform_edt(mask > 0.5) / S
    t = np.clip(dist / width, 0.0, 1.0)
    return np.sin(t * np.pi / 2)


def light(height, gain):
    gy, gx = np.gradient(height, 1.0 / S)
    return (gx * LIGHT[0] + gy * LIGHT[1]) * gain


def grain(shape, seed, std=5.0):
    rng = np.random.default_rng(seed)
    k = S // OUT
    std *= STIPPLE
    n = rng.normal(0.0, std, (shape[0] // k, shape[1] // k)).astype(np.float32)
    n = ndimage.gaussian_filter(n, 0.42 if OUT == 1 else 0.8)
    n *= std / max(n.std(), 1e-6)
    return np.kron(n, np.ones((k, k), dtype=np.float32))


def rim(body):
    """The moulded edge the hand drawn carts have: two pixels bright where the
    edge faces up, a little dark down the sides and dark along the bottom."""
    dist = ndimage.distance_transform_edt(body > 0.5) / S
    band = np.clip(2.2 - dist, 0, 1)
    smooth = ndimage.gaussian_filter(body, 2.0 * S)
    gy, gx = np.gradient(smooth)
    norm = np.hypot(gx, gy) + 1e-6
    nx, ny = -gx / norm, -gy / norm  # outward
    up = np.clip(-ny, 0, 1)
    down = np.clip(ny, 0, 1)
    return band * (60 * up - 25 * down - 20 * np.abs(nx))


def shade(height, body, well, seed, gain=26.0, occlusion=None, smooth=None):
    """Light the plastic, stipple it, and leave the label well flat. Where
    `smooth` is set the stipple fades out, as on a polished recess floor."""
    g = NEUTRAL + light(height, gain)
    if occlusion is not None:
        g -= occlusion
    g += rim(body)
    stipple = grain(height.shape, seed)
    if smooth is not None:
        stipple *= 1.0 - 0.85 * smooth
    g += stipple
    g = np.where(well > 0.5, WELL, g)
    return np.clip(g, 0, 255) * body


def rgba(grey, alpha):
    g = down(grey / np.maximum(alpha, 1e-3) * (alpha > 0))
    a = down(alpha)
    out = np.dstack([g, g, g, a * 255.0])
    return Image.fromarray(np.clip(out, 0, 255).round().astype(np.uint8), "RGBA")


def rgba_colour(rgb, alpha):
    a = down(alpha)
    c = down(rgb * alpha[..., None]) / np.maximum(a[..., None], 1e-3)
    out = np.dstack([c, a * 255.0])
    return Image.fromarray(np.clip(out, 0, 255).round().astype(np.uint8), "RGBA")


def clear_from(grey, body, seed):
    """The see-through shell: flatter plastic, a darker rim, a diagonal sheen."""
    h, w = body.shape
    dist = ndimage.distance_transform_edt(body > 0.5) / S
    rim = dist < 5
    ys, xs = np.mgrid[0:h, 0:w] / S
    sheen = np.abs(xs + ys - (w / S) / 3) < (w / S) / 14
    g = NEUTRAL + (grey - NEUTRAL) * 0.55
    g = np.where(sheen, g + 24, g)
    g = np.where(rim, g - 28, g)
    return np.clip(g, 0, 255) * body


def interior(c, body, seed, bosses):
    """The back plastic: flat grey with its moulded screw bosses and ribs."""
    height = bevel(body, 4.0) * 2.0
    for (cx, cy, r) in bosses:
        ring = c.ellipse(c.layer(), cx - r, cy - r, cx + r, cy + r)
        hole = c.ellipse(c.layer(), cx - r * 0.45, cy - r * 0.45, cx + r * 0.45, cy + r * 0.45)
        height += soft(f(ring), 0.6) * 2.0 - soft(f(hole), 0.4) * 3.0
    g = NEUTRAL - 6 + light(height, 24.0) + grain(height.shape, seed, 4.0)
    return rgba(np.clip(g, 0, 255) * body, body)


def pcb(c, region, seed, chips):
    """A green board with traces and chips, inside `region`."""
    h, w = c.H, c.W
    rng = np.random.default_rng(seed)
    base = np.array([31, 92, 58], dtype=np.float32)
    rgb = np.ones((h, w, 3), np.float32) * base
    rgb += grain((h, w), seed + 1, 5.0)[..., None]
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for _ in range(26):
        x = rng.uniform(0.1, 0.9) * c.w
        y = rng.uniform(0.15, 0.7) * c.h
        pts = [(x, y)]
        for _ in range(3):
            if rng.random() < 0.5:
                x += rng.uniform(-40, 40)
            else:
                y += rng.uniform(-30, 30)
            pts.append((x, y))
        d.line([(px * S, py * S) for px, py in pts], fill=255, width=int(1.2 * S))
    t = f(traces)[..., None]
    rgb = rgb * (1 - t) + np.array([52, 128, 80], np.float32) * t
    for (x0, y0, x1, y1) in chips:
        chip = f(c.rrect(c.layer(), x0, y0, x1, y1, 1.5))[..., None]
        rgb = rgb * (1 - chip) + np.array([22, 26, 34], np.float32) * chip
        leg = c.layer()
        for x in np.arange(x0 + 2, x1 - 1, 3.0):
            c.rrect(leg, x, y0 - 2, x + 1.4, y0, 0.3)
            c.rrect(leg, x, y1, x + 1.4, y1 + 2, 0.3)
        lg = f(leg)[..., None]
        rgb = rgb * (1 - lg) + np.array([196, 196, 190], np.float32) * lg
    return rgb * f(region)[..., None]


def fingers(c, x0, x1, y0, y1, count, rgb, alpha, width=0.55):
    """Gold edge contacts, `count` of them spread from x0 to x1."""
    pitch = (x1 - x0) / count
    gold = c.layer()
    for k in range(count):
        x = x0 + pitch * (k + (1 - width) / 2)
        c.rrect(gold, x, y0, x + pitch * width, y1, 0.4)
    g = f(gold)
    shine = np.linspace(1.08, 0.86, c.H)[:, None]
    colour = np.array([208, 164, 72], np.float32) * shine[..., None]
    rgb = rgb * (1 - g[..., None]) + colour * g[..., None]
    return rgb, np.maximum(alpha, g)


# --------------------------------------------------------------------------
# The WonderSwan board, after Bandai's own: a coin cell in its clip on the left,
# the big ROM in the middle, the mapper square on the right, the save RAM below,
# a little eight-leg chip, a light band of vias over the contacts, and notches in
# its sides where the shell's posts come through. No makers' names on anything.

GREEN = np.array([10, 88, 50], np.float32)
TRACE = np.array([38, 132, 80], np.float32)
SILK = np.array([226, 230, 222], np.float32)
CHIP = np.array([20, 24, 34], np.float32)
LEG = np.array([200, 202, 198], np.float32)
VIA = np.array([184, 148, 58], np.float32)

# Where the ROM's marking goes; `slot_ui::board` writes the game's name there.
WS_ROM = (124, 28, 236, 88)


def paint(rgb, mask, colour, k=1.0):
    m = mask[..., None] * k
    return rgb * (1 - m) + np.asarray(colour, np.float32) * m


def chip_with_legs(c, rgb, x0, y0, x1, y1, sides, pitch, leg=3.5, seed=0):
    """A black chip with silver legs on `sides` (any of "lrtb")."""
    legs = c.layer()
    def row(a0, a1, fixed0, fixed1, along_x):
        for a in np.arange(a0 + pitch * 0.7, a1 - pitch * 0.4, pitch):
            if along_x:
                c.rrect(legs, a, fixed0, a + pitch * 0.5, fixed1, 0.2)
            else:
                c.rrect(legs, fixed0, a, fixed1, a + pitch * 0.5, 0.2)
    if "l" in sides:
        row(y0, y1, x0 - leg, x0 + 0.5, False)
    if "r" in sides:
        row(y0, y1, x1 - 0.5, x1 + leg, False)
    if "t" in sides:
        row(x0, x1, y0 - leg, y0 + 0.5, True)
    if "b" in sides:
        row(x0, x1, y1 - 0.5, y1 + leg, True)
    lg = f(legs)
    shine = np.linspace(1.05, 0.85, c.H)[:, None, None]
    rgb = rgb * (1 - lg[..., None]) + (LEG * shine) * lg[..., None]
    shadow = soft(f(c.rrect(c.layer(), x0 + 1.2, y0 + 1.6, x1 + 1.2, y1 + 1.6, 1.2)), 1.2)
    rgb = rgb * (1 - 0.45 * shadow[..., None])
    body = f(c.rrect(c.layer(), x0, y0, x1, y1, 1.2))
    rgb = rgb * (1 - body[..., None]) + (CHIP + grain(body.shape, seed, 2.0)[..., None]) * body[..., None]
    # A soft sheen along the top edge, and the pin-one dimple.
    top = f(c.rrect(c.layer(), x0 + 1, y0 + 1, x1 - 1, y0 + 2.2, 0.6)) * body
    rgb = paint(rgb, top, [58, 64, 80], 0.6)
    r = min(x1 - x0, y1 - y0) * 0.07 + 1.2
    dimple = f(c.ellipse(c.layer(), x0 + 3, y1 - 3 - 2 * r, x0 + 3 + 2 * r, y1 - 3)) * body
    rgb = paint(rgb, dimple, [10, 12, 18], 0.9)
    return rgb


def silk_text(c, rgb, cx, cy, words, px, weight=0):
    t = f(c.text(c.layer(), cx, cy, words, px, weight=weight))
    shadow = np.roll(np.roll(soft(t, 0.4), S, axis=0), S // 2, axis=1)
    rgb = paint(rgb, shadow, [0, 30, 14], 0.5)
    return paint(rgb, t, SILK)


def silk_mark(c, rgb, right, cy, year_px=11, name_px=13):
    """The boards' maker's mark, "2026 SlotPlus+", set to end at `right`."""
    font = lambda px: ImageFont.truetype(FONT, int(px * S))
    probe = ImageDraw.Draw(Image.new("L", (1, 1)))
    width = lambda words, px, weight: (probe.textlength(words, font=font(px)) + 2 * weight * S) / S
    name_w = width("SlotPlus+", name_px, 0.5)
    year_w = width("2026", year_px, 0)
    gap = 4
    rgb = silk_text(c, rgb, right - name_w / 2, cy, "SlotPlus+", name_px, weight=0.5)
    return silk_text(c, rgb, right - name_w - gap - year_w / 2, cy + 0.5, "2026", year_px)


def silk_box(c, rgb, x0, y0, x1, y1, width=0.6):
    outer = f(c.rrect(c.layer(), x0, y0, x1, y1, 0.8))
    inner = f(c.rrect(c.layer(), x0 + width, y0 + width, x1 - width, y1 - width, 0.5))
    return paint(rgb, np.clip(outer - inner, 0, 1), SILK, 0.9)


def passive(c, rgb, x, y, vertical=False, label=None, label_at=None):
    """A little capacitor or resistor in its silkscreen box."""
    w, h = (4.0, 7.0) if vertical else (7.0, 4.0)
    rgb = silk_box(c, rgb, x - 1.6, y - 1.6, x + w + 1.6, y + h + 1.6)
    body = f(c.rrect(c.layer(), x, y, x + w, y + h, 0.5))
    rgb = paint(rgb, body, [150, 122, 92])
    cap = c.layer()
    if vertical:
        c.rrect(cap, x, y, x + w, y + 1.6, 0.4)
        c.rrect(cap, x, y + h - 1.6, x + w, y + h, 0.4)
    else:
        c.rrect(cap, x, y, x + 1.6, y + h, 0.4)
        c.rrect(cap, x + w - 1.6, y, x + w, y + h, 0.4)
    rgb = paint(rgb, f(cap), [214, 214, 206])
    if label:
        lx, ly = label_at or (x + w / 2, y - 6)
        rgb = silk_text(c, rgb, lx, ly, label, 7)
    return rgb


def vias(c, rgb, points, r=2.1):
    ring = c.layer()
    hole = c.layer()
    for (x, y) in points:
        c.ellipse(ring, x - r, y - r, x + r, y + r)
        c.ellipse(hole, x - r * 0.45, y - r * 0.45, x + r * 0.45, y + r * 0.45)
    rgb = paint(rgb, f(ring), VIA)
    return paint(rgb, f(hole), [8, 30, 18])


def route(d, pts, width):
    d.line([(x * S, y * S) for x, y in pts], fill=255, width=int(width * S), joint="curve")


def ws_pcb(c, shoulder, strip_x0, strip_x1):
    w, h = c.w, c.h
    rng = np.random.default_rng(41)
    x0, x1, y0, y1 = strip_x0 + 4, strip_x1 - 4, 14, h - 2
    outline = c.rrect(c.layer(), x0, y0, x1, y1, 4)
    notch = 118
    cut = c.layer()
    c.ellipse(cut, x0 - 9, notch - 9, x0 + 9, notch + 9)
    c.ellipse(cut, x1 - 9, notch - 9, x1 + 9, notch + 9)
    # A small keyed slot in the top edge.
    c.rrect(cut, w * 0.5 - 7, y0 - 2, w * 0.5 + 7, y0 + 5, 2)
    region = np.clip(f(outline) - f(cut), 0, 1)

    # Solder mask: green, mottled, darker where the copper plane shows through.
    rgb = np.ones((c.H, c.W, 3), np.float32) * GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.2)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 7.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 42, 4.0)[..., None]

    band_y0, band_y1 = shoulder - 13, shoulder + 4
    finger_y0, finger_y1 = shoulder + 5, h - 6
    count = 72
    pitch = (strip_x1 - 10 - (strip_x0 + 10)) / count

    # Traces: from the contacts up into the chips, in bundles with 45-degree jogs.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for k in range(0, count, 2):
        fx = strip_x0 + 10 + pitch * (k + 0.5)
        if 4 <= k < 24:      # to the battery side and the eight-leg chip
            tx, ty = 40 + (k - 4) * 1.6, 146
        elif 24 <= k < 50:   # up into the ROM
            tx, ty = 126 + (k - 24) * 4.1, 92
        elif 50 <= k < 62:   # the save RAM
            tx, ty = 150 + (k - 50) * 5.0, 143
        elif 62 <= k < 70:   # the mapper
            tx, ty = 266 + (k - 62) * 4.6, 76
        else:
            continue
        up = band_y0 - 3 - (k % 6) * 2.2
        route(d, [(fx, band_y0 + 2), (fx, up), (tx, up - 6), (tx, ty)], 1.3)
    for k in range(12):  # ROM to mapper
        y = 34 + k * 4.2
        route(d, [(240, y), (250 + k * 0.6, y), (258, y + 2)], 1.0)
    for k in range(6):   # mapper to save RAM
        x = 268 + k * 5.5
        route(d, [(x, 76), (x, 96 + k * 2), (220 + k * 1.5, 118 + k * 3), (214, 118 + k * 3)], 1.0)
    rgb = paint(rgb, soft(f(traces), 0.2), TRACE, 0.9)

    # Copper fill around the battery, a shade lighter.
    plane = soft(f(c.rrect(c.layer(), 22, 22, 112, 112, 8)), 0.5)
    rgb = paint(rgb, plane, [16, 102, 60], 0.35)

    # The coin cell in its clip.
    bx, by, br = 66, 66, 37
    rgb = silk_text(c, rgb, bx - 30, 22, "BT1", 7)
    ring = np.clip(f(c.ellipse(c.layer(), bx - br - 4, by - br - 4, bx + br + 4, by + br + 4))
                   - f(c.ellipse(c.layer(), bx - br - 3.2, by - br - 3.2, bx + br + 3.2, by + br + 3.2)), 0, 1)
    rgb = paint(rgb, ring, SILK, 0.9)
    for px in (bx - br - 7, bx + br + 1):
        rgb = paint(rgb, f(c.rrect(c.layer(), px, by + 6, px + 7, by + 18, 1)), [196, 160, 70])
    shadow = soft(f(c.ellipse(c.layer(), bx - br + 2, by - br + 3, bx + br + 2, by + br + 3)), 2.0)
    rgb = rgb * (1 - 0.5 * shadow[..., None])
    disc = f(c.ellipse(c.layer(), bx - br, by - br, bx + br, by + br))
    yy, xx = np.mgrid[0:c.H, 0:c.W] / S
    dist = np.hypot(xx - bx, yy - by) / br
    metal = 168 + 46 * (1 - dist) - 22 * ((xx - bx) + (yy - by)) / br
    metal = metal + 2.5 * np.sin(dist * 90)  # the fine lathe rings
    rgb = rgb * (1 - disc[..., None]) + np.dstack([metal, metal, metal * 1.02]) * disc[..., None]
    edge = np.clip(disc - f(c.ellipse(c.layer(), bx - br + 2, by - br + 2, bx + br - 2, by + br - 2)), 0, 1)
    rgb = paint(rgb, edge, [120, 122, 126], 0.8)
    plus = c.layer()
    c.rrect(plus, bx + 10, by - 26, bx + 20, by - 24.6, 0.4)
    c.rrect(plus, bx + 14.3, by - 30.3, bx + 15.7, by - 20.3, 0.4)
    rgb = paint(rgb, f(plus), [110, 112, 116], 0.8)
    strap = f(c.rrect(c.layer(), bx - br + 6, by - 7, bx + br - 6, by + 7, 2)) * disc
    sy = np.clip((yy - (by - 7)) / 14.0, 0, 1)
    steel = 206 + 22 * (1 - sy) - 30 * sy
    rgb = rgb * (1 - strap[..., None]) + np.dstack([steel, steel, steel * 1.02]) * strap[..., None]
    rgb = paint(rgb, np.clip(strap - f(c.rrect(c.layer(), bx - br + 6, by - 7, bx + br - 6, by + 6, 2)), 0, 1), [120, 122, 126], 0.8)
    for sx in (bx - 16, bx + 8):
        bump = f(c.rrect(c.layer(), sx, by - 4, sx + 8, by + 3, 2)) * strap
        rgb = paint(rgb, bump, [168, 170, 174], 0.6)
        hi = f(c.rrect(c.layer(), sx + 1, by - 4, sx + 7, by - 2.5, 1)) * strap
        rgb = paint(rgb, hi, [246, 248, 250], 0.8)
    tab = f(c.rrect(c.layer(), bx - 6, by + br - 3, bx + 6, by + br + 6, 2))
    rgb = paint(rgb, tab, [150, 152, 156])

    # The ROM, the mapper, the save RAM and the little eight-leg chip.
    rx0, ry0, rx1, ry1 = WS_ROM
    rgb = silk_text(c, rgb, rx0 + 4, ry0 - 8, "U1", 7)
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "lr", 2.6, seed=51)

    mx0, my0, mx1, my1 = 262, 30, 306, 74
    rgb = silk_text(c, rgb, mx1 + 8, my0 - 1, "U2", 7)
    rgb = chip_with_legs(c, rgb, mx0, my0, mx1, my1, "lrtb", 2.6, leg=3.0, seed=52)
    rgb = paint(rgb, f(c.text(c.layer(), (mx0 + mx1) / 2, my0 + 18, "2003", 7)), [104, 108, 116])
    rgb = paint(rgb, f(c.text(c.layer(), (mx0 + mx1) / 2, my0 + 27, "SW-2", 7)), [104, 108, 116])

    sx0, sy0, sx1, sy1 = 146, 104, 214, 140
    rgb = silk_text(c, rgb, sx0 - 10, sy0 + 2, "U3", 7)
    rgb = chip_with_legs(c, rgb, sx0, sy0, sx1, sy1, "tb", 2.6, seed=53)
    rgb = paint(rgb, f(c.text(c.layer(), (sx0 + sx1) / 2, sy0 + 13, "256K", 7)), [104, 108, 116])

    ex0, ey0, ex1, ey1 = 36, 122, 60, 140
    rgb = silk_text(c, rgb, ex0 - 1, ey0 - 9, "U4", 7)
    rgb = chip_with_legs(c, rgb, ex0, ey0, ex1, ey1, "tb", 5.2, leg=3.0, seed=54)
    rgb = paint(rgb, f(c.text(c.layer(), (ex0 + ex1) / 2, ey0 + 9, "8", 6)), [104, 108, 116])

    # Capacitors and resistors.
    for (x, y, v, lab, at) in [
        (100, 26, False, "C1", (106, 20)), (100, 40, False, "C2", None),
        (248, 84, False, "C3", (243, 80)), (248, 96, False, "C4", (243, 92)),
        (74, 128, True, "C5", (80, 124)), (86, 128, True, "C6", (92, 124)),
        (222, 112, False, "R1", (235, 114)), (222, 124, False, "R2", (235, 126)),
        (312, 84, True, "C7", (318, 80)), (114, 140, False, "C8", (110, 135)),
    ]:
        rgb = passive(c, rgb, x, y, v, lab, at)

    # Vias, scattered where the traces dive through.
    pts = [(fx, band_y0 - 3 - (k % 6) * 2.2) for k, fx in
           ((k, strip_x0 + 10 + pitch * (k + 0.5)) for k in range(1, count, 9))]
    pts += [(120, 100), (232, 98), (250, 108), (300, 92), (320, 64), (318, 40),
            (110, 116), (130, 150), (222, 148), (28, 140), (98, 100), (244, 30),
            (318, 110), (70, 148), (196, 96)]
    rgb = vias(c, rgb, pts)

    # The light band of vias over the contacts, then the contacts.
    band = f(c.rrect(c.layer(), strip_x0 + 6, band_y0, strip_x1 - 6, band_y1, 0.5))
    rgb = paint(rgb, band, [198, 204, 194])
    rgb = paint(rgb, band * (grain((c.H, c.W), 43, 1.0)[...] > 1.4), [190, 196, 186])
    dots = c.layer()
    for k in range(0, count, 3):
        x = strip_x0 + 10 + pitch * (k + 0.5) + rng.uniform(-1, 1)
        y = band_y0 + 4 + (k % 2) * 5
        if rng.random() < 0.7:
            c.ellipse(dots, x - 1.3, y - 1.3, x + 1.3, y + 1.3)
    rgb = paint(rgb, f(dots), [150, 132, 70])

    # The board's mark.
    rgb = silk_mark(c, rgb, 326, 145)

    # A dark rim round the board's edge.
    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    rgb, alpha = fingers(c, strip_x0 + 10, strip_x1 - 10, finger_y0, finger_y1, count, rgb, region)
    return rgb, alpha


# --------------------------------------------------------------------------
# WonderSwan: a wide shell with an oval nameplate, and the board's contacts
# showing below its shoulder.


def wonderswan():
    w, h = 352, 211
    c = Canvas(w, h)
    top_r = 13
    shoulder = round(h * 0.80)
    strip_x0, strip_x1 = round(w * 0.035), round(w * 0.965)

    upper = c.rrect(c.layer(), 0, 0, w, shoulder + 4, top_r)
    lower = c.rrect(c.layer(), strip_x0, shoulder - 6, strip_x1, h, 6)
    body = np.maximum(f(upper), f(lower))

    lx0, ly0 = round(w * 0.040), round(h * 0.140)
    lx1, ly1 = round(w * 0.960), round(h * 0.765)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, 2))

    plate = c.rrect(c.layer(), w * 0.31, h * 0.018, w * 0.69, h * 0.118, h * 0.05)
    name = c.text(c.layer(), w * 0.5, h * 0.068, "WonderSwan", 14.5, italic=0.24, weight=0)
    strip = c.rrect(c.layer(), strip_x0 + 7, shoulder + 1, strip_x1 - 7, h - 3, 3)

    height = bevel(body, 5.0) * 3.2
    height -= soft(f(plate), 0.6) * 3.4
    height += soft(f(name), 0.3) * 2.6 * f(plate)
    height -= soft(well, 0.8) * 1.4
    height -= soft(f(c.rrect(c.layer(), 0, shoulder, w, shoulder + 2, 0)), 0.6) * 0.8
    height -= soft(f(strip), 0.6) * 1.6
    occl = soft(f(plate), 1.4) * 10 + soft(well, 2.0) * 5

    neutral = shade(height, body, well, seed=11, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "ws_neutral.png"))
    rgba(clear_from(neutral, body, 12), body).save(os.path.join(ASSETS, "ws_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "ws_cart.png"))
    interior(c, body, 13, [(w * 0.5, h * 0.42, 9), (w * 0.12, h * 0.55, 6),
                           (w * 0.88, h * 0.55, 6)]).save(os.path.join(ASSETS, "ws_interior.png"))

    board, balpha = ws_pcb(c, shoulder, strip_x0, strip_x1)
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "ws_board.png"))

    # The strip below the shoulder is the bare board, drawn over any shell.
    decal = pcb(c, strip, 15, [])
    decal, dalpha = fingers(c, strip_x0 + 10, strip_x1 - 10, shoulder + 5, h - 6, 72,
                            decal, f(strip))
    rgba_colour(decal, dalpha).save(os.path.join(ASSETS, "ws_decal.png"))


# --------------------------------------------------------------------------
# Atari Lynx (the curved-lip card): a flat card whose top edge rolls into a
# lip, a label almost edge to edge, and the contacts behind a clear strip at
# the foot.


def lynx():
    w, h = 312, 328
    c = Canvas(w, h)
    body = f(c.rrect(c.layer(), 0, 0, w, h, 9))

    lip_bottom = round(h * 0.215)
    lx0, ly0 = round(w * 0.045), round(h * 0.255)
    lx1, ly1 = round(w * 0.955), round(h * 0.835)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, 2))
    wx0, wy0 = round(w * 0.04), round(h * 0.858)
    wx1, wy1 = round(w * 0.96), round(h * 0.968)
    window = c.rrect(c.layer(), wx0, wy0, wx1, wy1, 3)

    # The lip: a low swell that rolls over the top edge and eases back down
    # to the face along a gentle curve.
    ys = (np.arange(c.H) / S)[:, None] * np.ones((1, c.W))
    xs = (np.arange(c.W) / S)[None, :] * np.ones((c.H, 1))
    curve = lip_bottom - 12 * (1 - ((xs - w / 2) / (w / 2)) ** 2)
    lip = np.clip((curve - ys) / 5.0, 0, 1)
    lip = np.sin(lip * np.pi / 2) * (1 - np.clip((8 - ys) / 8, 0, 1) * 0.6)

    height = bevel(body, 4.0) * 2.6
    height += lip * 3.6
    height -= soft(well, 0.8) * 1.2
    height -= soft(f(window), 0.6) * 1.8
    occl = soft(well, 2.0) * 5 + soft(f(window), 1.5) * 4

    neutral = shade(height, body, well, seed=21, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "lynx_neutral.png"))
    rgba(clear_from(neutral, body, 22), body).save(os.path.join(ASSETS, "lynx_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "lynx_cart.png"))
    interior(c, body, 23, [(w * 0.5, h * 0.12, 8), (w * 0.15, h * 0.5, 6),
                           (w * 0.85, h * 0.5, 6)]).save(os.path.join(ASSETS, "lynx_interior.png"))

    board_region = c.rrect(c.layer(), 8, h * 0.18, w - 8, h - 4, 4)
    board = pcb(c, board_region, 24, [(w * 0.2, h * 0.32, w * 0.55, h * 0.6),
                                       (w * 0.62, h * 0.4, w * 0.8, h * 0.55)])
    board = silk_mark(c, board, w - 22, h * 0.80)
    board, balpha = fingers(c, wx0 + 4, wx1 - 4, wy0 + 3, wy1 - 2, 34, board,
                            f(board_region))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "lynx_board.png"))

    # Through the clear strip: the dark board with its gold contacts.
    under = np.ones((c.H, c.W, 3), np.float32) * np.array([40, 46, 44], np.float32)
    decal, dalpha = fingers(c, wx0 + 4, wx1 - 4, wy0 + 3, wy1 - 2, 34, under,
                            f(window) * 0.92)
    rgba_colour(decal, dalpha).save(os.path.join(ASSETS, "lynx_decal.png"))


# --------------------------------------------------------------------------
# Sega Game Gear: a nearly square pak. A raised hood with three grip ridges
# runs across the top and down both sides as far as the flanges, the label
# sits in the U it makes, and an oval plaque with SEGA pressed into it sits
# at the foot. The contacts are hidden under the bottom edge, so there
# is no decal.


GG_LABEL_R = 14  # the label's corner radius, as slot-ui rounds the art


def gamegear():
    w, h = 352, 329
    c = Canvas(w, h)
    flange = round(h * 0.376)
    inset = 4
    upper = c.rrect(c.layer(), 0, 0, w, flange + 6, 15, corners=(True, True, False, False))
    lower = c.rrect(c.layer(), inset, flange - 6, w - inset, h, 8)
    body = np.maximum(f(upper), f(lower))

    lx0, ly0 = round(w * 0.088), round(h * 0.145)
    lx1, ly1 = round(w * 0.912), round(h * 0.755)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, GG_LABEL_R))

    # The U the hood leaves open: the label well and the face around it,
    # from just under the grip band down to the foot.
    side = round(w * 0.058)
    band = round(h * 0.118)
    # Its top corners are big, slightly tall arches, as on the real pak.
    rx, ry = 42, 50
    face = c.layer()
    d = ImageDraw.Draw(face)
    d.rectangle([(side + rx) * S, band * S, (w - side - rx) * S, (h + 20) * S], fill=255)
    d.rectangle([side * S, (band + ry) * S, (w - side) * S, (h + 20) * S], fill=255)
    for cx in (side, w - side - 2 * rx):
        d.ellipse([cx * S, band * S, (cx + 2 * rx) * S, (band + 2 * ry) * S], fill=255)
    # Below the flanges the sides drop to the face too.
    c.rrect(face, 0, flange + 3, w, h + 20, 0)
    face = f(face)

    grips = c.layer()
    for y in (0.064, 0.083, 0.102):
        c.rrect(grips, w * 0.30, h * y, w * 0.70, h * y + 2.2, 1.1)
    plate = c.rrect(c.layer(), w * 0.305, h * 0.805, w * 0.695, h * 0.925, h * 0.06)
    name = c.text(c.layer(), w * 0.5, h * 0.866, "SEGA", 25, weight=1)

    height = bevel(body, 4.5) * 2.8
    height += (1 - soft(face, 0.7)) * 3.4
    height += soft(f(grips), 0.4) * 1.2
    height -= soft(well, 0.8) * 1.3
    height -= soft(f(plate), 0.7) * 2.6
    height -= soft(f(name), 0.3) * 2.2 * f(plate)  # the lettering is pressed in
    occl = soft(well, 2.0) * 5 + soft(f(plate), 1.5) * 7 + soft(face, 2.5) * 3 * (1 - well)
    occl += soft(f(name), 0.5) * 6 * f(plate)

    neutral = shade(height, body, well, seed=31, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "gg_neutral.png"))
    rgba(clear_from(neutral, body, 32), body).save(os.path.join(ASSETS, "gg_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "gg_cart.png"))
    interior(c, body, 33, [(w * 0.5, h * 0.2, 9), (w * 0.14, h * 0.6, 6),
                           (w * 0.86, h * 0.6, 6)]).save(os.path.join(ASSETS, "gg_interior.png"))

    gg_board(c)


def gg_board(c=None):
    """Only the board, after the real ones (see gg_pcb)."""
    board, balpha = gg_pcb(c or Canvas(352, 329))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "gg_board.png"))


# --------------------------------------------------------------------------
# The Game Gear board, after the real ones: green, a thin trace framing the top
# from one capacitor's pads to the other's, one tall chip with its legs down
# both sides, a post hole each side and a big one below the chip, dense bundles
# of traces running down round it, and two staggered rows of gold contacts.
# No makers' names or part numbers; the slotPlus mark instead.

GG_GREEN = np.array([22, 112, 52], np.float32)
GG_TRACE = np.array([60, 170, 92], np.float32)
GG_GOLD = [214, 176, 92]
# Where the chip's marking goes; `slot_ui::board` writes the game's name there.
GG_ROM = (136, 112, 202, 202)
GG_BOARD = (12, 53, 340, 326)
GG_HOLE = (176, 240, 15)


def gg_pcb(c):
    rng = np.random.default_rng(71)
    x0, y0, x1, y1 = GG_BOARD
    outline = c.rrect(c.layer(), x0, y0, x1, y1, 4)
    hx, hy, hr = GG_HOLE
    cut = c.ellipse(c.layer(), hx - hr, hy - hr, hx + hr, hy + hr)
    region = np.clip(f(outline) - f(cut), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * GG_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 72, 3.5)[..., None]

    rx0, ry0, rx1, ry1 = GG_ROM
    legs = 16
    pitch = (ry1 - ry0) / legs
    top_count, low_count = 22, 23
    fx0, fx1 = x0 + 10, x1 - 10
    top_pitch = (fx1 - fx0) / top_count
    top_x = [fx0 + top_pitch * (k + 0.5) for k in range(top_count)]
    top_y0, top_y1 = 286, 306
    low_y0, low_y1 = 309, 324

    # The ground plane, a shade lighter under the mask, round the edge and the hole.
    plane = c.layer()
    c.rrect(plane, x0 + 6, y0 + 16, x0 + 70, top_y0 - 8, 3)
    c.rrect(plane, x1 - 70, y0 + 16, x1 - 6, top_y0 - 8, 3)
    c.ellipse(plane, hx - hr - 9, hy - hr - 9, hx + hr + 9, hy + hr + 9)
    rgb = paint(rgb, soft(f(plane), 0.6), [34, 132, 64], 0.55)

    # Traces: legs out sideways to lanes down the side of the chip (the top leg
    # the farthest out, so none cross), down past it, then fanning out evenly
    # to the contacts. The legs between go to vias by the chip.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    routed = [0, 1, 3, 4, 6, 7, 9, 10, 12, 13, 15]
    stubs = []
    for side, edge in ((-1, rx0), (1, rx1)):
        for i in range(legs):
            ly = ry0 + pitch * (i + 0.5)
            if i not in routed:
                vx = edge + side * (8 + (i % 2) * 5)
                route(d, [(edge + side * 3, ly), (vx, ly)], 1.1)
                stubs.append((vx + side * 2, ly))
                continue
            n = routed.index(i)
            lane = edge + side * (12 + (len(routed) - 1 - n) * 6.0)
            k = n if side < 0 else top_count - 1 - n
            fx = top_x[k]
            route(d, [(edge + side * 3, ly), (lane, ly), (lane, 226),
                      (fx, 274), (fx, top_y0)], 1.2)
    stubs = stubs[::2]
    # The frame across the top, from C1's pads to C2's.
    route(d, [(56, 104), (56, 80), (296, 80), (296, 104)], 1.4)
    route(d, [(176, 80), (176, 98)], 1.4)
    rgb = paint(rgb, soft(f(traces), 0.2), GG_TRACE, 0.85)

    # Gold pads: a pair each side for C1 and C2, one over the chip, CE at the top.
    pads = c.layer()
    for px in (46, 286):
        c.rrect(pads, px, 98, px + 18, 116, 1.2)
        c.rrect(pads, px, 140, px + 18, 158, 1.2)
    c.rrect(pads, 168, 92, 184, 104, 1.2)
    c.rrect(pads, 168, 60, 184, 70, 1.2)
    for k in range(top_count):
        x = top_x[k]
        c.rrect(pads, x - top_pitch * 0.3, top_y0, x + top_pitch * 0.3, top_y1, 2.0)
    for k in range(low_count):
        x = fx0 + top_pitch * (k + 0.0)
        if x0 + 4 < x < x1 - 4:
            c.rrect(pads, x - top_pitch * 0.3, low_y0, x + top_pitch * 0.3, low_y1, 1.5)
    g = f(pads)
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array(GG_GOLD, np.float32) * shine[..., None]) * g[..., None]

    # The small caps beside the pads, in silkscreen boxes.
    rgb = passive(c, rgb, 72, 124, True)
    rgb = passive(c, rgb, 276, 124, True)
    rgb = silk_box(c, rgb, 46, 120, 64, 136)
    rgb = silk_box(c, rgb, 286, 120, 304, 136)

    # The chip, legs down both long sides.
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "lr", pitch, leg=5.0, seed=73)
    rgb = silk_text(c, rgb, rx0 - 16, ry0 + 4, "IC1", 7)
    rgb = silk_text(c, rgb, rx0 - 9, ry0 + 13, "1", 6)
    rgb = silk_text(c, rgb, rx1 + 12, ry0 + 4, "32", 6)
    rgb = silk_text(c, rgb, rx1 + 12, ry1 - 4, "17", 6)
    rgb = silk_text(c, rgb, 36, 92, "C1", 7)
    rgb = silk_text(c, rgb, 316, 92, "C2", 7)
    rgb = silk_text(c, rgb, 160, 65, "CE", 6)
    rgb = silk_text(c, rgb, 192, 62, "+", 6)

    # The marks along the top edge, and a fiducial in two corners.
    rgb = silk_text(c, rgb, 76, 66, "SP-2026A", 7)
    rgb = silk_mark(c, rgb, 330, 66, year_px=9, name_px=11)
    fid = c.layer()
    c.rrect(fid, x0 + 6, y0 + 6, x0 + 13, y0 + 13, 0.6)
    c.rrect(fid, x1 - 14, top_y0 - 22, x1 - 7, top_y0 - 15, 0.6)
    rgb = paint(rgb, f(fid), [150, 160, 170])

    # The post holes each side, and a copper ring round the big one.
    ring = np.clip(f(c.ellipse(c.layer(), hx - hr - 3, hy - hr - 3, hx + hr + 3, hy + hr + 3))
                   - f(cut), 0, 1)
    rgb = paint(rgb, ring, [24, 96, 46])
    for px, py in ((49, 197), (303, 197)):
        rgb = paint(rgb, f(c.ellipse(c.layer(), px - 7, py - 7, px + 7, py + 7)), [30, 124, 60])
        rgb = paint(rgb, f(c.ellipse(c.layer(), px - 4, py - 4, px + 4, py + 4)), [12, 40, 22])
    rgb = vias(c, rgb, stubs + [(118, 96), (234, 96), (176, 214)], r=1.9)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    return rgb * region[..., None], region


# --------------------------------------------------------------------------
# NeoGeo Pocket: a pak a little wider than it is tall. A ridged cap runs
# across the top, its sides standing a touch proud of the body; the wide
# label sits in a recessed frame; and below a seam the foot carries two
# plaques, SNK and NGP, with a down arrow between them, all pressed in.
# The contacts are hidden, so there is no decal.

NGP_LABEL_R = 6  # the label's corner radius, as slot-ui rounds the art


def neogeo_pocket():
    w, h = 312, 268
    c = Canvas(w, h)
    cap_h = round(h * 0.12)
    inset = 3
    cap = c.rrect(c.layer(), 0, 0, w, cap_h + 4, 9, corners=(True, True, False, False))
    lower = c.rrect(c.layer(), inset, cap_h - 4, w - inset, h, 6)
    body = np.maximum(f(cap), f(lower))

    lx0, ly0 = round(w * 0.115), round(h * 0.215)
    lx1, ly1 = round(w * 0.905), round(h * 0.712)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, NGP_LABEL_R))
    frame = f(c.rrect(c.layer(), w * 0.092, h * 0.195, w * 0.928, h * 0.732, 9))

    grooves = c.layer()
    for k in range(8):
        y = h * (0.03 + k * 0.019)
        c.rrect(grooves, w * 0.09, y, w * 0.91, y + 1.6, 0.8)

    seam_y = h * 0.79
    seam = c.rrect(c.layer(), inset, seam_y - 1, w - inset, seam_y + 1, 0)
    foot = f(c.rrect(c.layer(), inset, seam_y, w - inset, h, 0))
    plaques = c.layer()
    c.rrect(plaques, w * 0.08, h * 0.835, w * 0.355, h * 0.948, 3)
    c.rrect(plaques, w * 0.645, h * 0.835, w * 0.92, h * 0.948, 3)
    left_word = c.text(c.layer(), w * 0.2175, h * 0.8915, "SNK", 21, weight=1)
    right_word = c.text(c.layer(), w * 0.7825, h * 0.8915, "NGP", 21, weight=1)
    words = np.maximum(f(left_word), f(right_word)) * f(plaques)
    arrow = f(c.poly(c.layer(), [(w * 0.425, h * 0.842), (w * 0.582, h * 0.842),
                                 (w * 0.5035, h * 0.948)]))
    # The cap stands proud of the body below it, with a ledge along its foot.
    capband = f(c.rrect(c.layer(), 0, 0, w, cap_h, 9, corners=(True, True, False, False)))

    height = bevel(body, 4.0) * 2.6
    # Shaded the same way as the band below: a groove or a recess is dark
    # along its top and left edges and light along its bottom and right, and
    # the raised cap the other way round, so its foot casts a dark ledge.
    height -= soft(capband, 0.5) * 2.4
    height += soft(f(grooves), 0.35) * 1.1
    height += soft(frame, 0.7) * 1.6
    height += soft(well, 0.6) * 0.6
    # The seam above the band is a groove, shaded like the plaques: dark along
    # its top edge and light along its bottom.
    height += soft(f(seam), 0.5) * 2.4
    height += soft(foot, 0.6) * 0.5
    # The plaques and the arrow are pressed into the band and the lettering
    # stands up out of the plaques. They are shaded so that a pressed-in
    # shape is dark along its top and left edges and light along its bottom
    # and right, and the raised letters the other way round.
    height += soft(f(plaques), 0.6) * 2.6
    height += soft(arrow, 0.7) * 3.6
    height -= soft(words, 0.3) * 2.0
    ledge = np.clip(soft(capband, 2.4) - capband, 0, 1)
    occl = soft(frame, 1.8) * 6 + soft(f(plaques), 1.2) * 4 + soft(f(seam), 1.0) * 6
    occl += ledge * 110 + soft(arrow, 0.8) * 10 + f(plaques) * 5 - soft(words, 0.4) * 5

    # The floors of the plaques and the arrow are smooth, not stippled.
    floor = soft(np.clip(f(plaques) - words, 0, 1) + arrow, 0.4)
    neutral = shade(height, body, well, seed=41, occlusion=occl, smooth=floor)
    rgba(neutral, body).save(os.path.join(ASSETS, "ngp_neutral.png"))
    rgba(clear_from(neutral, body, 42), body).save(os.path.join(ASSETS, "ngp_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "ngp_cart.png"))
    interior(c, body, 43, [(w * 0.5, h * 0.16, 8), (w * 0.12, h * 0.6, 6),
                           (w * 0.88, h * 0.6, 6)]).save(os.path.join(ASSETS, "ngp_interior.png"))

    ngp_board(c)


# --------------------------------------------------------------------------
# The NeoGeo Pocket board, after the real ones: green, a bite out of the top
# edge, one tall chip with its legs along the top and bottom, a post pad each
# side of it, a hole near each edge, lettering in bare copper on the right,
# fine traces fanning down to two banks of long contacts either side of a slot.
# The pak's foot stays on when the lid comes off, so slot-ui lays it over the
# bottom of this and only the tips of the contacts show. No makers' names.

NGP_GREEN = np.array([24, 128, 84], np.float32)
NGP_TRACE = np.array([70, 184, 128], np.float32)
NGP_COPPER = [214, 184, 112]
# Where the chip's marking goes; `slot_ui::board` writes the game's name there.
NGP_ROM = (124, 63, 190, 184)
NGP_BOARD = (10, 43, 302, 265)


def ngp_pcb(c):
    rng = np.random.default_rng(81)
    x0, y0, x1, y1 = NGP_BOARD
    outline = c.rrect(c.layer(), x0, y0, x1, y1, 4)
    cut = c.layer()
    c.ellipse(cut, 163 - 8, y0 - 8, 163 + 8, y0 + 8)        # the bite in the top edge
    c.rrect(cut, 151, 182, 158, y1 + 2, 3)                  # the slot between the banks
    for hx in (24, 288):
        c.ellipse(cut, hx - 5, 153 - 5, hx + 5, 153 + 5)    # the holes by the edges
    region = np.clip(f(outline) - f(cut), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NGP_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 82, 3.5)[..., None]

    rx0, ry0, rx1, ry1 = NGP_ROM
    legs = 20
    pitch = (rx1 - rx0) / legs
    bank = 18
    left = [14 + k * (151 - 14) / bank + (151 - 14) / bank / 2 for k in range(bank)]
    right = [158 + k * (300 - 158) / bank + (300 - 158) / bank / 2 for k in range(bank)]
    tip_y = 204

    # Traces: from the legs along the chip's foot, out to either side and down
    # to the contacts, the outermost leg to the outermost contact so none cross.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for i in range(legs):
        lx = rx0 + pitch * (i + 0.5)
        if i < legs // 2:
            fx = left[int(round(i * (bank - 1) / (legs // 2 - 1)))]
        else:
            n = legs - 1 - i
            fx = right[bank - 1 - int(round(n * (bank - 1) / (legs // 2 - 1)))]
        route(d, [(lx, ry1 + 2), (lx, ry1 + 5), (fx, tip_y - 4), (fx, tip_y)], 0.9)
    # Some from the top legs off to the posts and round the edges.
    for i in range(0, legs, 3):
        lx = rx0 + pitch * (i + 0.5)
        side = -1 if lx < (rx0 + rx1) / 2 else 1
        ex = (x0 + 18) if side < 0 else (x1 - 18)
        route(d, [(lx, ry0 - 2), (lx, ry0 - 8 - i * 0.3), (ex, ry0 - 8 - i * 0.3 + 30),
                  (ex, 190)], 0.9)
    rgb = paint(rgb, soft(f(traces), 0.2), NGP_TRACE, 0.8)

    # The chip, legs along its top and bottom.
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "tb", pitch, leg=4.0, seed=83)

    copper = lambda rgb, mask: paint(rgb, mask, NGP_COPPER, 0.95)
    rgb = copper(rgb, f(c.text(c.layer(), 115, 70, "40", 7)))
    rgb = copper(rgb, f(c.text(c.layer(), 198, 70, "21", 7)))
    rgb = copper(rgb, f(c.text(c.layer(), 118, 191, "1", 7)))
    rgb = copper(rgb, f(c.text(c.layer(), 112, 146, "IC1", 7)))
    rgb = copper(rgb, f(c.text(c.layer(), 196, 55, "C1", 7)))
    rgb = copper(rgb, f(c.text(c.layer(), 18, 197, "36", 6)))
    rgb = copper(rgb, f(c.text(c.layer(), 294, 197, "1", 6)))
    # The lettering on the right, where the real boards have theirs.
    rgb = copper(rgb, f(c.text(c.layer(), 246, 82, "2026 SlotPlus+", 9)))
    rgb = copper(rgb, f(c.text(c.layer(), 246, 102, "NP-SP26", 15, weight=0.3)))
    rgb = copper(rgb, f(c.text(c.layer(), 246, 122, "MADE FOR RG SP", 9)))
    rgb = copper(rgb, f(c.text(c.layer(), 246, 136, "2026.11.17", 9)))

    # C1, the post pads, and copper round the holes.
    rgb = passive(c, rgb, 174, 52, False)
    for px, py in ((90, 92), (216, 156)):
        rgb = paint(rgb, f(c.ellipse(c.layer(), px - 9, py - 9, px + 9, py + 9)), [40, 150, 100])
        rgb = paint(rgb, f(c.rrect(c.layer(), px - 2.5, py - 2.5, px + 2.5, py + 2.5, 0.4)), NGP_COPPER)
    for hx in (24, 288):
        ring = np.clip(f(c.ellipse(c.layer(), hx - 8, 145, hx + 8, 161)) - f(cut), 0, 1)
        rgb = paint(rgb, ring, [40, 150, 100])

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.3 * np.clip(1.6 - dist, 0, 1))[..., None]
    rgb = rgb * region[..., None]
    alpha = region

    # Two banks of long contacts, either side of the slot.
    gold = c.layer()
    for xs in (left, right):
        w = (xs[1] - xs[0]) * 0.62
        for x in xs:
            c.rrect(gold, x - w / 2, tip_y, x + w / 2, y1 - 1, 0.6)
    g = f(gold) * region
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array([212, 172, 84], np.float32) * shine[..., None]) * g[..., None]
    return rgb, alpha


def ngp_board(c=None):
    """Only the board, after the real ones (see ngp_pcb)."""
    board, balpha = ngp_pcb(c or Canvas(312, 268))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "ngp_board.png"))


# --------------------------------------------------------------------------
# TurboGrafx-16 TurboChip (HuCard): a thin card the size of a credit card,
# 86 x 54 mm, its game art covering most of the face and its 38 gold
# contacts showing in a strip along the foot.

TG16_LABEL_R = 0  # HuCard labels are printed square, edge to edge


def turbochip():
    """The HuCard: a thin white card the size of a credit card. Gold contacts
    run along its top edge over a dark textured panel; the printed label fills
    the lower half, and a small ridged tab at the foot is the grip."""
    w, h = 214, 337
    c = Canvas(w, h)
    body = f(c.rrect(c.layer(), 0, 0, w, h, 9))

    # The label, printed flat on the card.
    lx0, ly0 = round(w * 0.06), round(h * 0.42)
    lx1, ly1 = round(w * 0.955), round(h * 0.905)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, TG16_LABEL_R))

    # The dark panel across the top, square along the card's edge and rounded
    # where it ends above the label; the contacts sit in a band at its top.
    px0, py0 = w * 0.035, h * 0.018
    px1, py1 = w * 0.965, h * 0.39
    panel = f(c.rrect(c.layer(), px0, py0, px1, py1, 13,
                      corners=(False, False, True, True)))
    cy0, cy1 = h * 0.024, h * 0.068

    # The grip: a low tab at the foot, peaked in the middle, with fine ridges
    # across it.
    gx0, gx1 = w * 0.365, w * 0.635
    gy0, gy1 = h * 0.925, h * 0.985
    tab = f(c.poly(c.layer(), [
        (gx0, gy1), (gx0 + w * 0.03, gy0 + h * 0.012), (w * 0.5, gy0),
        (gx1 - w * 0.03, gy0 + h * 0.012), (gx1, gy1)]))
    ridges = c.layer()
    for k in range(5):
        y = gy0 + h * 0.016 + k * (gy1 - gy0 - h * 0.02) / 5
        c.rrect(ridges, gx0, y, gx1, y + 1.1, 0.5)
    ridges = f(ridges) * tab

    height = bevel(body, 2.0) * 1.2
    height -= soft(tab, 0.5) * 1.8  # raised a little off the card
    height += soft(ridges, 0.25) * 1.2  # grooves pressed into it
    height += soft(panel, 0.4) * 0.15  # the panel is a thin film, barely in

    # The label is printed on the card, so the card's own texture runs under
    # it: a label shorter than the space leaves plain card above it.
    neutral = shade(height, body, np.zeros_like(well), seed=61, gain=20.0)
    rgba(neutral, body).save(os.path.join(ASSETS, "tg16_neutral.png"))
    rgba(clear_from(neutral, body, 62), body).save(os.path.join(ASSETS, "tg16_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "tg16_cart.png"))
    interior(c, body, 63, [(w * 0.5, h * 0.66, 6)]).save(os.path.join(ASSETS, "tg16_interior.png"))

    board_region = c.rrect(c.layer(), 4, 4, w - 4, h - 4, 7)
    board = pcb(c, board_region, 64, [(w * 0.25, h * 0.2, w * 0.75, h * 0.5)])
    board, balpha = fingers(c, px0 + 3, px1 - 3, cy0, cy1, 38, board,
                            f(board_region))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "tg16_board.png"))

    # The panel and its contacts are printed and plated, not moulded, so they
    # go in the decal and keep their colour over any shell: a deep plum-brown
    # with a pebbled texture, and a black band behind the contacts.
    rng = np.random.default_rng(65)
    pebble = rng.normal(0.0, 1.0, (c.H // S, c.W // S)).astype(np.float32)
    pebble = ndimage.gaussian_filter(pebble, 0.7)
    pebble = np.kron(pebble / pebble.std(), np.ones((S, S), np.float32))
    ys = np.arange(c.H, dtype=np.float32)[:, None] / S
    base = np.array([44, 36, 42], np.float32)
    under = base + pebble[..., None] * 4.5
    band = (ys >= cy0 - 1) & (ys <= cy1 + 1)
    under = np.where(band[..., None], np.array([16, 14, 15], np.float32), under)
    under = np.broadcast_to(under, (c.H, c.W, 3)).copy()
    decal, dalpha = fingers(c, px0 + 3, px1 - 3, cy0, cy1, 38, under, panel)
    rgba_colour(decal, dalpha).save(os.path.join(ASSETS, "tg16_decal.png"))


# --------------------------------------------------------------------------
# Nintendo DS game card: a small card a touch taller than it is wide,
# 33 x 35 mm, one bottom corner cut off so it only goes in one way round.
# The label sits in a shallow recess over most of the face, and a little
# arrow pressed into the foot shows which way it goes in. The contacts are
# on the back, so there is no decal.

NDS_LABEL_R = 4  # the label's corner radius, as slot-ui rounds the art


def ds_card():
    w, h = 288, 304
    c = Canvas(w, h)
    cut = w * 0.075
    r = 8
    # The outline: a rounded card with its bottom left corner cut away.
    outline = c.layer()
    d = ImageDraw.Draw(outline)
    d.rounded_rectangle([0, 0, w * S - 1, h * S - 1], radius=r * S, fill=255)
    d.polygon([(0, (h - cut) * S), (cut * S, h * S), (-S, h * S + S), (-S, (h - cut) * S)],
              fill=0)
    body = f(outline)

    lx0, ly0 = round(w * 0.10), round(h * 0.045)
    lx1, ly1 = round(w * 0.90), round(h * 0.87)
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, NDS_LABEL_R))
    rim_band = f(c.rrect(c.layer(), w * 0.075, h * 0.025, w * 0.925, h * 0.89, 7))

    arrow = f(c.poly(c.layer(), [(w * 0.465, h * 0.915), (w * 0.535, h * 0.915),
                                 (w * 0.5, h * 0.965)]))

    height = bevel(body, 3.5) * 2.4
    # The label's recess has a soft raised lip round it, then drops to the
    # well; the arrow is pressed into the foot.
    height += soft(rim_band, 0.8) * 0.8
    height -= soft(well, 0.6) * 1.6
    height += soft(arrow, 0.6) * 2.4
    occl = soft(well, 1.8) * 6 + soft(arrow, 0.7) * 8
    neutral = shade(height, body, well, seed=71, occlusion=occl, smooth=soft(arrow, 0.4))
    rgba(neutral, body).save(os.path.join(ASSETS, "nds_neutral.png"))
    rgba(clear_from(neutral, body, 72), body).save(os.path.join(ASSETS, "nds_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "nds_cart.png"))
    interior(c, body, 73, [(w * 0.5, h * 0.5, 7)]).save(os.path.join(ASSETS, "nds_interior.png"))

    nds_board(c)

# --------------------------------------------------------------------------
# The DS card's board, after the real ones: green, two U-shaped bites in the
# top edge and small notches in the sides, the big flat chip with its legs down
# both sides, a small eight-leg chip beside it, three capacitors and a
# resistor in boxes along the top, a ring of vias over the contacts, a line of
# silkscreen codes, and seventeen contacts on a bare strip at the foot (the
# first, the last and the middle one longer). No makers' names; the slotPlus
# mark instead.

NDS_GREEN = np.array([22, 142, 82], np.float32)
NDS_TRACE = np.array([46, 170, 104], np.float32)
# Where the chip's marking goes; `slot_ui::board` writes the game's name there.
NDS_ROM = (52, 92, 178, 170)
NDS_BOARD = (20, 26, 268, 290)


def nds_pcb(c):
    rng = np.random.default_rng(91)
    x0, y0, x1, y1 = NDS_BOARD
    outline = c.rrect(c.layer(), x0, y0, x1, y1, 3)
    cut = c.layer()
    for nx in (74, 220):                       # the bites in the top edge
        c.rrect(cut, nx - 11, y0 - 4, nx + 11, y0 + 16, 3)
        c.ellipse(cut, nx - 11, y0 + 5, nx + 11, y0 + 27)
    for sx in (x0, x1):                        # the notches in the sides
        c.ellipse(cut, sx - 5, 176 - 5, sx + 5, 176 + 5)
        c.rrect(cut, sx - 3, 82, sx + 3, 92, 1)
    c.ellipse(cut, 239 - 6, 172 - 6, 239 + 6, 172 + 6)   # the hole by C3
    region = np.clip(f(outline) - f(cut), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NDS_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.2)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 92, 3.5)[..., None]

    rx0, ry0, rx1, ry1 = NDS_ROM
    count = 17
    fx0, fx1 = x0 + 4, x1 - 6
    pitch = (fx1 - fx0) / count
    finger_x = [fx0 + pitch * (k + 0.5) for k in range(count)]
    strip_y = 226

    # Traces: from the chip's lower legs, round its foot and fanning down to
    # the contacts; from the small chip down the right; and the top parts' feed.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for n in range(7):
        ly = ry1 - 4 - n * 3.6
        lane = rx0 - 6 - n * 2.4
        fx = finger_x[1 + n]
        route(d, [(rx0 - 3, ly), (lane, ly), (lane, ry1 + 6 + n * 0.5),
                  (fx, 196 + n * 0.4), (fx, strip_y)], 1.0)
    for n in range(6):
        fx = finger_x[9 + n]
        sx = rx0 + 30 + n * 14
        route(d, [(sx, ry1 + 2), (sx, ry1 + 10), (fx, 196), (fx, strip_y)], 1.0)
    for n in range(3):
        x = 188 + n * 3
        route(d, [(x, 66), (x, 196 - n * 3), (finger_x[15 - n], 200), (finger_x[15 - n], strip_y)], 0.9)
    route(d, [(66, 88), (66, 80), (164, 80), (164, 88)], 1.0)
    route(d, [(118, 82), (118, 92)], 1.0)
    rgb = paint(rgb, soft(f(traces), 0.2), NDS_TRACE, 0.8)

    # The chips.
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "lr", 3.0, leg=4.5, seed=93)
    ux0, uy0, ux1, uy1 = 199, 100, 241, 150
    rgb = chip_with_legs(c, rgb, ux0, uy0, ux1, uy1, "tb", 9.0, leg=4.0, seed=94)

    # The capacitors and resistor in their boxes, and the labels.
    for x, lab, at in ((62, "C1", (52, 58)), (160, "C2", (150, 58)), (196, "R1", (190, 58))):
        rgb = silk_box(c, rgb, x - 4, 64, x + 10, 88)
        rgb = passive(c, rgb, x, 70, True)
        rgb = silk_text(c, rgb, at[0], at[1], lab, 9)
    rgb = silk_box(c, rgb, 206, 156, 220, 178)
    rgb = passive(c, rgb, 210, 162, True)
    rgb = silk_text(c, rgb, 214, 188, "C3", 9)
    rgb = silk_text(c, rgb, 132, 72, "U1", 9)
    rgb = silk_text(c, rgb, 256, 76, "U2", 9)
    # Pin-one arrows, and the small chip's outline.
    arrows = c.layer()
    c.poly(arrows, [(39, 81), (39, 89), (45, 85)])
    c.poly(arrows, [(252, 81), (252, 89), (246, 85)])
    c.poly(arrows, [(31, 214), (37, 214), (34, 220)])
    rgb = paint(rgb, f(arrows), SILK)
    rgb = silk_box(c, rgb, 196, 108, 199.8, 144, width=0.7)

    # The ring pad top right, two square fiducials, and the ring round the hole.
    rgb = paint(rgb, np.clip(f(c.ellipse(c.layer(), 238, 28, 254, 44))
                             - f(c.ellipse(c.layer(), 239.4, 29.4, 252.6, 42.6)), 0, 1), SILK)
    rgb = vias(c, rgb, [(246, 36)], r=2.6)
    fid = c.layer()
    c.rrect(fid, 33, 49, 40, 56, 0.5)
    c.rrect(fid, 253, 134, 260, 141, 0.5)
    rgb = paint(rgb, f(fid), [176, 150, 70])
    rgb = paint(rgb, np.clip(f(c.ellipse(c.layer(), 231, 164, 247, 180)) - f(cut), 0, 1), [190, 160, 80])

    # Vias: a row over the contacts, and along the top and sides.
    pts = [(fx, 202) for fx in finger_x[1:-1]]
    pts += [(36, 196), (36, 186), (254, 196), (254, 186), (130, 190), (150, 190)]
    pts += [(36, 36), (98, 36), (142, 36), (194, 36), (114, 88), (36, 84), (36, 120),
            (36, 150), (252, 100), (252, 112), (88, 178), (120, 176), (212, 150)]
    rgb = vias(c, rgb, pts, r=2.4)

    # The codes along the foot, and the board's mark.
    for x, words in ((62, "S P"), (132, "X-26"), (210, "C26-11")):
        rgb = silk_text(c, rgb, x, 216, words, 11)
    rgb = silk_mark(c, rgb, 186, 38, year_px=8, name_px=10)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.3 * np.clip(1.6 - dist, 0, 1))[..., None]

    # The bare strip at the foot, cream where there is no mask, and the contacts.
    strip = f(c.rrect(c.layer(), x0, strip_y, x1, y1, 0)) * region
    rgb = paint(rgb, strip, [226, 224, 204])
    rgb = rgb * region[..., None]
    gold = c.layer()
    for k, x in enumerate(finger_x):
        long = k in (0, 8, count - 1)
        c.rrect(gold, x - pitch * 0.36, strip_y + 1, x + pitch * 0.36, (y1 - 6) if long else (y1 - 13), 0.4)
    g = f(gold) * region
    shine = np.linspace(1.04, 0.84, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array([150, 124, 60], np.float32) * shine[..., None]) * g[..., None]
    return rgb, region


def nds_board(c=None):
    """Only the board, after the real ones (see nds_pcb)."""
    board, balpha = nds_pcb(c or Canvas(288, 304))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "nds_board.png"))


# --------------------------------------------------------------------------
# The Pokémon mini board, after the real one: bright green, a half-round cut in
# each side by the top for the shell's screw posts, one wide flat chip with its
# legs down both short sides, a few small parts round it, a little block of test
# pads, a row of vias over the contacts, and two rows of gold contacts along the
# foot. No makers' names or marks; the slotPlus mark instead.

PM_GREEN = np.array([30, 128, 58], np.float32)
PM_TRACE = np.array([64, 162, 86], np.float32)
# Where the chip's marking goes; `slot_ui::board` writes the game's name there.
PM_ROM = (95, 24, 197, 70)
PM_BOARD = (30, 14, 270, 224)


def pm_pcb(c):
    rng = np.random.default_rng(61)
    x0, y0, x1, y1 = PM_BOARD
    outline = c.rrect(c.layer(), x0, y0, x1, y1, 3)
    cut = c.layer()
    for cx in (x0, x1):
        c.ellipse(cut, cx - 17, 36 - 17, cx + 17, 36 + 17)
    region = np.clip(f(outline) - f(cut), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * PM_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.2)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 6.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 62, 4.0)[..., None]

    count = 17
    fx0, fx1 = x0 + 6, x1 - 6
    pitch = (fx1 - fx0) / count
    finger_x = [fx0 + pitch * (k + 0.5) for k in range(count)]
    via_y = 158
    rx0, ry0, rx1, ry1 = PM_ROM

    # Traces: up from the vias over the contacts, a 45-degree jog, and in under
    # the chip; and out from its legs to the small parts.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for k, fx in enumerate(finger_x):
        tx = rx0 + 8 + k * (rx1 - rx0 - 16) / (count - 1)
        bend = 134 - abs(k - count // 2) * 2.0
        route(d, [(fx, via_y), (fx, bend), (tx, bend - abs(fx - tx)), (tx, ry1)], 1.2)
    for k in range(9):
        y = ry0 + 4 + k * 5.0
        route(d, [(rx0 - 4, y), (rx0 - 12, y), (rx0 - 18 - k * 1.5, y + 8 + k * 1.2), (rx0 - 18 - k * 1.5, 100)], 1.0)
        route(d, [(rx1 + 4, y), (rx1 + 12, y), (rx1 + 18 + k * 1.2, y + 8 + k), (rx1 + 18 + k * 1.2, 98)], 1.0)
    rgb = paint(rgb, soft(f(traces), 0.2), PM_TRACE, 0.85)

    # The chip, legs down both short sides.
    rgb = silk_text(c, rgb, rx0 - 26, ry0 - 2, "U1", 7)
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "lr", 2.2, leg=4.0, seed=63)

    # The small parts.
    for (x, y, v, lab, at) in [
        (64, 68, True, "C4", (54, 72)),
        (60, 106, True, "R1", (61, 99)), (72, 106, True, "R2", (75, 99)),
        (132, 108, False, "C2", (136, 101)),
        (228, 66, True, "C3", (240, 70)),
        (234, 106, True, "C1", (244, 110)),
    ]:
        rgb = passive(c, rgb, x, y, v, lab, at)

    # The block of test pads, two rows of six in a box.
    rgb = silk_box(c, rgb, 164, 100, 214, 120)
    pads = c.layer()
    for row in range(2):
        for k in range(6):
            px, py = 168 + k * 7.6, 103 + row * 8
            c.rrect(pads, px, py, px + 5, py + 5, 0.8)
    rgb = paint(rgb, f(pads), [210, 176, 86])
    rgb = silk_text(c, rgb, 155, 111, "CN1", 6)

    # Vias: a row over the contacts, and a few where traces go through.
    pts = [(fx, via_y) for fx in finger_x]
    pts += [(52, 90), (88, 92), (120, 86), (180, 88), (214, 90), (250, 92),
            (56, 140), (246, 140), (150, 92)]
    rgb = vias(c, rgb, pts, r=2.4)

    # The board's mark, between where the stickers go.
    rgb = silk_mark(c, rgb, 182, 140, year_px=8, name_px=10)

    # A dark rim round the board's edge.
    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    rgb = rgb * region[..., None]
    alpha = region
    # Two rows of contacts, the lower with a gap in the middle, and a wide pad
    # at each end.
    rgb, alpha = fingers(c, fx0, fx1, 166, 187, count, rgb, alpha, width=0.62)
    lower = c.layer()
    for k, fx in enumerate(finger_x):
        if k == count // 2:
            continue
        c.rrect(lower, fx - pitch * 0.31, 192, fx + pitch * 0.31, y1 - 3, 0.4)
    for ex0, ex1 in ((x0 + 1, x0 + 5), (x1 - 5, x1 - 1)):
        c.rrect(lower, ex0, 162, ex1, y1 - 1, 0.6)
    g = f(lower)
    shine = np.linspace(1.08, 0.86, c.H)[:, None]
    gold = np.array([208, 164, 72], np.float32) * shine[..., None]
    rgb = rgb * (1 - g[..., None]) + gold * g[..., None]
    return rgb, np.maximum(alpha, g)


def pokemini():
    """Only the board: the rest of the Pokémon mini's layers come from
    tools/cart_art/pokemini.py."""
    c = Canvas(300, 262)
    board, balpha = pm_pcb(c)
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "pm_board.png"))


# --------------------------------------------------------------------------
# slotPlus 3.3: the PICO-8 cart, a fantasy cartridge (PICO-8 has no real one): a
# chunky portrait shell in light plastic, a ribbed grip along the top, and one
# tall recessed well that takes the label - the cart's own 128x128 picture in a
# dark window, with its title and author on a paper strip below, both put
# together by `slot_ui::cart`. No makers' names or marks.

P8_W, P8_H = 264, 336
# The label well, as the code's PICO8_LABEL_* constants: x, y, w, h.
P8_LABEL = (24, 34, 216, 282)
P8_LABEL_R = 6


def pico8():
    w, h = P8_W, P8_H
    c = Canvas(w, h)
    body = f(c.rrect(c.layer(), 0, 0, w, h, 14))
    lx, ly, lw, lh = P8_LABEL
    well = f(c.rrect(c.layer(), lx, ly, lx + lw, ly + lh, P8_LABEL_R))
    rim_band = f(c.rrect(c.layer(), lx - 6, ly - 6, lx + lw + 6, ly + lh + 6, P8_LABEL_R + 5))
    grip = f(c.rrect(c.layer(), 10, 6, w - 10, 24, 4))
    ribs = c.layer()
    for k in range(19):
        x = 22 + k * (w - 44) / 18
        c.rrect(ribs, x - 1.4, 9, x + 1.4, 21, 1.0)

    height = bevel(body, 4.0) * 2.6
    height += soft(rim_band, 0.8) * 0.7
    height -= soft(well, 0.6) * 1.8
    height += soft(grip, 0.7) * 0.9
    height -= soft(f(ribs), 0.4) * 1.1
    occl = soft(well, 1.8) * 6 + soft(f(ribs), 0.5) * 10
    neutral = shade(height, body, well, seed=131, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "pico8_neutral.png"))
    rgba(clear_from(neutral, body, 132), body).save(os.path.join(ASSETS, "pico8_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "pico8_cart.png"))
    interior(c, body, 133, [(30, 40, 7), (w - 30, 40, 7), (30, h - 30, 7), (w - 30, h - 30, 7)]).save(
        os.path.join(ASSETS, "pico8_interior.png"))
    pico8_board(c)


# The PICO-8 cart's board: a fantasy one, in the spirit of the others. One big
# square chip with legs on all four sides (the game's name goes on it), a smaller
# chip beside it, a few small parts, a clear patch for the play-time sticker, the
# slotPlus mark, and a row of contacts along the foot.

P8_GREEN = np.array([24, 116, 70], np.float32)
P8_TRACE = np.array([52, 150, 96], np.float32)
# Where the chip's marking goes; `slot_ui::board` writes the game's name there.
P8_ROM = (40, 44, 150, 154)
P8_BOARD = (16, 16, 248, 322)


def pico8_pcb(c):
    rng = np.random.default_rng(141)
    x0, y0, x1, y1 = P8_BOARD
    region = f(c.rrect(c.layer(), x0, y0, x1, y1, 6))
    rgb = np.ones((c.H, c.W, 3), np.float32) * P8_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.2)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 6.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 142, 4.0)[..., None]

    count = 20
    fx0, fx1 = x0 + 12, x1 - 12
    pitch = (fx1 - fx0) / count
    finger_x = [fx0 + pitch * (k + 0.5) for k in range(count)]
    via_y = 284
    rx0, ry0, rx1, ry1 = P8_ROM

    # Traces: up from the vias over the contacts, round the sticker's patch on the
    # right, and in under the chips.
    traces = c.layer()
    d = ImageDraw.Draw(traces)
    for k, fx in enumerate(finger_x):
        if fx < 160:
            # Left half: straight up the side, then in under the big chip.
            tx = rx0 + 6 + k * 9.0
            side = 30 + k * 1.2
            route(d, [(fx, via_y), (fx, 270 - k * 1.5), (side, 250 - k * 3), (side, 176), (tx, 168), (tx, ry1 + 4)], 1.1)
        else:
            tx = 176 + (k - 12) * 6.0
            route(d, [(fx, via_y), (fx, 250), (tx, 214), (tx, 104)], 1.1)
    for k in range(8):
        y = ry0 + 10 + k * 11.0
        route(d, [(rx1 + 4, y), (rx1 + 10, y), (168, 60 + k * 4.5)], 1.0)
    rgb = paint(rgb, soft(f(traces), 0.2), P8_TRACE, 0.85)

    rgb = silk_text(c, rgb, rx0 + 4, ry0 - 12, "U1", 7)
    rgb = chip_with_legs(c, rgb, rx0, ry0, rx1, ry1, "lrtb", 3.0, leg=4.0, seed=143)
    rgb = silk_text(c, rgb, 196, 50, "U2", 7)
    rgb = chip_with_legs(c, rgb, 174, 60, 222, 100, "lr", 2.6, leg=3.5, seed=144)

    for (x, y, v, lab, at) in [
        (180, 118, False, "C1", (210, 120)),
        (180, 134, False, "C2", (210, 136)),
        (60, 172, False, "R1", (52, 166)),
        (96, 172, False, "R2", (88, 166)),
        (226, 160, True, "C3", (226, 154)),
    ]:
        rgb = passive(c, rgb, x, y, v, lab, at)

    pts = [(fx, via_y) for fx in finger_x]
    pts += [(164, 60), (164, 150), (230, 120), (40, 170), (140, 170), (230, 200)]
    rgb = vias(c, rgb, pts, r=2.4)

    # The board's mark, below the sticker's patch.
    rgb = silk_mark(c, rgb, 232, 262, year_px=8, name_px=10)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    rgb = rgb * region[..., None]
    alpha = region
    rgb, alpha = fingers(c, fx0, fx1, 294, 320, count, rgb, alpha, width=0.6)
    return rgb, alpha


def pico8_board(c=None):
    board, balpha = pico8_pcb(c or Canvas(P8_W, P8_H))
    rgba_colour(board, balpha).save(os.path.join(ASSETS, "pico8_board.png"))


# --------------------------------------------------------------------------
# NES Game Pak (slotPlus, GKD), after the user's reference photographs
# (2026-12-12): a tall grey pak, a little taller than wide, that steps in on
# both sides near the foot. A column of finger ribs runs down the left of the
# face, with a deep stepped scoop at its top and a blank plate at its foot. The
# tall label sits right of it, reaching the top edge, and a pressed arrow below
# the label points the way the pak goes in. The contacts are inside the foot,
# so there is no decal. No makers' names or marks.

NES_W, NES_H = 304, 338
# The label, as slot-ui's NES_LABEL_*: x0, y0, x1, y1. 140 by 230: the shape of nearly every
# scan in the art set (365x600, 59 of a sample of 73), so a label shows whole.
NES_LABEL = (125, 3, 265, 233)
NES_LABEL_R = 5
NES_STEP_Y, NES_STEP_IN = 262, 17
NES_GRIP = (48, 113)  # the ribbed column's left and right
NES_SCOOP_Y = 40  # the scoop's floor ends here


def insides_save(what):
    """The NES, Famicom, SNES, Super Famicom, N64, Master System and Genesis insides are drawn by insides.py, after
    the user's photographs (2026-12-15); it writes <mould>_interior.png and _board.png."""
    import insides

    inside, board = getattr(insides, what)()
    if what == "fc":
        fc_save(inside, "fc_interior.png")
        fc_save(board, "fc_board.png")
    else:
        inside.save(os.path.join(ASSETS, f"{what}_interior.png"))
        board.save(os.path.join(ASSETS, f"{what}_board.png"))


def nes_body(c):
    w, h = NES_W, NES_H
    upper = c.rrect(c.layer(), 0, 0, w, NES_STEP_Y + 4, 3)
    lower = c.rrect(c.layer(), NES_STEP_IN, NES_STEP_Y - 6, w - NES_STEP_IN, h, 3)
    body = np.maximum(f(upper), f(lower))
    # The little keyways in the top edge, by each corner.
    keys = c.layer()
    for x in (10, w - 28):
        c.rrect(keys, x, -2, x + 18, 3, 0.6)
    return np.clip(body - f(keys), 0, 1)


def nintendo_pak():
    w, h = NES_W, NES_H
    c = Canvas(w, h)
    body = nes_body(c)
    gx0, gx1 = NES_GRIP
    lx0, ly0, lx1, ly1 = NES_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0 - 8, lx1, ly1, NES_LABEL_R)) * body

    # The channel the ribs stand in, and the ribs.
    channel = f(c.rrect(c.layer(), gx0, NES_SCOOP_Y - 2, gx1, h - 2, 2))
    ribs = c.layer()
    count, first, last = 20, 47, 304
    pitch = (last - first) / (count - 1)
    for k in range(count):
        y = first + pitch * k
        c.rrect(ribs, gx0 + 2, y, gx1 - 2, y + 6.4, 1.2)
    plate = f(c.rrect(c.layer(), gx0 + 2, 317, gx1 - 2, h - 4, 4))
    # The scoop: four ledges, each a step shallower, the deepest at the top edge.
    scoop = np.zeros_like(body)
    ledge = (NES_SCOOP_Y + 2) / 4
    for k in range(4):
        step = f(c.rrect(c.layer(), gx0 + 1, -4, gx1 - 1, ledge * (4 - k), 2,
                         corners=(False, False, True, True)))
        scoop += step
    scoop_any = np.clip(scoop, 0, 1)
    # The ridges that fence the label, and the seam left of the ribs.
    ridge = c.layer()
    c.rrect(ridge, gx1 + 1, -2, lx0 - 2, ly1 + 6, 1.5)
    c.rrect(ridge, lx1 + 2, -2, lx1 + 8, ly1 + 6, 1.5)
    seam = f(c.rrect(c.layer(), gx0 - 3, -2, gx0 - 1, NES_STEP_Y - 2, 0.6))
    arrow = f(c.poly(c.layer(), [(148, 242), (168, 242), (158, 257)]))

    height = bevel(body, 3.5) * 2.6
    height -= soft(channel, 0.5) * 1.5 * (1 - scoop_any)
    height += soft(f(ribs), 0.45) * 1.9
    height += soft(plate, 0.6) * 1.5
    height -= soft(scoop, 0.35) * 1.7
    height += soft(f(ridge), 0.5) * 1.3
    height -= soft(seam, 0.3) * 0.8
    height -= soft(well, 0.7) * 1.2
    height -= soft(arrow, 0.35) * 1.5
    occl = soft(well, 2.0) * 4 + soft(channel, 1.2) * 5 * (1 - f(ribs))
    occl += soft(scoop, 0.5) * 13 + soft(arrow, 0.6) * 7
    smooth = np.clip(scoop_any + arrow, 0, 1)

    neutral = shade(height, body, well, seed=91, occlusion=occl, smooth=smooth)
    rgba(neutral, body).save(os.path.join(ASSETS, "nes_neutral.png"))
    rgba(clear_from(neutral, body, 92), body).save(os.path.join(ASSETS, "nes_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "nes_cart.png"))
    # The back half's inside: a post in the middle, and a clip post by each top corner
    # and by each shoulder of the foot.
    interior(c, body, 93, [(w * 0.5, 96, 8), (28, 26, 5), (w - 28, 26, 5),
                           (30, 236, 5), (w - 30, 236, 5)]).save(os.path.join(ASSETS, "nes_interior.png"))
    nes_board(c)


def nes_board(c=None):
    """The board and the shell's inside, as insides.py draws them (2026-12-15)."""
    insides_save("nes")


# --------------------------------------------------------------------------
# The NES board. The real ones ran from half the shell's height to nearly all
# of it, as the game needed; ours takes 60% (the user, 2026-12-12), which leaves
# a clear pak room to show its chips and stickers. Green, two wide ROMs side by
# side with their legs above and below, the little lockout chip on its side at
# the left, a mapper chip on a tab at the top right, a half-round bite in each
# side for the shell's posts, and one row of 36 gold contacts.

NES_GREEN = np.array([26, 116, 60], np.float32)
NES_TRACE = np.array([70, 176, 104], np.float32)
NES_GOLD = [214, 176, 92]
NES_BOARD = (24, 135, 280, 334)  # 60% of the shell, from the foot up
# Where the program ROM's marking goes; `slot_ui::board` writes the game's name there.
NES_ROM = (60, 214, 148, 252)
NES_CHR = (166, 214, 254, 252)


def nes_pcb(c):
    rng = np.random.default_rng(94)
    x0, y0, x1, y1 = NES_BOARD
    tab_y = y0 + 34  # left of the tab the board's top edge sits lower
    outline = c.layer()
    c.rrect(outline, x0, tab_y, x1, y1, 3)
    c.rrect(outline, 150, y0, x1, tab_y + 8, 3)
    bites = c.layer()
    for bx in (x0, x1):
        c.ellipse(bites, bx - 6, 262 - 6, bx + 6, 262 + 6)
    region = np.clip(f(outline) - f(bites), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NES_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 95, 3.5)[..., None]

    count = 36
    fx0, fx1 = x0 + 12, x1 - 12
    pitch = (fx1 - fx0) / count
    finger_x = [fx0 + pitch * (k + 0.5) for k in range(count)]
    fy0, fy1 = 304, 331

    traces = c.layer()
    d = ImageDraw.Draw(traces)
    legs = 14
    stubs = []
    used = 0
    for (cx0, cy0, cx1, cy1) in (NES_ROM, NES_CHR):
        lp = (cx1 - cx0) / legs
        for i in range(legs):
            lx = cx0 + lp * (i + 0.72)
            # Down from the lower legs to the contacts, fanning out a little.
            k = round((lx - fx0) / pitch - 0.5)
            k = int(np.clip(k + (-2 if cx0 < 150 else 2), 0, count - 1))
            route(d, [(lx, cy1 + 3), (lx, cy1 + 16), (finger_x[k], cy1 + 34), (finger_x[k], fy0)], 1.1)
            # Up from the upper legs to a via.
            vy = cy0 - 10 - (i % 3) * 5
            route(d, [(lx, cy0 - 3), (lx, vy)], 1.0)
            stubs.append((lx, vy - 2))
            used += 1
    # The bus across the top of both ROMs, up to the mapper on its tab.
    route(d, [(52, 190), (262, 190)], 1.3)
    route(d, [(52, 190), (52, 280), (finger_x[0], 292), (finger_x[0], fy0)], 1.3)
    route(d, [(262, 190), (262, 150)], 1.3)
    route(d, [(170, 190), (170, 168), (196, 168)], 1.2)
    # The lockout chip's lines down to the first contacts.
    for n, ly in enumerate((224, 236, 248, 260)):
        route(d, [(44, ly), (36 - n * 0.0, ly), (36, 282 + n * 3), (finger_x[1 + n], 296), (finger_x[1 + n], fy0)], 1.0)
    rgb = paint(rgb, soft(f(traces), 0.2), NES_TRACE, 0.85)

    pads = c.layer()
    for x in finger_x:
        c.rrect(pads, x - pitch * 0.3, fy0, x + pitch * 0.3, fy1, 1.2)
    g = f(pads)
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array(NES_GOLD, np.float32) * shine[..., None]) * g[..., None]

    rgb = chip_with_legs(c, rgb, *NES_ROM, "tb", (NES_ROM[2] - NES_ROM[0]) / legs, leg=4.0, seed=96)
    rgb = chip_with_legs(c, rgb, *NES_CHR, "tb", (NES_CHR[2] - NES_CHR[0]) / legs, leg=4.0, seed=97)
    # The lockout chip, on its side at the left, and the mapper on the tab.
    rgb = chip_with_legs(c, rgb, 34, 216, 50, 268, "lr", 6.5, leg=3.0, seed=98)
    rgb = chip_with_legs(c, rgb, 196, 152, 250, 170, "tb", 6.75, leg=3.0, seed=99)
    rgb = passive(c, rgb, 128, 176, False)
    rgb = passive(c, rgb, 96, 176, False)
    rgb = passive(c, rgb, 262, 196, True)

    rgb = silk_text(c, rgb, NES_ROM[0] + 12, NES_ROM[1] - 22, "PRG", 7)
    rgb = silk_text(c, rgb, NES_CHR[0] + 12, NES_CHR[1] - 22, "CHR", 7)
    rgb = silk_text(c, rgb, 42, 208, "U3", 6)
    rgb = silk_text(c, rgb, 186, 146, "U4", 6)
    rgb = silk_text(c, rgb, 74, 178, "SP-2026N", 7)
    rgb = silk_mark(c, rgb, 272, 286, year_px=9, name_px=11)
    rgb = vias(c, rgb, stubs[::2] + [(120, 286), (150, 290), (62, 290)], r=1.7)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    return rgb * region[..., None], region


# --------------------------------------------------------------------------
# Tengen's own NES cart (slotPlus, GKD), after the user's reference photographs
# (2026-12-23): black, the Game Pak's size, but its label reads with the contacts at the
# top. The narrow end that goes into the console is up, a triangle of three sunken bars
# points to it, the label is nearly square, and the foot slopes away below a crease. It
# turns over to go in (`inserts_turned` in crates/slot-ui). No makers' names or marks.

TENGEN_W, TENGEN_H = 304, 343
# The label, as slot-ui's TENGEN_LABEL_*: x0, y0, x1, y1.
TENGEN_LABEL = (35, 103, 269, 335)
TENGEN_LABEL_R = 3
TENGEN_STEP_Y, TENGEN_STEP_IN = 62, 18
TENGEN_CREASE_Y = 300
# The triangle: its point, its foot, half its width there, and its bars' tops and feet.
TENGEN_MARK = (152, 41, 94, 52)
TENGEN_BARS = ((41, 54), (61, 74), (81, 94))


def tengen_body(c):
    w, h = TENGEN_W, TENGEN_H
    upper = c.rrect(c.layer(), TENGEN_STEP_IN, 0, w - TENGEN_STEP_IN, TENGEN_STEP_Y + 12, 5)
    lower = c.rrect(c.layer(), 0, TENGEN_STEP_Y, w, h, 5)
    # Below the crease the sides draw in a little, as the foot slopes away.
    foot = c.poly(c.layer(), [(-1, -1), (w + 1, -1), (w + 1, TENGEN_CREASE_Y), (w, TENGEN_CREASE_Y),
                              (w - 4, h + 1), (4, h + 1), (0, TENGEN_CREASE_Y), (-1, TENGEN_CREASE_Y)])
    return np.maximum(f(upper), f(lower) * f(foot))


def tengen_pak():
    w, h = TENGEN_W, TENGEN_H
    c = Canvas(w, h)
    body = tengen_body(c)
    lx0, ly0, lx1, ly1 = TENGEN_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, TENGEN_LABEL_R))
    frame = f(c.rrect(c.layer(), lx0 - 2.5, ly0 - 2.5, lx1 + 2.5, ly1 + 2.5, TENGEN_LABEL_R + 1))
    cx, top, bottom, half = TENGEN_MARK
    slope = half / (bottom - top)
    bars = c.layer()
    for (y0, y1) in TENGEN_BARS:
        a, b = (y0 - top) * slope, (y1 - top) * slope
        c.poly(bars, [(cx - a, y0), (cx + a, y0), (cx + b, y1), (cx - b, y1)])
    bars = f(bars)
    ys = np.mgrid[0:c.H, 0:c.W][0] / S

    height = bevel(body, 4.0) * 2.8
    height -= soft(frame, 0.5) * 1.2
    height -= soft(bars, 0.35) * 1.8
    occl = soft(frame, 1.2) * 7 + soft(bars, 0.3) * 40
    # The sloping foot turns from the light; the crease above it catches a little.
    occl += 15 * np.clip((ys - TENGEN_CREASE_Y) / 1.5, 0, 1)
    occl -= 12 * np.exp(-((ys - TENGEN_CREASE_Y) / 1.3) ** 2)

    neutral = shade(height, body, well, seed=191, occlusion=occl, smooth=bars)
    rgba(neutral, body).save(os.path.join(ASSETS, "tengen_neutral.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "tengen_cart.png"))
    insides_save("tengen")


# --------------------------------------------------------------------------
# Camerica's own NES cart (slotPlus, GKD), after the user's reference photographs
# (2026-12-24): plated gold or silver, its label reading with the contacts at the top, as
# Tengen's does. A polished rim runs round a grained face; a pyramid of five louvres points
# into the console; the label sits in a polished frame that runs on down to the foot, over a
# block of ribs. It turns over to go in. Measured on the head-on photograph (570 across).

CAMERICA_W, CAMERICA_H = 304, 343
# The label, as slot-ui's CAMERICA_LABEL_*: x0, y0, x1, y1. 0.84:1, as the photographs'.
CAMERICA_LABEL = (72, 91, 232, 281)
CAMERICA_LABEL_R = 3
CAMERICA_STEP_Y, CAMERICA_STEP_IN = 67, 19
CAMERICA_RIM = 5.2
# The frame's outer edge, and the ribs' block under the label.
CAMERICA_FRAME = (63, 82, 241)
CAMERICA_RIBS = (70, 285, 234, 338)
# The pyramid's louvres: top, foot, and half their width at each.
CAMERICA_BARS = ((30, 34.8, 0, 4), (37.3, 43.9, 8, 13.3), (46.2, 53.3, 17, 22.2),
                 (55.6, 62, 26.2, 31.4), (64.4, 70.8, 34, 39))


def camerica_body(c):
    w, h = CAMERICA_W, CAMERICA_H
    upper = c.rrect(c.layer(), CAMERICA_STEP_IN, 0, w - CAMERICA_STEP_IN, CAMERICA_STEP_Y + 12, 3)
    lower = c.rrect(c.layer(), 0, CAMERICA_STEP_Y, w, h, 3)
    # The ribs' block stops a little short of the two legs beside it.
    x0, _, x1, y1 = CAMERICA_RIBS
    notch = c.rrect(c.layer(), x0, y1, x1, h + 6, 1)
    return np.clip(np.maximum(f(upper), f(lower)) - f(notch), 0, 1)


def camerica_pak():
    w, h = CAMERICA_W, CAMERICA_H
    c = Canvas(w, h)
    body = camerica_body(c)
    ys, xs = np.mgrid[0:c.H, 0:c.W] / S
    lx0, ly0, lx1, ly1 = CAMERICA_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, CAMERICA_LABEL_R))
    fx0, fy0, fx1 = CAMERICA_FRAME
    frame = f(c.rrect(c.layer(), fx0, fy0, fx1, h + 9, 2.5))
    rx0, ry0, rx1, ry1 = CAMERICA_RIBS
    channel = f(c.rrect(c.layer(), lx0 - 2.2, ly0 - 2.6, lx1 + 2.2, h + 9, 2.5))
    inset = ndimage.distance_transform_edt(np.pad(body, 4) > 0.5)[4:-4, 4:-4] / S
    # The face inside the rim, clear of the frame: this is what is grained.
    face = np.clip((inset - CAMERICA_RIM) * S / 2, 0, 1) * (1 - frame)
    face *= np.clip((h - CAMERICA_RIM - ys) * S / 2, 0, 1)

    height = np.sin(np.clip(inset / 3.4, 0, 1) * np.pi / 2) * 2.2
    height -= soft(face, 0.3) * 0.8
    # The frame's slope falls from the face to the label.
    fall = np.clip((ndimage.distance_transform_edt(frame > 0.5) / S) / 6.5, 0, 1)
    height -= fall * 1.5
    height -= soft(channel, 0.3) * 1.0
    occl = soft(channel, 0.7) * 6 * (1 - well)

    bars = c.layer()
    for (y0, y1, a, b) in CAMERICA_BARS:
        c.poly(bars, [(152 - a, y0), (152 + a, y0), (152 + b, y1), (152 - b, y1)])
        t = np.clip((ys - y0) / (y1 - y0), 0, 1)
        half = a + (b - a) * t
        on = ((ys >= y0) & (ys <= y1) & (np.abs(xs - 152) <= half)).astype(np.float32)
        # Sunk at its top, rising to a bright lip at its foot.
        height -= soft(on, 0.16) * (1 - 0.8 * t) * 1.3
        occl += on * 34 * np.exp(-(ys - y0).clip(0) / 1.0)
        occl -= on * 62 * np.exp(-(y1 - ys).clip(0) / 0.7)
    bars = f(bars)

    ribs = f(c.rrect(c.layer(), rx0, ry0, rx1, ry1, 1.0))
    # Six ribs, nine apart: rounded tops with a hard dark line between.
    turn = ((ys - ry0) % 8.83) / 8.83
    height += soft(ribs, 0.2) * np.sin(np.clip(turn, 0, 1) * np.pi) ** 0.6 * 1.5
    occl += ribs * 46 * np.exp(-np.minimum(turn, 1 - turn) * 8.83 / 0.6)

    neutral = shade(-height, body, well, seed=211, gain=30.0, occlusion=occl, smooth=1 - face)
    # Plated: broad bands of light and dark across it, strongest where it is polished.
    lean = (ys * 0.92 + xs * 0.30) / 100.0
    sheen = 30 * np.sin(lean * 3.3 + 0.7) + 15 * np.sin(lean * 8.1 + 2.0)
    streak = 20 * np.sin(xs / 27.0 + 0.6) + 14 * np.sin(xs / 9.5 + ys / 80.0)
    polish = np.clip(1 - face, 0, 1) * (1 - well)
    neutral += body * (1 - well) * (sheen * (0.55 + 0.45 * polish) + 14)
    neutral += body * ribs * streak
    # The bright line where the rim turns down to the face.
    edge = soft(face, 0.35)
    neutral += np.clip(edge * (1 - edge) * 4, 0, 1) * 34 * body * (1 - bars)
    # The grain: a crackle that sparkles rather than a stipple.
    rng = np.random.default_rng(212)
    grit = rng.normal(0, 1, (c.H // 2 + 1, c.W // 2 + 1)).astype(np.float32)
    grit = np.kron(grit, np.ones((2, 2), np.float32))[: c.H, : c.W]
    grit = ndimage.gaussian_filter(grit, 0.34 * S)
    grit /= max(grit.std(), 1e-6)
    neutral += (grit * 8 + np.clip(grit - 1.6, 0, 2) * 34) * face * (1 - bars) * body
    neutral = np.where(well > 0.5, WELL, np.clip(neutral, 0, 255)) * body

    rgba(neutral, body).save(os.path.join(ASSETS, "camerica_neutral.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "camerica_cart.png"))
    # Its board is Tengen's, tengen_board.png.
    import insides
    insides.camerica()[0].save(os.path.join(ASSETS, "camerica_interior.png"))


# --------------------------------------------------------------------------
# Famicom cassette (slotPlus, GKD), after the user's reference photographs
# (2026-12-12): the standard Nintendo shape, much smaller than the NES pak and
# wider than tall (drawn to the same scale: 108 mm against the pak's 120). A
# wide label in a shallow frame, a plain band under it, and a narrower foot
# over the contacts. Two small slots in the top edge. The contacts are inside
# the foot, so there is no decal. No makers' names or marks.

FC_W, FC_H = 274, 172
# The label, as slot-ui's FC_LABEL_*: x0, y0, x1, y1. About 2.5:1, as the labels are.
FC_LABEL = (20, 18, 254, 112)
FC_LABEL_R = 4
FC_FOOT_Y, FC_FOOT_IN = 138, 20


# The cassette is drawn on the NES pak's canvas, standing on its foot in the middle, so
# the shelf (which gives a system's carts one box) shows both at their true sizes.
FC_AT = ((NES_W - FC_W) // 2, NES_H - FC_H)


def fc_save(img, name):
    k = img.width // (img.width // OUT) if OUT > 1 and name.endswith(("_neutral.png", "_clear.png", "_decal.png")) else 1
    wh = (NES_W, NES_H)
    canvas = Image.new("RGBA", (wh[0] * k, wh[1] * k), (0, 0, 0, 0))
    canvas.paste(img, (FC_AT[0] * k, FC_AT[1] * k))
    canvas.save(os.path.join(ASSETS, name))


def fc_body(c):
    w, h = FC_W, FC_H
    top = c.poly(c.layer(), [(7, 0), (w - 7, 0), (w, 7), (w, FC_FOOT_Y), (0, FC_FOOT_Y), (0, 7)])
    upper = np.maximum(f(top), f(c.rrect(c.layer(), 0, 8, w, FC_FOOT_Y + 2, 3)))
    foot = f(c.rrect(c.layer(), FC_FOOT_IN, FC_FOOT_Y - 6, w - FC_FOOT_IN, h, 3))
    body = np.maximum(upper, foot)
    slots = c.layer()
    for x in (30, w - 48):
        c.rrect(slots, x, -2, x + 18, 2.5, 0.6)
    return np.clip(body - f(slots), 0, 1)


def famicom_cassette():
    w, h = FC_W, FC_H
    c = Canvas(w, h)
    body = fc_body(c)
    lx0, ly0, lx1, ly1 = FC_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, FC_LABEL_R))
    # The frame the label sits in, and the panel it is pressed into.
    panel = f(c.rrect(c.layer(), lx0 - 7, ly0 - 7, lx1 + 7, ly1 + 7, FC_LABEL_R + 4))
    seam = f(c.rrect(c.layer(), 3, FC_FOOT_Y - 12, w - 3, FC_FOOT_Y - 10.5, 0.5))
    foot = f(c.rrect(c.layer(), FC_FOOT_IN, FC_FOOT_Y, w - FC_FOOT_IN, h, 3))
    # The top face slopes back to the top edge.
    slope = f(c.rrect(c.layer(), 0, 0, w, 9, 0))

    height = bevel(body, 4.0) * 2.8
    height -= soft(panel, 0.6) * 0.9
    height -= soft(well, 0.6) * 0.9
    height -= soft(seam, 0.3) * 1.0
    height -= soft(foot, 0.8) * 1.4
    height -= soft(slope, 1.2) * 1.2
    occl = soft(well, 2.0) * 4 + soft(panel, 1.5) * 2 * (1 - well) + soft(foot, 1.5) * 4

    neutral = shade(height, body, well, seed=101, occlusion=occl)
    fc_save(rgba(neutral, body), "fc_neutral.png")
    fc_save(rgba(clear_from(neutral, body, 102), body), "fc_clear.png")
    fc_save(rgba(np.full_like(body, 255.0) * body, body), "fc_cart.png")
    fc_save(interior(c, body, 103, [(w * 0.5, 22, 6), (26, 122, 5), (w - 26, 122, 5)]),
            "fc_interior.png")
    fc_board(c)


def fc_board(c=None):
    """The board and the shell's inside, as insides.py draws them (2026-12-15)."""
    insides_save("fc")


# --------------------------------------------------------------------------
# Bandai's own Famicom cassette (slotPlus, GKD), after the user's reference photograph
# (2026-12-24): rounded shoulders over a bright bullnose, two long louvres on each side of
# the maker's moulded name, eight short ones down each side, and a wide label with well
# rounded corners. Measured on the photograph, whose pixels `bandai_at` turns into ours.

BANDAI_W, BANDAI_H = 274, 178
# The label, as slot-ui's FC_BANDAI_LABEL_*: x0, y0, x1, y1. 2.33:1, as the photograph's.
BANDAI_LABEL = (28, 46, 246, 139)
BANDAI_LABEL_R = 7
BANDAI_PHOTO = 1325
BANDAI_BOX = (304, 343)


def bandai_at(x, y):
    k = BANDAI_W / BANDAI_PHOTO
    return x * k, y * k


def bandai_both(points):
    """A shape on the photograph, and the same on its other side."""
    left = [bandai_at(x, y) for (x, y) in points]
    return left, [(BANDAI_W - x, y) for (x, y) in left]


def bandai_body(c):
    w, h = BANDAI_W, BANDAI_H
    # The shoulder's edge, row by row down the photograph.
    shoulder = [(118, 0), (110, 2), (88, 10), (74, 18), (61, 26), (51, 34), (42, 42), (34, 50),
                (28, 58), (22, 66), (17, 74), (13, 82), (9, 90), (6, 98), (4, 106), (2, 114),
                (1, 128), (0, 142), (0, 757 - 14)]
    left, right = bandai_both(shoulder)
    upper = f(c.poly(c.layer(), left + right[::-1]))
    side = f(c.rrect(c.layer(), 0, 60, w, bandai_at(0, 757)[1], 2.6))
    foot_in = bandai_at(96, 0)[0]
    foot = f(c.rrect(c.layer(), foot_in, 100, w - foot_in, h, 2.4))
    return np.clip(np.maximum(np.maximum(upper, side), foot), 0, 1)


def bandai_name(c):
    """The maker's name as it is moulded, traced from the photograph at 1500 to 410."""
    def at(points, dx=0):
        return [bandai_at((x + dx) / 3.6585 + 463, y / 3.6585 + 30) for (x, y) in points]

    def arc(cx, cy, rx, ry, a0, a1, n=14):
        return [(cx + rx * np.cos(np.radians(a)), cy + ry * np.sin(np.radians(a)))
                for a in np.linspace(a0, a1, n)]

    solid = c.layer()
    c.poly(solid, at([(145, 106)] + arc(292, 165, 58, 59, -90, 78) + arc(292, 291, 60, 61, -78, 90)
                     + [(145, 352)]))
    a = [(350, 352), (430, 104), (494, 104), (574, 352), (518, 352), (457, 172), (413, 292),
         (478, 292), (478, 352)]
    c.poly(solid, at(a))
    c.poly(solid, at(a, 672))
    c.poly(solid, at([(590, 104), (642, 104), (735, 250), (735, 104), (787, 104), (787, 352),
                      (730, 352), (640, 205), (640, 352), (590, 352)]))
    c.poly(solid, at([(828, 101)] + arc(912, 226, 118, 125, -90, 90) + [(828, 352)]))
    c.poly(solid, at([(1262, 100), (1326, 100), (1326, 352), (1262, 352)]))
    holes = c.layer()
    c.poly(holes, at([(190, 155)] + arc(272, 180, 25, 25, -90, 90) + [(226, 205), (226, 232)]
                     + arc(274, 270, 29, 38, -90, 90) + [(190, 308)]))
    c.poly(holes, at([(877, 152)] + arc(912, 228, 62, 76, -90, 90) + [(877, 304)]))
    return np.clip(f(solid) - f(holes), 0, 1)


def bandai_cassette():
    w, h = BANDAI_W, BANDAI_H
    c = Canvas(w, h)
    body = bandai_body(c)
    ys, xs = np.mgrid[0:c.H, 0:c.W] / S
    k = BANDAI_W / BANDAI_PHOTO
    lx0, ly0, lx1, ly1 = BANDAI_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, BANDAI_LABEL_R))
    frame = f(c.rrect(c.layer(), lx0 - 2.4, ly0 - 2.4, lx1 + 2.4, ly1 + 3.4, BANDAI_LABEL_R + 2.2))
    # Measured with a margin, so an edge on the picture's own border counts.
    inset = ndimage.distance_transform_edt(np.pad(body, 4) > 0.5)[4:-4, 4:-4] / S

    height = np.sin(np.clip(inset / 6.0, 0, 1) * np.pi / 2) * 1.6
    occl = np.zeros_like(body)

    # The head: a bullnose, then louvres cut in it, their floors rising to a lip at the foot.
    head = np.clip((136 * k - ys) * S, 0, 1)
    height += head * np.sin(np.clip(inset / (62 * k), 0, 1) * np.pi / 2) * 2.6

    def louvre(mask, y0, y1, deep):
        nonlocal height, occl
        t = np.clip((ys - y0) / (y1 - y0), 0, 1)
        height = height - mask * deep * (1 - 0.72 * t)
        occl = occl + mask * 34 * np.exp(-np.clip(ys - y0, 0, None) / 0.9)

    for (y0, y1) in ((58, 85), (107, 135)):
        cut = c.layer()
        for side in bandai_both([(-5, y0), (452, y0), (452, y1), (-5, y1)]):
            c.poly(cut, side)
        cut = f(cut) * np.clip((inset - 5.6) * S / 2, 0, 1)
        louvre(soft(cut, 0.16), y0 * k, y1 * k, 1.5)
    plaque = c.layer()
    c.poly(plaque, [bandai_at(478, 52), bandai_at(848, 52), bandai_at(848, 133), bandai_at(478, 133)])
    plaque = soft(f(plaque), 0.16)
    height -= plaque * 0.45
    name = bandai_name(c)
    height += soft(name, 0.12) * 0.8
    occl += np.clip(soft(name, 0.55) - name, 0, 1) * 26

    # The step down from the head, in its shadow.
    step = np.clip((ys - 137 * k) * S / 3, 0, 1)
    height -= step * 1.5
    occl += 46 * np.exp(-((ys - 142 * k) / 1.0) ** 2)

    # The sides roll away from the flat face.
    roll = np.clip((60 * k - np.minimum(xs, w - xs)) / (60 * k), 0, 1) * step
    height -= roll ** 2 * 3.0
    # The short louvres, from the edge to beside the label.
    for n in range(8):
        y0, y1 = 242 + 50 * n, 272 + 50 * n
        cut = c.layer()
        for side in bandai_both([(-5, y0), (111, y0), (111, y1), (-5, y1)]):
            c.poly(cut, side)
        louvre(soft(f(cut), 0.14) * body, y0 * k, y1 * k, 1.05)

    # The grained panels above and below the label, a hair proud of the face.
    panels = c.layer()
    c.rrect(panels, *bandai_at(61, 159), *bandai_at(1325 - 61, 229), 0.8)
    c.rrect(panels, *bandai_at(61, 626), *bandai_at(1325 - 61, 727), 0.8)
    c.rrect(panels, *bandai_at(102, 640), *bandai_at(1325 - 102, 855), 1.6)
    panels = f(panels) * (1 - soft(frame, 0.2))
    height += soft(panels, 0.18) * 0.42
    height -= soft(frame, 0.3) * 1.1
    occl += soft(frame, 0.8) * 5 * (1 - well)

    # `light` takes a slope that faces down as lit, so the drawing is handed to it turned over.
    neutral = shade(-height, body, well, seed=196, gain=30.0, occlusion=occl)
    # The bullnose's long shine, as on the photograph.
    shine = np.exp(-((inset - 38 * k) / (13 * k)) ** 2) * head * np.clip(1 - (ys - 40 * k) / (70 * k), 0, 1)
    neutral += shine * 62 * body
    # The fine bright line round the raised letters.
    line = np.clip(soft(name, 0.22) * (1 - soft(name, 0.22)) * 4, 0, 1)
    neutral += line * 20 * plaque
    grit = np.random.default_rng(197).normal(0, 1, (c.H // 2 + 1, c.W // 2 + 1)).astype(np.float32)
    grit = ndimage.gaussian_filter(np.kron(grit, np.ones((2, 2), np.float32))[: c.H, : c.W], 0.16 * S)
    neutral += grit / max(grit.std(), 1e-6) * 2.6 * panels * (1 - well) * body
    neutral = np.clip(neutral, 0, 255)

    bandai_save(rgba(neutral, body), "fc_bandai_neutral.png")
    bandai_save(rgba(np.full_like(body, 255.0) * body, body), "fc_bandai_cart.png")
    import insides
    bandai_save(insides.fc_bandai(), "fc_bandai_interior.png")


def bandai_save(img, name):
    """Stood on the foot of the NES shelf's box, as the other cassettes are."""
    k = img.width // BANDAI_W
    (bw, bh) = BANDAI_BOX
    out = Image.new("RGBA", (bw * k, bh * k), (0, 0, 0, 0))
    out.paste(img, ((out.width - img.width) // 2, out.height - img.height))
    out.save(os.path.join(ASSETS, name))


# --------------------------------------------------------------------------
# Bandai's tall Famicom cassette, the Family Trainer games' (slotPlus, GKD), after the user's
# two reference photographs (2026-12-24), straightened to measure them: a slab the full
# height of the cart with a lower ear down each side, the series' name raised in a sunken
# plate, a big label on a raised panel that ends in round corners, and the maker's mark.

TALL_W, TALL_H = 274, 262
# The label, as slot-ui's FC_TALL_LABEL_*: x0, y0, x1, y1. 1.52:1, as the photographs'.
TALL_LABEL = (31, 41, 243, 180)
TALL_LABEL_R = 9
TALL_SLAB_IN = 20
TALL_EAR = (6.5, 236)


def tall_body(c):
    w, h = TALL_W, TALL_H
    slab = f(c.rrect(c.layer(), TALL_SLAB_IN, 0, w - TALL_SLAB_IN, h, 1.6))
    y0, y1 = TALL_EAR
    ears = f(c.rrect(c.layer(), 0, y0, w, y1 - 6, 9))
    ears = np.maximum(ears, f(c.rrect(c.layer(), 0, y0 + 30, w, y1, 1.6)))
    return np.maximum(slab, ears)


def tall_strokes(c, lines, width):
    """Round-ended strokes, for the series' name."""
    mask = c.layer()
    for points in lines:
        fine = []
        for (x0, y0), (x1, y1) in zip(points[:-1], points[1:]):
            n = max(int(max(abs(x1 - x0), abs(y1 - y0)) * 6), 1)
            fine += [(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n) for i in range(n + 1)]
        for (x, y) in fine:
            r = width / 2
            c.rrect(mask, x - r, y - r, x + r, y + r, r)
    return f(mask)


def tall_name(c):
    """"Family Trainer" in its even, round-ended strokes, traced from the photographs."""
    def arc(cx, cy, rx, ry, a0, a1, n=16):
        return [(cx + rx * np.cos(np.radians(a)), cy + ry * np.sin(np.radians(a)))
                for a in np.linspace(a0, a1, n)]

    top, mid, base = 14.6, 18.2, 25.4
    cy, r = (mid + base) / 2, (base - mid) / 2
    lines = []

    def a(x):
        lines.append(arc(x + r, cy, r, r, 0, 360, 30))
        lines.append([(x + 2 * r, mid), (x + 2 * r, base)])

    def i(x):
        lines.append([(x, mid), (x, base)])
        lines.append([(x, top - 0.4), (x, top - 0.3)])

    lines.append([(81.8, base), (81.8, top), (89.4, top)])
    lines.append([(81.8, 19.8), (88, 19.8)])
    a(92)
    lines.append([(103.2, base), (103.2, mid)])
    lines.append([(103.2, base)] + arc(105.7, mid + 2.5, 2.5, 2.5, 180, 360) + [(108.2, base)])
    lines.append([(108.2, base)] + arc(110.7, mid + 2.5, 2.5, 2.5, 180, 360) + [(113.2, base)])
    i(117.2)
    lines.append([(121.2, top - 0.6), (121.2, base)])
    lines.append([(124.6, mid), (127.9, base - 0.6)])
    lines.append([(131.2, mid), (126.6, base + 3.4)])
    lines.append([(138.8, top), (148.6, top)])
    lines.append([(143.7, top), (143.7, base)])
    lines.append([(150.4, base), (150.4, mid + 2.5)] + arc(153, mid + 2.5, 2.6, 2.5, 180, 290))
    a(156.2)
    i(167.4)
    lines.append([(171.4, base), (171.4, mid)])
    lines.append([(171.4, base)] + arc(174.3, mid + 2.9, 2.9, 2.9, 180, 360) + [(177.2, base)])
    lines.append([(180.6, cy + 0.2), (187.4, cy + 0.2)] + arc(184, cy, 3.5, r, 0, -320, 26))
    lines.append([(190.8, base), (190.8, mid + 2.5)] + arc(193.2, mid + 2.5, 2.4, 2.5, 180, 290))
    return tall_strokes(c, lines, 2.5)


def tall_mark(c):
    """The maker's mark: BAN over DAI, the A without its bar."""
    def arc(cx, cy, rx, ry, a0, a1, n=14):
        return [(cx + rx * np.cos(np.radians(a)), cy + ry * np.sin(np.radians(a)))
                for a in np.linspace(a0, a1, n)]

    solid, holes = c.layer(), c.layer()
    for (y0, y1) in ((205, 216), (220, 231)):
        m = (y0 + y1) / 2
        x = 216.2
        c.poly(solid, [(x, y1), (x + 4, y0), (x + 6.4, y0), (x + 10.4, y1)])
        c.poly(holes, [(x + 2.9, y1 - 2.1), (x + 5.2, y0 + 3.2), (x + 7.5, y1 - 2.1)])
        if y0 == 205:
            c.poly(solid, [(205, y0)] + arc(211.4, y0 + 2.9, 2.9, 2.9, -90, 70)
                   + arc(211.8, y1 - 3.1, 3.1, 3.1, -70, 90) + [(205, y1)])
            c.poly(holes, [(207.4, y0 + 2), (211.4, y0 + 2), (212, y0 + 3), (211.4, m - 1), (207.4, m - 1)])
            c.poly(holes, [(207.4, m + 1), (211.8, m + 1), (212.6, m + 2.3), (211.8, y1 - 2), (207.4, y1 - 2)])
            c.poly(solid, [(227.4, y1), (227.4, y0), (229.8, y0), (233.4, y0 + 6.6), (233.4, y0),
                           (235.8, y0), (235.8, y1), (233.4, y1), (229.8, y0 + 4.4), (229.8, y1)])
        else:
            c.poly(solid, [(205, y0)] + arc(210, m, 5, 5.5, -90, 90) + [(205, y1)])
            c.poly(holes, [(207.4, y0 + 2.2)] + arc(210, m, 2.6, 3.3, -90, 90) + [(207.4, y1 - 2.2)])
            c.poly(solid, [(227.6, y0), (230.1, y0), (230.1, y1), (227.6, y1)])
    return np.clip(f(solid) - f(holes), 0, 1)


def tall_cassette():
    w, h = TALL_W, TALL_H
    c = Canvas(w, h)
    body = tall_body(c)
    ys, xs = np.mgrid[0:c.H, 0:c.W] / S
    lx0, ly0, lx1, ly1 = TALL_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, TALL_LABEL_R))
    lip = f(c.rrect(c.layer(), lx0 - 1.2, ly0 - 1.2, lx1 + 1.2, ly1 + 1.2, TALL_LABEL_R + 1))
    slab = f(c.rrect(c.layer(), TALL_SLAB_IN, -8, w - TALL_SLAB_IN, h, 1.6))
    side = np.minimum(xs, w - xs)

    # The ears: a slope in from the edge to a flat, well below the slab.
    height = np.sin(np.clip((ndimage.distance_transform_edt(np.pad(body, 4) > 0.5)[4:-4, 4:-4] / S)
                            / 2.2, 0, 1) * np.pi / 2) * 1.2
    ear = 1 - slab
    height += ear * np.clip(side / 10.5, 0, 1) * 2.0
    height += soft(slab, 0.35) * 3.4
    occl = ear * 34 * np.exp(-np.clip(TALL_SLAB_IN - side, 0, None) / 1.6)
    # The raised panel behind the label, square to the top and round at its foot.
    panel = f(c.rrect(c.layer(), 23.5, -20, w - 23.5, 194, 15))
    height += soft(panel, 0.7) * 2.2
    below = np.clip(np.roll(soft(panel, 1.6), int(2.0 * S), axis=0) - panel, 0, 1)
    occl += below * slab * 30
    # The name's plate and the mark's.
    for box in ((69, 6, 205, 34), (201, 198.6, 239, 236)):
        plate = f(c.rrect(c.layer(), *box, 1.8))
        height -= soft(plate, 0.3) * 0.9
        occl += soft(plate, 0.3) * 3
    marks = np.maximum(tall_name(c), tall_mark(c))
    height += soft(marks, 0.2) * 1.0
    occl += np.clip(np.roll(soft(marks, 0.4), int(0.6 * S), axis=0) - marks, 0, 1) * 30
    height -= soft(lip, 0.3) * 0.9
    occl += soft(lip, 0.8) * 5 * (1 - well)

    neutral = shade(-height, body, well, seed=221, gain=26.0, occlusion=occl)
    tall_save(rgba(neutral, body), "fc_tall_neutral.png")
    tall_save(rgba(np.full_like(body, 255.0) * body, body), "fc_tall_cart.png")
    import insides
    tall_save(insides.fc_tall(), "fc_tall_interior.png")


def tall_save(img, name):
    """Stood on the foot of the NES shelf's box, as the other cassettes are."""
    k = img.width // TALL_W
    (bw, bh) = BANDAI_BOX
    out = Image.new("RGBA", (bw * k, bh * k), (0, 0, 0, 0))
    out.paste(img, ((out.width - img.width) // 2, out.height - img.height))
    out.save(os.path.join(ASSETS, name))


# --------------------------------------------------------------------------
# The Famicom board. Theirs varied in length too; ours fills 90% of the inside
# (the user, 2026-12-12), the cassette being small. Two wide ROMs side by side
# with a post hole between them, and one row of 30 gold contacts in the foot.

FC_BOARD = (12, 15, 262, 170)
# Where the program ROM's marking goes; `slot_ui::board` writes the game's name there.
FC_ROM = (26, 60, 120, 98)
FC_CHR = (154, 60, 248, 98)
FC_HOLE = (137, 80, 8)


def fc_pcb(c):
    rng = np.random.default_rng(104)
    x0, y0, x1, y1 = FC_BOARD
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, FC_FOOT_Y + 2, 3)
    c.rrect(outline, FC_FOOT_IN + 6, FC_FOOT_Y - 4, FC_W - FC_FOOT_IN - 6, y1, 2)
    hx, hy, hr = FC_HOLE
    cut = c.ellipse(c.layer(), hx - hr, hy - hr, hx + hr, hy + hr)
    region = np.clip(f(outline) - f(cut), 0, 1)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NES_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 105, 3.5)[..., None]

    count = 30
    fx0, fx1 = FC_FOOT_IN + 12, FC_W - FC_FOOT_IN - 12
    pitch = (fx1 - fx0) / count
    finger_x = [fx0 + pitch * (k + 0.5) for k in range(count)]
    fy0, fy1 = 146, 168

    traces = c.layer()
    d = ImageDraw.Draw(traces)
    legs = 14
    stubs = []
    for n, (cx0, cy0, cx1, cy1) in enumerate((FC_ROM, FC_CHR)):
        lp = (cx1 - cx0) / legs
        for i in range(legs):
            lx = cx0 + lp * (i + 0.72)
            k = n * 15 + i + (0 if n == 0 else 1)
            route(d, [(lx, cy1 + 3), (lx, cy1 + 12), (finger_x[k], cy1 + 30), (finger_x[k], fy0)], 1.1)
            vy = cy0 - 9 - (i % 3) * 5
            route(d, [(lx, cy0 - 3), (lx, vy)], 1.0)
            stubs.append((lx, vy - 2))
    route(d, [(20, 34), (254, 34)], 1.3)
    route(d, [(20, 34), (20, 120), (finger_x[14], 132), (finger_x[14], fy0)], 1.2)
    route(d, [(254, 34), (254, 120), (finger_x[29], 134), (finger_x[29], fy0)], 1.2)
    rgb = paint(rgb, soft(f(traces), 0.2), NES_TRACE, 0.85)

    pads = c.layer()
    for x in finger_x:
        c.rrect(pads, x - pitch * 0.3, fy0, x + pitch * 0.3, fy1, 1.2)
    g = f(pads)
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array(NES_GOLD, np.float32) * shine[..., None]) * g[..., None]

    rgb = chip_with_legs(c, rgb, *FC_ROM, "tb", (FC_ROM[2] - FC_ROM[0]) / legs, leg=4.0, seed=106)
    rgb = chip_with_legs(c, rgb, *FC_CHR, "tb", (FC_CHR[2] - FC_CHR[0]) / legs, leg=4.0, seed=107)
    rgb = passive(c, rgb, 128, 110, False)
    rgb = silk_text(c, rgb, FC_ROM[0] + 10, 26, "PRG", 7)
    rgb = silk_text(c, rgb, FC_CHR[0] + 2, 26, "CHR", 7)
    rgb = silk_text(c, rgb, 110, 26, "SP-2026F", 7)
    rgb = silk_mark(c, rgb, 250, 24, year_px=9, name_px=11)
    ring = np.clip(f(c.ellipse(c.layer(), hx - hr - 3, hy - hr - 3, hx + hr + 3, hy + hr + 3))
                   - f(cut), 0, 1)
    rgb = paint(rgb, ring, VIA)
    rgb = vias(c, rgb, stubs[::2], r=1.7)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    return rgb * region[..., None], region


# --------------------------------------------------------------------------
# Famicom Disk System disk card (slotPlus, GKD), after the user's reference
# photographs (2026-12-12): a small upright card, 76 mm by 90 against the pak's
# 120 by 133. A shallow channel runs down from the top edge to the hub, with
# the head window in it; the wide label sits low; and under the label the
# maker's name is pressed deep into a band along the foot. Ours reads SLOTPLUS
# (the user). The window and the hub keep their own colours, in the decal.
# It is drawn label upright; it turns end over end to go in window first.

DISK_W, DISK_H = 194, 228
# On the NES pak's canvas, standing in the middle (see FC_AT).
DISK_AT = ((NES_W - DISK_W) // 2, NES_H - DISK_H)
# The label, as slot-ui's DISK_LABEL_* less DISK_AT: x0, y0, x1, y1. 2.5:1.
DISK_LABEL = (22, 132, 172, 192)
DISK_LABEL_R = 3
DISK_HUB = (97, 94, 15)
DISK_WINDOW = (91, 14, 103, 70)
DISK_BAND = (10, 198, 184, 224)
# Where the back's blank sticker is; `slot_ui::board` writes the game's name there.
DISK_NAME = (30, 142, 164, 182)


def disk_save(img, name):
    k = img.width // (img.width // OUT) if OUT > 1 and name.endswith(("_neutral.png", "_clear.png", "_decal.png")) else 1
    wh = (NES_W, NES_H)
    canvas = Image.new("RGBA", (wh[0] * k, wh[1] * k), (0, 0, 0, 0))
    canvas.paste(img, (DISK_AT[0] * k, DISK_AT[1] * k))
    canvas.save(os.path.join(ASSETS, name))


def disk_body(c):
    w, h = DISK_W, DISK_H
    body = f(c.rrect(c.layer(), 0, 0, w, h, 3))
    # The steps in the top corners.
    steps = c.layer()
    c.rrect(steps, -2, -2, 4, 16, 0.5)
    c.rrect(steps, w - 4, -2, w + 2, 16, 0.5)
    return np.clip(body - f(steps), 0, 1)


def disk_card():
    w, h = DISK_W, DISK_H
    c = Canvas(w, h)
    body = disk_body(c)
    lx0, ly0, lx1, ly1 = DISK_LABEL
    hx, hy, hr = DISK_HUB
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, DISK_LABEL_R))
    # The channel from the top edge down round the hub.
    half = 39
    channel = c.layer()
    c.rrect(channel, hx - half, -4, hx + half, hy + 6, 0)
    c.ellipse(channel, hx - half, hy + 6 - half * 0.62, hx + half, hy + 6 + half * 0.62)
    channel = f(channel)
    hub_seat = f(c.ellipse(c.layer(), hx - hr - 5, hy - hr - 5, hx + hr + 5, hy + hr + 5))
    wx0, wy0, wx1, wy1 = DISK_WINDOW
    window = f(c.rrect(c.layer(), wx0 - 2, wy0 - 2, wx1 + 2, wy1 + 2, 1.5))
    # The square catches by the top corners, and a seam under the channel.
    holes = c.layer()
    for x in (12, w - 24):
        c.rrect(holes, x, 10, x + 12, 24, 1)
    panel = f(c.rrect(c.layer(), lx0 - 6, ly0 - 6, lx1 + 6, ly1 + 5, DISK_LABEL_R + 3))
    bx0, by0, bx1, by1 = DISK_BAND
    band = f(c.rrect(c.layer(), bx0, by0, bx1, by1, 2))
    name = f(c.text(c.layer(), w / 2, (by0 + by1) / 2 + 0.5, "SLOTPLUS", 24, weight=1.5))

    height = bevel(body, 3.0) * 2.4
    height -= soft(channel, 0.6) * 1.1
    height -= soft(hub_seat, 0.5) * 1.2
    height -= soft(window, 0.4) * 2.0
    height -= soft(f(holes), 0.4) * 2.4
    height -= soft(panel, 0.6) * 0.8
    height -= soft(well, 0.6) * 0.8
    height += soft(band, 0.6) * 0.9
    height -= soft(name, 0.35) * 4.0 * band  # pressed deep
    occl = soft(well, 2.0) * 4 + soft(channel, 2.0) * 3 + soft(f(holes), 0.6) * 12
    occl += soft(name, 0.5) * 26 * band + soft(hub_seat, 1.0) * 5
    smooth = np.clip(name * band + f(holes), 0, 1)

    neutral = shade(height, body, well, seed=111, occlusion=occl, smooth=smooth)
    disk_save(rgba(neutral, body), "disk_neutral.png")
    disk_save(rgba(clear_from(neutral, body, 112), body), "disk_clear.png")
    disk_save(rgba(np.full_like(body, 255.0) * body, body), "disk_cart.png")
    disk_save(interior(c, body, 113, [(16, 206, 4), (w - 16, 206, 4)]), "disk_interior.png")

    # The decal: the head window onto the dark disk, and the pale hub with its hole.
    rgb = np.zeros((c.H, c.W, 3), np.float32)
    alpha = np.zeros((c.H, c.W), np.float32)
    win = f(c.rrect(c.layer(), wx0, wy0, wx1, wy1, 1))
    rgb = paint(rgb, win, [34, 27, 24])
    alpha = np.maximum(alpha, win)
    ring = f(c.ellipse(c.layer(), hx - hr, hy - hr, hx + hr, hy + hr))
    rgb = paint(rgb, ring, [226, 224, 214])
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx - hr, hy - hr, hx + hr, hy + hr, width=1)), [150, 148, 140])
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx - 9, hy - 9, hx + 9, hy + 9, width=1)), [176, 174, 166], 0.8)
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx - 4.5, hy - 4.5, hx + 4.5, hy + 4.5)), [58, 56, 54])
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx + 5, hy + 7, hx + 8, hy + 10)), [70, 68, 66])
    alpha = np.maximum(alpha, ring)
    disk_save(rgba_colour(rgb, alpha), "disk_decal.png")
    disk_board(c)


def disk_board(c=None):
    """What a clear card shows, and the back: the magnetic disk itself, dark brown with a
    faint sheen, its hub, and a blank black sticker where the back's name is written."""
    c = c or Canvas(DISK_W, DISK_H)
    hx, hy, hr = DISK_HUB
    r = 84
    platter = f(c.ellipse(c.layer(), hx - r, hy - r, hx + r, hy + r))
    region = platter * disk_body(c)
    ys, xs = np.mgrid[0:c.H, 0:c.W] / S
    ang = np.arctan2(ys - hy, xs - hx)
    sheen = 0.5 + 0.5 * np.cos(ang * 2 + 0.9)
    rgb = np.ones((c.H, c.W, 3), np.float32) * np.array([44, 34, 30], np.float32)
    rgb += (sheen * 16)[..., None] + grain((c.H, c.W), 114, 2.0)[..., None]
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx - hr, hy - hr, hx + hr, hy + hr)), [226, 224, 214])
    rgb = paint(rgb, f(c.ellipse(c.layer(), hx - 4.5, hy - 4.5, hx + 4.5, hy + 4.5)), [58, 56, 54])
    nx0, ny0, nx1, ny1 = DISK_NAME
    sticker = f(c.rrect(c.layer(), nx0 - 4, ny0 - 4, nx1 + 4, ny1 + 4, 3))
    rgb = paint(rgb, sticker, [24, 24, 28])
    alpha = np.maximum(region, sticker)
    disk_save(rgba_colour(rgb * alpha[..., None], alpha), "disk_board.png")


# --------------------------------------------------------------------------
# SNES cart (slotPlus, GKD), after the user's reference photographs
# (2026-12-13): the US grey cart. A raised middle plate with the label across its
# top, six grip blocks stacked down each side (a groove between each), and below
# the label a sunk window with a raised tab in its middle where a finger pushes.
# A screw at the foot of each grip column. Drawn at the NES pak's scale (120 mm
# wide). The contacts are inside the foot, so there is no decal. No makers'
# names or marks.

SNES_W, SNES_H = 304, 192
# The label, as slot-ui's SNES_LABEL_*: x0, y0, x1, y1. 204 by 87, the shape of the art
# set's US scans (600x257, 17 of a sample of 18).
SNES_LABEL = (50, 0, 254, 87)
SNES_LABEL_R = 4
SNES_PLATE = (44, 260)  # the raised middle's left and right
SNES_GRIPS = 6
SNES_WINDOW = (79, 112, 225, 188)
SNES_TAB = (128, 116, 176, 168)
SNES_SCREWS = ((23, 177), (281, 177))


def snes_body(c):
    w, h = SNES_W, SNES_H
    px0, px1 = SNES_PLATE
    plate = c.rrect(c.layer(), px0, 0, px1, h, 3)
    grips = c.rrect(c.layer(), 0, 3, w, h - 1, 3)
    return np.maximum(f(plate), f(grips))


def snes_cart():
    w, h = SNES_W, SNES_H
    c = Canvas(w, h)
    body = snes_body(c)
    px0, px1 = SNES_PLATE
    lx0, ly0, lx1, ly1 = SNES_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, SNES_LABEL_R)) * body

    # The plate stands a little proud of the grips; its edges are lit and shaded.
    plate = f(c.rrect(c.layer(), px0, 0, px1, h, 3))
    # The grip blocks, a groove under each.
    grooves = c.layer()
    pitch = (h - 3) / SNES_GRIPS
    for k in range(1, SNES_GRIPS):
        y = 3 + pitch * k
        c.rrect(grooves, 0, y - 1.2, px0 - 1, y + 1.2, 0.6)
        c.rrect(grooves, px1 + 1, y - 1.2, w, y + 1.2, 0.6)
    # The sunk window below the label, and the raised tab in it.
    wx0, wy0, wx1, wy1 = SNES_WINDOW
    window = f(c.rrect(c.layer(), wx0, wy0, wx1, wy1, 4))
    tx0, ty0, tx1, ty1 = SNES_TAB
    tab = f(c.poly(c.layer(), [(tx0, ty0), (tx1, ty0), (tx1 - 4, ty1), (tx0 + 4, ty1)]))
    # The window's two seams either side of the tab, as on the reference.
    seams = c.layer()
    for x in (tx0 - 1, tx1 + 1):
        c.rrect(seams, x - 0.6, wy0 + 2, x + 0.6, wy1 - 2, 0.3)
    screws = c.layer()
    heads = c.layer()
    for (sx, sy) in SNES_SCREWS:
        c.ellipse(screws, sx - 5, sy - 5, sx + 5, sy + 5)
        c.ellipse(heads, sx - 3, sy - 3, sx + 3, sy + 3)

    height = bevel(body, 3.0) * 2.2
    height += soft(plate, 0.8) * 1.6
    height -= soft(f(grooves), 0.35) * 1.8
    height -= soft(window, 0.6) * 1.8
    height += soft(tab, 0.6) * 1.6 * window
    height -= soft(f(seams), 0.25) * 0.8
    height -= soft(f(screws), 0.4) * 1.6
    height += soft(f(heads), 0.4) * 1.2
    height -= soft(well, 0.7) * 1.0
    occl = soft(well, 2.0) * 4 + soft(window, 1.5) * 8 * (1 - tab)
    occl += soft(f(grooves), 0.6) * 6 + soft(f(screws), 0.8) * 10
    smooth = np.clip(window, 0, 1)

    neutral = shade(height, body, well, seed=121, occlusion=occl, smooth=smooth)
    # The screws are steel, not the shell's colour: dark in the shell art, so tinting keeps
    # them dark.
    rgba(neutral, body).save(os.path.join(ASSETS, "snes_neutral.png"))
    rgba(clear_from(neutral, body, 122), body).save(os.path.join(ASSETS, "snes_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "snes_cart.png"))
    # The back half's inside: the two screw posts at the foot, and clip posts by the top.
    interior(c, body, 123, [(23, 177, 7), (281, 177, 7), (30, 22, 5), (w - 30, 22, 5),
                            (w * 0.5, 30, 5)]).save(os.path.join(ASSETS, "snes_interior.png"))
    snes_board(c)


def snes_board(c=None):
    """The board and the shell's inside, as insides.py draws them (2026-12-15)."""
    insides_save("snes")


# --------------------------------------------------------------------------
# The SNES board, after the user's photographs of one opened: a green board in the
# lower part of the shell, wide at its top and stepping in at its shoulders to the
# contacts' tab, which reaches the foot. A wide program ROM along the top right with
# its legs above and below (the game's name goes on it), a small chip and the
# lockout chip down the left, a capacitor, and, where the save RAM would sit, room
# for slotPlus's two core sockets (snes9x and snes9x2010) side by side
# (`SNES_SEATS` in slot-ui). Two rows of contacts' worth on one face: 46 shown.

SNES_BOARD = (40, 58, 264, 191)
SNES_FINGER = (70, 234)  # the contacts' tab, its left and right
SNES_SHOULDER_Y = 166
SNES_ROM = (128, 66, 254, 92)
# The two sockets' top left corners, in the board's own pixels, as SNES_SOCKET_* in slot-ui.
SNES_SOCKETS = ((108, 102), (186, 102))
SNES_SOCKET = (64, 46)


def snes_pcb(c):
    rng = np.random.default_rng(124)
    x0, y0, x1, y1 = SNES_BOARD
    fx0, fx1 = SNES_FINGER
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, SNES_SHOULDER_Y + 6, 3)
    c.rrect(outline, fx0, SNES_SHOULDER_Y - 4, fx1, y1, 2)
    region = f(outline)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NES_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 125, 3.5)[..., None]

    count = 46
    pitch = (fx1 - fx0 - 12) / count
    finger_x = [fx0 + 6 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 174, 189

    traces = c.layer()
    d = ImageDraw.Draw(traces)
    legs = 18
    rx0, ry0, rx1, ry1 = SNES_ROM
    lp = (rx1 - rx0) / legs
    stubs = []
    for i in range(legs):
        lx = rx0 + lp * (i + 0.7)
        # Down from the ROM's lower legs, past the sockets' right, to the contacts.
        k = int(np.clip(count - 1 - (legs - 1 - i) * 2 - 1, 0, count - 1))
        route(d, [(lx, ry1 + 3), (lx, ry1 + 7), (finger_x[k], 160), (finger_x[k], gy0)], 0.9)
        vy = ry0 - 6 - (i % 3) * 3
        route(d, [(lx, ry0 - 3), (lx, vy)], 0.9)
        stubs.append((lx, vy - 2))
    # The left chips' lines down to the first contacts.
    for n, ly in enumerate((74, 80, 86, 114, 120, 126, 132)):
        route(d, [(64, ly), (56, ly), (56, 150 + n), (finger_x[1 + n * 2], 162), (finger_x[1 + n * 2], gy0)], 0.9)
    # The bus under the sockets.
    route(d, [(104, 154), (250, 154)], 1.2)
    route(d, [(104, 154), (finger_x[16], 166), (finger_x[16], gy0)], 1.1)
    rgb = paint(rgb, soft(f(traces), 0.2), NES_TRACE, 0.85)

    pads = c.layer()
    for x in finger_x:
        c.rrect(pads, x - pitch * 0.3, gy0, x + pitch * 0.3, gy1, 0.8)
    g = f(pads)
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array(NES_GOLD, np.float32) * shine[..., None]) * g[..., None]

    rgb = chip_with_legs(c, rgb, *SNES_ROM, "tb", lp, leg=3.5, seed=126)
    # A small chip and the lockout chip down the left, legs to the sides.
    rgb = chip_with_legs(c, rgb, 66, 70, 102, 90, "tb", 5.0, leg=3.0, seed=127)
    rgb = chip_with_legs(c, rgb, 66, 110, 102, 130, "tb", 5.0, leg=3.0, seed=128)
    # The capacitor, standing on its legs: a blue can seen from above.
    cap = f(c.ellipse(c.layer(), 64, 140, 78, 154))
    rgb = paint(rgb, cap, [36, 54, 120])
    rgb = paint(rgb, f(c.ellipse(c.layer(), 67, 143, 75, 151)), [70, 92, 170], 0.7)
    rgb = passive(c, rgb, 112, 74, True)
    rgb = passive(c, rgb, 112, 96, False)

    rgb = silk_text(c, rgb, rx0 + 14, ry0 - 13, "U1", 6)
    rgb = silk_text(c, rgb, 84, 64, "U3", 6)
    rgb = silk_text(c, rgb, 84, 104, "U4 CIC", 6)
    rgb = silk_text(c, rgb, 72, 160, "C1", 6)
    rgb = silk_text(c, rgb, 182, 98, "CORE", 6)
    rgb = silk_mark(c, rgb, 258, 166, year_px=8, name_px=10)
    rgb = vias(c, rgb, stubs[::2] + [(92, 150), (100, 140), (260, 132)], r=1.5)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    return rgb * region[..., None], region


# --------------------------------------------------------------------------
# Super Famicom cart (slotPlus, GKD), after the user's reference photographs
# (2026-12-13): Japan's cart, which Europe's SNES shared. A little narrower than
# the US cart, light grey, its top only a little rounded seen from the front. A
# wide label high across it; beside the label, the ribs moulded round the cart's
# sides show as short notches at its very edges. A seam either side runs from the label's ends to the foot, a
# long ribbed groove sits under the label, and a screw at each foot corner.
# Drawn standing in the middle of the US cart's canvas. No makers' names or marks.

SFC_X0, SFC_X1 = 5, 299  # 294 wide on the 304 canvas: 1.53:1, as a straight-on photograph
SFC_LABEL = (29, 10, 276, 96)  # 247 by 86: Japan's and Europe's scans are 600x209
SFC_LABEL_R = 5
SFC_GROOVE = (73, 121, 234, 133)
SFC_SEAMS = (55, 252)
SFC_SCREWS = ((26, 177), (280, 177))


def sfc_body(c):
    return f(c.rrect(c.layer(), SFC_X0, 0, SFC_X1, SNES_H, 6))


def super_famicom_cart():
    w, h = SNES_W, SNES_H
    c = Canvas(w, h)
    body = sfc_body(c)
    lx0, ly0, lx1, ly1 = SFC_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, SFC_LABEL_R)) * body
    seams = c.layer()
    for x in SFC_SEAMS:
        c.rrect(seams, x - 0.7, ly1 + 2, x + 0.7, h - 1, 0.3)
        c.rrect(seams, x - 0.7, 0, x + 0.7, 6, 0.3)
    c.rrect(seams, SFC_SEAMS[0], 5.4, SFC_SEAMS[1], 6.4, 0.3)
    # The side ribs, seen edge on down each strip beside the label.
    ribs = c.layer()
    grooves = c.layer()
    for k in range(6):
        y = 14 + k * 8.4
        for x0, x1 in ((SFC_X0 + 2, SFC_X0 + 12), (SFC_X1 - 12, SFC_X1 - 2)):
            c.rrect(ribs, x0, y, x1, y + 4.2, 1.4)
            c.rrect(grooves, x0, y + 4.2, x1, y + 6.0, 0.6)
    gx0, gy0, gx1, gy1 = SFC_GROOVE
    groove = f(c.rrect(c.layer(), gx0, gy0, gx1, gy1, 6))
    lines = c.layer()
    for k in range(4):
        y = gy0 + 2.6 + k * 2.4
        c.rrect(lines, gx0 + 6, y, gx1 - 6, y + 0.9, 0.4)
    splits = c.layer()
    for x in (gx0 + (gx1 - gx0) / 3, gx0 + 2 * (gx1 - gx0) / 3):
        c.rrect(splits, x - 0.6, gy0 + 1, x + 0.6, gy1 - 1, 0.3)
    screws = c.layer()
    heads = c.layer()
    for (sx, sy) in SFC_SCREWS:
        c.ellipse(screws, sx - 4.5, sy - 4.5, sx + 4.5, sy + 4.5)
        c.ellipse(heads, sx - 2.8, sy - 2.8, sx + 2.8, sy + 2.8)

    height = bevel(body, 4.0) * 2.4
    height -= soft(f(seams), 0.25) * 1.0
    height += soft(f(ribs), 0.4) * 1.6
    height -= soft(f(grooves), 0.3) * 1.4
    height -= soft(groove, 0.6) * 2.6
    height += soft(f(lines), 0.25) * 0.5 * groove
    height -= soft(f(splits), 0.25) * 0.6
    height -= soft(f(screws), 0.4) * 1.4
    height += soft(f(heads), 0.4) * 1.0
    height -= soft(well, 0.7) * 0.9
    occl = soft(well, 2.0) * 4 + soft(groove, 1.0) * 22 * (1 - 0.5 * f(lines))
    occl += soft(f(grooves), 0.5) * 8 + soft(f(screws), 0.8) * 10
    smooth = np.clip(groove, 0, 1)

    neutral = shade(height, body, well, seed=131, occlusion=occl, smooth=smooth)
    rgba(neutral, body).save(os.path.join(ASSETS, "sfc_neutral.png"))
    rgba(clear_from(neutral, body, 132), body).save(os.path.join(ASSETS, "sfc_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "sfc_cart.png"))
    interior(c, body, 133, [(26, 177, 7), (280, 177, 7), (40, 24, 5), (w - 40, 24, 5),
                            (w * 0.5, 30, 5)]).save(os.path.join(ASSETS, "sfc_interior.png"))
    # The same board as the US cart's: Japan's and America's boards were one design.
    insides_save("sfc")


# --------------------------------------------------------------------------
# Satellaview memory pack (slotPlus, GKD), after the user's reference photographs
# (2026-12-13): a small grey pack, at its true size on the SNES cart's canvas, standing in
# its foot. A wide head with the label across it, a raised half-round tongue under the
# label with three dimples, and a narrower body below with a screw each side and the
# connector's slit along its foot. No makers' names or marks.

PACK_W, PACK_H = 168, 160  # drawn at this size, then saved at PACK_SIZE
# Its true size beside the Super Famicom carts (its head is 0.52 of the adapter cart's
# width in the user's photographs): 154x147 on the canvas.
PACK_SIZE = (154, 147)
PACK_AT = ((SNES_W - PACK_SIZE[0]) // 2, SNES_H - PACK_SIZE[1])
PACK_HEAD = 58  # where the head's sides end and the body begins
PACK_BODY = (10, 158)  # the body's left and right
# The label, in the pack's own (drawn) coordinates. slot-ui's PACK_LABEL_* are these scaled
# to PACK_SIZE, plus PACK_AT.
PACK_LABEL = (19, 7, 149, 37)
PACK_LABEL_R = 3
PACK_TONGUE = (84, 44, 27)  # the arch under the label: centre x, top y, half width
PACK_SCREWS = ((22, 112), (146, 112))
PACK_BOARD = (14, 30, 154, 158)
# The flash chip, pack coordinates. slot-ui's PACK_ROM_* is its marking, on the canvas.
PACK_FLASH = (30, 38, 138, 68)
# The core picker's sockets' top left corners, on the canvas, as slot-ui's PACK_SOCKET_*.
PACK_SOCKETS = ((86, 112), (154, 112))


def pack_save(img, name):
    k = OUT if name.endswith(("_neutral.png", "_clear.png")) else 1
    canvas = Image.new("RGBA", (SNES_W * k, SNES_H * k), (0, 0, 0, 0))
    canvas.paste(img.resize((PACK_SIZE[0] * k, PACK_SIZE[1] * k), Image.LANCZOS), (PACK_AT[0] * k, PACK_AT[1] * k))
    canvas.save(os.path.join(ASSETS, name))


def pack_head(c):
    """The wide head, its lower edge bowing down a little under the half-round."""
    tx, _, tr = PACK_TONGUE
    head = c.rrect(c.layer(), 0, 0, PACK_W, PACK_HEAD + 6, 6)
    c.ellipse(head, tx - tr - 6, PACK_HEAD - 4, tx + tr + 6, PACK_HEAD + 6 + 6)
    return f(head)


def pack_body(c):
    bx0, bx1 = PACK_BODY
    body = c.rrect(c.layer(), bx0, PACK_HEAD - 6, bx1, PACK_H, 3)
    return np.clip(pack_head(c) + f(body), 0, 1)


def memory_pack():
    w, h = PACK_W, PACK_H
    c = Canvas(w, h)
    body = pack_body(c)
    head = pack_head(c)
    lx0, ly0, lx1, ly1 = PACK_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, PACK_LABEL_R))
    # The half-round: a shallow arch standing on the head's lower edge, three dimples in it.
    tx, ty, tr = PACK_TONGUE
    base = PACK_HEAD + 8
    arch = f(c.ellipse(c.layer(), tx - tr, ty, tx + tr, base + (base - ty)))
    arch *= f(c.rrect(c.layer(), tx - tr - 2, ty - 2, tx + tr + 2, base, 0))
    rim_in = f(c.ellipse(c.layer(), tx - tr + 2.5, ty + 2.5, tx + tr - 2.5, base + (base - ty) - 2.5))
    dimples = c.layer()
    for dx in (-7, 0, 7):
        y = ty + 11 + abs(dx) * 0.12
        c.ellipse(dimples, tx + dx - 1.4, y - 1.4, tx + dx + 1.4, y + 1.4)
    bx0, bx1 = PACK_BODY
    slit = f(c.rrect(c.layer(), bx0 + 6, h - 5, bx1 - 6, h - 1.5, 0.6))
    screws = c.layer()
    heads = c.layer()
    for (sx, sy) in PACK_SCREWS:
        c.ellipse(screws, sx - 5, sy - 5, sx + 5, sy + 5)
        c.ellipse(heads, sx - 3.2, sy - 3.2, sx + 3.2, sy + 3.2)
    # The head stands proud of the body; its lower edge throws a shadow down it.
    below = np.clip(f(c.rrect(c.layer(), bx0, PACK_HEAD - 6, bx1, h, 3)) - head, 0, 1)
    ys = np.mgrid[0:c.H, 0:c.W][0] / S
    under = below * np.clip(1 - (ys - PACK_HEAD - 4) / 10, 0, 1)

    height = bevel(body, 3.0) * 2.0 + bevel(head, 3.5) * 2.0
    height -= soft(arch, 0.6) * 0.9
    height += soft(rim_in, 0.6) * 0.3 * arch
    height -= soft(f(dimples), 0.3) * 1.0
    height -= soft(well, 0.6) * 0.8
    height -= soft(f(screws), 0.4) * 1.4
    height += soft(f(heads), 0.4) * 1.0
    height -= soft(slit, 0.3) * 2.0
    occl = soft(well, 2.0) * 4 + soft(under, 1.0) * 34 + soft(f(screws), 0.8) * 10
    occl += soft(slit, 0.4) * 60 + soft(f(dimples), 0.4) * 10 + soft(arch, 1.2) * 4
    smooth = np.clip(slit, 0, 1)

    neutral = shade(height, body, well, seed=141, occlusion=occl, smooth=smooth)
    pack_save(rgba(neutral, body), "pack_neutral.png")
    pack_save(rgba(clear_from(neutral, body, 142), body), "pack_clear.png")
    pack_save(rgba(np.full_like(body, 255.0) * body, body), "pack_cart.png")
    pack_save(interior(c, body, 143, [(22, 112, 6), (146, 112, 6), (26, 26, 4), (w - 26, 26, 4)]),
              "pack_interior.png")
    pack_board(c)


def pack_board(c=None):
    """What a clear pack shows: a small green board, the flash chip across its top (where
    slot-ui writes the game's name), room under it for the core picker's two sockets
    (`PACK_SOCKETS`), and the connector's gold fingers along its foot."""
    c = c or Canvas(PACK_W, PACK_H)
    body = pack_body(c)
    x0, y0, x1, y1 = PACK_BOARD
    region = f(c.rrect(c.layer(), x0, y0, x1, y1, 2)) * body
    rgb = np.ones((c.H, c.W, 3), np.float32) * GREEN
    rgb += grain((c.H, c.W), 144, 2.0)[..., None]
    alpha = region.copy()
    cx0, cy0, cx1, cy1 = PACK_FLASH
    rgb = chip_with_legs(c, rgb, cx0, cy0, cx1, cy1, "lr", 4.0, seed=145)
    rgb, alpha = fingers(c, x0 + 6, x1 - 6, y1 - 12, y1 - 1, 31, rgb, alpha)
    rgb = vias(c, rgb, [(28, 130), (48, 134), (84, 130), (120, 134), (140, 130)])
    pack_save(rgba_colour(rgb * alpha[..., None], alpha), "pack_board.png")



# --------------------------------------------------------------------------
# The Satellaview adapter cart (slotPlus, GKD), after the user's photographs of the BS-X
# cart (2026-12-13): a Super Famicom cart drawn taller (294, square to its width), with a
# recess across its top where the memory pack's head seats and the dark slot the pack goes
# down into. Side ribs at its upper corners, four screws, a big label (slotPlus's own,
# `bsx_label.png` from satellaview_labels.py) across its middle, and below it a ledge and a
# sunk window with a tab. It is only ever drawn whole, coloured and labelled, docking the
# pack and going into the slot: `bsx_adapter.png`. No makers' names or marks.

BSX_W, BSX_H = SNES_W, 294
BSX_X0, BSX_X1 = SFC_X0, SFC_X1
BSX_LABEL = (28, 96, 274, 183)
BSX_SEAMS = (51, 253)
BSX_SCREWS = ((21, 87), (283, 87), (20, 277), (284, 277))
BSX_WINDOW = (71, 213, 233, BSX_H + 4)
BSX_TAB = (126, 217, 180, 268)
BSX_SHELL = (0x84, 0x86, 0x8b)


def bsx_recess(c, grow=0.0):
    """Where the pack's head seats: its outline when it stands at the top, a little over."""
    sx, sy = PACK_SIZE[0] / PACK_W, PACK_SIZE[1] / PACK_H
    x0 = (SNES_W - PACK_SIZE[0]) / 2
    tx, _, tr = PACK_TONGUE
    m = c.layer()
    c.rrect(m, x0 - grow, -6, x0 + PACK_SIZE[0] + grow, (PACK_HEAD + 6) * sy + grow, 5)
    c.ellipse(m, x0 + (tx - tr - 6) * sx - grow, (PACK_HEAD - 4) * sy,
              x0 + (tx + tr + 6) * sx + grow, (PACK_HEAD + 12) * sy + grow)
    return f(m)


def overlay(base, colour):
    """Photoshop's Overlay, as slot-ui tints a neutral shell: 128 grey leaves the colour."""
    b = base[..., None] / 255.0
    c = np.asarray(colour, np.float32)[None, None, :] / 255.0
    out = np.where(b < 0.5, 2 * b * c, 1 - 2 * (1 - b) * (1 - c))
    return out * 255.0


def bsx_adapter():
    w, h = BSX_W, BSX_H
    c = Canvas(w, h)
    body = f(c.rrect(c.layer(), BSX_X0, 0, BSX_X1, h, 6))
    recess = bsx_recess(c, 1.0) * body
    lx0, ly0, lx1, ly1 = BSX_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, 4))
    # The slot the pack goes down into, at the back of the recess.
    px0 = (SNES_W - PACK_SIZE[0]) / 2
    bx0, bx1 = px0 + PACK_BODY[0] * PACK_SIZE[0] / PACK_W, px0 + PACK_BODY[1] * PACK_SIZE[0] / PACK_W
    slot = c.layer()
    c.rrect(slot, bx0 + 2, 30, bx1 - 2, 46, 5)
    c.ellipse(slot, bx0 + 2, 30, bx1 - 2, 58)  # its foot curves, as the pack's does
    slot = f(slot) * recess
    seams = c.layer()
    for x in BSX_SEAMS:
        c.rrect(seams, x - 0.7, 0, x + 0.7, ly0 - 2, 0.3)
        c.rrect(seams, x - 0.7, ly1 + 2, x + 0.7, h, 0.3)
    c.rrect(seams, BSX_SEAMS[0], ly1 + 8, BSX_SEAMS[1], ly1 + 9.2, 0.3)  # the ledge
    steps = c.layer()
    for x0, x1 in ((BSX_SEAMS[0], px0 - 1), (px0 + PACK_SIZE[0] + 1, BSX_SEAMS[1])):
        c.rrect(steps, x0, -2, x1, 2.5, 0.5)
    ribs = c.layer()
    grooves = c.layer()
    for k in range(7):
        y = 18 + k * 7.0
        for x0, x1 in ((BSX_X0 + 2, BSX_X0 + 11), (BSX_X1 - 11, BSX_X1 - 2)):
            c.rrect(ribs, x0, y, x1, y + 3.6, 1.2)
            c.rrect(grooves, x0, y + 3.6, x1, y + 5.2, 0.5)
    wx0, wy0, wx1, wy1 = BSX_WINDOW
    window = f(c.rrect(c.layer(), wx0, wy0, wx1, wy1, 4))
    tx0, ty0, tx1, ty1 = BSX_TAB
    tab = f(c.rrect(c.layer(), tx0, ty0, tx1, ty1, 3))
    screws = c.layer()
    heads = c.layer()
    for (sx, sy) in BSX_SCREWS:
        c.ellipse(screws, sx - 4.5, sy - 4.5, sx + 4.5, sy + 4.5)
        c.ellipse(heads, sx - 2.8, sy - 2.8, sx + 2.8, sy + 2.8)
    ys = np.mgrid[0:c.H, 0:c.W][0] / S

    height = bevel(body, 4.0) * 2.4
    height -= soft(recess, 0.8) * 3.0
    height -= soft(f(seams), 0.25) * 1.0
    height -= soft(f(steps), 0.4) * 0.8
    height += soft(f(ribs), 0.4) * 1.4
    height -= soft(f(grooves), 0.3) * 1.2
    height -= soft(window, 0.6) * 1.6
    height += soft(tab, 0.6) * 1.2 * window
    height -= soft(f(screws), 0.4) * 1.4
    height += soft(f(heads), 0.4) * 1.0
    height -= soft(well, 0.7) * 0.9
    # The recess's back wall in shadow, deepest at the top; the slot near black.
    occl = soft(recess, 1.5) * (26 - np.clip(ys, 0, 60) * 0.2) + soft(slot, 0.8) * 70
    occl += soft(well, 2.0) * 4 + soft(window, 1.2) * 10 * (1 - tab) + soft(f(grooves), 0.5) * 8
    occl += soft(f(screws), 0.8) * 30 - soft(f(heads), 0.4) * 8
    smooth = np.clip(recess, 0, 1)
    neutral = shade(height, body, well, seed=151, occlusion=occl, smooth=smooth)

    rgb = overlay(neutral, BSX_SHELL)
    label = Image.open(os.path.join(ASSETS, "bsx_label.png")).convert("RGBA")
    lw, lh = lx1 - lx0, ly1 - ly0
    big = np.asarray(label.resize((lw * S, lh * S), Image.LANCZOS), np.float32)
    lab = np.zeros((c.H, c.W, 4), np.float32)
    lab[ly0 * S:ly1 * S, lx0 * S:lx1 * S] = big
    a = (lab[..., 3] / 255.0) * well
    rgb = rgb * (1 - a[..., None]) + lab[..., :3] * a[..., None]
    rgba_colour(rgb, body).save(os.path.join(ASSETS, "bsx_adapter.png"))

# --------------------------------------------------------------------------
# N64 Game Pak (slotPlus, GKD), after the user's reference photographs (2026-12-14):
# one cart for Japan, America and Europe. Seen from the front: an arched top, a raised
# middle plate with a tall label in a rounded well, a wing either side behind a seam, and
# at each wing's foot a stepped-in corner with its recess. Grey, with some games in their
# own colours. No makers' names or marks.

N64_W, N64_H = 304, 196  # 116 x 75 mm at the NES pak's scale; the cart is 298 wide on it
N64_X0, N64_X1 = 3, 301
N64_SAG = 20  # how far the one even arch drops from the middle to the outer corners
N64_PLATE = (70, 234)  # the raised middle's left and right, the seams
# The label, as slot-ui's N64_LABEL_*: 140 by 161, the shape of the label scans (522x600).
# Its corners are rounded more than a scan's, so the grey a scan shows outside its own
# rounded corners is cut away.
N64_LABEL = (82, 18, 222, 179)
N64_LABEL_R = 9
N64_FOOT = 152  # where each wing's foot recess begins


def n64_arch(x):
    t = (x - N64_W / 2) / ((N64_X1 - N64_X0) / 2)
    return N64_SAG * t * t


def n64_outline(c, x0, x1, drop=0.0, bottom=None):
    """The shape between x0 and x1 under the arch: straight sides, a flat bottom."""
    pts = [(x, n64_arch(x) + drop) for x in np.linspace(x0, x1, 80)]
    b = N64_H if bottom is None else bottom
    pts += [(x1, b), (x0, b)]
    return f(c.poly(c.layer(), pts))


def n64_body(c):
    body = n64_outline(c, N64_X0, N64_X1)
    # The outer corners are well rounded, top and foot.
    round_ = (ndimage.gaussian_filter(body, 3.6 * S) > 0.5).astype(np.float32)
    return np.minimum(body, round_)


def n64_indent(c):
    """The recess the label lies in: the label's own outline (slot-ui's `label_arch` and
    `label_corner`: a top that falls 7 from its middle to its sides, corners of 10), a pixel
    and a half larger all round (the user, 2026-12-19)."""
    lx0, ly0, lx1, ly1 = N64_LABEL
    grow, arch, r = 1.5, 7.0, 10.0
    mid, half = (lx0 + lx1) / 2, (lx1 - lx0) / 2
    pts = [(x, ly0 - grow + arch * ((x - mid) / half) ** 2)
           for x in np.linspace(lx0 - grow, lx1 + grow, 80)]
    pts += [(lx1 + grow, ly1 + grow), (lx0 - grow, ly1 + grow)]
    raw = f(c.poly(c.layer(), pts))
    # Round the corners: where a disc of the corner's radius fits inside.
    inside = ndimage.distance_transform_edt(raw > 0.5) / S
    core = ndimage.distance_transform_edt(inside < r + grow) / S
    return ((core <= r + grow) & (raw > 0.5)).astype(np.float32)


def n64_cart():
    w, h = N64_W, N64_H
    c = Canvas(w, h)
    body = n64_body(c)
    px0, px1 = N64_PLATE
    plate = n64_outline(c, px0, px1) * body
    lx0, ly0, lx1, ly1 = N64_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, N64_LABEL_R)) * body
    indent = n64_indent(c) * body

    # The seams between the plate and the wings, top to bottom.
    seams = c.layer()
    for x in (px0, px1):
        c.rrect(seams, x - 0.8, 0, x + 0.8, h, 0.4)
    # Each wing's foot: a shallow recess in the outer corner, inside the straight side.
    recess = c.layer()
    c.rrect(recess, N64_X0 + 3, N64_FOOT, N64_X0 + 20, h + 6, 4)
    c.rrect(recess, N64_X1 - 20, N64_FOOT, N64_X1 - 3, h + 6, 4)
    # The wings' faces lean back a little toward their outer edges.
    xs = np.linspace(0, w, c.W)[None, :]
    lean = np.clip(np.where(xs < px0, (px0 - xs) / (px0 - N64_X0), (xs - px1) / (N64_X1 - px1)), 0, 1)
    lean = np.where((xs > px0) & (xs < px1), 0, lean)

    height = bevel(body, 3.5) * 2.4
    height += soft(plate, 0.8) * 1.4
    height -= lean * 1.6 * body
    height -= soft(f(seams), 0.3) * 1.6
    height -= soft(f(recess), 0.6) * 1.0 * body
    height -= soft(indent, 0.7) * 1.5
    occl = soft(indent, 2.0) * 4 + soft(f(seams), 0.8) * 8 + soft(f(recess), 1.2) * 4 * body

    # The whole indent is the flat floor the label lies on.
    neutral = shade(height, body, indent, seed=141, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "n64_neutral.png"))
    rgba(clear_from(neutral, body, 142), body).save(os.path.join(ASSETS, "n64_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "n64_cart.png"))
    # The back half's inside: two screw posts under the arch, clip posts by the sides.
    interior(c, body, 143, [(100, 34, 7), (204, 34, 7), (22, 60, 5), (w - 22, 60, 5),
                            (w * 0.5, 24, 5)]).save(os.path.join(ASSETS, "n64_interior.png"))
    n64_board(c)


def n64_board(c=None):
    """The board and the shell's inside, as insides.py draws them (2026-12-15)."""
    insides_save("n64")


# The N64 board, after the user's photograph of one opened: a green board across the lower
# part of the shell, its contacts along the foot on a narrower tab; the program ROM, wide,
# across the middle (the game's name goes on it), the lockout chip at the top left, a
# capacitor and a few resistors. One core, so no sockets.
N64_BOARD = (26, 72, 278, 196)
N64_FINGER = (58, 246)
N64_SHOULDER_Y = 172
N64_ROM = (116, 118, 248, 146)
N64_CIC = (52, 82, 96, 100)


def n64_pcb(c):
    rng = np.random.default_rng(144)
    x0, y0, x1, y1 = N64_BOARD
    fx0, fx1 = N64_FINGER
    outline = c.layer()
    c.rrect(outline, x0, y0, x1, N64_SHOULDER_Y + 6, 3)
    c.rrect(outline, fx0, N64_SHOULDER_Y - 4, fx1, y1, 2)
    region = f(outline)

    rgb = np.ones((c.H, c.W, 3), np.float32) * NES_GREEN
    blotch = ndimage.gaussian_filter(rng.normal(0, 1, (c.H // 8 + 1, c.W // 8 + 1)), 2.4)
    blotch = np.kron(blotch / max(blotch.std(), 1e-6), np.ones((8, 8)))[: c.H, : c.W]
    rgb += (blotch * 5.0)[..., None].astype(np.float32)
    rgb += grain((c.H, c.W), 145, 3.5)[..., None]

    count = 50
    pitch = (fx1 - fx0 - 12) / count
    finger_x = [fx0 + 6 + pitch * (k + 0.5) for k in range(count)]
    gy0, gy1 = 178, 194

    traces = c.layer()
    d = ImageDraw.Draw(traces)
    legs = 18
    rx0, ry0, rx1, ry1 = N64_ROM
    lp = (rx1 - rx0) / legs
    stubs = []
    for i in range(legs):
        lx = rx0 + lp * (i + 0.7)
        k = int(np.clip(count - 2 - (legs - 1 - i) * 2, 0, count - 1))
        route(d, [(lx, ry1 + 3), (lx, ry1 + 8), (finger_x[k], 166), (finger_x[k], gy0)], 0.9)
        vy = ry0 - 6 - (i % 3) * 3
        route(d, [(lx, ry0 - 3), (lx, vy)], 0.9)
        stubs.append((lx, vy - 2))
    cx0, cy0, cx1, cy1 = N64_CIC
    for n in range(6):
        ly = cy1 + 3
        lx = cx0 + 4 + n * 7
        route(d, [(lx, ly), (lx, 112 + n * 2), (finger_x[2 + n * 2], 160), (finger_x[2 + n * 2], gy0)], 0.9)
    route(d, [(40, 160), (270, 160)], 1.2)
    rgb = paint(rgb, soft(f(traces), 0.2), NES_TRACE, 0.85)

    pads = c.layer()
    for x in finger_x:
        c.rrect(pads, x - pitch * 0.3, gy0, x + pitch * 0.3, gy1, 0.8)
    g = f(pads)
    shine = np.linspace(1.06, 0.88, c.H)[:, None]
    rgb = rgb * (1 - g[..., None]) + (np.array(NES_GOLD, np.float32) * shine[..., None]) * g[..., None]

    rgb = chip_with_legs(c, rgb, *N64_ROM, "tb", lp, leg=3.5, seed=146)
    rgb = chip_with_legs(c, rgb, *N64_CIC, "tb", 5.0, leg=3.0, seed=147)
    cap = f(c.ellipse(c.layer(), 64, 122, 80, 138))
    rgb = paint(rgb, cap, [28, 28, 34])
    rgb = paint(rgb, f(c.ellipse(c.layer(), 67, 125, 77, 135)), [70, 72, 84], 0.7)
    rgb = passive(c, rgb, 104, 96, False)
    rgb = passive(c, rgb, 90, 150, False)
    rgb = passive(c, rgb, 252, 104, True)

    rgb = silk_text(c, rgb, rx0 + 14, ry0 - 13, "U1", 6)
    rgb = silk_text(c, rgb, cx0 + 8, cy0 - 7, "U2 CIC", 6)
    rgb = silk_text(c, rgb, 72, 146, "C5", 6)
    rgb = silk_mark(c, rgb, 270, 84, year_px=8, name_px=10)
    rgb = vias(c, rgb, stubs[::2] + [(44, 150), (108, 110), (262, 150)], r=1.5)

    dist = ndimage.distance_transform_edt(region > 0.5) / S
    rgb = rgb * (1 - 0.35 * np.clip(1.6 - dist, 0, 1))[..., None]
    return rgb * region[..., None], region


# --------------------------------------------------------------------------
# Master System cartridge (slotPlus, GKD), after the user's reference photographs
# (2026-12-15): a square-cornered black box, 107 mm by 70 at the NES pak's scale. The
# label is a strip along the top edge; under it three ridges run from side to side; the
# rest of the front is plain, set in a little from the head's sides. The contacts are
# inside the open foot, so there is no decal. No makers' names or marks.

SMS_W, SMS_H = 272, 178
# The label, as slot-ui's SMS_LABEL_*: x0, y0, x1, y1. 256 by 37, the shape of the art
# set's scans (600x87, 25 of a sample of 32).
SMS_LABEL = (8, 4, 264, 41)
SMS_LABEL_R = 1
SMS_HEAD_Y = 62  # the head (label and ridges) ends here
SMS_HEAD_OUT = 3  # how far the head stands out past the body's sides
SMS_RIDGES = (46.5, 51.5, 56.5)  # the grooves between the ridges


def sms_body(c):
    w, h = SMS_W, SMS_H
    head = c.poly(c.layer(), [(2, 0), (w - 2, 0), (w, 2), (w, SMS_HEAD_Y), (0, SMS_HEAD_Y), (0, 2)])
    lower = c.rrect(c.layer(), SMS_HEAD_OUT, SMS_HEAD_Y - 4, w - SMS_HEAD_OUT, h, 2)
    return np.maximum(f(head), f(lower))


def master_system_cart():
    w, h = SMS_W, SMS_H
    c = Canvas(w, h)
    body = sms_body(c)
    lx0, ly0, lx1, ly1 = SMS_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, SMS_LABEL_R)) * body
    grooves = c.layer()
    for y in SMS_RIDGES:
        c.rrect(grooves, 0, y - 1.3, w, y + 1.3, 0.4)
    # The plain front sits a little lower than the head, and leans back to the foot.
    lower = f(c.rrect(c.layer(), 0, SMS_HEAD_Y, w, h + 4, 0))
    ys = np.linspace(0, h, c.H)[:, None]
    lean = np.clip((ys - SMS_HEAD_Y) / (h - SMS_HEAD_Y), 0, 1)
    # The lip along the foot, where the shell opens onto the contacts.
    lip = f(c.rrect(c.layer(), SMS_HEAD_OUT, h - 5, w - SMS_HEAD_OUT, h - 3.6, 0.4))

    height = bevel(body, 3.0) * 2.2
    height -= soft(well, 0.6) * 0.9
    height -= soft(f(grooves), 0.3) * 2.6
    height -= soft(lower, 0.7) * 1.3
    height -= lean * 0.5 * body
    height -= soft(lip, 0.3) * 0.9
    occl = soft(well, 2.0) * 4 + soft(f(grooves), 0.6) * 14 + soft(lip, 0.6) * 4

    neutral = shade(height, body, well, seed=161, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "sms_neutral.png"))
    rgba(clear_from(neutral, body, 162), body).save(os.path.join(ASSETS, "sms_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "sms_cart.png"))
    sms_board(c)


def sms_board(c=None):
    """The board and the shell's inside, as insides.py draws them."""
    insides_save("sms")


# The Master System board, after the user's photograph of one opened: a plain rectangle
# across the lower part of the shell, a post through a hole in each top corner, and one
# row of contacts along the whole foot. Ours shows the parts' side: the program ROM across
# the top (the game's name goes on it) and slotPlus's two core sockets under it, PicoDrive
# and Gearsystem (`SMS_SEATS` in slot-ui).
SMS_BOARD = (30, 42, 242, 178)
SMS_ROM = (76, 60, 196, 84)
SMS_HOLES = ((44, 60), (228, 60))
# The two sockets' top left corners, in the board's own pixels, as SMS_SOCKET_* in slot-ui.
SMS_SOCKETS = ((66, 94), (142, 94))


# --------------------------------------------------------------------------
# Genesis / Mega Drive cartridge (slotPlus, GKD), after the user's reference photographs
# (2026-12-15): a black shell, 108 mm by 68 at the NES pak's scale, its top corners well
# rounded and its two ends curving back like the side of a barrel. The big label fills the
# flat middle and runs over the top edge; a small dimple sits high on the right end. The
# contacts are inside the open foot, so there is no decal. One shape for every region (the
# taller cart a few games came in is to come). No makers' names or marks.

MD_W, MD_H = 274, 172
# The label, as slot-ui's MD_LABEL_*: x0, y0, x1, y1. 202 by 158, the shape of the art
# set's scans (600x469, the user's sample).
MD_LABEL = (36, 0, 238, 158)
MD_LABEL_R = 5
MD_ENDS = (36, 238)  # the flat middle's left and right; the curved ends lie outside


def md_body(c):
    w, h = MD_W, MD_H
    top = c.rrect(c.layer(), 0, 0, w, h - 12, 13)
    foot = c.rrect(c.layer(), 0, 30, w, h, 4)
    return np.maximum(f(top), f(foot))


def genesis_cart():
    w, h = MD_W, MD_H
    c = Canvas(w, h)
    body = md_body(c)
    lx0, ly0, lx1, ly1 = MD_LABEL
    # The label's recess: square where it runs over the top edge, rounded at its foot.
    well = np.maximum(f(c.rrect(c.layer(), lx0, ly0 - 8, lx1, ly1, MD_LABEL_R)),
                      f(c.rrect(c.layer(), lx0, ly0 - 8, lx1, ly0 + 12, 0))) * body
    ex0, ex1 = MD_ENDS
    # The ends curve back toward the sides, as a barrel's.
    xs = np.linspace(0, w, c.W)[None, :]
    t = np.clip(np.where(xs < ex0, (ex0 - xs) / ex0, (xs - ex1) / (w - ex1)), 0, 1)
    curve = (t ** 2) * body
    # The front rolls over a little at the top edge and at the foot.
    ys = np.linspace(0, h, c.H)[:, None]
    roll = np.clip((6 - ys) / 6, 0, 1) ** 2 + 0.6 * np.clip((ys - (h - 8)) / 8, 0, 1) ** 2
    dimple = f(c.ellipse(c.layer(), w - 15.5, 12.5, w - 11.5, 16.5))
    # The seam where the two halves meet, along the foot.
    seam = f(c.rrect(c.layer(), 6, h - 4.6, w - 6, h - 3.4, 0.4))

    height = bevel(body, 3.5) * 2.4
    height -= curve * 3.4
    height -= roll * 1.2 * body
    height -= soft(well, 0.7) * 1.0
    height -= soft(dimple, 0.4) * 1.6
    height -= soft(seam, 0.3) * 0.8
    occl = soft(well, 2.0) * 4 + soft(dimple, 0.6) * 12 + soft(seam, 0.6) * 4 + curve * 10
    # The streak of light each curved end carries down its length, as in the photographs.
    streak = np.exp(-((t - 0.42) / 0.16) ** 2) * (t > 0.02) * body
    occl -= streak * 16

    neutral = shade(height, body, well, seed=171, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "md_neutral.png"))
    rgba(clear_from(neutral, body, 172), body).save(os.path.join(ASSETS, "md_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "md_cart.png"))
    md_board(c)


def md_board(c=None):
    """The board and the shell's inside, as insides.py draws them."""
    insides_save("md")


# The Genesis board, after the user's photograph of one opened: a plain rectangle across
# the lower part of the shell, two holes at each end (the shell's posts through the upper
# pair), one long program ROM across it (the game's name goes on it), a capacitor in each
# lower corner, and a row of contacts along the foot. One core, so no sockets.
MD_BOARD = (30, 80, 244, 172)
MD_ROM = (62, 102, 212, 126)
MD_POSTS = ((44, 102), (230, 102))
MD_HOLES = ((44, 130), (230, 130))


# --------------------------------------------------------------------------
# Japan's Mega Drive cartridge (slotPlus, GKD), after the user's reference photographs
# (2026-12-15), on the Genesis cart's canvas: a black body with rounded top corners and a
# square foot, and a narrow ear down each side, shorter than the body, round at its ends,
# ribbed for the fingers and notched low down. The label fills the front and runs over the
# top edge. The board is the Genesis cart's (the user). No makers' names or marks.

# The label, as slot-ui's MDJ_LABEL_*: x0, y0, x1, y1. 204 by 153, the shape of the art
# set's scans (600x450, the user's sample).
MDJ_LABEL = (35, 0, 239, 153)
MDJ_LABEL_R = 5
MDJ_EAR = 15  # how wide each ear is
MDJ_EAR_Y = (9, 150)  # the ears' top and bottom
MDJ_NOTCH_Y = (108, 118)
MDJ_RIBS = ((30, 102), (124, 144))  # the two ribbed runs on each ear


def mdj_body(c):
    w, h = MD_W, MD_H
    e = MDJ_EAR
    top = c.rrect(c.layer(), e - 2, 0, w - e + 2, h - 12, 9)
    foot = c.rrect(c.layer(), e - 2, 30, w - e + 2, h, 2)
    body = np.maximum(f(top), f(foot))
    ears = c.layer()
    y0, y1 = MDJ_EAR_Y
    c.rrect(ears, 0, y0, e + 6, y1, 7)
    c.rrect(ears, w - e - 6, y0, w, y1, 7)
    notch = c.layer()
    n0, n1 = MDJ_NOTCH_Y
    c.rrect(notch, -2, n0, 5, n1, 1.5)
    c.rrect(notch, w - 5, n0, w + 2, n1, 1.5)
    return np.clip(np.maximum(body, f(ears)) - f(notch) * (1 - body), 0, 1)


def mega_drive_cart():
    w, h = MD_W, MD_H
    c = Canvas(w, h)
    body = mdj_body(c)
    e = MDJ_EAR
    lx0, ly0, lx1, ly1 = MDJ_LABEL
    well = np.maximum(f(c.rrect(c.layer(), lx0, ly0 - 8, lx1, ly1, MDJ_LABEL_R)),
                      f(c.rrect(c.layer(), lx0, ly0 - 8, lx1, ly0 + 12, 0))) * body
    xs = np.linspace(0, w, c.W)[None, :]
    # The ears sit lower than the body and round off to the sides.
    ear = np.clip(np.where(xs < w / 2, (e - 2 - xs) / 2.0, (xs - (w - e + 2)) / 2.0), 0, 1) * body
    t = np.clip(np.where(xs < w / 2, (e - xs) / e, (xs - (w - e)) / e), 0, 1)
    # The body's shoulders slope from the label's edge down to the ears.
    slope = np.clip(np.where(xs < w / 2, (lx0 - 2 - xs) / (lx0 - e), (xs - lx1 - 2) / (w - e - lx1)), 0, 1)
    slope = slope * (1 - ear) * body
    ribs = c.layer()
    for (r0, r1) in MDJ_RIBS:
        y = r0
        while y < r1:
            c.rrect(ribs, 0, y, e - 4, y + 1.6, 0.5)
            c.rrect(ribs, w - e + 4, y, w, y + 1.6, 0.5)
            y += 4.0
    ys = np.linspace(0, h, c.H)[:, None]
    roll = np.clip((6 - ys) / 6, 0, 1) ** 2
    seam = f(c.rrect(c.layer(), e + 4, h - 4.6, w - e - 4, h - 3.4, 0.4))

    height = bevel(body, 3.0) * 2.2
    height -= ear * 1.6
    height -= (t ** 2) * 2.4 * ear
    height -= slope * 1.0
    height -= roll * 1.0 * body
    height -= soft(f(ribs), 0.3) * 1.8 * ear
    height -= soft(well, 0.7) * 1.0
    height -= soft(seam, 0.3) * 0.8
    occl = soft(well, 2.0) * 4 + soft(f(ribs), 0.5) * 12 * ear + soft(seam, 0.6) * 4 + ear * 5
    # The gloss down each ear, as in the photographs.
    occl -= np.exp(-((t - 0.5) / 0.2) ** 2) * ear * 12

    neutral = shade(height, body, well, seed=181, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "mdj_neutral.png"))
    rgba(clear_from(neutral, body, 182), body).save(os.path.join(ASSETS, "mdj_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "mdj_cart.png"))
    mdj_board(c)


def mdj_board(c=None):
    """The Genesis board in the Mega Drive shell's inside, as insides.py draws them."""
    insides_save("mdj")


# --------------------------------------------------------------------------
# 32X cartridge (slotPlus, GKD), after the user's reference photographs (2026-12-15), on
# the Genesis cart's canvas: rounder than the Genesis cart, narrower across its rounded top
# and flaring out to its sides; a raised plate in the middle carries the label, which has
# well rounded corners and stops short of every edge; a crease runs out from each of the
# plate's lower corners, and seven short ticks are pressed in along the foot. No makers'
# names or marks.

# The label, as slot-ui's X32_LABEL_*: x0, y0, x1, y1. 186 by 110, the shape of the art
# set's scans (600x354, the user's sample).
X32_LABEL = (44, 16, 230, 126)
X32_LABEL_R = 9
X32_PLATE = (30, 244, 136)  # the raised plate's left, right and bottom


def x32_body(c):
    w, h = MD_W, MD_H
    raw = f(c.poly(c.layer(), [(16, 0), (w - 16, 0), (w - 7, 10), (w, 64), (w, h), (0, h),
                               (0, 64), (7, 10)]))
    pad = int(8 * S)
    big = np.pad(raw, pad)
    round_ = (ndimage.gaussian_filter(big, 3.0 * S) > 0.5).astype(np.float32)
    return round_[pad:-pad, pad:-pad]


def sega_32x_cart():
    w, h = MD_W, MD_H
    c = Canvas(w, h)
    body = x32_body(c)
    lx0, ly0, lx1, ly1 = X32_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, X32_LABEL_R)) * body
    px0, px1, py1 = X32_PLATE
    plate = f(c.rrect(c.layer(), px0, -12, px1, py1, 12)) * body
    xs = np.linspace(0, w, c.W)[None, :]
    ys = np.linspace(0, h, c.H)[:, None]
    # The wings fall away from the plate to the sides, and the front rolls over at the top.
    lean = np.clip(np.where(xs < w / 2, (px0 - xs) / px0, (xs - px1) / (w - px1)), 0, 1)
    roll = np.clip((8 - ys) / 8, 0, 1) ** 2
    creases = c.layer()
    d = ImageDraw.Draw(creases)
    for (a, b) in (((px0 + 6, py1 - 2), (0, py1 + 16)), ((px1 - 6, py1 - 2), (w, py1 + 16))):
        d.line([(a[0] * S, a[1] * S), (b[0] * S, b[1] * S)], fill=255, width=int(1.4 * S))
    ticks = c.layer()
    for k in range(7):
        x = 62 + k * 25
        c.rrect(ticks, x - 0.9, 151, x + 0.9, 161, 0.6)

    height = bevel(body, 4.0) * 2.6
    height += soft(plate, 1.2) * 1.5
    height -= (lean ** 1.5) * 2.6 * body
    height -= roll * 1.2 * body
    height -= soft(f(creases), 0.4) * 0.9 * (1 - plate)
    height -= soft(f(ticks), 0.3) * 1.6
    height -= soft(well, 0.7) * 1.0
    occl = soft(well, 2.0) * 4 + soft(f(ticks), 0.5) * 12 + soft(f(creases), 0.6) * 4 * (1 - plate)
    occl += (lean ** 1.5) * 6 * body

    neutral = shade(height, body, well, seed=191, occlusion=occl)
    rgba(neutral, body).save(os.path.join(ASSETS, "x32_neutral.png"))
    rgba(clear_from(neutral, body, 192), body).save(os.path.join(ASSETS, "x32_clear.png"))
    rgba(np.full_like(body, 255.0) * body, body).save(os.path.join(ASSETS, "x32_cart.png"))
    x32_board(c)


def x32_board(c=None):
    """The board and the shell's inside, as insides.py draws them."""
    insides_save("x32")


# The 32X board, after the user's photograph of one opened: a wide board over most of the
# shell, notched in near its foot, a hole at each side where the shell's screw posts come
# through, one long program ROM right of the middle (the game's name goes on it), a blue
# capacitor standing at its left and a small one at its right, clusters of vias in the top
# corners, and contacts along the foot. One core, so no sockets.
X32_BOARD = (22, 52, 252, 172)
X32_FOOT = (38, 236)  # the contacts' tab, its left and right
X32_NOTCH_Y = 144
X32_ROM = (84, 104, 214, 128)
X32_POSTS = ((40, 96), (234, 96))


# --------------------------------------------------------------------------
# The 32X itself (slotPlus, GKD), the unit a 32X cart goes into, as the Satellaview's
# adapter cart is drawn for a memory pack; after the user's reference photographs
# (2026-12-15). Seen from the front: a wide black lozenge of a head, half as wide again as
# a cart; the raised cart slot along its top; a line sweeping across it, high at the ends
# and low in the middle, glossy above and matte below; a glossy shield of a plaque in the
# middle, with 32X on it under a white strip (the user asked for the name, in a face of
# our own; no maker's name); a few vent slits at each end; and under
# it the narrower stem, with two openings, that goes down into the console's slot. Whole,
# in its own colour.

X32A_W, X32A_H = 420, 210
X32A_HEAD = (16, 142)  # the head's top and bottom
X32A_HUMP = (60, 360, 26)  # the cart slot's hump: left, right, bottom
X32A_STEM = (112, 308)
X32A_SHELL = (0x24, 0x24, 0x28)


def x32_wave(x):
    """The sweeping line's height at x: high at the ends, low in the middle."""
    t = np.abs((x - X32A_W / 2) / (X32A_W / 2))
    return 112.0 - 34.0 * t ** 1.7


def x32_adapter():
    w, h = X32A_W, X32A_H
    c = Canvas(w, h)
    hy0, hy1 = X32A_HEAD
    ux0, ux1, uy1 = X32A_HUMP
    sx0, sx1 = X32A_STEM
    head = f(c.rrect(c.layer(), 2, hy0, w - 2, hy1, 46))
    hump = f(c.rrect(c.layer(), ux0, 0, ux1, uy1 + 14, 9))
    stem = f(c.rrect(c.layer(), sx0, hy1 - 30, sx1, h, 5))
    body = np.maximum(np.maximum(head, hump), stem)
    top = np.maximum(head, hump)
    xs = np.linspace(0, w, c.W)[None, :]
    ys = np.linspace(0, h, c.H)[:, None]
    wave = x32_wave(xs)
    upper = np.clip((wave - ys) / 1.2, 0, 1) * top  # above the line: the glossy part
    lower = (1 - np.clip((wave - ys) / 1.2, 0, 1)) * head
    # The slot's mouth along the hump's top, and the two keys in it.
    mouth = f(c.rrect(c.layer(), ux0 + 10, -6, ux1 - 10, 7, 3))
    # The shield: wide at the top, narrower at the foot, well rounded.
    raw = f(c.poly(c.layer(), [(150, 40), (270, 40), (254, 88), (166, 88)]))
    pad = int(8 * S)
    shield = (ndimage.gaussian_filter(np.pad(raw, pad), 5.0 * S) > 0.5).astype(np.float32)[pad:-pad, pad:-pad]
    vents = c.layer()
    for k in range(4):
        for x in (372 + k * 6.0, w - 372 - k * 6.0 - 2.4):
            c.rrect(vents, x, 58 - k * 1.5, x + 2.4, 74 - k * 1.5, 1.2)
    windows = c.layer()
    for x0 in (sx0 + 30, sx1 - 30 - 50):
        c.rrect(windows, x0, 160, x0 + 50, 178, 1.5)
    step = f(c.rrect(c.layer(), sx0, hy1, sx1, hy1 + 6, 0))

    # The head bulges: highest across its middle, rolling off to the ends and the foot.
    t = np.clip(np.abs(xs - w / 2) / (w / 2), 0, 1)
    v = np.clip((ys - hy0) / (hy1 - hy0), 0, 1)
    bulge = (1 - t ** 2.6) * (1 - np.abs(v - 0.45) ** 2.2 * 1.6) * head
    height = bevel(body, 6.0) * 3.0
    height += np.clip(bulge, 0, 1) * 2.4
    height += soft(upper, 0.8) * 0.9  # the glossy part stands a little proud of the band
    height += soft(hump, 1.0) * 1.2 * (1 - head)
    height -= soft(mouth, 0.6) * 3.2
    ring = np.clip(soft(shield, 0.5) * 4 * (1 - soft(shield, 0.5)), 0, 1)
    height += soft(shield, 0.8) * 0.7
    height -= ring * 1.0
    height -= soft(f(vents), 0.4) * 2.0
    height -= soft(f(windows), 0.4) * 2.4
    height -= stem * (1 - head) * 1.8
    occl = soft(mouth, 0.8) * 80 + soft(f(vents), 0.6) * 50 + soft(f(windows), 0.6) * 60
    occl += soft(step, 2.0) * 44 * stem * (1 - head) + stem * (1 - head) * 8
    # Matte below the line and lighter for it; glossy above, darker, with a soft streak of
    # light following the line and another across the shield.
    occl -= lower * 9
    occl += upper * 5
    streak = np.exp(-((wave - ys - 9) / 5.0) ** 2) * upper * (1 - shield)
    occl -= streak * 11
    occl -= np.exp(-((ys - 52) / 7.0) ** 2) * shield * 16
    occl += ring * 12 + shield * 3
    smooth = np.clip(upper + shield, 0, 1) * 0.9
    neutral = shade(height, body, np.zeros_like(body), seed=201, occlusion=occl, smooth=smooth)
    rgb = overlay(neutral, X32A_SHELL)
    # The name on the shield, under a white strip (the user, 2026-12-15): in slotPlus's own
    # label face, not the maker's lettering.
    strip = f(c.rrect(c.layer(), 180, 49.5, 240, 53.5, 0.4))
    name = f(c.text(c.layer(), 210, 70, "32X", 25, weight=0.5))
    mark = np.clip(strip + name, 0, 1) * shield
    shine = np.linspace(1.0, 0.86, c.H)[:, None, None]
    white = np.array([232, 232, 228], np.float32)[None, None, :] * shine
    rgb = rgb * (1 - mark[..., None]) + white * mark[..., None]
    rgba_colour(rgb, body).save(os.path.join(ASSETS, "x32_adapter.png"))


# --------------------------------------------------------------------------
# Sega Card / Sega My Card (slotPlus, GKD), after the user's reference photograph
# (2026-12-16): almost exactly a HuCard, but the other way up: the printed label fills the
# top, and the dark panel with two rows of contacts runs along the foot, so it goes in
# contacts first without turning over. The card's own off-white shows round the label and
# above the panel. Drawn at its size beside a Master System cartridge (54 by 85 mm to the
# cartridge's 133 mm across), it stands in the foot of the cartridge's box, as the Famicom
# cassette stands in the Game Pak's. The board inside is insides.py's `smscard`.

SMSCARD_W, SMSCARD_H = 112, 176
SMSCARD_AT = (80, 2)  # its top left corner in the Master System canvas
SMSCARD_LABEL = (6, 6, 106, 88)  # x0, y0, x1, y1 on the card: 100 by 82, as Japan's label scans (600x492)
SMSCARD_PANEL_Y = 106  # the dark panel's top
SMSCARD_ROWS = ((150, 157.5), (160.5, 168))  # the two rows of contacts, as insides.SMSCARD_ROWS


def smscard_save(img, name):
    k = img.width // (img.width // OUT) if OUT > 1 and name.endswith(("_neutral.png", "_clear.png", "_decal.png")) else 1
    wh = (SMS_W, SMS_H)
    canvas = Image.new("RGBA", (wh[0] * k, wh[1] * k), (0, 0, 0, 0))
    canvas.paste(img, (SMSCARD_AT[0] * k, SMSCARD_AT[1] * k))
    canvas.save(os.path.join(ASSETS, name))


def sega_card():
    w, h = SMSCARD_W, SMSCARD_H
    c = Canvas(w, h)
    body = f(c.rrect(c.layer(), 0, 0, w, h, 5))
    lx0, ly0, lx1, ly1 = SMSCARD_LABEL
    well = f(c.rrect(c.layer(), lx0, ly0, lx1, ly1, 1.5))
    panel = f(c.rrect(c.layer(), 4, SMSCARD_PANEL_Y, w - 4, h - 3, 6, corners=(True, True, False, False)))

    height = bevel(body, 1.4) * 1.2
    height += soft(panel, 0.4) * 0.15
    height -= soft(well, 0.4) * 0.25
    neutral = shade(height, body, np.zeros_like(well), seed=211, gain=20.0)
    smscard_save(rgba(neutral, body), "smscard_neutral.png")
    smscard_save(rgba(clear_from(neutral, body, 212), body), "smscard_clear.png")
    smscard_save(rgba(np.full_like(body, 255.0) * body, body), "smscard_cart.png")
    import insides

    inside, board = insides.smscard()
    smscard_save(inside, "smscard_interior.png")
    smscard_save(board, "smscard_board.png")

    # The panel and its contacts are printed and plated, as the HuCard's: a black film with
    # a fine pebble, and the gold of the two rows.
    rng = np.random.default_rng(215)
    pebble = rng.normal(0.0, 1.0, (c.H // S, c.W // S)).astype(np.float32)
    pebble = ndimage.gaussian_filter(pebble, 0.7)
    pebble = np.kron(pebble / pebble.std(), np.ones((S, S), np.float32))
    under = np.array([22, 22, 24], np.float32) + pebble[..., None] * 3.5
    decal, dalpha = np.broadcast_to(under, (c.H, c.W, 3)).copy(), panel
    for k, (cy0, cy1) in enumerate(SMSCARD_ROWS):
        inset = 8 if k == 0 else 6
        decal, dalpha = fingers(c, inset, w - inset, cy0, cy1, 22 - k, decal, dalpha)
    smscard_save(rgba_colour(decal, dalpha), "smscard_decal.png")


MOULDS = {
    "tengen": tengen_pak,
    "camerica": camerica_pak,
    "fc_tall": tall_cassette,
    "ws": wonderswan,
    "lynx": lynx,
    "pm": pokemini,
    "gg": gamegear,
    "gg_board": gg_board,
    "ngp": neogeo_pocket,
    "ngp_board": ngp_board,
    "tg16": turbochip,
    "nds": ds_card,
    "nds_board": nds_board,
    "pico8": pico8,
    "pico8_board": pico8_board,
    "nes": nintendo_pak,
    "nes_board": nes_board,
    "fc": famicom_cassette,
    "fc_bandai": bandai_cassette,
    "fc_board": fc_board,
    "disk": disk_card,
    "disk_board": disk_board,
    "snes": snes_cart,
    "snes_board": snes_board,
    "sfc": super_famicom_cart,
    "pack": memory_pack,
    "pack_board": pack_board,
    "bsx": bsx_adapter,
    "n64": n64_cart,
    "n64_board": n64_board,
    "sms": master_system_cart,
    "sms_board": sms_board,
    "md": genesis_cart,
    "md_board": md_board,
    "mdj": mega_drive_cart,
    "mdj_board": mdj_board,
    "x32": sega_32x_cart,
    "x32_board": x32_board,
    "x32_adapter": x32_adapter,
    "smscard": sega_card,
}

if __name__ == "__main__":
    for name in sys.argv[1:] or MOULDS:
        MOULDS[name]()
        print("drew", name)
