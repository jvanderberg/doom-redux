"""Recipes for the surfaces that cover most of the first level, and the parts other recipes borrow."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from functools import partial

import numpy as np

from forging.slab import Field, Rgb, Slab, smooth

# ---- recipes ----
GREY, TAN, BROWN, GREEN = (0.45, 0.45, 0.44), (0.45, 0.315, 0.21), (0.40, 0.315, 0.245), (0.35, 0.385, 0.285)


def cladding(s: Slab, paint: Rgb, accent: Rgb | None) -> None:
    """Pressed steel panels, 32 wide, in two uneven courses with plain bands between."""
    s.z -= 2.3
    for x in range(0, s.w, 32):
        for y0, y1, r in ((0.9, 11.2, 1.8), (13.2, 42.8, 2.2), (56.7, 66.6, 1.8), (68.6, 109.8, 2.2)):
            s.raise_(s.box(x + 0.9, y0, x + 31.1, y1, r), -0.3, 1.9, 0.4)
            if y1 - y0 > 12:  # a shallow pressed field keeps the sheet from looking like a pillow
                s.sink(s.box(x + 5.2, y0 + 3.6, x + 26.8, y1 - 3.6, 1.6), -0.95, 0.9)
    for y0, y1 in ((44.6, 54.8), (111.6, 126.9)):
        s.raise_(np.maximum(y0 - s.y, s.y - y1), -0.9, 0.7)
        for x in range(0, s.w, 32):
            s.z = np.minimum(s.z, -0.9 - 1.3 * smooth(0.55, 0.3, np.abs((s.x - x + s.w / 2) % s.w - s.w / 2)))
    s.z += 0.05 * s.noise(16, 2.4)
    for x in range(0, s.w, 32):
        for y in (49.5, 119.3):
            for dx in (4.5, 27.5):
                s.bolt(x + dx, y, 1.0, 0.6)
        for y in (17.8, 38.4, 72.8, 105.2):
            for dx in (3.6, 28.4):
                s.bolt(x + dx, y, 0.62, 0.3)
    s.rgb[:] = paint
    if accent is not None:  # the outer columns are stained
        side = smooth(14, 56, np.abs(s.x - s.w / 2) + 7 * s.noise(18, 1.8, 1, 0.25))
        s.mix(side * 0.85, accent)
    s.tint(0.035 * s.noise(22, 1.8) + 0.05 * s.noise(2.5, 1.2, 1, 0.06) + 0.02 * s.noise(0.5, 0.4))
    s.rough[:] = 0.5
    # Frame behind the panels is unpainted.
    s.mix(smooth(-1.7, -2.2, s.z), (0.25, 0.25, 0.25), 0.5, 0.6)
    s.weather(chips=0.9, rust=0.6, grime=0.75)


def corrugated(s: Slab) -> None:
    """Ribbed iron sheets hung from hooks and lapped at two flanges."""
    fold = np.abs((s.x + 0.12 * s.noise(40, 2, 1, 0.2)) % 8 - 4)  # folded flat, not rolled
    s.z += -2.1 + 1.0 * np.clip((fold - 1.3) / 0.9, 0, 1) + 0.05 * s.noise(10, 2)
    for y, lip in ((16.5, 1.3), (73.5, 1.3)):
        s.z = np.where(np.abs(s.y - y) < 2.6, np.maximum(s.z, -0.55 - 0.3 * smooth(1.2, 2.6, np.abs(s.y - y))), s.z)
        s.z = np.where((s.y - y > 2.6) & (s.y - y < 2.6 + lip), np.minimum(s.z, -3.0), s.z)
        for x in np.arange(4, s.w, 8):
            s.bolt(x, y, 0.95, 0.55)
    for x in (8.5, 20.5, 33.5, 46, 58, 82, 97, 109, 121.5):
        s.raise_(s.box(x - 1.9, 2, x + 1.9, 13.4, 0.3), 0, 0.5)
    s.rgb[:] = (0.43, 0.345, 0.255)
    right = smooth(56, 72, s.x + 6 * s.noise(16, 1.8, 1, 0.2)) * smooth(127.5, 122, s.x)
    s.mix(right * 0.85, (0.47, 0.285, 0.15))
    green = smooth(0.75, 1.4, s.noise(7, 1.4, 1, 0.07)) * right
    s.mix(green * 0.8, (0.30, 0.37, 0.27), 0.7)
    pits = smooth(2.0, 2.7, s.noise(1.3, 0.9))
    s.z -= 0.16 * pits
    s.mix(0.4 * pits, (0.16, 0.105, 0.07), 0.9)
    s.tint(0.05 * s.noise(3, 1.2, 1, 0.05) + 0.04 * s.noise(20, 1.8))
    s.rough[:] = 0.62
    s.weather(chips=0.35, rust=0.8, grime=0.6, runs=22)


def corroded(s: Slab, lugs: Sequence[float], top: float, moss: float, rust: float) -> None:
    """Heavy plate eaten by rust, with a row of bracket lugs over a flange."""
    eaten = s.noise(26, 1.7, 1, 0.45)
    s.z += -1.7 + 0.14 * eaten + 0.03 * s.noise(3, 1.5)
    if lugs:
        s.z = np.where(s.y < 33, s.z - 0.7, s.z)
        d = np.abs(s.y - 33.6)
        s.z = np.where(d < 1.7, np.maximum(s.z, -0.5 - 0.5 * smooth(0.9, 1.7, d)), s.z)
        for x in lugs:
            slope = np.clip((s.y - 9) / 14, 0, 1)
            shape = s.box(x - 3.4, 8.6, x + 3.4, 23.2, 0.7)
            s.z = np.where(shape < 0, np.maximum(s.z, s.z + (-1.9 + 1.9 * slope - s.z) * smooth(0, -0.6, shape)), s.z)
            s.bolt(x, 28.2, 0.9, 0.5)
    for x in range(0, s.w, 32):  # welded upright joints
        d = np.abs((s.x - x + s.w / 2) % s.w - s.w / 2)
        below = s.y > top
        bead = -1.25 + 0.14 * np.sin(s.y * 5.2) + 0.1 * s.noise(2, 1)
        s.z = np.where(below & (d < 1.0), np.maximum(s.z, bead - 0.9 * (d / 1.0) ** 2), s.z)
    for y in np.arange(top + 9, s.h, 15):
        for x in range(0, s.w, 32):
            s.bolt(x + 4.2, y, 0.75, 0.45)
            s.bolt(x + 27.8, y, 0.75, 0.45)
    s.rgb[:] = (0.20, 0.20, 0.205)
    s.rough[:] = 0.5
    s.metal[:] = 0.75
    s.tint(0.07 * s.noise(2.2, 1.2, 1, 0.07) + 0.06 * s.noise(24, 1.8))
    flow = 0.55 * s.noise(6, 1.3, 1, 0.1) + 0.45 * eaten + 0.25 * s.noise(1.1, 0.8)
    crust = smooth(0.35 - rust, 0.95 - rust, flow)
    s.z += 0.07 * crust * (1 + 0.35 * s.noise(0.8, 1.1))
    s.mix(crust * 0.95, s.rusty(0.78), 0.92, 0)
    if moss:
        grow = smooth(0.9 - moss, 1.5 - moss, 0.8 * s.noise(9, 1.4, 1, 0.12) + 0.3 * s.noise(1.0, 0.8))
        s.z += 0.1 * grow * (1 + 0.4 * s.noise(0.5, 0.7))
        s.mix(grow * 0.9, np.array([0.115, 0.15, 0.07]) * (1 + 0.28 * s.noise(1.1, 0.9))[..., None].clip(0.4, 1.9), 0.8, 0)
    s.weather(chips=0.2, rust=0.6, runs=24, scratches=60)


def hexes(s: Slab, base: Rgb, centre: Rgb, stain: float, metal: float, zoom: float = 1) -> None:
    """Six-sided slabs with deep joints, polished where boots pass."""
    s.x, s.y = s.x * zoom, s.y * zoom
    points = [(8, 0), (8, 32), (40, 16), (40, 48)]
    near = np.stack([(s.x - a + 32) % 64 - 32 for a, _ in points]), np.stack([(s.y - b + 32) % 64 - 32 for _, b in points])
    dist = np.hypot(*near)
    own = dist.argmin(0)
    ox, oy = np.take_along_axis(near[0], own[None], 0)[0], np.take_along_axis(near[1], own[None], 0)[0]
    edge = np.full_like(s.x, 99)
    for dx, dy in ((0, 32), (0, -32), (32, 16), (32, -16), (-32, 16), (-32, -16)):
        reach = np.hypot(dx, dy)
        edge = np.minimum(edge, reach / 2 - (ox * dx + oy * dy) / reach)
    edge = edge + 0.10 * s.noise(3, 1.4)
    tilt = s.rng.uniform(-0.012, 0.012, (4, 2))
    s.z -= 3.4
    s.raise_(0.75 - edge, -0.35, 1.5)
    s.z += np.where(edge > 0.75, tilt[own, 0] * ox + tilt[own, 1] * oy, 0) + 0.035 * s.noise(7, 1.7)
    pits = smooth(1.9, 2.6, s.noise(1.6, 0.9)) * (edge > 1)
    s.z -= 0.28 * pits
    knocks = smooth(1.2, 2.2, s.noise(4, 1.2)) * smooth(3.2, 1.0, edge)
    s.z -= 0.7 * knocks * (edge > 0.6)
    s.rgb[:] = np.asarray(base)
    s.tint(s.rng.uniform(-0.13, 0.13, 4)[own] + 0.10 * s.noise(9, 1.5) + 0.05 * s.noise(0.8, 0.7))
    worn = smooth(16, 1, np.hypot(ox, oy) + 1.5 * s.noise(13, 2.0))
    s.rough[:] = 0.66
    s.metal[:] = metal
    s.mix(worn * 0.8, centre, 0.28)
    scuffs = s.lines(150, (1, 7), 0.12, (0, 360))
    s.mix(scuffs * 0.28, np.asarray(centre) * 1.25, 0.5)
    s.z -= 0.03 * scuffs
    if stain:
        spill = smooth(0.9 - stain, 1.25 - stain, s.noise(20, 1.9) + 0.25 * s.noise(1.5, 0.9))
        s.z += 0.06 * spill * s.noise(0.8, 0.8)
        s.mix(spill * 0.9, s.rusty(0.95), 0.9, 0)
    s.mix(smooth(1.5, 0.5, edge), (0.05, 0.043, 0.036), 0.95, 0)
    s.mix(0.5 * knocks + 0.5 * pits, np.asarray(base) * 0.55, 0.9)
    s.mix(0.35 * smooth(0.6, 1.9, s.noise(16, 1.6)), (0.09, 0.08, 0.068), 0.85, 0)


def concrete(s: Slab) -> None:
    """Cast ceiling slabs with shutter joints, tie holes, pores and hairline cracks."""
    joint = np.minimum(np.abs(s.x - 17.3), np.abs(s.x - 49.3))
    middle = (s.x > 17.3) & (s.x < 49.3)
    joint = np.minimum(joint, np.where(middle, np.abs((s.y - 58 + 32) % 64 - 32), np.abs((s.y - 11 + 32) % 64 - 32)))
    s.z += -0.5 + 0.04 * s.noise(18, 2.1) + 0.025 * s.noise(1.2, 0.9)
    s.z -= 2.2 * smooth(0.85, 0.45, joint + 0.1 * s.noise(3, 1.2))
    pores = smooth(2.3, 2.9, s.noise(1.1, 0.8))
    s.z -= 0.35 * pores
    crack = smooth(0.030, 0.0, np.abs(s.noise(34, 1.75))) * smooth(0.2, 1.0, s.noise(40, 2))
    s.z -= 0.5 * crack
    s.rgb[:] = (0.245, 0.243, 0.235)
    s.tint(0.12 * s.noise(24, 1.7) + 0.05 * s.noise(1.0, 0.6))
    s.rough[:] = 0.88
    for x, y in ((23, 6), (43.5, 6), (23, 50), (43.5, 50), (8, 20), (57, 20), (8, 62), (57, 62)):
        s.sink(s.disc(x, y, 1.15), -1.5, 0.25)
    stain = s.drip(smooth(0.9, 0.4, joint) * smooth(0.4, 1.4, s.noise(6, 1.2)), 7)
    s.mix(0.45 * stain + 0.35 * smooth(0.6, 2, s.noise(28, 1.9)), (0.12, 0.105, 0.085), 0.8)
    s.mix(0.9 * crack + 0.6 * pores, (0.07, 0.065, 0.06), 0.95)


def plate(s: Slab, rust: float, tread: bool) -> None:
    """Rusty deck plate, optionally with raised lozenges for grip."""
    s.z += -0.9 + 0.05 * s.noise(18, 2)
    if tread:
        for flip, off in ((1, 0), (-1, 4)):
            u, v = (s.x + off + 4) % 8 - 4, (s.y + off * flip + 4) % 8 - 4
            u, v = (u + flip * v) * 0.7071, (v - flip * u) * 0.7071
            s.z += 0.5 * smooth(1, 0.35, np.hypot(u / 2.6, v / 0.95))
    seam = np.minimum(np.abs((s.x + 32) % 64 - 32), np.abs((s.y + 32) % 64 - 32))
    s.z -= 1.9 * smooth(0.5, 0.25, seam)
    for x in (4, 20, 44, 60):
        for y in (4, 60):
            s.bolt(x, y, 0.95, 0.4)
            s.bolt(y, x, 0.95, 0.4)
    s.rgb[:] = (0.215, 0.20, 0.185)
    s.metal[:] = 0.7
    s.rough[:] = 0.5
    s.tint(0.10 * s.noise(20, 1.7) + 0.05 * s.noise(1, 0.7))
    crust = smooth(0.4 - rust, 1.0 - rust, 0.8 * s.noise(18, 1.6) + 0.35 * s.noise(1.6, 0.9))
    s.z += 0.07 * crust * s.noise(0.7, 0.8)
    s.mix(crust * 0.94, s.rusty(0.8), 0.92, 0)
    s.weather(chips=0.3, rust=0.6, scratches=200)


def tiles(s: Slab) -> None:
    """Small ceramic tiles."""
    i, j = (s.x // 8).astype(int), (s.y // 8).astype(int)
    edge = np.minimum(4 - np.abs(s.x % 8 - 4), 4 - np.abs(s.y % 8 - 4)) + 0.06 * s.noise(2, 1)
    n = s.w // 8 * (s.h // 8)
    pick = lambda spread: s.rng.uniform(-spread, spread, n)[(j * (s.w // 8) + i) % n]  # noqa: E731
    s.z -= 1.5
    s.raise_(0.28 - edge, -0.25, 0.7)
    s.z += np.where(edge > 0.3, pick(0.02) * (s.x % 8 - 4) + pick(0.02) * (s.y % 8 - 4) + pick(0.06), 0)
    chip = smooth(1.5, 2.1, s.noise(3, 1.1)) * smooth(1.6, 0.4, edge)
    s.z -= 0.45 * chip
    s.rgb[:] = (0.47, 0.475, 0.47)
    s.tint(pick(0.10) + 0.05 * s.noise(12, 1.5))
    s.rough[:] = 0.26 + 0.08 * np.clip(s.noise(8, 1.5), -1, 2)
    s.mix(chip * 0.9, (0.38, 0.36, 0.33), 0.9)
    s.mix(smooth(0.42, 0.2, edge), (0.11, 0.10, 0.09), 0.95)
    s.mix(0.45 * smooth(0.5, 1.9, s.noise(20, 1.7)) + 0.3 * smooth(1.4, 0.4, edge), (0.16, 0.14, 0.115), 0.75)


def matting(s: Slab, rgb: Rgb) -> None:
    """Moulded rubber floor: rows of short ribs, every other square turned."""
    cell = ((s.x // 8).astype(int) + (s.y // 8).astype(int)) % 2
    along = np.where(cell == 0, s.x, s.y)
    ribs = np.abs(along % 1.6 - 0.8) / 0.8
    rim = np.minimum(4 - np.abs(s.x % 8 - 4), 4 - np.abs(s.y % 8 - 4))
    s.z += -0.9 + 0.5 * smooth(0.72, 0.4, ribs) * smooth(0.35, 0.7, rim) + 0.02 * s.noise(6, 1.5)
    s.rgb[:] = rgb
    s.tint(0.10 * s.noise(18, 1.7) + 0.05 * s.noise(0.8, 0.6))
    s.rough[:] = 0.46
    dust = np.clip(0.35 + 0.35 * s.noise(22, 1.8), 0, 1) * smooth(-0.5, -0.9, s.z)
    s.mix(0.5 * dust, (0.13, 0.125, 0.13), 0.9)
    s.mix(0.16 * smooth(0.4, 1.8, s.noise(10, 1.4)) * smooth(-0.8, -0.45, s.z), (0.42, 0.42, 0.55), 0.7)


def casing(s: Slab, seams: Sequence[tuple[float, float, float, float]]) -> None:
    """Dark satin equipment panels."""
    s.z -= 1.9
    for x0, y0, x1, y1 in seams:
        s.raise_(s.box(x0 + 0.35, y0 + 0.35, x1 - 0.35, y1 - 0.35, 0.7), -0.7, 0.35)
    s.z += 0.015 * s.noise(18, 2)
    s.rgb[:] = (0.150, 0.155, 0.165)
    s.rough[:] = 0.44
    s.metal[:] = 0.35
    s.tint(0.06 * s.noise(24, 1.8) + 0.03 * s.noise(0.5, 0.3))


def blue_deck(s: Slab) -> None:
    casing(s, [(0, 0, 32, 64), (0, 64, 32, 128), (96, 0, 128, 64), (96, 64, 128, 128)])
    inside = s.box(32, -4, 96, 132, 0.3)
    for y in (12, 28, 44, 76, 92, 108):
        inside = np.minimum(inside, s.box(22, y, 106, y + 8.5, 0.4))
    s.sink(inside, -2.3, 0.4)
    mesh = np.maximum(np.abs(s.x % 2 - 1), np.abs(s.y % 2 - 1))
    s.z = np.where(inside < -0.5, -2.3 + 0.7 * smooth(0.55, 0.85, mesh), s.z)
    s.mix(smooth(-0.3, -0.7, inside), np.array([0.02, 0.025, 0.36]) * (0.55 + 0.45 * smooth(0.5, 0.9, mesh))[..., None], 0.35, 0.3)
    s.weather(chips=0.12, rust=0.15, scratches=60)


def lamps(s: Slab, rgb: Rgb, spots: Sequence[tuple[float, float]], r: float, ground: Callable[[Slab], None]) -> None:
    """Round fittings let into a ceiling: bezel, reflector and a hot lens."""
    ground(s)
    for x, y in spots:
        d = s.disc(x, y, r)
        s.raise_(s.disc(x, y, r + 1.9), 0, 0.6)
        s.mix(smooth(0.1, -0.1, s.disc(x, y, r + 1.9)), (0.33, 0.33, 0.34), 0.35, 0.9)
        s.sink(d, -0.6, 0.5)
        lens = smooth(0, -1.0, d)
        core = smooth(0, -r, d)
        s.mix(smooth(0.1, -0.2, d), np.asarray(rgb) * (0.7 + 0.3 * core)[..., None] + (0.12 * core**3)[..., None], 0.2, 0)
        fins = 0.72 + 0.28 * smooth(0.25, 0.6, np.abs((s.x - x) % 1.6 - 0.8))
        s.glow = np.maximum(s.glow, lens * (0.55 + 0.45 * core) * fins)


def ribs(s: Slab) -> None:
    """Machined steel support: three flutes with slotted vents."""
    s.z += -2.2 + 1.5 * np.sqrt(np.clip(1 - ((s.x % 21.333 - 10.667) / 10.9) ** 2, 0, 1))
    for y in (0, 72):
        d = np.abs((s.y - y + s.h / 2) % s.h - s.h / 2)
        s.z = np.where(d < 3, np.maximum(s.z, -0.35 - 0.4 * smooth(2.2, 3, d)), s.z)
        for x in np.arange(5.3, 64, 10.667):
            s.bolt(x, y if y else 0.01, 1.1, 0.35)
    for y in (12, 28, 44, 60, 84.5, 100.5, 116.5):  # milled pockets, each with a raised pad
        for x in (10.667, 32, 53.333):
            s.sink(s.box(x - 4.6, y - 4.6, x + 4.6, y + 4.6, 0.25), -2.5, 0.35)
            s.raise_(s.box(x - 3.6, y - 3.6, x + 3.6, y + 3.6, 0.25), -1.7, 0.35)
            s.bolt(x, y, 0.8, 0.35)
    s.rgb[:] = (0.44, 0.445, 0.455)
    s.metal[:] = 1
    brushed = s.noise(0.35, 0.5, 1, 0.01)
    s.tint(0.05 * brushed + 0.05 * s.noise(16, 1.6))
    s.rough[:] = 0.33 + 0.04 * brushed
    s.mix(smooth(-2.2, -2.5, s.z), (0.05, 0.05, 0.052), 0.8, 0.2)
    s.weather(chips=0.2, rust=0.3, scratches=90)


def circuit(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Exposed board behind a cut-out: traces, chips, capacitors and a few live lamps."""
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        hole = s.box(x0, y0, x1, y1, 0.8)
        s.raise_(s.box(x0 - 1.3, y0 - 1.3, x1 + 1.3, y1 + 1.3, 1.2), -0.2, 0.4)
        s.sink(hole, -3.6, 0.35)
        inside = smooth(-0.2, -0.45, hole)
        s.mix(inside, (0.035, 0.085, 0.045), 0.4, 0)
        rng = s.rng
        for _ in range(int((x1 - x0) * (y1 - y0) / 14)):  # traces with one bend
            x, y, a, b = rng.uniform(x0 + 1, x1 - 1), rng.uniform(y0 + 1, y1 - 1), rng.uniform(2, 11), rng.uniform(2, 11)
            a, b = min(x + a, x1 - 1), min(y + b, y1 - 1)
            d = np.minimum(s.box(x - 0.13, y, x + 0.13, b, 0.05), s.box(x, b - 0.13, a, b + 0.13, 0.05))
            s.mix(smooth(0.06, -0.06, d), (0.52, 0.42, 0.2), 0.3, 1)
        for _ in range(int((x1 - x0) * (y1 - y0) / 34)):
            w, h = rng.choice([1.6, 2.4, 4.4]), rng.choice([1.2, 2.2, 3.4])
            x, y = rng.uniform(x0 + 1, x1 - w - 1), rng.uniform(y0 + 1, y1 - h - 1)
            with s.window(x - 1, y - 1, x + w + 1, y + h + 1):
                pins = s.box(x - 0.45, y + 0.1, x + w + 0.45, y + h - 0.1, 0.05)
                s.mix(smooth(0.03, -0.05, pins) * (np.abs(s.y % 0.6 - 0.3) < 0.16), (0.72, 0.72, 0.7), 0.28, 1)
                d = s.box(x, y, x + w, y + h, 0.12)
                s.raise_(d, rng.uniform(-3.1, -2.3), 0.12)
                tone = [(0.045, 0.045, 0.05), (0.045, 0.045, 0.05), (0.5, 0.49, 0.45), (0.42, 0.17, 0.06), (0.06, 0.1, 0.22)][rng.integers(5)]
                s.mix(smooth(0.02, -0.04, d), tone, 0.45, 0)
        for _ in range(int((x1 - x0) * (y1 - y0) / 60)):
            x, y = rng.uniform(x0 + 1.5, x1 - 1.5), rng.uniform(y0 + 1.5, y1 - 1.5)
            lamp(s, x, y, 0.42, [(0.2, 1, 0.3), (1, 0.55, 0.1), (1, 0.12, 0.08)][rng.integers(3)], 0.55)


def lamp(s: Slab, x: float, y: float, r: float, rgb: Rgb, power: float) -> None:
    with s.window(x - 2, y - 2, x + 2, y + 2):
        d = s.disc(x, y, r)
        s.raise_(d, s.level(x, y) + 0.25, r)
        lit = smooth(0.02, -0.12, d)
        s.mix(lit, rgb, 0.2, 0)
        s.glow = np.maximum(s.glow, lit * power)


def vent(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        for y in np.arange(y0, y1 - 0.8, 1.7):
            d = s.box(x0, y, x1, y + 0.95, 0.4)
            s.sink(d, -2.6, 0.3)
            s.mix(smooth(-0.1, -0.3, d), (0.015, 0.015, 0.016), 0.95, 0)


def screen(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """Terminal with rows of glowing text and a status grid."""
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        s.raise_(s.box(x0 - 1.6, y0 - 1.6, x1 + 1.6, y1 + 1.6, 1.4), -0.15, 0.6)
        glass = s.box(x0, y0, x1, y1, 1.0)
        s.sink(glass, -1.1, 0.4)
        s.mix(smooth(-0.1, -0.4, glass), (0.012, 0.022, 0.016), 0.08, 0)
        lines = np.abs(s.y % 0.5 - 0.25) < 0.17
        for i, y in enumerate(np.arange(y0 + 2, y1 - 3, 1.9)):
            x = x0 + 2
            while x < x0 + 2 + s.rng.uniform(0.25, 0.5) * (x1 - x0):
                w = s.rng.uniform(0.5, 2.1)
                m = smooth(0.05, -0.05, s.box(x, y, x + w, y + 1, 0.1)) * lines
                s.mix(m, (0.25, 1, 0.4), 0.1, 0)
                s.glow = np.maximum(s.glow, 0.34 * m)
                x += w + 0.45
            del i
        gx = x0 + 0.62 * (x1 - x0)
        for i in range(3):
            for j in range(4):
                a, b = gx + i * 2.9, y0 + 2.2 + j * 3.4
                box = s.box(a, b, a + 2.3, b + 2.6, 0.2)
                m = smooth(0.05, -0.05, np.abs(box) - 0.12)
                on = s.rng.random() < 0.45
                m = np.maximum(m, smooth(0.05, -0.05, box + 0.5) * on * lines)
                s.mix(m, (0.25, 1, 0.4) if (i + j) % 4 else (1, 0.5, 0.12), 0.1, 0)
                s.glow = np.maximum(s.glow, 0.3 * m)


def rack(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    """A shelf of instruments: keypads, lamps, meters and sockets."""
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        tray = s.box(x0, y0, x1, y1, 0.5)
        s.sink(tray, -1.5, 0.3)
        x = x0 + 1.2
        mid = (y0 + y1) / 2
        while x < x1 - 5:
            kind, w = s.rng.integers(5), float(s.rng.choice([6, 9, 12]))
            w = min(w, x1 - 1 - x)
            unit = s.box(x, y0 + 0.9, x + w, y1 - 0.9, 0.4)
            s.raise_(unit, -0.75, 0.3)
            s.mix(smooth(0, -0.1, unit), (0.105, 0.108, 0.115), 0.42, 0.4)
            if kind in (0, 1):  # lamps in rows
                for a in np.arange(x + 1.3, x + w - 0.8, 1.5):
                    for b in np.arange(y0 + 2.1, y1 - 1.5, 1.6):
                        if s.rng.random() < 0.62:
                            tone = [(1, 0.5, 0.1), (1, 0.5, 0.1), (0.25, 1, 0.35), (1, 0.14, 0.08)][s.rng.integers(4)]
                            lamp(s, a, b, 0.42, tone, s.rng.choice([0.12, 0.5, 0.7]))
            elif kind == 2:  # blue readout
                d = s.box(x + 1, mid - 1.5, x + w - 1, mid + 1.5, 0.3)
                s.sink(d, -1.2, 0.2)
                bars = (s.x % 0.9 < 0.55) & (np.abs(s.y - mid) < 0.3 + 0.9 * np.abs(np.sin(np.floor(s.x / 0.9) * 2.3)))
                s.mix(smooth(0, -0.2, d), (0.015, 0.03, 0.12), 0.1, 0)
                m = smooth(-0.1, -0.3, d) * bars
                s.mix(m, (0.25, 0.45, 1), 0.1, 0)
                s.glow = np.maximum(s.glow, 0.5 * m)
            elif kind == 3:  # switches
                for a in np.arange(x + 1.4, x + w - 1, 2.1):
                    s.raise_(s.box(a - 0.6, mid - 1.3, a + 0.6, mid + 1.3, 0.3), -0.1, 0.3)
                    s.mix(smooth(0, -0.1, s.box(a - 0.6, mid - 1.3, a + 0.6, mid + 1.3, 0.3)), (0.46, 0.45, 0.42), 0.4, 0)
            else:
                vent(s, x + 1, y0 + 2, x + w - 1, y1 - 1.5)
            x += w + 0.8


def hazard(s: Slab, x0: float, y0: float, x1: float, y1: float) -> None:
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        d = s.box(x0, y0, x1, y1, 0.3)
        stripe = ((s.x + s.y) % 11) < 5.5
        s.mix(smooth(0.05, -0.05, d), np.where(stripe[..., None], (0.58, 0.40, 0.06), (0.05, 0.05, 0.05)), 0.5, 0)


def console(s: Slab) -> None:
    """Wall of equipment: boards, vents, a terminal and instrument shelves."""
    casing(s, [(0, 0, 32, 32), (0, 32, 32, 64), (32, 0, 96, 64), (96, 0, 160, 64), (160, 0, 192, 32), (160, 32, 192, 64), (192, 0, 256, 42), (192, 42, 256, 64),
               (0, 64, 64, 128), (64, 64, 128, 128), (128, 64, 256, 76), (128, 76, 256, 90), (128, 90, 256, 106), (128, 106, 256, 128)])
    for x, y in ((7, 9), (7, 40), (167, 9), (167, 40), (87, 79), (87, 97)):
        vent(s, x, y, x + 18, y + 14)
    circuit(s, 41, 7, 88, 55)
    circuit(s, 9, 71, 56, 119)
    hazard(s, 112, 11, 145, 21)
    screen(s, 202, 7, 246, 33)
    rack(s, 130, 77, 190, 89)
    rack(s, 194, 77, 254, 89)
    rack(s, 130, 91, 190, 105)
    rack(s, 194, 91, 254, 105)
    rack(s, 200, 66, 250, 75)
    for x0, y0, x1, y1 in ((32, 0, 96, 64), (96, 0, 160, 64), (0, 64, 64, 128), (64, 64, 128, 128)):
        for x in (x0 + 2.6, x1 - 2.6):
            for y in (y0 + 2.6, y1 - 2.6):
                s.bolt(x, y, 0.75, 0.3)
    s.weather(chips=0.35, rust=0.12, grime=0.8, scratches=60)


def shelves(s: Slab) -> None:
    """Long low bank of instruments."""
    casing(s, [(0, 0, 256, 10), (0, 10, 256, 26), (0, 26, 256, 42), *((x, 43, x + 21.33, 56) for x in np.arange(0, 255, 21.333))])
    for x in range(0, 256, 64):
        rack(s, x + 1, 1, x + 63, 9)
        rack(s, x + 1, 12, x + 63, 24.5)
        rack(s, x + 1, 28, x + 63, 40.5)
    for x in np.arange(0, 255, 21.333):
        vent(s, x + 6, 46, x + 15, 53)
    s.weather(chips=0.35, rust=0.12, grime=0.8, scratches=60)


def lug(s: Slab, x0: float, y0: float, x1: float, y1: float, top: float = -0.2, r: float = 0.8, edge: float = 0.8) -> Field:
    d = s.box(x0, y0, x1, y1, r)
    s.raise_(d, top, edge)
    return d


def blast_door(s: Slab, paint: Rgb) -> None:
    """Big vertical-lift door: armoured frame, pressed leaf, pipes, warning strip."""
    s.z -= 2.4
    lug(s, 0.3, 0.3, 127.7, 14, -0.3, 1)
    lug(s, 0.3, 112, 127.7, 127.7, -0.2, 1)
    for x in (0.3, 117.7):
        lug(s, x, 15, x + 10, 111, -0.7, 1)
        for y in np.arange(20, 111, 9.0):
            s.bolt(x + 5, y, 1.25, 0.6)
    lug(s, 12, 16, 116, 110, -1.5, 2, 1)
    # Two leaves of pressed armour with a central spine.
    for x0, x1 in ((14.5, 58.5), (69.5, 113.5)):
        lug(s, x0, 19, x1, 52, -0.55, 4, 1.4)
        s.sink(s.box(x0 + 5, 24, x1 - 5, 47, 2.5), -1.5, 1.0)
        lug(s, x0, 74, x1, 107, -0.55, 4, 1.4)
        s.sink(s.box(x0 + 5, 79, x1 - 5, 102, 2.5), -1.5, 1.0)
        for y in (21.8, 49.2, 76.8, 104.2):
            for x in (x0 + 2.9, x1 - 2.9):
                s.bolt(x, y, 0.95, 0.4)
        for y in (57.5, 63, 68.5):  # conduits
            lug(s, x0 - 1, y - 1.7, x1 + 1, y + 1.7, -0.35, 1.7, 1.7)
        for x in (x0 + 9, x1 - 9):
            lug(s, x - 2, 54.6, x + 2, 71.4, -0.05, 0.7, 0.6)
    lug(s, 60.5, 17, 67.5, 109, -0.25, 1.2, 1)
    for y in np.arange(22, 108, 10.5):
        s.sink(s.box(62.2, y, 65.8, y + 5.5, 1), -1.3, 0.5)
    s.rgb[:] = paint
    s.tint(0.04 * s.noise(22, 1.8) + 0.05 * s.noise(2.5, 1.2, 1, 0.06))
    s.rough[:] = 0.47
    s.mix(smooth(-1.9, -2.3, s.z), (0.2, 0.2, 0.2), 0.5, 0.6)
    vent(s, 20, 27.5, 53, 44)
    vent(s, 75, 27.5, 108, 44)
    for x0, x1 in ((5, 57), (71, 123)):
        hazard(s, x0, 116, x1, 124)
    s.weather(chips=0.9, rust=0.75)
    for x in (5.3, 122.7):
        for y in (32.8, 77.8, 95.8):
            s.sink(s.box(x - 2.2, y - 1.6, x + 2.2, y + 1.6, 0.6), -0.9, 0.3)
            lamp(s, x, y, 1.3, (1, 0.09, 0.05), 0.8)
    for x in (20, 25, 30, 98, 103, 108):
        lamp(s, x, 7, 1.5, (1, 0.09, 0.05), 0.6)


def switch(s: Slab, on: bool, wall: Callable[[Slab], None], cx: float, cy: float) -> None:
    """Wall plate with a lever and two lamps, set into whatever wall it belongs to."""
    wall(s)
    s.repaint()
    brush = 1 + 0.05 * s.noise(0.5, 0.5, 1, 0.02)
    x0, y0, x1, y1 = cx - 16, cy - 16, cx + 16, cy + 16
    with s.window(x0 - 2, y0 - 2, x1 + 2, y1 + 2):
        frame = s.box(x0, y0, x1, y1, 1.5)
        s.z = np.where(frame < 0, -1.2, s.z)
        s.raise_(frame, -0.15, 0.7)
        s.mix(smooth(0.1, -0.1, frame), np.array([0.42, 0.425, 0.43]) * s.view(brush)[..., None], 0.34, 0.9)
        for bx in (x0 + 2.6, x1 - 2.6):
            for by in (y0 + 2.6, y1 - 2.6):
                s.bolt(bx, by, 0.9, 0.12)
        s.sink(s.box(cx + 4, cy - 10, cx + 11, cy + 10, 1.5), -2.2, 0.4)
        s.mix(smooth(-0.2, -0.6, s.box(cx + 4, cy - 10, cx + 11, cy + 10, 1.5)), (0.03, 0.03, 0.03), 0.9, 0)
        end = 7 if on else -7
        bar = s.box(cx + 6.4, cy + min(0, end), cx + 8.6, cy + max(0, end), 1)
        grip = s.box(cx + 4.6, cy + end - 2, cx + 10.4, cy + end + 2, 1.4)
        s.raise_(bar, -0.8, 0.8)
        s.raise_(grip, 0, 1)
        s.mix(smooth(0.05, -0.05, np.minimum(bar, grip)), (0.5, 0.5, 0.5), 0.3, 1)
        s.mix(smooth(0.05, -0.05, grip), (0.35, 0.05, 0.03), 0.4, 0)
        for dy, rgb, lit in ((-6, (1, 0.09, 0.05), not on), (6, (0.15, 1, 0.3), on)):
            box = s.box(cx - 11.5, cy + dy - 4, cx - 1, cy + dy + 4, 1.2)
            s.sink(box, -1.0, 0.5)
            s.mix(smooth(-0.1, -0.5, box), np.asarray(rgb) * (1 if lit else 0.13), 0.15, 0)
            s.glow = np.maximum(s.glow, smooth(-0.3, -1.2, box) * 0.75 * lit)


def riser(s: Slab, paint: Rgb) -> None:
    """Face of a step: a kicked and scraped steel nosing over a plain plate."""
    s.z -= 1.6
    lug(s, -8, 0.3, s.w + 8, min(3.4, s.h * 0.35), -0.1, 0.5, 0.6)
    for x in range(0, s.w, 32):
        lug(s, x + 0.3, min(4.1, s.h * 0.42), x + 31.7, s.h - 0.3, -0.6, 0.5, 0.5)
        for dx in (3, 29):
            s.bolt(x + dx, s.h * 0.72, 0.8, 0.35)
    s.rgb[:] = paint
    s.tint(0.05 * s.noise(14, 1.7))
    s.rough[:] = 0.5
    s.weather(chips=1, rust=0.8)


def tubes(s: Slab) -> None:
    """Column of stacked light tubes."""
    s.z -= 2.2
    s.rgb[:] = (0.3, 0.3, 0.3)
    s.metal[:] = 0.9
    s.rough[:] = 0.35
    for y in range(0, s.h, 8):
        d = s.box(1.6, y + 1.1, s.w - 1.6, y + 6.9, 1.2)
        s.sink(d, -3.0, 0.4)
        bulb = s.box(2.4, y + 2.2, s.w - 2.4, y + 5.8, 1.8)
        s.raise_(bulb, -1.0, 1.8)
        s.mix(smooth(0.1, -0.3, bulb), (1, 0.96, 0.88), 0.2, 0)
        s.glow = np.maximum(s.glow, smooth(0.1, -0.8, bulb) * 0.8)


def brushed(s: Slab, shutter: bool) -> None:
    """Plain machined steel, or a small door made of it."""
    s.z -= 0.9
    if shutter:
        s.raise_(s.box(0.5, 0.5, s.w - 0.5, s.h - 0.5, 1), -0.5, 0.6)
        for y in np.arange(10, s.h - 6, 7.0):
            s.sink(s.box(6, y, s.w - 20, y + 1.2, 0.5), -1.3, 0.5)
        lug(s, s.w - 17, s.h / 2 - 9, s.w - 5, s.h / 2 + 9, 0, 1, 0.7)
        s.sink(s.box(s.w - 14, s.h / 2 - 5, s.w - 8, s.h / 2 + 5, 1), -1.8, 0.6)
        for x in (3, s.w - 3):
            for y in (3, s.h - 3):
                s.bolt(x, y, 1, 0.4)
    else:
        for y in np.arange(4, s.h, 16.0):
            s.bolt(s.w / 2, y, min(1.3, s.w / 6), 0.5)
    grain = s.noise(0.35, 0.5, 1, 0.01)
    s.rgb[:] = (0.43, 0.435, 0.445)
    s.metal[:] = 1
    s.tint(0.05 * grain + 0.05 * s.noise(16, 1.6))
    s.rough[:] = 0.33 + 0.04 * grain
    s.weather(chips=0.2, rust=0.3, scratches=200)


WHITE, WARM, RED = (1.0, 0.93, 0.82), (1.0, 0.68, 0.42), (1.0, 0.10, 0.06)
FOUR = [(16, 16), (48, 16), (16, 48), (48, 48)]
DARK = partial(plate, rust=-0.5, tread=False)
LUGS = (10, 24, 42, 56, 75, 88, 106, 120)

RECIPES: dict[str, tuple[int, int, Callable[[Slab], None]]] = {
    "STARTAN3": (128, 128, partial(cladding, paint=GREY, accent=TAN)),
    "STARG3": (128, 128, partial(cladding, paint=(0.45, 0.46, 0.44), accent=GREEN)),
    "STARGR1": (64, 128, partial(cladding, paint=GREY, accent=None)),
    "STARTAN1": (64, 128, partial(cladding, paint=BROWN, accent=None)),
    "BROWN1": (128, 128, corrugated),
    "BROWN96": (128, 128, partial(corroded, lugs=LUGS, top=35.5, moss=0, rust=0.25)),
    "BROWN144": (128, 128, partial(corroded, lugs=(), top=-1, moss=0, rust=0.3)),
    "BROWNGRN": (64, 128, partial(corroded, lugs=(8, 23, 41, 56), top=35.5, moss=0.75, rust=-0.05)),
    "BIGDOOR2": (128, 128, partial(blast_door, paint=(0.43, 0.435, 0.44))),
    "BIGDOOR4": (128, 128, partial(blast_door, paint=(0.40, 0.31, 0.235))),
    "SW1STRTN": (64, 128, partial(switch, on=False, wall=partial(cladding, paint=BROWN, accent=None), cx=32, cy=88)),
    "SW2STRTN": (64, 128, partial(switch, on=True, wall=partial(cladding, paint=BROWN, accent=None), cx=32, cy=88)),
    "STEP6": (32, 16, partial(riser, paint=BROWN)),
    "STEP1": (32, 8, partial(riser, paint=BROWN)),
    "LITE3": (32, 128, tubes),
    "DOOR3": (64, 72, partial(brushed, shutter=True)),
    "DOORSTOP": (8, 128, partial(brushed, shutter=False)),
    "SUPPORT2": (64, 128, ribs),
    "COMPTALL": (256, 128, console),
    "COMPUTE2": (256, 56, shelves),
    "COMPTILE": (128, 128, blue_deck),
    "COMPSPAN": (32, 128, partial(casing, seams=[(0, 0, 32, 64), (0, 64, 32, 128)])),
    "F:FLOOR4_8": (64, 64, partial(hexes, base=(0.235, 0.238, 0.245), centre=(0.40, 0.405, 0.415), stain=0, metal=0.15)),
    "F:FLOOR5_1": (64, 64, partial(hexes, base=(0.195, 0.19, 0.185), centre=(0.33, 0.325, 0.32), stain=0.45, metal=0.15)),
    "F:FLOOR5_2": (64, 64, partial(hexes, base=(0.33, 0.215, 0.115), centre=(0.44, 0.295, 0.17), stain=0, metal=0)),
    "F:CEIL3_5": (64, 64, concrete),
    "F:CEIL5_2": (64, 64, partial(plate, rust=0.35, tread=False)),
    "F:CEIL5_1": (64, 64, DARK),
    "F:FLOOR7_1": (64, 64, partial(plate, rust=0.35, tread=True)),
    "F:FLAT20": (64, 64, tiles),
    "F:FLAT14": (64, 64, partial(matting, rgb=(0.07, 0.085, 0.31))),
    "F:TLITE6_1": (64, 64, partial(lamps, rgb=WARM, spots=[(32, 32)], r=10, ground=DARK)),
    "F:TLITE6_4": (64, 64, partial(lamps, rgb=WHITE, spots=FOUR, r=5, ground=DARK)),
    "F:TLITE6_5": (64, 64, partial(lamps, rgb=RED, spots=FOUR, r=5, ground=DARK)),
    "F:TLITE6_6": (64, 64, partial(lamps, rgb=WARM, spots=FOUR, r=5, ground=partial(plate, rust=0.35, tread=False))),
}
