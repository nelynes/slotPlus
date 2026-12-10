"""slotPlus: a chip soldered into its socket, synthesized: a quick, bright sizzle.

Writes crates/slot/assets/solder.pcm (signed 16-bit little-endian, mono, 48 kHz), 300 ms.
Made from noise alone, seeded, so it builds the same every time:
  * the touch: a tiny metallic tick as the iron meets the pins;
  * the sizzle: high, band-passed noise, a fast swell and a quick fade, like flux spitting;
  * the spits: sparse bright crackles over it, thinning out as the sparks die.
Run: python3 tools/sfx/solder.py
"""
import math
import random
import struct
import sys

RATE = 48_000
LENGTH = 0.30
OUT = "crates/slot/assets/solder.pcm"


def biquad_bp(x, f, q):
    w = 2 * math.pi * f / RATE
    al = math.sin(w) / (2 * q)
    b0, b1, b2 = al, 0.0, -al
    a0, a1, a2 = 1 + al, -2 * math.cos(w), 1 - al
    y, x1, x2, y1, y2 = [], 0.0, 0.0, 0.0, 0.0
    for v in x:
        o = (b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0
        y.append(o)
        x2, x1, y2, y1 = x1, v, y1, o
    return y


def main():
    rnd = random.Random(0x501D)
    n = int(RATE * LENGTH)

    # The touch: two short, damped high partials.
    touch = [0.0] * n
    for i in range(int(0.02 * RATE)):
        t = i / RATE
        env = math.exp(-t / 0.004)
        touch[i] = env * (0.6 * math.sin(2 * math.pi * 3100 * t) + 0.4 * math.sin(2 * math.pi * 4700 * t))

    # The sizzle: noise band-passed high, swelling in 8 ms and fading over ~120 ms.
    sizzle = biquad_bp([rnd.uniform(-1, 1) for _ in range(n)], 6500, 1.2)
    for i in range(n):
        t = i / RATE
        sizzle[i] *= 2.6 * min(1.0, t / 0.008) * math.exp(-t / 0.075)

    # The spits: tiny clicks, dense at first.
    spits = [0.0] * n
    t = 0.004
    while t < LENGTH:
        rate = 260 * math.exp(-t / 0.09) + 15
        t += rnd.expovariate(rate)
        if t >= LENGTH:
            break
        at = int(t * RATE)
        amp = rnd.uniform(0.3, 1.0) * math.exp(-t / 0.12)
        decay = rnd.uniform(0.0002, 0.0007)
        for k in range(int(decay * 6 * RATE)):
            if at + k >= n:
                break
            spits[at + k] += amp * rnd.uniform(-1, 1) * math.exp(-k / (decay * RATE))
    spits = biquad_bp(spits, 5000, 0.7)

    mix = [a * 0.35 + b + c * 1.4 for a, b, c in zip(touch, sizzle, spits)]
    fade = int(0.003 * RATE)
    for i in range(fade):
        mix[i] *= i / fade
        mix[n - 1 - i] *= i / fade
    peak = max(abs(v) for v in mix) or 1.0
    gain = 0.42 * 32767 / peak
    data = b"".join(struct.pack("<h", int(max(-32768, min(32767, v * gain)))) for v in mix)
    with open(sys.argv[1] if len(sys.argv) > 1 else OUT, "wb") as f:
        f.write(data)


if __name__ == "__main__":
    main()
