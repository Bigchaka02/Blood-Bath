#!/usr/bin/env python3
"""Draws BloodBath's pixel scenes: bathtubs filling up, tap by tap.

    python3 tools/brand/art.py <output dir>

Writes band.svg, footer.svg and footer-night.svg. Every cell comes from a small deterministic function, so the
same script always draws the same picture. The app reads band.svg as rows of 6 px cells, one path per colour.
"""
import math, sys
from pathlib import Path

INK, DEEP, SHADE, BODY, RED, LIGHT, PALE = "#200d0e", "#5c0a15", "#74101f", "#c92a30", "#eb4340", "#f58a84", "#fbcfca"
GROUND, SPECKLE = "#faf9f5", "#e7dccb"   # the app paints these in its own page and line colours


def noise(x, y, seed=0):
    h = (x * 0x9E3779B1 ^ y * 0x85EBCA77 ^ seed * 0xC2B2AE3D) & 0xFFFFFFFF
    h ^= h >> 15; h = h * 0x2C1B3C6D & 0xFFFFFFFF
    h ^= h >> 12; h = h * 0x297A2D39 & 0xFFFFFFFF
    return ((h ^ h >> 15) >> 8) / (1 << 24)


class Grid:
    def __init__(self, cols, rows, cell):
        self.cols, self.rows, self.cell = cols, rows, cell
        self.at = [[None] * cols for _ in range(rows)]

    def put(self, x, y, color):
        if color and 0 <= x < self.cols and 0 <= y < self.rows:
            self.at[y][x] = color

    def svg(self):
        runs = {}
        for y, row in enumerate(self.at):
            x = 0
            while x < self.cols:
                color, start = row[x], x
                while x < self.cols and row[x] == color:
                    x += 1
                if color:
                    runs.setdefault(color, []).append((start, y, x - start))
        c = self.cell
        paths = "".join(
            f'<path fill="{color}" d="' + "".join(f"M{x*c} {y*c}h{w*c}v{c}h-{w*c}z" for x, y, w in cells) + '"/>'
            for color, cells in runs.items())
        return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.cols*c} {self.rows*c}" '
                f'shape-rendering="crispEdges">{paths}</svg>\n')


def tub(g, cx, base, w, h):
    """A bathtub on feet, `w` cells wide at the rim, with blood running over it."""
    left, top = cx - w // 2, base - h
    for dx in (w // 5, w - 1 - w // 5):
        side = -1 if dx < w // 2 else 1
        for i in range(4):
            for j in range(2):
                g.put(left + dx + side * (i // 2) + j, base - 4 + i, INK if i == 3 else BODY)
    deep = h - 6
    for r in range(deep):
        inset = 1 + round((1 - math.sqrt(max(0, 1 - (r / deep) ** 2.6))) * w * 0.22)
        for c in range(inset, w - inset):
            edge = c in (inset, w - inset - 1) or r == deep - 1
            shade = c > w - inset - 1 - w // 8
            g.put(left + c, top + 3 + r, INK if edge else LIGHT if shade else PALE)
    for c in range(-1, w + 1):
        corner = c in (-1, w)
        g.put(left + c, top + 1, INK if corner else LIGHT)
        g.put(left + c, top + 2, INK if corner else BODY)
        if not corner:
            g.put(left + c, top, INK)
        g.put(left + c, top + 3, INK)
    c = 3
    while c < w - 5:
        wide = 2 + int(noise(left + c, base, 7) * 3)
        run = 2 + int(noise(left + c, base, 9) ** 1.6 * (deep - 4))
        for i in range(min(wide, w - 3 - c)):
            for r in range(run - (i in (0, wide - 1) and wide > 2)):
                g.put(left + c + i, top + 3 + r, BODY if i == wide - 1 else RED)
        c += wide + int(noise(left + c, base, 13) * 5)


def drop(g, x, y):
    """One drop, its top at `y`."""
    for r, row in enumerate(("..#..", ".#o#.", ".#o#.", "#Loo#", "#Loo#", "#ooo#", ".###.")):
        for c, ch in enumerate(row):
            if ch != ".":
                g.put(x - 2 + c, y + r, {"#": INK, "o": RED, "L": PALE}[ch])


def tap(g, x, base, tall, reach, color, dark):
    """A standing pipe with a tap that reaches `reach` cells over a tub, and what falls from it."""
    side = 1 if reach > 0 else -1
    top = base - tall
    for y in range(top, base):
        joint = (base - y) % 9 == 0
        for dx in range(-1, 2):
            g.put(x + dx, y, dark if joint or dx == 1 else color)
        if joint:
            g.put(x - 2, y, dark); g.put(x + 2, y, dark)
    for i in range(abs(reach) + 2):
        for dy in range(3):
            g.put(x + side * i, top + dy, dark if dy == 2 else color)
    end = x + side * (abs(reach) + 1)
    for dy in range(3, 6):
        for dx in range(-1, 2):
            g.put(end + dx, top + dy, dark if dy == 5 or dx == 1 else color)
    for dx in range(-3, 4):
        g.put(x + side * 4 + dx, top - 3, RED)
    g.put(x + side * 4, top - 2, dark); g.put(x + side * 4, top - 1, dark)
    return end, top + 7


def puddle(g, cx, y, w):
    for r, trim in ((0, 0), (1, 3)):
        for c in range(trim, w - trim):
            g.put(cx - w // 2 + c, y + r, BODY if r or c in (0, w - 1) else RED)


def duck(g, x, base):
    """The rubber duck, looking left."""
    shape = ("...####.....", "..#oooo#....", "..#oKoo#...#", "bb#oooo#..#o", "..#ooooo##oo", ".#oooooooooo", ".#ooosssoooo", "..#oooooooo#", "...########.")
    colors = {"#": INK, "o": "#f2b63c", "s": "#c98a1b", "K": INK, "b": "#e8743b"}
    for r, row in enumerate(shape):
        for c, ch in enumerate(row):
            if ch != ".":
                g.put(x + c, base - len(shape) + r, colors[ch])


def speckle(g, base):
    for y in range(base, g.rows):
        for x in range(g.cols):
            g.put(x, y, SPECKLE if noise(x, y, 3) < 0.16 else GROUND)


def band():
    g = Grid(266, 42, 6)
    base = 38
    pipe, dark = "#5a544d", "#3b3733"
    speckle(g, base)
    for cx, w, h, tall, reach in ((46, 46, 18, 33, 14), (96, 34, 13, 28, -9), (155, 52, 20, 34, 16), (236, 40, 16, 31, -13)):
        side = -1 if reach > 0 else 1
        x, y = tap(g, cx + side * (w // 2 + 4), base, tall, reach + (4 if reach > 0 else -4), pipe, dark)
        puddle(g, cx, base, w + 10)
        tub(g, cx, base, w, h)
        if base - h - y >= 7:
            drop(g, x, y)
    duck(g, 196, base)
    puddle(g, 202, base, 20)
    puddle(g, 8, base + 1, 9)
    return g.svg()


def footer(night):
    """A tub afloat on a red sea."""
    g = Grid(200, 70, 8)
    if night:
        sky, disc = ["#191816", "#1e1615", "#231615", "#2c1918"], PALE
        sea, crest, deep = "#2a0f11", "#4a171b", "#150b0b"
    else:
        sky, disc = ["#faf9f5", "#fbefec", "#f8e0dc", "#f3cdc8"], RED
        sea, crest, deep = "#8a1420", "#c92a30", "#200d0e"
    horizon = 44
    for y in range(horizon + 4):
        level = min(1, y / horizon) * (len(sky) - 1)
        for x in range(g.cols):
            low = int(level)
            pick = low + (noise(x, y, 11) < level - low)
            g.put(x, y, sky[min(pick, len(sky) - 1)])
    cx, cy, r = 158, 27, 13
    for y in range(cy - r, cy + r + 1):
        for x in range(cx - r, cx + r + 1):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r + 2 and not (not night and y > cy and y % 3 == 0):
                g.put(x, y, disc)
    if night:
        for y in range(4, 34):
            for x in range(g.cols):
                if noise(x, y, 21) < 0.006 and (x - cx) ** 2 + (y - cy) ** 2 > (r + 2) ** 2:
                    g.put(x, y, "#a8a39a")

    def water(top, seed, ahead):
        for x in range(g.cols):
            swell = round(1.6 * math.sin(x / 7 + seed) + 0.8 * math.sin(x / 3.1 + seed * 2))
            for y in range(top + swell, g.rows):
                depth = (y - top) / (g.rows - top)
                g.put(x, y, crest if y == top + swell else deep if noise(x // 3, y, seed) < depth * 1.5 - 0.3 or ahead and depth > 0.45 else sea)

    water(horizon, 1, False)
    tub(g, 62, 60, 50, 22)
    duck(g, 100, 55)
    for x, y in ((50, 21), (62, 5), (28, 12)):
        drop(g, x, y)
    water(54, 4, True)
    for y in range(66, g.rows):
        for x in range(g.cols):
            g.put(x, y, deep)
    return g.svg()


if __name__ == "__main__":
    out = Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    (out / "band.svg").write_text(band())
    (out / "footer.svg").write_text(footer(False))
    (out / "footer-night.svg").write_text(footer(True))
