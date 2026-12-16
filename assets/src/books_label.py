#!/usr/bin/env python3
"""Draw Book-On's label: the Play-On label's look (its big pixel title, a bar, small print and a
scene drawn in lines), with the little cart reading on a stack of books under a moon.
slotPlus's own; no maker's marks.

    python3 assets/src/books_label.py   -> card/System/books_label.png
"""
import os

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "..", "card", "System", "books_label.png")

CELL = 8
GW, GH = 160, 83
BACK = (12, 12, 16)
WHITE = (240, 246, 250)
AMBER = (240, 176, 72)
DIM = (150, 104, 40)
TEAL = (88, 206, 214)
DEEP = (46, 128, 140)
PINK = (240, 110, 200)

# The title's letters, as Play-On's: each mark two cells square, a stroke two marks thick.
BIG = {
    "B": ["####.", "#####", "##.##", "##.##", "####.", "####.", "##.##", "##.##", "##.##",
          "#####", "####."],
    "O": [".###.", "#####", "##.##", "##.##", "##.##", "##.##", "##.##", "##.##", "##.##",
          "#####", ".###."],
    "K": ["##.##", "##.##", "##.##", "####.", "###..", "###..", "####.", "##.##", "##.##",
          "##.##", "##.##"],
    "-": ["....", "....", "....", "....", "####", "####", "....", "....", "....", "....",
          "...."],
    "N": ["##..##", "###.##", "###.##", "######", "######", "##.###", "##.###", "##..##",
          "##..##", "##..##", "##..##"],
}

# The small print's letters, one cell a mark, as Play-On's "SD AUDIO CARTRIDGE".
SMALL = {
    "S": [".tttt", "tt...", ".ttt.", ".....", "....t", "tttt."],
    "D": ["tttt.", "tt.tt", "t...t", "t...t", "tt.tt", "tttt."],
    "A": [".ttt.", "tt.tt", "ttttt", "t...t", "t...t", "t...t"],
    "U": ["t...t", "t...t", "t...t", "t...t", "tt.tt", ".ttt."],
    "I": ["t", "t", "t", "t", "t", "t"],
    "O": [".ttt.", "tt.tt", "t...t", "t...t", "tt.tt", ".ttt."],
    "B": ["tttt.", "tt.tt", "tttt.", "t...t", "tt.tt", "tttt."],
    "K": ["t..tt", "t.tt.", "ttt..", "t.tt.", "t..tt", "t...t"],
    "C": [".ttt.", "tt.tt", "t....", "t....", "t...t", ".ttt."],
    "R": ["tttt.", "tt.tt", "tttt.", "t...t", "t...t", "t...t"],
    "T": ["tttt", ".tt.", ".tt.", ".tt.", ".tt.", ".tt."],
    "G": [".tttt", "tt...", "t.ttt", "t...t", "tt.tt", ".tttt"],
    "E": ["ttttt", "tt...", "tttt.", "tt...", "tt...", "ttttt"],
}

grid = [[BACK] * GW for _ in range(GH)]


def put(x, y, c):
    if 0 <= x < GW and 0 <= y < GH:
        grid[y][x] = c


def rect(x, y, w, h, c):
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            put(xx, yy, c)


def outline(x, y, w, h, c):
    rect(x, y, w, 1, c)
    rect(x, y + h - 1, w, 1, c)
    rect(x, y, 1, h, c)
    rect(x + w - 1, y, 1, h, c)


def big(text, x, y):
    for ch in text:
        rows = BIG[ch]
        for my, row in enumerate(rows):
            for mx, m in enumerate(row):
                if m == "#":
                    rect(x + mx * 2, y + my * 2, 2, 2, WHITE)
        x += len(rows[0]) * 2 + 2


def small(text, x, y, c):
    for ch in text:
        if ch == " ":
            x += 4
            continue
        rows = SMALL[ch]
        for yy, row in enumerate(rows):
            for xx, m in enumerate(row):
                if m == "t":
                    put(x + xx, y + yy, c)
        x += len(rows[0]) + 1


# The title, the bar and the small print, where Play-On's are.
big("BOOK-ON", 5, 7)
rect(6, 40, 44, 2, AMBER)
small("SD AUDIOBOOK", 6, 47, DEEP)
small("CARTRIDGE", 6, 55, DEEP)

# The floor, and a stack of books on it, each outlined with a line along its spine.
rect(84, 81, GW - 84, 1, AMBER)
stack = [  # x, y, w, h, colour
    (98, 72, 54, 9, AMBER),
    (104, 64, 42, 8, TEAL),
    (96, 56, 46, 8, PINK),
    (106, 49, 36, 7, AMBER),
]
for (x, y, w, h, c) in stack:
    outline(x, y, w, h, c)
    rect(x + 3, y + 2, 1, h - 4, c)
    rect(x + w - 4, y + 2, 1, h - 4, c)
    rect(x + 6, y + h // 2, w - 12, 1, c)

# Two more books standing beside the stack.
outline(86, 62, 7, 19, TEAL)
rect(88, 66, 3, 1, TEAL)
rect(88, 76, 3, 1, TEAL)
outline(78, 67, 7, 14, PINK)
rect(80, 71, 3, 1, PINK)

# The little cart, sitting on top of the stack and reading: white with his face on his label.
gx, floor = 116, 49
for yy in range(floor - 15, floor - 4):
    for xx in range(gx + 1, gx + 10):
        if not (yy == floor - 15 and xx in (gx + 1, gx + 9)):
            put(xx, yy, WHITE)
rect(gx + 3, floor - 13, 5, 6, DEEP)
put(gx + 4, floor - 11, WHITE)
put(gx + 6, floor - 11, WHITE)
rect(gx + 4, floor - 9, 3, 1, WHITE)
rect(gx + 2, floor - 4, 7, 1, WHITE)
# Legs hanging over the front of the top book.
for dx in (3, 7):
    rect(gx + dx, floor - 3, 1, 3, WHITE)
    put(gx + dx, floor, WHITE)
    put(gx + dx, floor + 1, WHITE)
# An arm down at his side, and one out to the open book he's holding up beside him.
for (dx, dy) in [(0, -10), (0, -9), (0, -8), (10, -10), (11, -10), (12, -10)]:
    put(gx + dx, floor + dy, WHITE)
bx, by = gx + 13, floor - 16
for i in range(5):
    # Two pages open in a shallow V, their inner edges lower, and the spine between.
    drop = 1 if i == 4 else 0
    rect(bx + i, by + drop, 1, 8, WHITE)
    rect(bx + 10 - i, by + drop, 1, 8, WHITE)
rect(bx + 5, by + 1, 1, 8, AMBER)
for k in range(3):
    rect(bx + 1, by + 2 + k * 2, 3, 1, DIM)
    rect(bx + 7, by + 2 + k * 2, 3, 1, DIM)

# A moon and a few stars: a book at bedtime.
for (x, y, w) in [(140, 10, 6), (138, 11, 9), (137, 12, 10), (137, 13, 5), (137, 14, 5),
                  (137, 15, 5), (137, 16, 10), (138, 17, 9), (140, 18, 6)]:
    rect(x, y, w, 1, WHITE)
for (x, y) in [(120, 14), (152, 26), (128, 28), (100, 20), (156, 8)]:
    put(x, y, PINK)
    put(x - 1, y, PINK)
    put(x + 1, y, PINK)
    put(x, y - 1, PINK)
    put(x, y + 1, PINK)
# Three Zs drifting up from the stack: the sleep timer's.
for (x, y) in [(150, 40), (154, 34)]:
    rect(x, y, 4, 1, TEAL)
    put(x + 2, y + 1, TEAL)
    put(x + 1, y + 2, TEAL)
    rect(x, y + 3, 4, 1, TEAL)

img = Image.new("RGB", (GW * CELL, GH * CELL))
px = img.load()
for y in range(GH):
    for x in range(GW):
        c = grid[y][x]
        for yy in range(CELL):
            for xx in range(CELL):
                px[x * CELL + xx, y * CELL + yy] = c
img = img.crop((0, 0, 1280, 661))
img.save(OUT)
print(OUT)
