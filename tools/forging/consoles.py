"""Computer walls: every keypad, readout and vent stands where the original has one."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from functools import partial

import numpy as np
from PIL import ImageDraw

from forging.base import casing, hazard, lamp, screen
from forging.doors import BLACK, RED, bevel, frame, inside, light, louvres, part, rivets, slot
from forging.episode import AMBER, BLUE, cast, font
from forging.slab import Rgb, Slab, smooth

Item = tuple[str, float, float, float, float]
GREEN_TILE: Rgb = (0.16, 0.80, 0.14)
ORANGE: Rgb = (0.66, 0.37, 0.19)


# ---- instruments ----
def tray(s: Slab, x0: float, y0: float, x1: float, y1: float, deep: float = 1.0, rim: float = 0.7) -> float:
    """Steel bezel round a dark recess; gives back the level of its floor."""
    here = s.level(x0 - 1, y0 - 1)
    with s.window(x0 - 2, y0 - 2, x1 + 2, y1 + 2):
        edge = s.box(x0 - rim, y0 - rim, x1 + rim, y1 + rim, 0.3)
        bevel(s, edge, min(0.0, here + 0.3), 0.3)
        s.mix(inside(edge), (0.20, 0.205, 0.21), 0.38, 0.8)
        hole = s.box(x0, y0, x1, y1, 0.2)
        s.sink(hole, here - deep, 0.2)
        s.mix(smooth(0, -0.2, hole), BLACK, 0.5, 0)
    return here - deep


def keys(s: Slab, x0: float, y0: float, x1: float, y1: float, tone: Rgb, lit: float = 0) -> None:
    floor = tray(s, x0, y0, x1, y1, 0.9)
    nx, ny = max(2, round((x1 - x0) / 1.9)), max(2, round((y1 - y0) / 1.9))
    w, h = (x1 - x0) / nx, (y1 - y0) / ny
    for i in range(nx):
        for j in range(ny):
            x, y = x0 + i * w, y0 + j * h
            with s.window(x, y, x + w, y + h):
                cap = s.box(x + 0.22, y + 0.22, x + w - 0.22, y + h - 0.22, 0.25)
                bevel(s, cap, floor + 1.05, 0.3)
                shade = float(s.rng.uniform(0.72, 1.12))
                s.mix(inside(cap), np.asarray(tone) * shade, 0.42, 0)
                if lit:
                    s.glow = np.maximum(s.glow, smooth(-0.1, -0.4, cap) * lit * shade)


def tiles(s: Slab, x0: float, y0: float, x1: float, y1: float, tone: Rgb) -> None:
    """Read-out of back-lit cells, each at its own brightness."""
    tray(s, x0, y0, x1, y1, 0.7)
    nx, ny = round((x1 - x0) / 2), max(2, round((y1 - y0) / 2))
    w, h = (x1 - x0 - 0.6) / nx, (y1 - y0 - 0.6) / ny
    for i in range(nx):
        for j in range(ny):
            x, y = x0 + 0.3 + i * w, y0 + 0.3 + j * h
            level = float(s.rng.choice([0.16, 0.3, 0.45, 0.7, 1.0]))
            with s.window(x, y, x + w, y + h):
                m = inside(s.box(x + 0.12, y + 0.12, x + w - 0.12, y + h - 0.12, 0.1))
                s.mix(m, np.asarray(tone) * (0.35 + 0.65 * level), 0.12, 0)
                s.glow = np.maximum(s.glow, m * (0.05 + 0.33 * level))


def amber(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Two warm filament lamps behind smoked glass."""
    tray(s, x0, y0, x1, y1, 0.9)
    mid = (y0 + y1) / 2
    with s.window(x0, y0, x1, y1):
        m = inside(s.box(x0 + 1.4, mid - 1.1, x1 - 1.4, mid + 1.1, 0.5), 0.2)
        s.mix(m, (0.16, 0.085, 0.02), 0.15, 0)
        s.glow = np.maximum(s.glow, 0.05 * m)
    for x in (x0 + 0.34 * (x1 - x0), x0 + 0.66 * (x1 - x0)):
        lamp(s, x, mid, min(0.95, (y1 - y0) * 0.24), AMBER, 0.6)


def module(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Pulled-apart drawer: a dial, lamps over switches and a bar that glows red-hot."""
    floor, cy = tray(s, x0, y0, x1, y1, 1.6), (y0 + y1) / 2
    w, h = x1 - x0, y1 - y0
    r = h * 0.36
    cx = x0 + r + 1.2
    with s.window(cx - r - 1, cy - r - 1, cx + r + 1, cy + r + 1):
        d = np.hypot(s.x - cx, s.y - cy) - r
        s.raise_(d, floor + 1.5, 0.8)
        s.mix(inside(d), (0.42, 0.40, 0.36), 0.28, 1)
        face = d + 0.28 * r
        s.sink(face, floor + 0.9, 0.3)
        s.mix(inside(face), (0.30, 0.185, 0.08), 0.35, 0.2)
        turn = np.arctan2(s.y - cy, s.x - cx)
        s.mix(inside(np.abs(d + 0.42 * r) - 0.18) * (np.abs(turn * 12 / np.pi % 2 - 1) < 0.35), (0.75, 0.66, 0.5), 0.5, 0)
        s.mix(inside(s.box(cx - 0.12, cy - 0.55 * r, cx + 0.12, cy, 0.05)), (0.85, 0.1, 0.05), 0.4, 0)
    left = cx + r + 1.2
    step = (x1 - left - 0.6) / 3
    for k in range(3):
        a = left + k * step
        part(s, a + 0.2, y0 + 0.7, a + step - 0.5, y1 - 0.7, floor + 0.6, (0.13, 0.115, 0.10), 0.3, 0.4)
        for x in np.arange(a + 1.2, a + step - 1, 1.9):
            lamp(s, x, y0 + 0.33 * h, 0.5, AMBER, float(s.rng.choice([0.08, 0.35, 0.65])))
        if k == 0:
            with s.window(a, y1 - 3, a + step, y1):
                m = inside(s.box(a + 0.8, y1 - 2.3, a + step - 1.1, y1 - 1.3, 0.2))
                s.mix(m, (1, 0.28, 0.03), 0.2, 0)
                s.glow = np.maximum(s.glow, 0.5 * m)
        else:
            for x in np.arange(a + 1.2, a + step - 1, 1.9):
                part(s, x - 0.4, y1 - 3.6, x + 0.4, y1 - 1.4, floor + 1.4, (0.44, 0.43, 0.40), 0.25, 0.9)


def socket(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Long connector: contacts in the middle, blanks at the ends."""
    floor = tray(s, x0, y0, x1, y1, 1.8)
    for x in np.arange(x0 + 0.6, x1 - 0.8, 1.5):
        u = (x - x0) / (x1 - x0)
        if 0.28 < u < 0.74:
            part(s, x, y0 + 0.7, x + 0.95, y1 - 0.7, floor + 1.3, np.array([0.46, 0.46, 0.45]) * s.rng.uniform(0.6, 1.15), 0.2, 1)
        elif s.rng.random() < 0.55:
            part(s, x, y0 + 1, x + 0.95, y1 - 1, floor + 0.5, (0.09, 0.09, 0.095), 0.2, 0.4)


def cards(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Open slot full of circuit cards on edge."""
    floor = tray(s, x0, y0, x1, y1, 2.2)
    x = x0 + 0.6
    while x < x1 - 1:
        w = float(s.rng.choice([0.5, 0.5, 0.9, 1.6]))
        w = min(w, x1 - 0.5 - x)
        tone = [(0.055, 0.12, 0.06), (0.055, 0.12, 0.06), (0.22, 0.14, 0.07), (0.30, 0.30, 0.29), (0.08, 0.08, 0.085)][int(s.rng.integers(5))]
        top = y0 + float(s.rng.uniform(0.3, 0.25 * (y1 - y0)))
        part(s, x, top, x + w, y1 - 0.3, floor + float(s.rng.uniform(0.8, 1.9)), tone, 0.15, 0.2)
        if w > 0.8:
            for y in np.arange(top + 0.8, y1 - 1.2, 1.3):
                part(s, x + 0.15, y, x + w - 0.15, y + 0.7, floor + 2.1, (0.5, 0.5, 0.48) if s.rng.random() < 0.4 else BLACK, 0.1, 0.5)
        if s.rng.random() < 0.16:
            lamp(s, x + w / 2, top + 0.9, 0.35, [AMBER, GREEN_TILE, (1, 0.1, 0.05)][int(s.rng.integers(3))], 0.5)
        x += w + float(s.rng.uniform(0.25, 0.7))


def labels(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Engraved strips beside a row of toggles."""
    here = s.level(x0 - 0.5, y0 - 0.5)
    for y in np.arange(y0, y1 - 1.5, 3.6):
        part(s, x0, y, x1, y + 1.5, here + 0.25, (0.30, 0.31, 0.20), 0.2, 0)
        for x in np.arange(x0 + 0.7, x1 - 0.8, 1.3):
            if s.rng.random() < 0.7:
                slot(s, x, y + 0.5, x + 0.8, y + 0.95, here + 0.1, 0.8)


def rain(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Green tube display drawing columns."""
    tray(s, x0, y0, x1, y1, 0.8)
    with s.window(x0, y0, x1, y1):
        col = np.floor((s.x - x0) / 1.5).astype(int)
        tall = s.rng.uniform(0.1, 0.7, 64)[np.clip(col, 0, 63)]
        on = smooth(0.1, 0.3, (s.x - x0) % 1.5) * smooth(tall * (y1 - y0) - 1, tall * (y1 - y0) + 3, s.y - y0) * (np.abs(s.y % 0.75 - 0.37) < 0.28)
        m = on * inside(s.box(x0 + 0.8, y0 + 0.8, x1 - 0.8, y1 - 0.8, 1))
        s.mix(m, (0.22, 1.0, 0.16), 0.1, 0)
        s.glow = np.maximum(s.glow, 0.45 * m)


def badge(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Company screen: the mark and its name in blue."""
    tray(s, x0, y0, x1, y1, 1.1, 1.6)
    w, h = x1 - x0, y1 - y0

    def art(draw: ImageDraw.ImageDraw, k: float) -> None:
        a, b = x0 + 0.23 * w, y0 + 0.08 * h
        u, v = 0.33 * w, 0.50 * h
        for dx in (0, 0.23 * w):
            draw.ellipse(((a + dx) * k, b * k, (a + dx + u) * k, (b + v) * k), fill=255)
        draw.polygon([((a + 0.11 * w) * k, (b + 0.13 * h) * k), ((a + 0.11 * w) * k, (b + 0.39 * h) * k), ((a + 0.43 * w) * k, (b + 0.27 * h) * k)], fill=0)
        draw.text(((x0 + w / 2) * k, (y0 + 0.72 * h) * k), "UAC  BASE", fill=255, font=font(0.17 * h * k), anchor="mm", stroke_width=round(0.25 * k), stroke_fill=255)

    with s.window(x0, y0, x1, y1):
        scan = 0.45 + 0.55 * (np.abs(s.y % 0.5 - 0.25) < 0.16)
        foot = smooth(y1 - 0.14 * h, y1 - 0.03 * h, s.y)
        mark = np.maximum(s.stamp(art), 0.35 * foot) * scan * inside(s.box(x0 + 0.6, y0 + 0.6, x1 - 0.6, y1 - 0.6, 0.8))
        s.mix(mark, (0.06, 0.10, 1.0), 0.1, 0)
        s.glow = np.maximum(s.glow, 0.42 * mark)
        s.rough[:] = np.where(s.box(x0, y0, x1, y1, 0.3) < -0.2, 0.08, s.rough)


KINDS: dict[str, Callable[..., None]] = {
    "keys": lambda s, *b: keys(s, *b, (0.40, 0.40, 0.395)), "dots": lambda s, *b: keys(s, *b, ORANGE, 0.1), "blue": lambda s, *b: tiles(s, *b, BLUE), "green": lambda s, *b: tiles(s, *b, GREEN_TILE),
    "amber": amber, "module": module, "socket": socket, "cards": cards, "labels": labels, "rain": rain, "badge": badge, "text": screen,
    "vent": lambda s, *b: louvres(s, *b, 1.7),
}  # fmt: skip


def fit(s: Slab, items: Sequence[Item]) -> None:
    """Weather the bare housing with the original's moss and rust, then set the instruments into it clean."""
    if s.original is not None:
        pixels = s.original.copy()
        plain = np.median(pixels.reshape(-1, 3), 0)
        for _, x0, y0, x1, y1 in items:
            pixels[max(0, int(y0) - 1) : int(y1) + 2, max(0, int(x0) - 1) : int(x1) + 2] = plain
        s.original = pixels
        s.depth_of_shade = 0.3
    s.weather(chips=0.3, rust=0.12, grime=0.7, scratches=60)
    for kind, *box in items:
        KINDS[kind](s, *box)


# ---- walls ----
def grates(s: Slab, top: float) -> None:
    for k in range(12):
        x = k * 64 / 3
        part(s, x + 0.4, top + 0.4, x + 21, top + 12.6, -0.75, None, 0.4)
        rivets(s, (x + 2.2, x + 19.1), (top + 2.3, top + 10.7), 0.6, 0.35)


def vents(top: float) -> list[Item]:
    return [("vent", k * 64 / 3 + 7, top + 4.2, k * 64 / 3 + 14.5, top + 11) for k in range(12)]


def console(s: Slab) -> None:
    """Wall of equipment: boards, a hatch, a terminal and instrument shelves."""
    casing(s, [(0, 0, 32, 32), (0, 32, 32, 64), (32, 0, 96, 64), (96, 0, 160, 64), (160, 0, 192, 32), (160, 32, 192, 64), (192, 0, 256, 42), (192, 42, 256, 64),
               (0, 64, 64, 128), (64, 64, 128, 128), (128, 64, 256, 74), (128, 75, 256, 91), (128, 92, 256, 106), (128, 107, 192, 128), (192, 107, 256, 128)])
    for x0, y0, x1, y1 in ((104, 6, 153, 57), (72, 70, 121, 121)):
        frame(s, x0, y0, x1, y1, 0.5)
    for x0, y0, x1, y1 in ((32, 0, 96, 64), (96, 0, 160, 64), (0, 64, 64, 128), (64, 64, 128, 128), (192, 42, 256, 64)):
        rivets(s, (x0 + 2.6, x1 - 2.6), (y0 + 2.6, y1 - 2.6), 0.7, 0.35)
    part(s, 137, 31, 147.5, 43, -0.3, None, 0.5)
    fit(s, [
        *(("vent", x, y, x + 17.5, y + 15) for x, y in ((7.3, 9), (7.3, 40), (167.3, 9), (167.3, 40), (87.3, 78.5), (87.3, 99.5))),
        ("cards", 41, 7, 64, 18), ("cards", 66, 7, 88, 27), ("keys", 41, 20, 63, 28), ("module", 48, 32, 86, 44), ("cards", 41, 47, 88, 55),
        ("cards", 9, 73, 32, 86), ("cards", 34, 73, 56, 84), ("socket", 9, 89, 56, 94), ("cards", 9, 97, 30, 119), ("keys", 33, 87, 55, 94), ("cards", 33, 97, 56, 108), ("socket", 33, 111, 56, 118),
        ("text", 205, 8, 246, 33), ("blue", 211, 66, 229, 71), ("amber", 230.5, 66, 240, 71),
        ("keys", 133, 77.5, 144, 88), ("module", 148, 78, 187.5, 87), ("labels", 194, 78.5, 207, 87), ("cards", 210, 78, 241, 87), ("vent", 245, 78, 252.5, 88),
        ("keys", 133, 93.5, 144, 104), ("dots", 149, 95, 158.5, 102.5), ("blue", 160, 94.5, 178, 98.7), ("blue", 160, 99.8, 178, 104), ("amber", 179.3, 94.5, 188, 98.7), ("amber", 179.3, 99.8, 188, 104), ("socket", 198, 97, 252, 101.5),
    ])  # fmt: skip
    with s.window(108, 8, 149, 25):
        sign = s.box(112, 11, 146, 21.5, 0.3)
        bevel(s, sign - 0.9, -0.35, 0.4)
    hazard(s, 112, 11, 146, 21.5)
    with s.window(140, 34, 146, 41):
        s.sink(s.box(140.5, 35, 145, 39.5, 0.3), -1.6, 0.3)


SHELF: list[Item] = [
    ("cards", 17.5, 2, 48, 7.5), ("blue", 83, 3, 100.5, 7), ("amber", 102, 3, 111.5, 7),
    ("keys", 4, 13, 14.5, 24), ("module", 19, 14, 58, 22), ("labels", 66, 14.5, 78.5, 25), ("cards", 82, 14, 113, 22.5), ("vent", 116.5, 14.5, 124, 24.5),
    ("keys", 4, 30, 14.5, 40.5), ("dots", 19, 32.5, 24.5, 39.5), ("module", 33, 32.5, 55.5, 39.5), ("socket", 70, 33.5, 123, 37.5),
]  # fmt: skip


def shelves(s: Slab) -> None:
    """Long low bank of instruments over a row of grates."""
    casing(s, [(0, 0, 256, 10), (0, 11, 256, 27), (0, 28, 256, 42)])
    grates(s, 43)
    fit(s, [
        *SHELF, *vents(43),
        ("cards", 145, 2, 177, 7.5), ("amber", 197, 3, 205, 7), ("cards", 209, 2, 241, 7.5),
        ("amber", 133, 14, 138, 22), ("dots", 143, 15, 152, 22), ("green", 154, 14, 172, 18), ("green", 154, 19, 172, 23), ("amber", 173.5, 14, 182, 18), ("amber", 173.5, 19, 182, 23),
        *(("green", x, y, x + 18, y + 4) for x in (197, 216, 235) for y in (14, 19)),
        ("labels", 131, 31.5, 140, 39), ("cards", 145, 33, 177, 39), ("labels", 181, 33, 190, 37), ("keys", 196, 30, 206.5, 40.5), ("dots", 211, 32.5, 216.5, 39.5), ("module", 225, 32.5, 247.5, 39.5),
    ])  # fmt: skip


def control_room(s: Slab) -> None:
    """Long dark bank: instrument shelves with two big screens, leather bumpers along the edges."""
    casing(s, [(0, a, 256, b) for y in (0, 64) for a, b in ((y, y + 10), (y + 11, y + 27), (y + 28, y + 42), (y + 56, y + 64))])
    grates(s, 43)
    grates(s, 107)
    for top in (58, 122):
        for x in range(0, 256, 8):
            with s.window(x, top - 1, x + 8, top + 6):
                d = s.box(x + 0.35, top, x + 7.65, top + 5.3, 0.8)
                s.raise_(d, -0.05, 1.6)
                s.mix(inside(d), (0.33, 0.205, 0.10), 0.5, 0)
    fit(s, [
        *SHELF, *vents(43), *vents(107), ("text", 140, 8, 181, 32),
        ("cards", 209, 2, 241, 7.5), ("amber", 197, 14, 202, 22), ("dots", 207, 15, 216, 22), ("green", 218, 14, 236, 18), ("green", 218, 19, 236, 23), ("amber", 237.5, 14, 246, 18), ("amber", 237.5, 19, 246, 23),
        ("labels", 195, 31.5, 203, 39), ("cards", 209, 33, 241, 39), ("labels", 245, 33, 253, 37),
        ("badge", 12, 71.5, 53, 96.5), ("amber", 133, 67, 140.5, 71), ("cards", 145.5, 66, 177.5, 71.5),
        ("keys", 68, 77, 78.5, 87.5), ("module", 83, 78, 122, 86), *(("green", x, y, x + 18, y + 4) for x in (133, 152, 171) for y in (78, 83)), ("cards", 202, 77.5, 216.5, 86.5), ("keys", 237, 77.5, 252.5, 88),
        ("keys", 68, 94, 78.5, 104.5), ("dots", 84, 96, 93, 103), ("blue", 95, 95, 113, 98.7), ("blue", 95, 100, 113, 103.7), ("amber", 114.5, 95, 122.5, 98.7), ("amber", 114.5, 100, 122.5, 103.7),
        ("keys", 132, 94, 142.5, 104.5), ("dots", 147, 96, 152.5, 103), ("module", 161, 96, 183.5, 103), ("rain", 202, 93, 229, 106), ("cards", 242, 93, 251.5, 106),
    ])  # fmt: skip


def cabinet(s: Slab) -> None:
    """Pale equipment cabinet with a screen, racks and drawers."""
    casing(s, [(0, 0, 55, 48), (55.6, 0, 73, 48), (73.6, 0, 128, 48), (0, 56.5, 128, 64), (0, 64.6, 55, 112), (55.6, 64.6, 73, 112), (73.6, 64.6, 128, 112), (0, 120.5, 128, 128)])
    for y in (49, 113):
        part(s, -1, y, 129, y + 6.6, -0.1, None, 1.0)
        slot(s, -1, y + 3, 129, y + 3.8, -0.9, 0.6)
    s.rgb[:] = np.array([0.46, 0.465, 0.46]) * (1 + 0.03 * s.noise(20, 1.7))[..., None]
    s.metal[:] = 0
    for x0, x1 in ((0, 55), (73.6, 128)):
        for y0, y1 in ((0, 48), (64.6, 112)):
            rivets(s, (x0 + 2.5, x1 - 2.5), (y0 + 2.5, y1 - 2.5), 0.7, 0.35)
    for x0, x1 in ((77, 98.5), (99.5, 121)):
        part(s, x0, 93, x1, 110, -0.3, None, 0.5)
        part(s, x0 + 6, 95.5, x1 - 6, 97.5, 0, (0.45, 0.45, 0.45), 0.5, 0.9)
    part(s, 99, 5, 112, 21, -0.3, None, 0.6)
    fit(s, [
        ("badge", 7, 5, 49, 30), ("dots", 8.5, 36, 28.5, 43), ("module", 31, 35.5, 47.5, 43.5), ("cards", 87, 6, 97.5, 20.5), ("module", 87, 27, 103, 39.5), ("cards", 105, 27, 111.5, 39.5), ("vent", 87, 42, 111.5, 47),
        ("module", 8.5, 70, 48, 78.5), ("dots", 8.5, 85.5, 18, 93), ("green", 20, 85, 38, 89), ("green", 20, 90, 38, 94), ("amber", 39.5, 85, 47.5, 89), ("amber", 39.5, 90, 47.5, 94),
        ("dots", 8.5, 99.5, 18, 107), ("blue", 20, 99, 38, 103), ("blue", 20, 104, 38, 108), ("amber", 39.5, 99, 47.5, 103), ("amber", 39.5, 104, 47.5, 108),
        ("module", 80, 70, 120, 78.5), ("socket", 78, 85.5, 123, 89.5),
    ])  # fmt: skip


def exit_switch(s: Slab, on: bool) -> None:
    """Concrete pier with a plate: a wide sign lamp over a red button."""
    cast(s, (0.42, 0.42, 0.41), [], damp=0.25)
    s.repaint()
    button_plate(s, on, (0.5, 16, 31.5, 47.5), (5, 20, 27, 25.5), (12, 32, 21, 40))


def button_plate(s: Slab, on: bool, plate: tuple[float, float, float, float], sign: tuple[float, float, float, float], button: tuple[float, float, float, float]) -> None:
    grain = s.noise(0.5, 0.5, 1, 0.02)
    with s.window(plate[0] - 1, plate[1] - 1, plate[2] + 1, plate[3] + 1):
        d = s.box(*plate, 0.6)
        s.z = np.where(d < 0, -1.2, s.z)
        bevel(s, d, -0.15, 0.6)
        s.mix(inside(d), np.array([0.44, 0.445, 0.45]) * (1 + 0.06 * s.view(grain))[..., None], 0.32, 0.9)
    rivets(s, (plate[0] + 2, plate[2] - 2), (plate[1] + 2, plate[3] - 2), 0.75, 0.12)
    light(s, *sign, RED if on else (0.20, 0.012, 0.01), 0.65 if on else 0.03)
    light(s, *button, (0.25, 0.015, 0.012) if on else RED, 0.05 if on else 0.55, 0.8)


def gray_switch(s: Slab, on: bool) -> None:
    cast(s, (0.42, 0.42, 0.41), [(64, 71.5)], damp=0.25)
    s.repaint()
    button_plate(s, on, (16, 70, 48, 102), (21, 74, 43, 80), (28, 86, 37, 94))


RECIPES: dict[str, tuple[int, int, Callable[[Slab], None]]] = {
    "COMPTALL": (256, 128, console),
    "COMPUTE2": (256, 56, shelves),
    "COMP2": (256, 128, control_room),
    "COMPUTE1": (128, 128, cabinet),
    **{f"SW{1 + on}EXIT": (32, 72, partial(exit_switch, on=bool(on))) for on in (0, 1)},
    **{f"SW{1 + on}GRAY": (64, 128, partial(gray_switch, on=bool(on))) for on in (0, 1)},
}
