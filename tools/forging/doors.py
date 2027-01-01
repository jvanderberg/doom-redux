"""Doors and lifts: machined parts laid out where the originals drew them, in map units."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from functools import partial

import numpy as np
from PIL import ImageDraw

from forging.base import WHITE
from forging.episode import AMBER, LIME, hose, steel_wall, strip, tube
from forging.slab import Field, Rgb, Slab, smooth

Point = tuple[float, float]
RED: Rgb = (0.86, 0.045, 0.03)
COPPER: Rgb = (0.50, 0.295, 0.165)
BLACK: Rgb = (0.03, 0.03, 0.032)


# ---- parts ----
def inside(d: Field, soft: float = 0.06) -> Field:
    return smooth(soft, -soft, d)


def facet(s: Slab, points: Sequence[Point]) -> Field:
    """Distance to a convex outline given clockwise, negative inside."""
    out = np.full_like(s.x, -999)
    for (x0, y0), (x1, y1) in zip(points, [*points[1:], points[0]], strict=True):
        long = float(np.hypot(x1 - x0, y1 - y0))
        out = np.maximum(out, ((s.x - x0) * (y1 - y0) - (s.y - y0) * (x1 - x0)) / long)
    return out


def bevel(s: Slab, d: Field, top: float, edge: float, sunk: bool = False) -> None:
    """Flat-faced step with a straight chamfer, as a milling cutter leaves it."""
    t = np.clip(-d / edge, 0, 1)
    s.z = np.where(d < 0, s.z + (top - s.z) * t, s.z) if not sunk else np.where(d < 0, np.minimum(s.z, s.z + (top - s.z) * t), s.z)


def part(s: Slab, x0: float, y0: float, x1: float, y1: float, top: float, tone: Rgb | None = None, edge: float = 0.35, metal: float | None = None) -> None:
    """Squared block with a narrow chamfer."""
    with s.window(x0 - 1, y0 - 1, x1 + 1, y1 + 1):
        d = s.box(x0, y0, x1, y1, 0.15)
        bevel(s, d, top, edge)
        if tone is not None:
            s.mix(inside(d), tone, None, metal)


def slot(s: Slab, x0: float, y0: float, x1: float, y1: float, depth: float = -3.4, dark: float = 0.9) -> None:
    with s.window(x0 - 1, y0 - 1, x1 + 1, y1 + 1):
        d = s.box(x0, y0, x1, y1, 0.2)
        s.sink(d, depth, 0.25)
        s.mix(dark * smooth(0, -0.2, d), BLACK, 0.9, 0)


def frame(s: Slab, x0: float, y0: float, x1: float, y1: float, cut: float = 0.5, deep: float = 0.9) -> None:
    """Panel joint: a narrow groove round a rectangle, with a screw in each corner."""
    with s.window(x0 - 1, y0 - 1, x1 + 1, y1 + 1):
        d = np.abs(s.box(x0, y0, x1, y1, 0.3)) - cut / 2
        s.z -= deep * smooth(0.08, -0.08, d)
        s.mix(0.8 * inside(d), BLACK, 0.9, 0)
        if min(x1 - x0, y1 - y0) > 7:
            for x in (x0 + 1.5, x1 - 1.5):
                for y in (y0 + 1.5, y1 - 1.5):
                    s.bolt(x, y, 0.45, 0.25)


def rivets(s: Slab, xs: Sequence[float] | np.ndarray, ys: Sequence[float] | np.ndarray, r: float = 0.6, up: float = 0.4) -> None:
    for x in xs:
        for y in ys:
            with s.window(x - 2 * r, y - 2 * r, x + 2 * r, y + 2 * r):
                s.bolt(x, y, r, up)


def light(s: Slab, x0: float, y0: float, x1: float, y1: float, rgb: Rgb = RED, power: float = 0.4, rim: float = 0.55) -> None:
    """Lens in a squared steel bezel. Ribs are moulded into the glass."""
    with s.window(x0 - 2, y0 - 2, x1 + 2, y1 + 2):
        here = s.level((x0 + x1) / 2, (y0 + y1) / 2)
        outer = s.box(x0 - rim, y0 - rim, x1 + rim, y1 + rim, 0.3)
        bevel(s, outer, min(0.0, here + 0.45), 0.25)
        s.mix(inside(outer), (0.20, 0.20, 0.205), 0.35, 0.9)
        glass = s.box(x0, y0, x1, y1, 0.3)
        s.sink(glass, min(0.0, here + 0.45) - 0.35, 0.18)
        s.raise_(glass + 0.15, min(0.0, here + 0.4), 0.6)
        along = s.x if x1 - x0 > y1 - y0 else s.y
        rib = 0.75 + 0.25 * np.cos(along * 2 * np.pi / 0.8)
        s.mix(inside(glass), np.asarray(rgb) * (0.55 + 0.45 * rib)[..., None], 0.15, 0)
        s.glow = np.maximum(s.glow * (outer > 0), smooth(0, -0.5, glass) * power * rib)


def stripes(s: Slab, d: Field, pitch: float = 7, grit: Field | None = None) -> None:
    """Black and yellow warning paint inside an outline."""
    on = smooth(-0.06, 0.06, np.abs((s.x + s.y) % pitch - pitch / 2) - pitch / 4)[..., None]
    wear = 1.0 if grit is None else 1 - 0.85 * smooth(0.9, 1.3, s.view(grit))
    s.mix(inside(d) * wear, on * np.array([0.72, 0.47, 0.05]) + (1 - on) * np.array([0.045, 0.045, 0.045]), 0.5, 0)


def louvres(s: Slab, x0: float, y0: float, x1: float, y1: float, pitch: float = 2.0) -> None:
    """Pressed vents: each opening has its own hood."""
    for y in np.arange(y0, y1 - pitch * 0.6, pitch):
        with s.window(x0 - 1, y - 1, x1 + 1, y + pitch + 1):
            here = s.level(x0 - 0.6, y)
            d = s.box(x0, y, x1, y + pitch * 0.72, 0.2)
            hood = np.clip((s.y - y) / (pitch * 0.72), 0, 1)
            s.z = np.where(d < 0, here - 1.5 * (1 - hood) + 0.25 * hood, s.z)
            s.mix(inside(d) * smooth(0.45, 0.05, hood), BLACK, 0.9, 0)


def clamp(s: Slab, x0: float, x1: float, y: float, tone: Rgb) -> None:
    """Jaw gripping the leaf: an upper block, a dark gap and a lower lip."""
    with s.window(x0 - 2, y - 2, x1 + 2, y + 16):
        bevel(s, facet(s, [(x0, y + 1), (x0 + 1, y), (x1 - 1, y), (x1, y + 1), (x1, y + 6), (x1 - 2, y + 8), (x0 + 2, y + 8), (x0, y + 6)]), -0.15, 0.9)
        d = facet(s, [(x0 + 0.5, y + 6), (x1 - 0.5, y + 6), (x1 - 3, y + 9.5), (x0 + 3, y + 9.5)])
        s.sink(d, -3.3, 0.3)
        s.mix(smooth(0, -0.2, d), BLACK, 0.9, 0)
        d = s.box(x0 - 1, y + 11, x1 + 1, y + 14.2, 0.3)
        bevel(s, d, -0.3, 0.8)
        s.mix(inside(d), np.asarray(tone) * 1.15)
    rivets(s, (x0 + 1.9, x1 - 1.9), (y + 3,), 0.7, 0.12)


def arch(s: Slab, x0: float, x1: float, top: float) -> None:
    """Low dark opening at the foot, its roof studded with bolts."""
    with s.window(x0 - 2, top - 2, x1 + 2, s.h):
        d = facet(s, [(x0, 130), (x0, top + 2.5), (x0 + 3, top), (x1 - 3, top), (x1, top + 2.5), (x1, 130)])
        bevel(s, d - 0.8, -0.1, 0.5)
        s.sink(d, -2.6, 0.5)
        s.mix(smooth(-0.1, -0.4, d), (0.09, 0.09, 0.09), 0.7, 0.3)
    rivets(s, np.arange(x0 + 4, x1 - 3, 4), (top + 3.4,), 0.7, 0.5)


def streaks(s: Slab, runs: Sequence[tuple[float, float, float, float, float]]) -> None:
    """Rust run down the metal: x, top, bottom, width and strength of each."""
    thread, grit = s.noise(1.3, 1.0, 1, 0.05), s.noise(1.6, 0.9)
    wander = 0.5 * s.noise(18, 1.6, 1, 0.5)
    mask = np.zeros_like(s.x)
    for x, y0, y1, wide, power in runs:
        side = np.abs(s.x - x + wander) - wide / 2 - 0.25 * thread
        fade = smooth(y0 - 0.6, y0 + 0.8, s.y) * smooth(y1 + 3, y1 - 0.45 * (y1 - y0), s.y + 2 * grit)
        mask = np.maximum(mask, smooth(0.45, -0.35, side) * fade * power)
    mask = np.clip(mask * (0.85 + 0.25 * grit), 0, 1)
    s.mix(mask, s.rusty(1.05), 0.9, 0)
    s.z += 0.05 * mask * grit


def steel(s: Slab, tone: Rgb, bare: float = 0.35) -> None:
    """Even satin paint over steel, with fine brushing."""
    s.rgb[:] = tone
    s.rough[:] = 0.44
    s.metal[:] = bare
    s.tint(0.03 * s.noise(20, 1.8) + 0.035 * s.noise(0.6, 0.5, 1, 0.02) + 0.02 * s.noise(0.4, 0.4))


# ---- big doors ----
def belly(s: Slab, tone: np.ndarray) -> None:
    """What the large door and the lift share: a leaf with a milled eight-sided field full of fittings."""
    dark = tone * 0.72
    field = facet(s, [(33, 18.5), (92, 18.5), (113, 39), (113, 93), (93, 110.5), (43, 110.5), (16, 93), (16, 39)])
    bevel(s, field, -2.0, 1.7, sunk=True)
    s.mix(smooth(-1.5, -1.7, field), tone * 0.9)
    for x0, x1, y0, y1 in ((20, 29, 41, 53), (31, 47, 24, 34.5), (68.5, 74.5, 21, 58), (76, 81.5, 21, 58), (83.5, 92, 24, 59), (55, 66, 46, 60), (53, 67, 96, 107), (70, 80, 97, 107), (82, 91, 77, 87)):
        part(s, x0, y0, x1, y1, -1.15, tone * 1.04, 0.6)
    for x in (71.5, 78.7, 87.7):
        slot(s, x - 0.5, 25, x + 0.5, 55, -2.3)
    part(s, 30, 35.5, 46, 42.5, -0.8, dark)
    louvres(s, 31, 36.6, 45, 42, 1.9)
    part(s, 57, 28.5, 63.5, 39.5, -0.9, dark)
    for y in (31, 33.5, 36):
        slot(s, 58.5, y, 62, y + 0.9, -1.8)
    part(s, 47, 42, 67, 45, -0.7, dark)
    rivets(s, np.arange(49, 66.5, 2), (43.5,), 0.42, 0.35)


def blast(s: Slab, paint: Rgb) -> None:
    """Vertical-lift blast door: instrument lintel, riveted guides, milled leaf and a striped foot."""
    tone = np.asarray(paint)
    dark = tone * 0.62
    steel(s, paint)
    grit = s.noise(2.5, 1.0)
    s.z -= 3.2
    # Leaf and the guides it runs in.
    part(s, 8.3, 15, 119.7, 112, -0.7, None, 0.5)
    belly(s, tone)
    for x0, x1 in ((0.4, 7.4), (120.6, 127.6)):
        part(s, x0, 15, x1, 111.5, -1.1, dark, 0.5)
        for y in np.arange(17.5, 110, 6.0):
            slot(s, x0 + 2, y, x1 - 2, y + 2.7, -2.5)
    rivets(s, (11, 117.2), np.arange(19.5, 78, 6.0), 0.7, 0.45)
    rivets(s, (16.5, 22.5, 28.5), (19.8,), 0.55, 0.4)
    rivets(s, (16.5,), (25.8, 31.8), 0.55, 0.4)
    # Lintel.
    part(s, 0.4, 0.4, 127.6, 13.6, -0.45, None, 0.5)
    frame(s, 1.5, 1.5, 8, 12.5)
    for x in (14, 18, 27.5):
        slot(s, x, 2.6, x + 2.2, 12.2, -2.4)
    part(s, 21.3, 2.4, 26.3, 12.4, -0.1, dark)
    frame(s, 32.5, 3.6, 53, 9, 0.4)
    rivets(s, np.arange(34.5, 52, 2), (6.3,), 0.4, 0.35)
    part(s, 55.5, 0.8, 63.5, 7.8, 0, tone * 1.15)
    part(s, 65, 1, 82, 4.3, -0.05, tone * 1.05)
    for x in np.arange(65.5, 82, 2):
        part(s, x, 5, x + 1, 7.8, -0.1, COPPER, 0.2, 0.9)
    for x in np.arange(65.5, 89, 2.2):
        slot(s, x, 9.4, x + 1.1, 13.9, -2.6)
    frame(s, 92.5, 1.6, 98.6, 12.6, 0.5)
    part(s, 89.8, 2.9, 95, 5.6, -0.05, dark)
    frame(s, 101.5, 1.2, 115.5, 13, 0.4)
    frame(s, 121, 1.5, 126.5, 12.5)
    # Fittings in the field.
    clamp(s, 56, 67.5, 61, tone)
    clamp(s, 83, 92, 61, tone)
    clamp(s, 99, 112.5, 61, tone)
    part(s, 71, 61, 79.5, 73, -0.5, tone * 1.05)
    for x in (72.6, 76.9):
        part(s, x, 67, x + 1.1, 71.8, -0.1, COPPER, 0.3, 0.9)
    for m in (tube(s, 50.3, 1.1, -0.7, 20, 57), tube(s, 56.3, 0.9, -0.8, 19, 42)):
        s.mix(m, tone * 1.1, 0.35, 0.8)
    for x, r in ((41.2, 0.9), (49.8, 0.9)):
        s.mix(tube(s, x, r, -0.9, 59, 109), tone * 0.95, 0.35, 0.8)
    for x0, y0, x1, lean in ((54, 88, 68, 2), (83, 88, 92, 3), (67, 91, 84, 3)):
        with s.window(x0 - 2, y0 - 2, x1 + 2, y0 + 6):
            d = facet(s, [(x0, y0), (x1, y0), (x1 - lean, y0 + 3.4), (x0 + lean, y0 + 3.4)])
            bevel(s, d - 0.7, -0.7, 0.5)
            s.sink(d, -3.4, 0.3)
            s.mix(smooth(0, -0.2, d), BLACK, 0.9, 0)
    rivets(s, (84, 88, 92), (85.5,), 0.6, 0.4)
    part(s, 9.8, 80.5, 38.5, 99.5, -0.25, None, 0.5)
    louvres(s, 12, 84, 28.5, 95, 2.4)
    for x in (31.5, 34, 36.5):
        slot(s, x - 0.5, 84, x + 0.5, 87.5, -1.6)
    frame(s, 30.5, 90, 37, 97.5, 0.4)
    for x in (17, 21, 33.5):
        slot(s, x - 0.6, 103, x + 0.6, 109, -2.2)
    part(s, 96.5, 87.5, 116, 111, -0.35, tone * 1.02, 0.5)
    frame(s, 97.8, 88.8, 114.7, 109.8, 0.4)
    # Display: an L of bars behind a dark window.
    for x0, y0, x1, y1 in ((31, 55.5, 37.5, 78), (25, 68.5, 37.5, 78)):
        part(s, x0 - 0.8, y0 - 0.8, x1 + 0.8, y1 + 0.8, -0.2, dark, 0.4)
    for x0, y0, x1, y1 in ((31, 55.5, 37.5, 78), (25, 68.5, 37.5, 78)):
        slot(s, x0, y0, x1, y1, -1.5, 1)
    # Foot.
    part(s, 0.4, 112.6, 127.6, 127.6, -0.35, None, 0.8)
    for x0, x1 in ((15, 48.5), (81, 114.5)):
        with s.window(x0 - 2, 115, x1 + 2, 126):
            d = facet(s, [(x0, 116.8), (x1, 116.8), (x1 - 5.5, 123.2), (x0 + 5.5, 123.2)])
            bevel(s, d - 0.9, 0, 0.5)
            s.sink(d, -0.7, 0.3)
            stripes(s, d + 0.15, 7, grit)
    with s.window(99, 88, 116, 99):
        sign = s.box(101, 90, 114, 96.5, 0.3)
        bevel(s, sign - 0.6, 0, 0.3)
        stripes(s, sign, 6.5, grit)
    rivets(s, np.arange(54.5, 76, 4), (117.6,), 0.7, 0.45)
    arch(s, 50, 78, 121.5)
    frame(s, 2.3, 114.6, 12.7, 125.6, 0.4)
    frame(s, 115.3, 114.6, 125.7, 125.6, 0.4)
    s.weather(chips=0.75, rust=0.45, grime=0.7, scratches=110, runs=10)
    streaks(s, [(50.3, 17, 57, 1.1, 0.8), (56.4, 17, 34, 1, 0.7), (64.8, 43, 82, 1.6, 0.9), (97.4, 16, 76, 1, 0.7), (111.3, 16, 40, 0.9, 0.6), (118.4, 16, 32, 0.8, 0.6), (103.8, 24, 88, 2.4, 1), (106.5, 36, 84, 1.2, 0.9), (67.3, 98, 116, 1, 0.8), (25.3, 103, 120, 0.9, 0.7), (99.5, 110, 118, 0.9, 0.7), (104, 110, 119, 1.6, 0.7), (24.6, 25, 36, 1.4, 0.6), (1, 16, 50, 1, 0.5), (127, 16, 50, 1, 0.5)])
    for y in (2.6, 6.5, 10.4):
        light(s, 104, y, 113, y + 1.7)
    light(s, 55, 9.2, 64, 11)
    for x in (15.1, 19.1, 23.8, 28.6):
        light(s, x - 0.5, 1.3, x + 0.5, 2.1, power=0.35, rim=0.3)
    for x in (44.1, 46.5):
        light(s, x - 0.45, 53, x + 0.45, 57.8, rim=0.35)
    for y in (85, 89, 93, 100):
        light(s, 43, y, 48, y + 1.6)
    for x in (7, 115):
        for y in (100, 103):
            light(s, x + 0.2, y, x + 5, y + 1.5)
    for x in (4, 8, 117, 121):
        light(s, x, 116.4, x + 2.9, 117.3, power=0.35, rim=0.35)
        light(s, x, 119.8, x + 2.9, 123.4)
    for x0, y0, x1, y1 in ((32, 58, 34.8, 60), (32, 61, 34.8, 63), (32, 64, 34.8, 66), (33.9, 58, 34.8, 77), (26, 71, 34.8, 72.8), (26, 74.2, 34.8, 76.2)):
        with s.window(x0 - 1, y0 - 1, x1 + 1, y1 + 1):
            d = inside(s.box(x0, y0, x1, y1, 0.1)) * (np.abs(s.x % 0.5 - 0.25) < 0.2)
            s.mix(d, RED, 0.15, 0)
            s.glow = np.maximum(s.glow, 0.3 * d)
    for y in (58, 61, 64):
        light(s, 29, y, 29.9, y + 0.9, rim=0.3)


def lift(s: Slab) -> None:
    """Lift front: two bright rams in copper glands either side of the service plate."""
    tone = np.array([0.32, 0.325, 0.33])
    dark = tone * 0.62
    steel(s, tone)
    grit = s.noise(2.5, 1.0)
    s.z -= 3.3
    part(s, 0.4, 0.4, 127.6, 6.6, -0.5, None, 0.5)
    for x in np.arange(3, 126, 8.0):
        slot(s, x, 1.6, x + 1, 5.6, -1.8)
    part(s, 0.4, 8, 127.6, 22.5, -0.7, None, 0.5)
    part(s, 27, 24, 100.5, 111, -0.7, None, 0.5)
    with s.window(28, 24, 100, 111):
        field = facet(s, [(46, 27), (78, 27), (93, 42), (93, 90), (77, 108.5), (50, 108.5), (38, 96), (38, 35)])
        bevel(s, field, -2.0, 1.5, sunk=True)
    for x0, x1 in ((0.4, 6.8), (121.2, 127.6)):
        part(s, x0, 24, x1, 111, -0.8, None, 0.5)
    rivets(s, (3.5, 124.5), np.arange(28, 104, 7), 0.9, 0.5)
    # Service plate.
    part(s, 47, 27, 71.5, 31, -0.9, dark)
    for x0, x1, y0, y1 in ((40, 46, 33, 56), (53.5, 58.5, 33, 42), (60, 66, 33, 42), (74, 79, 45, 60), (81, 88.5, 45, 60), (57.5, 64, 47, 60), (52, 62, 92, 105), (64.5, 75, 96, 106)):
        part(s, x0, y0, x1, y1, -1.1, tone * 1.06, 0.6)
    for x in (43, 76.5, 84.7):
        slot(s, x - 0.5, 47, x + 0.5, 55, -2.2)
    part(s, 50, 42.5, 69, 45.5, -0.7, dark)
    rivets(s, np.arange(52, 69, 2.5), (44,), 0.45, 0.35)
    hose(s, [(78, 26), (78, 30), (89.5, 42), (89.5, 59)], 1.5, -0.4, tuple(tone * 0.8), 0, 0.8)
    for y in (30.5, 41.5, 49.5):  # cable brackets
        with s.window(28, y - 2, 39, y + 8):
            bevel(s, facet(s, [(29, y), (37, y), (36, y + 4.5), (30, y + 4.5)]), -0.1, 0.7)
        rivets(s, (30.7, 35.2), (y + 2,), 0.55, 0.1)
    clamp(s, 63, 71.5, 62, tone)
    clamp(s, 75, 92.5, 62, tone)
    rivets(s, (75.5, 80.5, 85.5, 90.5), (78.6,), 0.75, 0.4)
    rivets(s, (31.5, 36.5, 41.5, 46.5), (84.5, 109), 0.8, 0.45)
    part(s, 37, 58, 56, 82, -0.35, tone * 1.05, 0.5)
    frame(s, 38.2, 59.2, 54.8, 80.8, 0.4)
    louvres(s, 30.5, 88, 37, 95, 2.0)
    for x0, y0, x1 in ((52, 88, 62), (63, 91, 80), (81, 87.5, 88)):
        with s.window(x0 - 2, y0 - 2, x1 + 2, y0 + 6):
            d = facet(s, [(x0, y0), (x1, y0), (x1 - 2.5, y0 + 3.2), (x0 + 2.5, y0 + 3.2)])
            bevel(s, d - 0.7, -0.7, 0.5)
            s.sink(d, -3.4, 0.3)
            s.mix(smooth(0, -0.2, d), BLACK, 0.9, 0)
    with s.window(38, 59, 55, 68):
        sign = s.box(40, 61, 53, 66, 0.3)
        bevel(s, sign - 0.6, 0, 0.3)
        stripes(s, sign, 7.5, grit)
    # Instrument band.
    frame(s, 31, 9, 50, 13, 0.4)
    for x in np.arange(33.5, 56, 4):
        slot(s, x - 1.5, 18, x - 0.4, 22.4, -2.4)
        part(s, x, 18.2, x + 1.2, 21.6, -0.1, (0.5, 0.5, 0.5), 0.2, 1)
    for x0, x1 in ((57, 64.5), (65.5, 73)):
        frame(s, x0, 9, x1, 21.3, 0.4)
    part(s, 77.8, 9, 91.3, 21.5, -0.35, dark)
    for y in (11.2, 15.2, 19.2):
        with s.window(77, y - 3, 92, y + 3):
            s.mix(tube(s, y, 1.45, 0, 79, 90, across=True), (0.47, 0.34, 0.25), 0.4, 0.2)
            s.mix(tube(s, y, 1.2, -0.1, 79, 81, across=True), COPPER, 0.35, 0.9)
            s.mix(tube(s, y, 1.2, -0.1, 88, 90, across=True), COPPER, 0.35, 0.9)
    # Foot.
    part(s, 0.4, 112, 127.6, 127.6, -0.45, None, 0.8)
    rivets(s, [*np.arange(8, 30, 5), *np.arange(54, 76, 5), *np.arange(98, 120, 5)], (116.6,), 0.75, 0.45)
    rivets(s, (38.5, 43.5, 83.5, 88.5), (121,), 0.75, 0.45)
    for x0, x1 in ((4, 32.5), (49, 78), (94, 123)):
        arch(s, x0, x1, 121.5)
    s.weather(chips=0.6, rust=0.4, grime=0.8, scratches=110, runs=10)
    for x in (15.5, 111.5):  # rams go on last: they are kept greased and clean
        with s.window(x - 12, 7, x + 12, 112):
            s.mix(smooth(8.6, 8.4, np.abs(s.x - x)) * (s.y > 23) * (s.y < 111), (0.05, 0.05, 0.052), 0.7, 0.3)
            s.z = np.where((np.abs(s.x - x) < 8.5) & (s.y > 23) & (s.y < 111), -3.6, s.z)
            turn = lambda r, x=x: np.sqrt(np.clip(1 - ((s.x - x) / r) ** 2, 0, 1))  # noqa: E731
            s.mix(tube(s, x, 5.6, -0.25, 22, 99), np.array([0.56, 0.565, 0.57]) * (0.35 + 0.65 * turn(5.7))[..., None], 0.2, 1)
            for y0, y1, r in ((8.2, 16.4, 9.8), (17.2, 21.2, 8.3), (98, 107, 5.9), (107.4, 110.8, 9.3)):
                m = tube(s, x, r, 0, y0, y1)
                s.z -= 0.35 * m * smooth(0.5, 0.0, np.minimum(s.y - y0, y1 - s.y))
                ring = 1 - 0.3 * smooth(0.25, 0.1, np.abs((s.y - y0) % 3.2 - 1.6))
                s.mix(m, np.asarray(COPPER) * (ring * (0.45 + 0.75 * turn(r + 0.1)))[..., None], 0.3, 0.95)
    for x in (7.3, 20.9, 103.3, 116.9):
        for y in (100.2, 103.4):
            light(s, x + 0.2, y, x + 2.8, y + 1.4)
    for y in (100.2, 103.4):
        light(s, 31.2, y, 35.8, y + 1.4)
    for x in np.arange(32.5, 49, 2):
        light(s, x - 0.45, 14.3, x + 0.45, 16.3, rim=0.3)
    light(s, 57.8, 11.3, 62.6, 13.4, LIME, 0.4)
    light(s, 66.5, 17.3, 71.5, 18.7, AMBER, 0.45)
    for y in (70.3, 73.3):
        light(s, 54.2, y, 56.6, y + 1.4)
    for x, rgb in ((47.5, (0.45, 0.03, 0.025)), (49.5, (0.03, 0.05, 0.5))):
        hose(s, [(x, 52.5), (x, 58)], 0.55, -0.1, rgb)
        part(s, x - 0.7, 51.8, x + 0.7, 53, 0, (0.4, 0.4, 0.4), 0.2, 1)


# ---- steel doors ----
def shutter_pins(s: Slab, x0: float, x1: float, y: float, drop: float) -> None:
    """Latch: a stepped housing with two copper pins running into a keeper."""
    mid = (x0 + x1) / 2
    with s.window(x0 - 2, y - 2, x1 + 2, y + 20):
        bevel(s, facet(s, [(x0, y), (x1, y), (x1, y + 3), (x1 - 1.3, y + 4.5), (x0 + 1.3, y + 4.5), (x0, y + 3)]), 0, 0.5)
        for x in (mid - 2, mid + 2):
            s.sink(s.box(x - 1, y + 4.2, x + 1, y + 4.5 + drop, 0.2), -2.8, 0.25)
            s.mix(tube(s, x, 0.65, -0.5, y + 4, y + 4.5 + drop), COPPER, 0.28, 0.95)
        bevel(s, s.box(x0 + 0.8, y + 4.5 + drop, x1 - 0.8, y + 7.5 + drop, 0.2), -0.1, 0.5)
        s.mix(inside(s.box(x0 + 0.8, y + 4.5 + drop, x1 - 0.8, y + 7.5 + drop, 0.2)), (0.5, 0.5, 0.51))
    rivets(s, (mid - 2, mid + 2), (y + 2,), 0.5, 0.05)


def keyway(s: Slab, x: float, y0: float, y1: float) -> None:
    """Narrow milled groove ending in a round pin."""
    with s.window(x - 2, y0 - 2, x + 2, y1 + 1):
        d = s.box(x - 0.45, y0, x + 0.45, y1, 0.4)
        s.sink(d, -2.4, 0.25)
        s.mix(smooth(0, -0.2, d), (0.07, 0.07, 0.07), 0.8, 0.3)
        s.bolt(x, y0, 0.75, 0.4)


def sheet(s: Slab) -> None:
    """Brushed stainless, flat rather than dished, in two tempers."""
    steel_wall(s, 999)
    s.z[:] = -0.75
    s.tint(0.05 * s.noise(3, 1.0, 1, 0.01))


def cargo(s: Slab) -> None:
    """Steel cargo door carrying the company plate."""
    sheet(s)
    field = s.box(25.5, 8.5, 105, 89, 0.3)
    bevel(s, -field, -0.25, 0.9)
    s.z = np.where(np.abs(field) < 0.25, -2.0, s.z)
    for x in (33.5, 49.5, 65.5, 81.5, 97.5):
        keyway(s, x, 12.5, 22.5)
        keyway(s, x, 85, 93)
    for y0, y1 in ((68.6, 70.6), (71.6, 74)):
        part(s, 26, y0, 104.5, y1, -0.1, (0.52, 0.525, 0.53), 0.4)
    for x in (40.5, 57.5, 72.5, 88.5):
        shutter_pins(s, x - 4.3, x + 4.3, 74.3, 5)
    for x in (30, 48.8, 64.8, 80.5, 97):
        slot(s, x - 1.6, 77.5, x + 1.6, 78.4, -1.8)
    with s.window(94, 23, 128, 66):  # hinge: three knuckles on a copper-lined pin
        s.z = np.where(inside(s.box(94.5, 24, 113, 65, 0.2)) > 0.5, -2.6, s.z)
        for x in np.arange(96, 113, 2.1):
            s.mix(tube(s, x, 1, -1.5, 24, 64), np.asarray(COPPER) * (0.85 if int(x) % 2 else 1.1), 0.35, 0.9)
        for y in (24, 40, 55):
            d = s.box(94.5, y, 113, y + 8.6, 0.3)
            bevel(s, d, 0, 0.7)
            s.mix(inside(d), (0.5, 0.505, 0.51), 0.3, 1)
    for y in (24, 40, 55):
        keyway(s, 99.2, y + 3, y + 7)
        keyway(s, 110.3, y + 3, y + 7)
    s.weather(chips=0.25, rust=0.35, grime=0.6, scratches=190, runs=9)
    plate = s.box(17, 24, 94.6, 64, 0.3)
    bevel(s, plate, 0, 0.35)
    enamel = np.array([0.31, 0.235, 0.135]) * (1 + 0.05 * s.noise(3, 1.1) + 0.04 * s.noise(14, 1.7))[..., None]
    s.mix(inside(plate), enamel, 0.42, 0)

    def art(draw: ImageDraw.ImageDraw, k: float) -> None:
        def box(x0: float, y0: float, x1: float, y1: float, r: float, fill: int) -> None:
            draw.rounded_rectangle((x0 * k, y0 * k, x1 * k, y1 * k), r * k, fill=fill)

        def poly(points: Sequence[Point], fill: int) -> None:
            draw.polygon([(x * k, y * k) for x, y in points], fill=fill)

        for x0, x1 in ((38, 69), (63, 92)):
            draw.ellipse((x0 * k, 33 * k, x1 * k, 48 * k), fill=255)
        poly([(58.5, 37), (58.5, 44), (77, 40.5)], 0)
        box(39, 42, 53, 60, 4.5, 255)  # U
        box(43, 30, 49, 56.3, 2.4, 0)
        box(78, 50, 96, 60, 4.5, 255)  # C
        box(82, 53, 98, 57, 1.8, 0)
        draw.rectangle((90 * k, 49 * k, 97 * k, 61 * k), fill=0)
        draw.rectangle((38 * k, 41 * k, 54 * k, 50 * k), fill=0)
        poly([(59, 60), (66, 50), (72, 50), (72, 60), (68, 60), (68, 57.4), (65.2, 57.4), (63.4, 60)], 255)  # A
        poly([(66.3, 54.9), (68, 52.4), (68, 54.9)], 0)
        for x0, x1 in ((38, 69), (63, 92)):  # the letters' clearing cut into the mark
            draw.chord((x0 * k, 33 * k, x1 * k, 48 * k), 0, 360, fill=255)
        poly([(58.5, 37), (58.5, 44), (77, 40.5)], 0)

    rub = smooth(1.3, 1.7, s.noise(5, 1.1) + 0.4 * s.noise(0.9, 0.7))
    mark = s.stamp(art) * inside(plate) * (1 - 0.9 * rub)
    s.mix(mark, (0.60, 0.49, 0.345), 0.5, 0)
    s.z -= 0.1 * mark
    scar = s.lines(70, (2, 9), 0.1, (-30, 30)) * inside(plate)
    s.mix(0.6 * scar + 0.8 * rub * smooth(1.5, 0.4, -plate) * inside(plate), (0.5, 0.5, 0.5), 0.35, 0.9)
    rivets(s, (19.5, 92), (26.5, 61.5), 0.8, 0.0)
    for x in (19.5, 92):
        for y in (26.5, 61.5):
            s.mix(inside(s.disc(x, y, 0.8)), (0.45, 0.45, 0.45), 0.3, 1)


def shutter(s: Slab) -> None:
    """Small brushed door with a latch."""
    sheet(s)
    field = s.box(8.5, 8.5, 56.5, 64, 0.3)
    bevel(s, -field, -0.2, 0.9)
    s.z = np.where(np.abs(field) < 0.25, -2.0, s.z)
    part(s, 9, 57, 56, 59.2, -0.15, (0.5, 0.505, 0.51), 0.4)
    for x in (16.5, 24.5, 32.5, 40.5, 48.5):
        keyway(s, x, 11.6, 21)
        keyway(s, x, 61, 68)
    with s.window(44, 30, 64, 46):
        d = s.box(46, 32.5, 63, 41, 0.3)
        bevel(s, d, 0, 0.7)
        s.mix(inside(d), (0.5, 0.505, 0.51))
    keyway(s, 50.5, 35.5, 39)
    keyway(s, 60.5, 35.5, 39)
    shutter_pins(s, 46, 55, 41.5, 6)
    s.weather(chips=0.2, rust=0.3, grime=0.6, scratches=190, runs=8)


def crate(s: Slab) -> None:
    """Galvanised sheet behind a heavy painted casting with six windows."""
    sheet(s)
    s.z[:] = -2.6
    windows = [
        [(6, 6), (22.5, 13), (22.5, 14.3), (6, 14.3)],
        [(58, 6), (58, 14.3), (41.5, 14.3), (41.5, 13)],
        [(22, 6), (42, 6), (36.5, 10.5), (27.5, 10.5)],
        [(6, 25), (21, 25), (21, 32.5), (6, 46.5)],
        [(43, 25), (58, 25), (58, 46.5), (43, 32.5)],
        [(27.5, 37.5), (36.5, 37.5), (55.5, 58), (8.5, 58)],
    ]
    solid = -np.min([facet(s, w) for w in windows], 0)
    casting = np.maximum(solid, s.box(0.2, 0.2, 63.8, 64, 0.5))
    bevel(s, casting, 0, 0.9)
    pits = smooth(1.6, 2.3, s.noise(1.0, 0.7))
    face = inside(casting)
    s.z -= face * (0.16 * pits - 0.03 * s.noise(1.2, 0.8))
    tone = np.array([0.40, 0.31, 0.235]) * (1 + 0.05 * s.noise(10, 1.5) + 0.05 * s.noise(0.7, 0.5))[..., None]
    s.mix(face, tone, 0.55, 0)
    s.mix(0.5 * face * pits, tone * 0.5, 0.9)
    rivets(s, (3, 61), (3, 19.5, 35, 50, 61), 0.9, 0.0)
    for x, y in ((31.9, 20), (24, 20), (40, 20), (18, 43), (46, 43)):
        rivets(s, (x,), (y,), 1.1, 0.0)
    part(s, 0.2, 64.8, 63.8, 71.8, -0.2, (0.47, 0.475, 0.48), 0.6, 0.95)
    slot(s, 2, 68, 62, 69, -1.4)
    s.weather(chips=0.8, rust=0.5, scratches=130, runs=9)


def exit_lock(s: Slab) -> None:
    """Exit door: turbine above a warning window, hoses slung either side, rams, lamps and a light tube."""
    olive, pale, black = np.array([0.33, 0.35, 0.25]), np.array([0.50, 0.49, 0.38]), (0.05, 0.05, 0.048)
    s.z -= 3.8
    s.rgb[:] = (0.035, 0.035, 0.032)
    s.rough[:] = 0.6
    part(s, 0.4, 0.4, 62, 71.6, -3.1, (0.075, 0.075, 0.068), 0.5)
    for x0, x1 in ((6.5, 11.5), (52.5, 57.5)):  # cylinder heads
        part(s, x0, 2, x1, 16, -1.2, olive, 1.2, 0.5)
        for y in np.arange(4, 15, 2.2):
            slot(s, x0 + 0.8, y, x1 - 0.8, y + 0.9, -2.2)
    for x in (4, 59.5):
        s.mix(tube(s, x, 1.3, -0.9, 1, 19), pale, 0.32, 0.9)
    part(s, 14, 0.5, 49.5, 23.5, -1.6, olive * 0.8, 1.0, 0.5)
    for x0, x1 in ((14.2, 17.8), (45.4, 49)):
        part(s, x0, 7, x1, 21.5, -0.4, pale, 0.7, 0.8)
    part(s, 13, 0.4, 50, 5.5, -0.5, pale * 0.9, 0.8, 0.5)
    with s.window(17, 0, 46, 25):  # turbine
        u, v = (s.x - 31.5) / 11.6, (s.y - 11.2) / 9.6
        r, turn = np.hypot(u, v), np.arctan2(v, u)
        rim = (np.abs(r - 0.92) - 0.13) * 10
        bowl = (r - 0.82) * 10
        s.sink(bowl, -3.5, 0.4)
        s.mix(smooth(0, -0.3, bowl), black, 0.5, 0.5)
        blade = smooth(0.1, 0.42, np.sin(turn * 11 + 3 * r)) * (r > 0.3) * (r < 0.78)
        s.z += 1.5 * blade
        s.mix(blade, olive * 1.1, 0.35, 0.9)
        s.raise_((r - 0.3) * 10, -0.7, 1.5)
        s.mix(smooth(0.31, 0.29, r), pale, 0.3, 0.9)
        s.raise_(rim, 0, 1.2)
        s.mix(inside(rim), pale, 0.3, 0.95)
    for k in range(10):
        rivets(s, (31.5 + 10.7 * np.cos(k * np.pi / 5),), (11.2 + 8.9 * np.sin(k * np.pi / 5),), 0.55, 0.0)
    with s.window(23, 24, 41, 34):  # fluted neck
        s.mix(tube(s, 31.5, 7.8, -1.0, 24.5, 34), olive, 0.35, 0.8)
        s.z -= 0.5 * smooth(0.3, 0.1, np.abs(s.x % 2.2 - 1.1)) * (np.abs(s.x - 31.5) < 7)
    for flip in (1, -1):
        at = lambda x, f=flip: x if f > 0 else 63 - x  # noqa: E731
        hose(s, [(at(x), y) for x, y in ((12, 15), (8.5, 21), (5.2, 27), (4.4, 33), (5.5, 39), (9, 45), (14, 50), (19, 53))], 2.5, -0.1, tuple(pale), 1.7, 0.6)
        hose(s, [(at(x), y) for x, y in ((14.2, 31), (13.3, 36), (14.8, 41), (17, 45))], 1.5, -0.9, tuple(olive), 0, 0.8)
        hose(s, [(at(20.3), 32), (at(20.3), 37)], 0.8, -0.5, tuple(pale), 0, 0.9)
        x0, x1 = sorted((at(0.5), at(14)))
        part(s, x0, 53.5, x1, 60, -0.7, olive * 1.1, 1.3, 0.6)
        s_x0, s_x1 = sorted((at(1.5), at(12)))
        slot(s, s_x0, 61, s_x1, 62.5, -3.4)
    with s.window(18, 31, 45, 51):  # window
        d = s.box(20.5, 32.8, 42.5, 49.2, 3.5)
        bevel(s, d, 0, 0.9)
        s.mix(inside(d), pale, 0.32, 0.9)
        glass = s.box(22.8, 35.2, 40.2, 47, 2)
        s.sink(glass, -0.9, 0.35)
        band = np.abs((s.x - 31.5) + 0.95 * (s.y - 41.1)) * 0.72 - 3.4
        m = smooth(-0.05, -0.3, glass)
        s.mix(m, (0.27, 0.17, 0.085), 0.2, 0)
        s.mix(m * inside(band), (0.95, 0.66, 0.06), 0.2, 0)
        s.glow = np.maximum(s.glow, 0.05 * m * inside(band))
    part(s, 16.5, 54.5, 46.5, 64, -0.5, olive, 0.8, 0.6)
    for x in np.arange(18.2, 46, 3.9):
        part(s, x, 51.5, x + 1.7, 56, -0.1, pale, 0.4, 0.9)
    for y in (58, 60.2, 62.4):
        slot(s, 18.5, y, 44.5, y + 0.8, -2)
    with s.window(0, 63, 64, 72):
        d = facet(s, [(3, 73), (3, 69), (6.5, 65.3), (56.5, 65.3), (60, 69), (60, 73)])
        bevel(s, d, -0.2, 1)
        s.mix(inside(d), pale * 0.95, 0.35, 0.8)
        s.sink(s.box(7, 68, 56, 80, 0.3), -0.9, 0.4)
        s.z -= 0.35 * smooth(0.45, 0.2, np.abs(s.x % 2 - 1)) * (s.box(7, 68, 56, 80, 0.3) < -0.4)
    for x in (69.3, 105.5):  # rams
        s.mix(tube(s, x, 1.9, -0.6, 0, 72), pale, 0.22, 1)
        for y0, y1, r in ((0, 4.5, 3), (28.5, 33, 3), (34.5, 36.5, 2.6), (52, 59.5, 3.1), (66, 72, 2.7)):
            m = tube(s, x, r, 0, y0, y1)
            s.z -= 0.4 * m * smooth(0.4, 0, np.minimum(s.y - y0, y1 - s.y))
            s.mix(m, olive, 0.35, 0.8)
    for x in (83.8, 92):  # tanks
        s.mix(tube(s, x, 3.9, -0.2, 0, 24.5), np.array([0.62, 0.61, 0.55]) * (0.35 + 0.65 * np.sqrt(np.clip(1 - ((s.x - x) / 4) ** 2, 0, 1)))[..., None], 0.16, 1)
        s.mix(tube(s, x, 4.05, -0.1, 24.5, 31), olive, 0.4, 0.6)
        for y in (6, 24.3):
            m = tube(s, x, 4.1, 0, y, y + 1.3)
            s.mix(m, olive * 0.7, 0.35, 0.9)
    for x in (79.4, 83.4, 91.4, 95.4):
        s.mix(tube(s, x, 0.95, -0.8, 46, 72), pale, 0.22, 1)
        for y in (55, 63):
            s.mix(tube(s, x, 1.45, -0.5, y, y + 3), COPPER, 0.3, 0.9)
    for x0 in (76.2, 88.3):
        for y0 in (31.8, 39.6):
            part(s, x0, y0, x0 + 10.6, y0 + 6.6, -0.3, pale, 0.6, 0.9)
            slot(s, x0 + 1.4, y0 + 1.3, x0 + 9.2, y0 + 5.3, -1.0)
    s.tint(0.05 * s.noise(10, 1.5) + 0.04 * s.noise(0.7, 0.5))
    s.weather(chips=0.3, rust=0.4, grime=0.8, scratches=90, runs=7)
    for x0 in (76.2, 88.3):
        for y0 in (31.8, 39.6):
            light(s, x0 + 1.9, y0 + 2.2, x0 + 8.7, y0 + 4.3, rim=0.3)
    strip(s, [(114, 3, 125.5, 69)], WHITE, 112, 128)
    rivets(s, (112.9, 126.9), (2, 20, 36, 52, 70), 0.55, 0.3)


RECIPES: dict[str, tuple[int, int, Callable[[Slab], None]]] = {
    "BIGDOOR1": (128, 96, cargo),
    "BIGDOOR2": (128, 128, partial(blast, paint=(0.42, 0.425, 0.43))),
    "BIGDOOR4": (128, 128, partial(blast, paint=(0.40, 0.305, 0.225))),
    "DOOR1": (64, 72, crate),
    "DOOR3": (64, 72, shutter),
    "EXITDOOR": (128, 72, exit_lock),
    "PLAT1": (128, 128, lift),
}
