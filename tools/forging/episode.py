"""Recipes for the rest of the shareware episode: stone, slime works, machinery, displays and switches."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from functools import partial

import numpy as np
from PIL import ImageDraw, ImageFont

from forging.base import BROWN, DARK, GREEN, GREY, RED, WHITE, casing, circuit, cladding, corroded, corrugated, hazard, hexes, lamp, lamps, lug, rack, riser, screen, switch, vent
from forging.slab import RES, Field, Rgb, Slab, smooth

Wall = Callable[[Slab], None]
BLUE, LIME, AMBER = (0.10, 0.20, 1.0), (0.25, 1.0, 0.35), (1.0, 0.5, 0.1)
SLIME = (0.10, 0.46, 0.05)


# ---- rust and slime ----
def slime_foot(s: Slab, tall: float) -> None:
    """Glowing waste that has crept up from the bottom edge."""
    up = s.h - s.y
    edge = tall * np.clip(0.55 + 0.2 * s.noise(9, 1.3, 1, 0.6) + 0.1 * s.noise(1.5, 1), 0.1, 1.2)
    wet = smooth(edge + 1.5, edge - 1, up)
    s.z += 0.3 * wet * (1 + 0.3 * s.noise(2, 1.2))
    s.mix(wet * 0.95, np.array(SLIME) * (1 + 0.35 * s.noise(4, 1.3))[..., None].clip(0.3, 2), 0.12, 0)
    s.glow = np.maximum(s.glow, wet * (0.03 + 0.11 * smooth(edge, 0, up)))


def rusted(s: Slab, slime: float = 0) -> None:
    """Thick plate that has rusted all over, flaking in sheets."""
    flake = s.noise(13, 1.5)
    s.z += -0.9 + 0.10 * s.noise(22, 1.8) + 0.16 * smooth(0.1, 0.35, flake) + 0.12 * smooth(0.9, 1.1, flake)
    s.z -= 0.3 * smooth(1.5, 2.4, s.noise(1.7, 0.9))
    s.rgb[:] = (0.235, 0.155, 0.085)
    s.tint(0.13 * s.noise(28, 1.8) + 0.10 * s.noise(3, 1.2, 1, 0.07) + 0.07 * s.noise(0.7, 0.6))
    s.rough[:] = 0.88
    s.mix(0.55 * smooth(0.2, 0.9, flake), s.rusty(0.72))
    s.mix(0.6 * smooth(0.5, 1.5, s.noise(20, 1.7, 1, 0.3)), (0.115, 0.105, 0.095), 0.55, 0.6)
    s.mix(0.8 * s.hollows(0.5), (0.05, 0.035, 0.025), 0.95)
    if slime:
        slime_foot(s, slime)


def scales(s: Slab, slime: float = 0) -> None:
    """Armour of mossy cast pads, four to a row, each sitting on a heavy foot."""
    s.z -= 3.3
    for y in range(0, s.h, 32):
        for x in range(0, s.w, 16):
            with s.window(x, y, x + 16, y + 32):
                lug(s, x + 1.7, y + 1.0, x + 14.3, y + 23, -1.0, 1.6, 1.1)
                s.sink(s.box(x + 4.3, y + 3.6, x + 11.7, y + 20.5, 1.2), -1.65, 0.7)
                lug(s, x + 2.6, y + 24.2, x + 13.4, y + 31, -0.15, 1.2, 1.5)
    s.z += 0.07 * s.noise(9, 1.7) + 0.04 * s.noise(1.2, 0.9)
    s.rgb[:] = (0.20, 0.205, 0.165)
    s.metal[:] = 0.35
    s.tint(0.08 * s.noise(18, 1.7) + 0.06 * s.noise(2, 1.1, 1, 0.08))
    grow = smooth(-0.5, 0.7, 0.8 * s.noise(9, 1.4, 1, 0.3) + 0.25 * s.noise(0.9, 0.8) + 0.5 * (s.z < -1.2))
    s.mix(0.85 * grow, np.array([0.115, 0.165, 0.06]) * (1 + 0.28 * s.noise(1.1, 0.9))[..., None].clip(0.4, 1.9), 0.8, 0)
    s.z += 0.07 * grow * s.noise(0.6, 0.8)
    s.mix(smooth(-2.6, -3.1, s.z), (0.05, 0.05, 0.042), 0.9, 0)
    s.weather(chips=0.5, rust=0.55, runs=10, scratches=40)
    if slime:
        slime_foot(s, slime)


def outflow(s: Slab, step: int) -> None:
    """A barred drain pouring glowing waste down the pads."""
    scales(s)
    fall = s.noise(5, 1.2, 1, 0.16)
    fall = np.roll(fall, step * s.ny // 3, 0)
    wave = 2.2 * s.noise(12, 1.6, 1, 0.3)
    mouth = s.box(14, 64, 50, 98, 1.5)
    s.raise_(s.box(12, 62, 52, 100, 2), -0.3, 0.8)
    s.mix(smooth(0.1, -0.1, s.box(12, 62, 52, 100, 2)), (0.2, 0.19, 0.175), 0.5, 0.7)
    s.sink(mouth, -3.8, 0.4)
    s.mix(smooth(0, -0.4, mouth), (0.02, 0.022, 0.016), 0.9, 0)
    side = np.abs(s.x - 32) - 17 + wave * 0.6 * smooth(90, 120, s.y)
    wet = smooth(0.6, -0.6, side) * smooth(84, 90, s.y + 2 * fall)
    s.z = np.where(wet > 0.02, s.z + (-1.0 + 0.35 * fall * 0.5 - s.z) * wet, s.z)
    s.mix(wet, np.array(SLIME) * (1.1 + 0.4 * fall)[..., None].clip(0.35, 2.2), 0.08, 0)
    s.glow = np.maximum(s.glow, wet * np.clip(0.2 + 0.11 * fall, 0.04, 0.6))
    for x in (20, 28, 36, 44):
        d = np.abs(s.x - x)
        bar = (d < 1.5) & (s.y > 62) & (s.y < 99)
        s.z = np.where(bar, np.maximum(s.z, -0.9 + 0.5 * np.sqrt(np.clip(1 - (d / 1.5) ** 2, 0, 1))), s.z)
        s.mix(smooth(1.55, 1.4, d) * bar, (0.17, 0.15, 0.13), 0.5, 0.8)
        s.glow = np.where(bar, 0, s.glow)


def lugged(s: Slab) -> None:
    """Rust-streaked wall with a row of bracket lugs along the top."""
    rusted(s)
    s.z = np.where(s.y < 33, s.z - 0.6, s.z)
    for x in range(8, s.w, 16):
        slope = np.clip((s.y - 8) / 14, 0, 1)
        d = s.box(x - 4, 7, x + 4, 23, 0.8)
        s.z = np.where(d < 0, np.maximum(s.z, s.z + (-1.6 + 1.5 * slope - s.z) * smooth(0, -0.6, d)), s.z)
        s.bolt(x, 28, 0.9, 0.5)
    flange = np.abs(s.y - 34)
    s.z = np.where(flange < 1.8, np.maximum(s.z, -0.35 - 0.5 * smooth(1, 1.8, flange)), s.z)
    s.weather(chips=0.5, rust=0.7, runs=26, scratches=40)


def grille(s: Slab, header: float, slots: Callable[[Slab], Field]) -> None:
    """Rusted screen with openings cut right through; `slots` gives the distance to them."""
    if header > 20:
        lugged(s)
    else:
        rusted(s)
        s.z = np.where(np.abs(s.y - header) < 1, np.maximum(s.z, -0.4), s.z)
        s.weather(chips=0.5, rust=0.7, scratches=40)
    d = slots(s)
    lip = smooth(2.2, 1.7, d)
    s.z = s.z + (-0.25 * (1 - 0.3 * smooth(0.8, 0, d)) - s.z) * lip
    s.mix(0.75 * lip, (0.30, 0.27, 0.235), 0.42, 0.8)
    s.z -= 1.5 * smooth(0.45, 0, d)
    s.mix(smooth(0.35, 0.05, d), (0.06, 0.05, 0.04), 0.9, 0)
    s.gone = np.where(d < 0, 1, s.gone)


def slant(s: Slab, top: float, bottom: float, left: float = -99, right: float = 999, pitch: float = 32, half: float = 5.6, flip: int = 1) -> Field:
    """Parallel slots at 45 degrees with softened ends."""
    u = np.abs((s.x + flip * s.y) % pitch - pitch / 2) * 0.7071 - half
    v = np.maximum(np.maximum(top - s.y, s.y - bottom), np.maximum(left - s.x, s.x - right))
    r = 1.6
    return np.hypot(np.maximum(u + r, 0), np.maximum(v + r, 0)) + np.minimum(np.maximum(u + r, v + r), 0) - r


# ---- stone ----
def cast(s: Slab, rgb: Rgb, ledges: Sequence[tuple[float, float]], boards: float = 16, damp: float = 0.4) -> None:
    """Board-marked concrete, with ledges, blowholes, cracks and water stains."""
    grain = s.noise(2.2, 1.1, 1, 0.03)
    plank = np.floor(s.x / boards).astype(int) % max(1, round(s.w / boards))
    lift = s.rng.uniform(-0.12, 0.12, round(s.w / boards))[plank]
    line = np.minimum(s.x % boards, boards - s.x % boards) + 0.07 * s.noise(4, 1.2)
    s.z += -1.0 + lift + 0.06 * s.noise(24, 2) + 0.035 * grain + 0.02 * s.noise(1, 0.8)
    s.z -= 0.22 * smooth(0.35, 0.05, line)
    worn = s.noise(5, 1.3)
    for y0, y1 in ledges:
        d = np.maximum(y0 - s.y, s.y - y1) + 0.22 * np.maximum(worn, 0)
        s.raise_(d, -0.12, 0.7)
    pores = 0.6 * smooth(2.6, 3.1, s.noise(1.1, 0.8)) + smooth(2.6, 2.9, s.noise(2.6, 1))
    spall = smooth(2.3, 2.45, s.noise(11, 1.45))
    crack = smooth(0.028, 0, np.abs(s.noise(44, 1.7))) * smooth(0.3, 1.0, s.noise(40, 2))
    s.z -= 0.3 * pores + 0.5 * crack + spall * (0.35 + 0.08 * s.noise(1, 0.9))
    s.rgb[:] = rgb
    s.tint(0.8 * lift + 0.10 * s.noise(28, 1.8) + 0.05 * grain + 0.035 * s.noise(0.7, 0.5))
    s.rough[:] = 0.86
    wet = s.drip(smooth(0.5, 1.6, s.noise(7, 1.2, 1, 0.6)) * (smooth(2, 0, np.min([np.abs(s.y - y1) for _, y1 in ledges], 0)) if ledges else 0.6 * smooth(0.8, 2, s.noise(9, 1.2))), 15)
    streak = np.clip(0.5 + 0.4 * s.noise(1.8, 1, 1, 0.04), 0, 1)
    s.mix(damp * (wet * streak * 1.3 + 0.55 * smooth(0.3, 1.8, s.noise(26, 1.8, 1, 0.6))), np.asarray(rgb) * np.array([0.34, 0.32, 0.27]), 0.68)
    s.mix(spall * 0.7, np.asarray(rgb) * 1.16 + np.array([0.02, 0.01, 0]), 0.95)
    s.mix(0.9 * crack + 0.6 * np.clip(pores, 0, 1), np.asarray(rgb) * 0.25, 0.95)


Rect = tuple[float, float, float, float]


def courses(w: int, h: int, first: float, tall: float, wide: float, offsets: Sequence[float]) -> list[Rect]:
    return [(x + offsets[i % len(offsets)], first + i * tall, x + offsets[i % len(offsets)] + wide, first + (i + 1) * tall) for i in range(round(h / tall)) for x in np.arange(0, w, wide)]


def masonry(s: Slab, rects: Sequence[Rect], rgb: Rgb, moss: float = 0, r: float = 0.9, gap: float = 0.55, polish: float = 0, joint: float = 0.3) -> None:
    """Dressed blocks with worn arrises, chipped corners and dark joints."""
    edge = np.full_like(s.x, -99)
    tone, slope = np.zeros_like(s.x), np.zeros_like(s.x)
    for x0, y0, x1, y1 in rects:
        d = s.box(x0 + gap, y0 + gap, x1 - gap, y1 - gap, r)
        inside = d < 0.2
        dx = (s.x - (x0 + x1) / 2 + s.w / 2) % s.w - s.w / 2
        dy = (s.y - (y0 + y1) / 2 + s.h / 2) % s.h - s.h / 2
        tone = np.where(inside, s.rng.uniform(-1, 1), tone)
        slope = np.where(inside, s.rng.uniform(-0.008, 0.008) * dx + s.rng.uniform(-0.008, 0.008) * dy, slope)
        edge = np.maximum(edge, -d)
    edge += 0.14 * s.noise(3, 1.2)
    s.z -= 2.7
    s.raise_(-edge, -0.4, 1.1)
    hewn = s.noise(3.5, 1.2, 1, 0.25)
    s.z += np.where(edge > 0, slope + 0.07 * tone + 0.07 * hewn + 0.05 * s.noise(9, 1.6), 0.1 * s.noise(1, 0.8))
    chip = smooth(1.1, 1.9, s.noise(5, 1.2)) * smooth(3.5, 0.5, edge) * (edge > 0)
    pits = smooth(1.7, 2.4, s.noise(1.5, 0.9)) * (edge > 0.6)
    s.z -= 0.8 * chip + 0.25 * pits
    s.rgb[:] = rgb
    s.tint(0.15 * tone + 0.10 * s.noise(18, 1.7) + 0.05 * hewn + 0.04 * s.noise(0.7, 0.6))
    s.rough[:] = 0.84
    s.mix(0.7 * smooth(1.2, 0.2, edge) * (edge > 0), np.asarray(rgb) * 1.25)
    if polish:
        s.mix(polish * smooth(0.1, 1.4, s.noise(20, 1.8)) * smooth(0.5, 2.5, edge), np.asarray(rgb) * 1.25, 0.38)
    s.mix(0.6 * pits + 0.35 * chip, np.asarray(rgb) * 0.5, 0.95)
    s.mix(smooth(0.25, -0.15, edge), np.asarray(rgb) * joint, 0.95)
    if moss:
        grow = smooth(0.9 - moss, 1.5 - moss, 0.75 * s.noise(13, 1.4, 1, 0.3) + 0.25 * s.noise(1, 0.8) + 0.6 * s.hollows(1.2))
        s.z += 0.1 * grow * (1 + 0.4 * s.noise(0.5, 0.7))
        s.mix(grow * 0.88, np.array([0.14, 0.175, 0.07]) * (1 + 0.28 * s.noise(1.1, 0.9))[..., None].clip(0.4, 1.9), 0.85)


def weave(w: int, h: int, brick: float) -> list[Rect]:
    """Basket pattern: pairs of bricks, every other pair turned."""
    out: list[Rect] = []
    for j in range(round(h / (2 * brick))):
        for i in range(round(w / (2 * brick))):
            x, y = i * 2 * brick, j * 2 * brick
            if (i + j) % 2:
                out += [(x, y, x + brick, y + 2 * brick), (x + brick, y, x + 2 * brick, y + 2 * brick)]
            else:
                out += [(x, y, x + 2 * brick, y + brick), (x, y + brick, x + 2 * brick, y + 2 * brick)]
    return out


def gravel(s: Slab, across: int, rgb: Rgb, soil: Rgb, buried: float, spread: float = 0.35) -> None:
    """Loose stones of two sizes, half sunk in dirt."""
    s.x, s.y = s.x + 0.4 * s.noise(5, 2.4), s.y + 0.4 * s.noise(5, 2.4)
    s.z[:] = -2.6 + 0.3 * s.noise(9, 1.6) + 0.12 * s.noise(0.9, 0.7)
    dirt = s.z.copy()
    s.rgb[:] = soil
    s.tint(0.15 * s.noise(10, 1.5) + 0.12 * s.noise(0.7, 0.5))
    s.rough[:] = 0.95
    for n in (across * 2, across):
        edge, _, _, own = s.stones(n, n)
        size = s.w / n
        up = np.clip(edge / (size * 0.42), 0, 1)
        dome = np.sqrt(1 - (1 - up) ** 2)
        here = own * 7.13 % 1 > buried
        top = dirt + (0.35 + 0.9 * own) * size * 0.32 * dome + 0.05 * s.noise(1.1, 1)
        on = here & (top > s.z) & (edge > 0.12)
        s.z = np.where(on, top, s.z)
        tone = (1 + spread * (own * 2 - 1) + 0.10 * s.noise(1.3, 0.9))[..., None].clip(0.3, 2)
        s.mix(on * smooth(0.1, 0.5, edge), np.asarray(rgb) * tone, 0.72)
    s.mix(0.75 * s.hollows(1.0), np.asarray(soil) * 0.35, 0.95)
    s.z = np.minimum(s.z, -0.05)


def cobbles(s: Slab) -> None:
    """Worn green-stained cobbles."""
    s.x, s.y = s.x + 0.8 * s.noise(9, 2.2), s.y + 0.8 * s.noise(9, 2.2)
    edge, ox, oy, own = s.stones(6, 6, 0.75)
    s.z[:] = -2.3
    s.raise_(0.5 - edge, -0.35, 2.8)
    s.z += 0.09 * s.noise(3, 1.2) + 0.25 * (own - 0.5) * (edge > 0.5) + 0.01 * (own * 9 % 1 - 0.5) * (ox + oy)
    s.z = np.minimum(s.z, -0.02)
    s.rgb[:] = (0.27, 0.275, 0.20)
    s.tint(0.5 * (own - 0.5) + 0.10 * s.noise(8, 1.5) + 0.07 * s.noise(0.8, 0.6))
    s.rough[:] = 0.78
    s.mix(0.5 * smooth(0.6, 1.5, s.noise(7, 1.3)), (0.34, 0.24, 0.15))
    grow = smooth(-0.2, 0.8, 0.5 * s.noise(10, 1.5) + 0.2 * s.noise(0.9, 0.8) + 1.1 * smooth(2.2, 0.4, edge) - 0.3)
    s.z += 0.12 * grow * (1 + 0.5 * s.noise(0.5, 0.7))
    s.mix(0.9 * grow, np.array([0.13, 0.18, 0.06]) * (1 + 0.3 * s.noise(0.9, 0.8))[..., None].clip(0.3, 2), 0.9)
    s.mix(0.7 * smooth(0.5, 0, edge), (0.05, 0.05, 0.03), 0.95)


def screed(s: Slab, rgb: Rgb, joints: Sequence[float] = (0,)) -> None:
    """Ground concrete: stone chips show in the worn face, saw cuts divide it, hairlines run between them."""
    broom = s.noise(0.9, 0.7, 1, 0.03)
    chip, _, _, tone = s.stones(44, 44, 0.95)
    s.z += -0.5 + 0.04 * s.noise(20, 2) + 0.02 * broom + 0.02 * s.noise(0.5, 0.5)
    cut = np.minimum.reduce([np.abs((s.y - y + s.h / 2) % s.h - s.h / 2) for y in joints] + [np.abs((s.x + s.w / 2) % s.w - s.w / 2)])
    nicks = 0.5 * np.maximum(s.noise(2.5, 1.0), 0) * smooth(1.6, 0.3, cut)
    s.z -= 1.5 * smooth(0.42, 0.24, cut - 0.3 * nicks)
    pores = smooth(2.5, 3.0, s.noise(0.9, 0.7))
    crack = smooth(0.016, 0, np.abs(s.noise(40, 1.7))) * smooth(0.5, 1.2, s.noise(36, 2))
    s.z -= 0.3 * pores + 0.45 * crack
    s.rgb[:] = rgb
    shown = smooth(0.12, 0.3, chip) * (tone > 0.45) * smooth(-0.8, 0.6, s.noise(12, 1.3) + 0.5 * s.noise(1.5, 0.9))
    s.mix(0.75 * shown, np.asarray(rgb) * (0.5 + 1.0 * tone)[..., None])
    s.tint(0.05 * s.noise(28, 1.7) + 0.035 * broom + 0.05 * s.noise(0.4, 0.3))
    s.rough[:] = 0.82 - 0.14 * shown
    scuffs = s.lines(90, (1, 9), 0.12, (0, 360))
    s.mix(0.3 * scuffs, np.asarray(rgb) * 1.35, 0.6)
    spill = s.noise(15, 1.35) + 0.25 * s.noise(1, 0.7)
    s.mix(0.28 * smooth(1.35, 1.55, spill) + 0.3 * smooth(0.12, 0, np.abs(spill - 1.4)) * smooth(1.2, 1.4, spill), np.asarray(rgb) * 0.35, 0.5)
    s.mix(crack + 0.6 * pores + smooth(-1.0, -1.7, s.z), np.asarray(rgb) * 0.18, 0.95)


def render_coat(s: Slab) -> None:
    """Pinkish floor paint trowelled on thin and scraped through to a green undercoat."""
    a, s.fx, s.fy = (s.fx, s.fy), (s.fx + s.fy) * 0.7071, (s.fy - s.fx) * 0.7071
    drag, patch = s.noise(2.2, 0.9, 1, 0.07), s.noise(9, 1.2, 1, 0.35)
    s.fx, s.fy = a
    flake = 0.55 * patch + 0.5 * drag + 0.35 * s.noise(0.8, 0.6)
    gone = smooth(0.42, 0.52, flake)
    s.z += -0.35 - 0.16 * gone + 0.03 * drag + 0.025 * s.noise(0.5, 0.5)
    s.rgb[:] = (0.42, 0.335, 0.27)
    s.mix(gone, (0.315, 0.325, 0.235))
    s.mix(0.6 * smooth(0.95, 1.1, flake), (0.27, 0.262, 0.24))
    s.tint(0.05 * drag + 0.05 * s.noise(18, 1.6) + 0.05 * s.noise(0.45, 0.4))
    s.rough[:] = 0.78 + 0.1 * gone
    s.mix(0.5 * s.hollows(0.3), (0.10, 0.09, 0.07), 0.95)
    s.mix(0.35 * s.lines(120, (1, 10), 0.1, (30, 60)), (0.5, 0.46, 0.40), 0.6)


def sacking(s: Slab) -> None:
    """Coarse woven matting."""
    u, v = s.x * np.pi, s.y * np.pi
    over = np.sign(np.sin(u) * np.sin(v))
    warp, weft = np.abs(np.sin(u)) ** 0.5, np.abs(np.sin(v)) ** 0.5
    fibre = np.where(over > 0, s.noise(0.5, 0.6, 1, 0.1), s.noise(0.5, 0.6, 0.1, 1))
    s.z += -0.9 + 0.35 * np.where(over > 0, warp, weft) + 0.04 * fibre + 0.04 * s.noise(9, 1.6)
    s.rgb[:] = (0.39, 0.30, 0.215)
    s.tint(0.10 * fibre + 0.04 * s.noise(14, 1.6) + 0.08 * over)
    s.rough[:] = 0.95
    s.mix(0.8 * s.hollows(0.3), (0.12, 0.085, 0.055))
    worn = smooth(1.5, 1.8, s.noise(7, 1.1) + 0.5 * fibre)
    s.z -= 0.2 * worn
    s.mix(0.6 * worn, (0.17, 0.135, 0.10))


def slotted(s: Slab, rgb: Rgb, moss: float) -> None:
    """Cast floor panel with two columns of raised treads."""
    s.z -= 1.5
    for x0, x1 in ((2, 30), (34, 62)):
        for y in range(0, 64, 8):
            lug(s, x0, y + 1.5, x1, y + 6.3, -0.5, 2.3, 1.2)
    s.z += 0.05 * s.noise(8, 1.6)
    s.rgb[:] = rgb
    s.tint(0.08 * s.noise(18, 1.7) + 0.05 * s.noise(1, 0.7))
    s.rough[:] = 0.6
    if moss:
        s.mix(0.7 * smooth(0.6 - moss, 1.3 - moss, s.noise(12, 1.5) + 0.3 * s.noise(1, 0.8)), (0.29, 0.34, 0.22), 0.8)
    s.weather(chips=0.5, rust=0.7)


def trays(s: Slab, rgb: Rgb) -> None:
    """Four pressed panels with big round corners."""
    s.z -= 2.4
    for x in (0, 32):
        for y in (0, 32):
            lug(s, x + 1.5, y + 1.5, x + 30.5, y + 30.5, -0.5, 6, 2.2)
            s.sink(s.box(x + 6, y + 6, x + 26, y + 26, 4), -1.1, 1.2)
    s.rgb[:] = rgb
    s.tint(0.08 * s.noise(18, 1.7) + 0.04 * s.noise(1, 0.7))
    s.rough[:] = 0.5
    s.weather(chips=0.5, rust=0.8)


def treads(s: Slab, turned: bool) -> None:
    """Two ribbed mats held in steel frames."""
    if turned:
        s.x, s.y = s.y, s.x
    s.z -= 0.35
    s.rgb[:] = (0.40, 0.40, 0.405)
    s.metal[:] = 1
    s.rough[:] = 0.36
    s.tint(0.06 * s.noise(12, 1.6) + 0.05 * s.noise(0.5, 0.4, 0.1, 1))
    for y in (2, 34):
        d = s.box(3, y + 1, 61, y + 27, 1)
        s.sink(d, -1.6, 0.4)
        rib = 0.8 * smooth(0.75, 0.35, np.abs(s.y % 2 - 1))
        s.z = np.where(d < -0.6, -1.6 + rib, s.z)
        s.mix(smooth(-0.1, -0.5, d), np.array([0.155, 0.11, 0.06]) * (0.6 + 0.6 * rib)[..., None], 0.75, 0)
        for x in (1.6, 62.4):
            s.bolt(x, y + 14, 0.8, 0.3)
    s.weather(chips=0.15, rust=0.5)


# ---- pipes and machines ----
def tube(s: Slab, cx: float, r: float, top: float, y0: float, y1: float, ripple: float = 0, across: bool = False) -> Field:
    """Round pipe lying on the surface; gives back its mask."""
    along, side = (s.x, s.y) if across else (s.y, s.x)
    span = s.h if across else s.w
    d = np.abs((side - cx + span / 2) % span - span / 2)
    wide = r * (1 - 0.14 * (0.5 - 0.5 * np.cos(along * 2 * np.pi / ripple)) if ripple else 1)
    on = (d < wide) & (along >= y0) & (along <= y1)
    lift = top - min(r, 2.6) * (1 - np.sqrt(np.clip(1 - (d / wide) ** 2, 0, 1)))
    s.z = np.where(on, np.maximum(s.z, lift), s.z)
    return (on & (s.z <= lift + 1e-3)).astype(np.float32)


def pipework(s: Slab, bottom: float, rgb: Rgb) -> None:
    """Service wall: hoses, risers, thin conduits and a few panels."""
    s.z -= 3.6
    s.rgb[:] = np.asarray(rgb) * 0.55
    s.rough[:] = 0.7
    x = 0.0
    kinds = ["hose", "thin", "panel", "fat", "thin", "hose", "fat", "panel", "thin"]
    i = int(s.rng.integers(3))
    tones = (np.asarray(rgb), np.asarray(rgb) * np.array([1.0, 0.86, 0.74]), np.asarray(rgb) * np.array([0.72, 0.92, 0.72]), np.asarray(rgb) * 0.78)
    while x < s.w - 0.1:
        kind = kinds[i % len(kinds)]
        i += 1
        w = {"hose": 10.0, "thin": 9.0, "panel": 26.0, "fat": 12.0}[kind]
        if s.w - x - w < 9:
            w = s.w - x
            kind = "thin" if kind == "panel" and w < 20 else kind
        tone = tones[int(s.rng.integers(4))]
        with s.window(x, 0, x + w, bottom):
            if kind in ("hose", "fat"):
                r = min(w / 2 - 0.5, 5.5)
                m = tube(s, x + w / 2, r, -0.2, 0, bottom, 2.6 if kind == "hose" else 0)
                s.mix(m, tone * (0.85 if kind == "hose" else 1), 0.55 if kind == "hose" else 0.42, 0.15)
                if kind == "fat":
                    for y in np.arange(float(s.rng.uniform(3, 20)), bottom, 24):
                        m = tube(s, x + w / 2, r + 0.5, 0, y, y + 4.5)
                        s.mix(m, tone * 0.8, 0.4, 0.5)
            elif kind == "thin":
                n = int(w // 2.9)
                for k in range(n):
                    m = tube(s, x + (k + 0.5) * w / n, 1.3, -1.2 - 0.5 * (k % 2), 0, bottom)
                    s.mix(m, tones[(k + i) % 4], 0.45, 0.2)
                for y in np.arange(float(s.rng.uniform(4, 20)), bottom - 4, 30):
                    d = lug(s, x + 0.3, y, x + w - 0.3, y + 3, -0.6, 0.5, 0.4)
                    s.mix(smooth(0, -0.1, d), np.asarray(rgb) * 0.7, 0.5, 0.4)
            else:
                for y in np.arange(0, bottom, 32):
                    d = lug(s, x + 0.8, y + 0.8, x + w - 0.8, y + 31.2, -1.5, 1.2, 0.8)
                    s.mix(smooth(0, -0.2, d), tone, 0.55, 0)
                    style = int(s.rng.integers(3))
                    if style == 0:
                        vent(s, x + 5, y + 7, x + w - 5, y + 24)
                    elif style == 1:
                        for yy in (y + 9, y + 16, y + 23):
                            s.mix(tube(s, yy, 1.5, -0.5, x + 3, x + w - 3, across=True), tone * 0.85, 0.42, 0.3)
                        for xx in (x + 5, x + w - 5):
                            lug(s, xx - 1.5, y + 5, xx + 1.5, y + 27, -0.25, 0.7, 0.6)
                    else:
                        s.sink(s.box(x + 4, y + 5, x + w - 4, y + 27, 2), -2.3, 0.7)
                        wheel = np.abs(np.hypot(s.x - x - w / 2, s.y - y - 16) - 5)
                        s.raise_(wheel - 1.1, -0.5, 1)
                        for flat in (s.box(x + w / 2 - 5, y + 15.3, x + w / 2 + 5, y + 16.7, 0.5), s.box(x + w / 2 - 0.7, y + 11, x + w / 2 + 0.7, y + 21, 0.5)):
                            s.raise_(flat, -0.8, 0.6)
                    for xx in (x + 2.4, x + w - 2.4):
                        for yy in (y + 2.6, y + 29.4):
                            s.bolt(xx, yy, 0.7, 0.35)
        x += w
    s.tint(0.07 * s.noise(18, 1.7) + 0.06 * s.noise(2.2, 1.1, 1, 0.08))
    s.mix(0.45 * smooth(0.7, 1.5, s.noise(8, 1.3, 1, 0.1)), (0.24, 0.33, 0.24), 0.75)
    s.weather(chips=0.6, rust=1, runs=20, scratches=50)


def pipe_base(s: Slab) -> None:
    """Pipes above, lugged brown sheeting below."""
    pixels, s.original = s.original, None
    pipework(s, 66, (0.43, 0.32, 0.215))
    s.original = pixels
    with s.window(0, 66, s.w, s.h):
        s.z[:] = -2.4
        for x in range(0, s.w, 16):
            lug(s, x + 0.5, 96, x + 15.5, 127.5, -0.6, 1, 0.9)
            lug(s, x + 4.5, 76, x + 11.5, 91, -0.3, 1, 1.4)
        for y in (69, 93.5):
            lug(s, -8, y - 2, s.w + 8, y + 2, -0.2, 0.8, 0.8)
            for x in range(8, s.w, 16):
                s.bolt(x, y, 0.9, 0.4)
        s.rgb[:] = (0.40, 0.30, 0.20)
        s.rough[:] = 0.6
    s.weather(chips=0.5, rust=0.7, scratches=40)


def hose(s: Slab, points: Sequence[tuple[float, float]], r: float, top: float, tone: Rgb, ripple: float = 0, metal: float = 0) -> None:
    """Pipe following a path, rounded at the bends."""
    best, along, run = np.full_like(s.x, 99), np.zeros_like(s.x), 0.0
    for (x0, y0), (x1, y1) in zip(points, points[1:], strict=False):
        dx, dy = x1 - x0, y1 - y0
        length = max(float(np.hypot(dx, dy)), 1e-3)
        t = np.clip(((s.x - x0) * dx + (s.y - y0) * dy) / length**2, 0, 1)
        d = np.hypot(s.x - x0 - t * dx, s.y - y0 - t * dy)
        along = np.where(d < best, run + t * length, along)
        best, run = np.minimum(best, d), run + length
    wide = r * (1 - (0.13 * (0.5 - 0.5 * np.cos(along * 2 * np.pi / ripple)) if ripple else 0))
    lift = top - min(r, 2) * (1 - np.sqrt(np.clip(1 - (best / wide) ** 2, 0, 1)))
    on = (best < wide) & (lift > s.z)
    s.z = np.where(on, lift, s.z)
    s.mix(on.astype(np.float32), tone, 0.38, metal)


def unit(s: Slab, x0: float, y0: float, x1: float, y1: float, tone: Field) -> None:
    """One machine part filling a rectangle."""
    w, h = x1 - x0, y1 - y0
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    top = float(s.rng.uniform(-1.9, -0.5))
    kind = int(s.rng.integers(7))
    with s.window(x0, y0, x1, y1):
        if kind == 0 and min(w, h) > 12:  # open board
            circuit(s, x0 + 2, y0 + 2, x1 - 2, y1 - 2)
            return
        if kind == 1:  # parallel pipes
            tall = h >= w
            n = max(2, int((w if tall else h) // 3.2))
            for k in range(n):
                at = (x0 if tall else y0) + (k + 0.5) * (w if tall else h) / n
                m = tube(s, at, 1.35, top - 0.6 * (k % 2), y0 if tall else x0, y1 if tall else x1, 1.3 if k % 3 == 1 else 0, across=not tall)
                s.mix(m, tone * (0.75 + 0.3 * (k % 2)), 0.34, 0.85)
            return
        if kind == 2 and min(w, h) > 10:  # round housing
            r = min(w, h) / 2 - 1.2
            d = np.hypot(s.x - cx, s.y - cy)
            s.raise_(d - r, top, 1.6)
            for k, ring in enumerate((0.78, 0.5)):
                s.sink(np.abs(d - r * ring) - 0.55, top - 1.2 - 0.3 * k, 0.4)
            s.mix(smooth(r, r - 0.2, d), tone, 0.33, 0.9)
            for k in range(6):
                s.bolt(cx + 0.64 * r * np.cos(k * np.pi / 3), cy + 0.64 * r * np.sin(k * np.pi / 3), 0.6, 0.3)
            lamp(s, cx, cy, r * 0.2, [(1, 0.12, 0.08), LIME, AMBER][int(s.rng.integers(3))], 0.35 * (s.rng.random() < 0.5))
            return
        d = lug(s, x0 + 0.5, y0 + 0.5, x1 - 0.5, y1 - 0.5, top, float(s.rng.choice([0.5, 1.5, 3])), 1)
        s.mix(smooth(0, -0.2, d), tone, 0.42, 0.8)
        if kind == 3:  # cooling fins
            for a in np.arange(x0 + 2, x1 - 2.2, 1.7) if w > h else np.arange(y0 + 2, y1 - 2.2, 1.7):
                fin = s.box(a, y0 + 2, a + 0.9, y1 - 2, 0.3) if w > h else s.box(x0 + 2, a, x1 - 2, a + 0.9, 0.3)
                s.sink(fin, -3, 0.25)
        elif kind == 4:  # bolted cover with a pressed field
            s.sink(s.box(x0 + 2.6, y0 + 2.6, x1 - 2.6, y1 - 2.6, 1.2), top - 0.7, 0.6)
            for a in (x0 + 1.7, x1 - 1.7):
                for b in (y0 + 1.7, y1 - 1.7):
                    s.bolt(a, b, 0.55, 0.3)
        elif kind == 5 and w > 7 and h > 5:  # gauge block
            for a in np.arange(x0 + 2.6, x1 - 2, 3.2):
                lamp(s, a, cy, 0.75, [(1, 0.12, 0.08), LIME, AMBER, WHITE][int(s.rng.integers(4))], float(s.rng.choice([0, 0, 0.3, 0.55])))
        else:  # stacked cylinder
            for a in np.arange(y0 + 1.5, y1 - 2, 3.4):
                s.mix(tube(s, a + 1.3, 1.35, min(top + 0.9, 0), x0 + 1.8, x1 - 1.8, across=True), tone * 0.8, 0.3, 0.95)


def split(s: Slab, x0: float, y0: float, x1: float, y1: float, least: float) -> list[Rect]:
    w, h = x1 - x0, y1 - y0
    if max(w, h) < least * 2 or (max(w, h) < least * 3.2 and s.rng.random() < 0.35):
        return [(x0, y0, x1, y1)]
    k = float(s.rng.uniform(0.35, 0.65))
    if w * s.rng.uniform(0.8, 1.25) > h:
        m = x0 + round(k * w)
        return split(s, x0, y0, m, y1, least) + split(s, m, y0, x1, y1, least)
    m = y0 + round(k * h)
    return split(s, x0, y0, x1, m, least) + split(s, x0, m, x1, y1, least)


def machinery(s: Slab, tone: Rgb, least: float = 9) -> None:
    """Dense works: housings, boards, fins and pipes packed together, hoses slung across."""
    s.z -= 3.8
    s.rgb[:] = (0.05, 0.05, 0.05)
    pixels, s.original = s.original, None  # each part takes the colour the original has there
    for cell in split(s, 0, 0, s.w, s.h, least):
        paint = np.asarray(tone) * s.rng.uniform(0.6, 1.25)
        if pixels is not None:
            x0, y0, x1, y1 = (round(c) for c in cell)
            spot = pixels[y0:y1, x0:x1].reshape(-1, 3)
            bright = spot[np.argsort(spot.sum(-1))[len(spot) // 2 :]].mean(0)
            paint = 0.35 * paint + 0.65 * bright * (0.33 / max(0.2, float(bright.mean()))) ** 0.6
        unit(s, *cell, paint)
    for _ in range(max(2, s.w * s.h // 2600)):
        x, y = s.rng.uniform(6, s.w - 6), s.rng.uniform(5, s.h * 0.6)
        xx, yy = float(np.clip(x + s.rng.uniform(-36, 36), 5, s.w - 5)), float(min(y + s.rng.uniform(24, 70), s.h - 4))
        mid, r = s.rng.uniform(y + 4, yy - 4), float(s.rng.uniform(1.1, 2.3))
        bend = float(np.clip((xx - x) / 2, -5, 5))
        path = [(x, y), (x, mid - abs(bend)), (x + bend, mid), (xx - bend, mid), (xx, mid + abs(bend)), (xx, yy)]
        black = s.rng.random() < 0.5
        hose(s, path, r, -0.1, (0.05, 0.05, 0.055) if black else np.asarray(tone) * 1.1, 1.5 if black else 0, 0 if black else 0.9)
        for a, b in (path[0], path[-1]):
            d = lug(s, a - r - 0.9, b - 1.8, a + r + 0.9, b + 1.8, 0, 0.8, 0.7)
            s.mix(smooth(0, -0.1, d), np.asarray(tone) * 0.9, 0.3, 1)
    s.tint(0.06 * s.noise(12, 1.6) + 0.05 * s.noise(1, 0.7))
    s.weather(chips=0.25, rust=0.3, grime=1, scratches=60, runs=8)


def airlock(s: Slab) -> None:
    """Exit door: a hose ring round a hazard plate, twin pistons, and a light tube down the side."""
    machinery(s, (0.30, 0.30, 0.25), 8)
    steel = (0.36, 0.365, 0.35)
    d = lug(s, 0.5, 0.5, 63.5, 71.5, -2.2, 2, 1)
    s.mix(smooth(0, -0.2, d), (0.13, 0.13, 0.125), 0.45, 0.6)
    ring = np.hypot(s.x - 32, (s.y - 31) * 1.02)
    spin = np.arctan2(s.y - 31, s.x - 32)
    rib = 3.9 * (1 - 0.1 * (0.5 - 0.5 * np.cos(spin * 54)))
    band = np.abs(ring - 25)
    s.z = np.where(band < rib, np.maximum(s.z, -0.1 - 2 * (1 - np.sqrt(np.clip(1 - (band / rib) ** 2, 0, 1)))), s.z)
    s.mix(smooth(rib, rib - 0.2, band), (0.09, 0.09, 0.088), 0.4, 0.2)
    s.raise_(ring - 18.5, -0.9, 1)
    s.mix(smooth(18.5, 18.3, ring), steel, 0.34, 1)
    d = lug(s, 18, 21, 46, 41, -0.3, 3, 0.8)
    s.sink(s.box(20, 23, 44, 39, 2), -0.9, 0.5)
    hazard(s, 20.8, 23.8, 43.2, 38.2)
    for k in range(8):
        s.bolt(32 + 15.9 * np.cos(k * np.pi / 4 + 0.39), 31 + 15.9 * np.sin(k * np.pi / 4 + 0.39), 0.8, 0.35)
    d = lug(s, 8, 58, 56, 70, -0.1, 1.5, 0.8)
    s.mix(smooth(0, -0.2, d), (0.30, 0.285, 0.25), 0.4, 0.7)
    vent(s, 11, 60.5, 53, 68)
    for x in (70, 104):
        s.mix(tube(s, x, 4.6, 0, 0, 72), steel, 0.25, 1)
        for y in (6, 30, 54):
            s.mix(tube(s, x, 5.2, 0.0, y, y + 6), np.asarray(steel) * 0.55, 0.35, 1)
    for x in (80, 87, 94):
        s.mix(tube(s, x, 2.6, -0.8, 0, 72, 1.8 if x == 87 else 0), (0.5, 0.5, 0.48) if x != 87 else (0.06, 0.06, 0.06), 0.3, 1 if x != 87 else 0)
    d = lug(s, 76, 31, 98, 46, -0.1, 1, 0.8)
    s.mix(smooth(0, -0.2, d), (0.2, 0.2, 0.2), 0.4, 0.8)
    for x in (82, 92):
        for y in (35.5, 41.5):
            with s.window(x - 5, y - 3, x + 5, y + 3):
                b = s.box(x - 3.6, y - 1.7, x + 3.6, y + 1.7, 0.6)
                s.sink(b, -0.5, 0.3)
                s.mix(smooth(-0.1, -0.3, b), RED, 0.2, 0)
                s.glow = np.maximum(s.glow, 0.45 * smooth(-0.1, -0.8, b))
    s.weather(chips=0.3, rust=0.3, scratches=90)
    strip(s, [(113.5, 1, 126.5, 71)], WHITE, 112, 128)


def strip(s: Slab, tubes: Sequence[Rect], rgb: Rgb, x0: float = 0, x1: float = 999, power: float = 0.75) -> None:
    """Lamps with a rounded lens, set in polished steel between x0 and x1."""
    side = (s.x > x0) & (s.x < x1)
    s.z = np.where(side, -0.4, s.z)
    s.mix(side.astype(np.float32), (0.30, 0.30, 0.305), 0.33, 0.95)
    s.glow = np.where(side, 0, s.glow)
    for a, b, c, d in tubes:
        with s.window(a - 1, b - 1, c + 1, d + 1):
            s.sink(s.box(a, b, c, d, 1), -1.8, 0.4)
            r = max(0.6, min(c - a, d - b) / 2 - 1.1)
            bulb = s.box(a + 1, b + 1, c - 1, d - 1, r)
            s.raise_(bulb, -0.7, r)
            core = smooth(0.1, -r, bulb)
            s.mix(smooth(0.1, -0.15, bulb), np.asarray(rgb) * (0.75 + 0.25 * core)[..., None] + (0.15 * core**2)[..., None], 0.18, 0)
            s.glow = np.maximum(s.glow, smooth(0.05, -0.6, bulb) * power * (0.6 + 0.4 * core))


def lightwall(s: Slab, tubes: Sequence[Rect], rgb: Rgb, power: float = 0.75) -> None:
    strip(s, tubes, rgb, power=power)
    s.weather(chips=0.1, rust=0.25, scratches=80)
    s.metal = np.where(s.glow > 0.02, 0, s.metal)


def furnace(s: Slab) -> None:
    """Translucent red panels lit from behind."""
    s.z -= 1.6
    s.rgb[:] = (0.16, 0.05, 0.045)
    s.metal[:] = 0.5
    for y in (0, 64):
        for x in (0, 32, 64, 96):
            d = lug(s, x + 1, y + 1, x + 31, y + 63, -0.5, 1.5, 1)
            lit = smooth(-0.2, -1.5, d)
            band = 0.55 + 0.45 * np.cos((s.y - y - 32) / 32 * np.pi * 0.9) ** 2
            s.mix(lit, np.array([1.0, 0.07, 0.035]) * (0.8 + 0.2 * band)[..., None], 0.25, 0)
            s.glow = np.maximum(s.glow, lit * band * 0.42)


# ---- steel and displays ----
def steel_wall(s: Slab, bays: float = 64, turned: bool = False) -> None:
    """Satin stainless sheet, slightly dished between its seams."""
    along = s.x if turned else s.y
    s.z += -0.55 + 0.3 * np.cos(along / bays * 2 * np.pi)
    s.z -= 1.0 * smooth(0.35, 0.15, np.minimum(along % bays, bays - along % bays))
    grain = s.noise(0.35, 0.5, 1, 0.01) if not turned else s.noise(0.35, 0.5, 0.01, 1)
    s.rgb[:] = (0.46, 0.465, 0.475)
    s.metal[:] = 1
    s.tint(0.05 * grain + 0.05 * s.noise(18, 1.7))
    s.rough[:] = 0.31 + 0.05 * grain
    s.weather(chips=0.08, rust=0.15, scratches=130)


def font(size: float) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    return ImageFont.load_default(size)


def display(s: Slab, x0: float, y0: float, x1: float, y1: float, kind: str) -> None:
    """Recessed monitor showing one of several pictures."""
    w, h = x1 - x0, y1 - y0
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    broad, fine = s.noise(14, 1.5), s.noise(4, 1.1)
    with s.window(x0 - 3, y0 - 3, x1 + 3, y1 + 3):
        broad, fine = s.view(broad), s.view(fine)
        d = s.box(x0 - 1.4, y0 - 1.4, x1 + 1.4, y1 + 1.4, 1.4)
        s.raise_(d, -0.1, 0.5)
        s.mix(smooth(0, -0.2, d), (0.09, 0.09, 0.095), 0.4, 0.3)
        glass = s.box(x0, y0, x1, y1, 1)
        s.sink(glass, -1.0, 0.4)
        lit = smooth(-0.2, -0.6, glass)
        s.mix(lit, (0.008, 0.012, 0.016), 0.07, 0)
        scan = 0.72 + 0.28 * np.cos(s.y * np.pi * 4)

        def put(mask: Field, rgb: Rgb | Field, power: float = 0.3) -> None:
            m = np.clip(mask, 0, 1) * lit
            s.mix(m, rgb, 0.08, 0)
            s.glow = np.where(m > 0.02, np.maximum(s.glow * (1 - m), power * m * scan), s.glow)

        def words(x: float, y: float, rows: int, wide: float, tall: float = 1.7) -> Field:
            out = np.zeros_like(s.x)
            for j in range(rows):
                a = x
                while a < x + wide * s.rng.uniform(0.5, 1):
                    n = float(s.rng.uniform(0.7, 2.4))
                    out = np.maximum(out, smooth(0.06, -0.06, s.box(a, y + j * tall, min(a + n, x + wide), y + j * tall + tall * 0.55, 0.1)))
                    a += n + 0.5
            return out

        def ball(bx: float, by: float, r: float, land: Rgb, sea: Rgb, level: float) -> None:
            dx, dy = (s.x - bx) / r, (s.y - by) / r
            rr = np.hypot(dx, dy)
            sun = np.clip(-0.55 * dx - 0.45 * dy + 0.7 * np.sqrt(np.clip(1 - rr**2, 0, 1)), 0, 1)
            t = smooth(level - 0.2, level + 0.2, broad + 0.4 * fine)[..., None]
            tone = (np.asarray(land) * t + np.asarray(sea) * (1 - t)) * (1 + 0.15 * fine)[..., None].clip(0.3, 1.8)
            put(smooth(1.01, 0.99, rr), tone * (0.06 + 0.94 * sun)[..., None], 0.3)
            put(0.5 * smooth(1.12, 1.0, rr) * smooth(0.97, 1.0, rr), (0.4, 0.6, 1), 0.2)

        if kind in ("logo", "badge"):
            k = h / (1.9 if kind == "logo" else 1.15)
            mid = y0 + k * 0.55
            rings = np.minimum(np.abs(np.hypot(s.x - cx + k * 0.38, s.y - mid) - k * 0.27), np.abs(np.hypot(s.x - cx - k * 0.38, s.y - mid) - k * 0.27))
            put(smooth(k * 0.10, k * 0.10 - 0.15, rings), BLUE, 0.5)
            if kind == "logo":
                put(words(x0 + w * 0.2, y0 + h * 0.62, 5, w * 0.25), LIME)
                put(words(x0 + w * 0.56, y0 + h * 0.62, 5, w * 0.25), LIME)
        elif kind == "giant":
            ball(cx + 2, cy - 2, h * 0.42, (0.85, 0.22, 0.10), (0.42, 0.05, 0.03), 0)
            for k, tall in enumerate((0.16, 0.32, 0.22, 0.12, 0.18, 0.1)):
                put(smooth(0.05, -0.05, s.box(x0 + 3 + k * 2.6, y1 - 3 - tall * h, x0 + 4.8 + k * 2.6, y1 - 3, 0.1)), AMBER, 0.45)
            put(words(x1 - 15, y1 - 10, 4, 12), LIME)
        elif kind == "moon":
            ball(cx, cy - 3, h * 0.38, (0.72, 0.50, 0.33), (0.45, 0.27, 0.17), 0.2)
            put(words(x0 + 3, y1 - 8, 3, 10), LIME)
            put(words(x1 - 14, y1 - 13, 5, 11), LIME)
        elif kind == "earth":
            ball(cx + 3, cy, h * 0.43, (0.30, 0.36, 0.16), (0.04, 0.13, 0.42), 0.35)
            cloud = smooth(0.5, 1.3, fine + 0.5 * broad) * smooth(1, 0.85, np.hypot(s.x - cx - 3, s.y - cy) / (h * 0.43))
            put(0.8 * cloud, (0.85, 0.9, 0.95), 0.25)
            put(words(x0 + 2, y1 - 14, 6, 11), LIME)
            for k in range(7):
                put(smooth(0.05, -0.05, s.box(x1 - 6, y1 - 5 - k * 2.7, x1 - 2.5, y1 - 3 - k * 2.7, 0.1)), RED, 0.5 if k < 5 else 0.1)
        elif kind == "nebula":
            gas = smooth(-0.2, 1.8, broad + 0.4 * fine)
            put(gas, np.stack([0.9 * gas, 0.16 * gas**2, 0.20 * gas**2], -1), 0.28)
            put(smooth(2.3, 2.8, fine), WHITE, 0.5)
            put(words(x1 - 16, y1 - 9, 4, 13), LIME)
        elif kind == "chart":
            for k in range(3):
                put(smooth(0.16, 0.04, np.abs(np.hypot(s.x - x1 + w * 0.27, s.y - y0 - h * 0.28) - (k + 1) * h * 0.07)), LIME, 0.35)
            put(smooth(1.4, 0.2, np.hypot(s.x - x1 + w * 0.27, s.y - y0 - h * 0.28)), LIME, 0.5)
            put(words(x0 + 3, y0 + 4, 7, w * 0.35), LIME)
            for i in range(4):
                for j in range(3):
                    a, b = x0 + 4 + i * (w - 8) / 4, y0 + h * 0.56 + j * h * 0.13
                    box = s.box(a, b, a + (w - 8) / 4 - 1.2, b + h * 0.13 - 1, 0.2)
                    put(smooth(0.1, 0, np.abs(box)), BLUE, 0.4)
                    if s.rng.random() < 0.4:
                        put(smooth(0, -0.1, box + 0.5), [LIME, AMBER, RED][int(s.rng.integers(3))], 0.28)
        elif kind == "map":
            k = h * 0.11
            spots = [(0, 0), (1.9, 0), (-1.9, 0), (0, 1.9), (0, -1.9), (2.9, -2.6), (-2.9, 2.6)]
            for a, b in spots:
                r = np.maximum(np.abs(s.x - cx - a * k), np.abs(s.y - cy - b * k)) + 0.4 * np.minimum(np.abs(s.x - cx - a * k), np.abs(s.y - cy - b * k))
                put(smooth(k, k - 0.15, r) * 0.45, LIME, 0.25)
                put(smooth(0.25, 0.1, np.abs(r - k)), LIME, 0.5)
            put(words(x1 - 9, y0 + 3, 8, 7), LIME)
        elif kind == "grid":
            step = h / 7
            put(smooth(0.18, 0.06, np.minimum(np.abs((s.x - x0) % step - step / 2), np.abs((s.y - y0) % step - step / 2))), LIME, 0.28)
            for _ in range(5):
                a, b = x0 + (int(s.rng.integers(1, max(2, int(w / step)))) - 0.5) * step, y0 + (int(s.rng.integers(1, 6)) + 0.5) * step
                put(smooth(0, -0.1, s.box(a, b, a + step, b + step, 0.1)), [LIME, BLUE, AMBER][int(s.rng.integers(3))], 0.3)
        elif kind == "bars":
            for k in range(int((w - 6) // 2.6)):
                tall = (0.15 + 0.7 * abs(np.sin(k * 1.7 + 0.6))) * (h - 7)
                put(smooth(0.05, -0.05, s.box(x0 + 3 + k * 2.6, y1 - 3 - tall, x0 + 4.9 + k * 2.6, y1 - 3, 0.1)), AMBER if k % 3 else RED, 0.42)
        else:  # trace
            wave = cy + h * 0.2 * np.sin((s.x - x0) * 0.9) * np.exp(-(((s.x - cx) / (w * 0.3)) ** 2))
            put(smooth(0.4, 0.15, np.abs(s.y - wave)), LIME, 0.5)
            put(0.5 * smooth(0.14, 0.04, np.abs((s.x - x0) % 4 - 2)), (0.1, 0.4, 0.15), 0.1)


def monitors(s: Slab, views: Sequence[tuple[float, float, float, float, str]]) -> None:
    steel_wall(s)
    for view in views:
        display(s, *view)


def cabinet(s: Slab) -> None:
    """Pale equipment cabinet with a screen, racks and drawers."""
    casing(s, [(0, 0, 64, 64), (64, 0, 128, 64), (0, 64, 64, 128), (64, 64, 128, 128)])
    s.rgb[:] = np.array([0.47, 0.475, 0.47]) * (1 + 0.04 * s.noise(20, 1.7))[..., None]
    s.metal[:] = 0
    for x in (0, 64):
        for y in (0, 64):
            lug(s, x, y + 46, x + 64, y + 52, -0.2, 0.8, 0.6)
            for dx in (3, 61):
                s.bolt(x + dx, y + 3, 0.7, 0.3)
                s.bolt(x + dx, y + 42, 0.7, 0.3)
    display(s, 8, 5, 50, 30, "badge")
    rack(s, 7, 34, 51, 44)
    circuit(s, 86, 7, 112, 20)
    circuit(s, 86, 26, 112, 43)
    for y in (69, 84, 98):
        rack(s, 7, y, 51, y + 10)
    rack(s, 79, 69, 123, 80)
    for x0, x1 in ((79, 100), (102, 123)):
        d = lug(s, x0, 86, x1, 110, -0.3, 1, 0.6)
        lug(s, x0 + 5, 89, x1 - 5, 91.5, 0, 0.8, 0.6)
        del d
    s.weather(chips=0.35, rust=0.2, scratches=70)


def control_room(s: Slab) -> None:
    """Long dark bank: instrument shelves with two big screens."""
    rows = ((0, 10), (10, 28), (28, 42), (42, 56), (56, 64), (64, 74), (74, 92), (92, 106), (106, 120), (120, 128))
    casing(s, [(0, a, 256, b) for a, b in rows])
    for y in (0, 64):
        for x in range(0, 256, 64):
            rack(s, x + 1, y + 1, x + 63, y + 9)
            rack(s, x + 1, y + 11.5, x + 63, y + 26.5)
            rack(s, x + 1, y + 29.5, x + 63, y + 40.5)
            for dx in (4, 20, 36, 52):
                vent(s, x + dx, y + 45, x + dx + 9, y + 54)
        d = lug(s, -8, y + 57, 264, y + 63, 0, 1.5, 1.6)
        s.mix(smooth(0, -0.2, d), (0.22, 0.14, 0.07), 0.55, 0.1)
    screen(s, 142, 8, 180, 32)
    display(s, 10, 72, 52, 98, "badge")
    s.weather(chips=0.35, rust=0.15, grime=0.8, scratches=60)


def logo_door(s: Slab) -> None:
    """Steel cargo door carrying the company plate."""
    steel_wall(s, 96)
    s.z -= 0.6
    for x0, y0, x1, y1 in ((0.5, 0.5, 24, 95.5), (104, 0.5, 127.5, 95.5)):
        lug(s, x0, y0, x1, y1, -0.5, 1.5, 1)
    lug(s, 25, 6, 103, 66, -1.1, 2, 1)
    lug(s, 25, 69, 103, 91, -0.9, 2, 1)
    for x in np.arange(33, 100, 17.0):
        for dx in (0, 5):
            s.mix(tube(s, x + dx, 1.8, -0.1, 74, 88), (0.5, 0.5, 0.5), 0.25, 1)
        lug(s, x - 2.6, 71, x + 7.6, 75, 0, 0.8, 0.7)
    for y in (28, 42, 56):
        lug(s, 95, y - 4.5, 112, y + 4.5, -0.05, 1, 0.9)
        s.bolt(108.5, y, 1.3, 0.05)
        s.sink(s.box(97.5, y - 1.5, 104, y + 1.5, 0.6), -1.4, 0.4)
    for x in (4.5, 20, 108, 123.5):
        for y in (5, 48, 91):
            s.bolt(x, y, 1, 0.4)
    plate = lug(s, 17, 22, 95, 65, -0.15, 2, 0.8)
    s.mix(smooth(0, -0.2, plate), np.array([0.28, 0.185, 0.085]) * (1 + 0.06 * s.noise(3, 1.1, 1, 0.08))[..., None], 0.5, 0.1)
    for x in (20, 92):
        for y in (25, 62):
            s.bolt(x, y, 0.8, 0.1)

    def art(draw: ImageDraw.ImageDraw, k: float) -> None:
        draw.text((56 * k, 54.5 * k), "UAC", fill=255, font=font(19 * k), anchor="mm", stroke_width=round(0.7 * k), stroke_fill=255)

    rings = np.minimum(np.abs(np.hypot(s.x - 48, s.y - 35.5) - 6), np.abs(np.hypot(s.x - 64, s.y - 35.5) - 6))
    mark = np.maximum(smooth(2.2, 2.0, rings), s.stamp(art))
    s.z -= 0.15 * mark
    s.mix(mark, (0.56, 0.47, 0.34), 0.5, 0)
    s.weather(chips=0.5, rust=0.4, scratches=170)


def lift_face(s: Slab) -> None:
    """Front of a lift: copper-collared columns either side of a cluttered service plate."""
    casing(s, [(0, 0, 128, 20), (0, 20, 26, 112), (26, 20, 102, 112), (102, 20, 128, 112), (0, 112, 128, 128)])
    s.rgb[:] = np.array([0.33, 0.335, 0.34]) * (1 + 0.05 * s.noise(18, 1.7))[..., None]
    s.metal[:] = 0.5
    for cells in split(s, 30, 24, 98, 108, 13):
        x0, y0, x1, y1 = cells
        d = lug(s, x0 + 0.6, y0 + 0.6, x1 - 0.6, y1 - 0.6, float(s.rng.uniform(-0.9, -0.2)), 1.2, 0.8)
        del d
        style = int(s.rng.integers(4))
        if style == 0:
            vent(s, x0 + 3, y0 + 3, x1 - 3, y1 - 3)
        elif style == 1:
            s.sink(s.box(x0 + 3, y0 + 3, x1 - 3, y1 - 3, 1.5), -1.5, 0.7)
        for x in (x0 + 2, x1 - 2):
            for y in (y0 + 2, y1 - 2):
                s.bolt(x, y, 0.6, 0.3)
    hazard(s, 40, 57, 58, 65)
    rack(s, 30, 6, 64, 16)
    rack(s, 66, 6, 98, 16)
    for x in (15, 113):
        s.mix(tube(s, x, 5.2, -0.1, 8, 122), (0.5, 0.5, 0.505), 0.24, 1)
        for y, tall in ((8, 11), (98, 13)):
            s.mix(tube(s, x, 7.5, 0, y, y + tall), (0.50, 0.27, 0.13), 0.35, 0.9)
    for x in range(4, 128, 12):
        s.bolt(x, 120, 1.1, 0.5)
    s.weather(chips=0.5, rust=0.5, scratches=120)


def track(s: Slab) -> None:
    """Toothed rail a door runs in."""
    s.z -= 1
    for y in np.arange(0, s.h, 4.0):
        s.sink(s.box(1.6, y + 0.8, 6.4, y + 3.2, 0.5), -3.2, 0.4)
    s.rgb[:] = (0.15, 0.15, 0.155)
    s.metal[:] = 0.8
    s.rough[:] = 0.4
    s.weather(chips=0.5, rust=0.6)


def red_line(s: Slab) -> None:
    """Concrete with a painted guide stripe."""
    cast(s, (0.40, 0.40, 0.39), [], damp=0.35)
    d = np.abs(s.x - 87.5) - 4 + 0.1 * s.noise(2, 1)
    s.mix(smooth(0.1, -0.1, d) * np.clip(1.25 - 0.4 * np.maximum(s.noise(3, 1), 0) - 0.3 * smooth(1, 2, s.noise(8, 1.2)), 0, 1), (0.34, 0.03, 0.025), 0.5)


def poison(s: Slab, wall: Wall, top: float = 45) -> None:
    """Three-cornered warning plate screwed over whatever wall it hangs on."""
    wall(s)
    drop = top - 45
    a = np.array([[1.5, top], [62.5, top], [32, top + 33]])
    reach = np.full_like(s.x, -99)
    for (x0, y0), (x1, y1) in zip(a, np.roll(a, -1, 0), strict=True):
        long = np.hypot(x1 - x0, y1 - y0)
        reach = np.maximum(reach, ((s.x - x0) * (y1 - y0) - (s.y - y0) * (x1 - x0)) / -long * -1)
    s.z = np.where(reach < 0.5, -0.7, s.z)
    s.raise_(reach, 0, 0.5)
    s.mix(smooth(0.1, -0.1, reach), (0.045, 0.045, 0.045), 0.45, 0)

    def art(draw: ImageDraw.ImageDraw, k: float) -> None:
        draw.text((32 * k, 50.5 * k), "POISON", fill=255, font=font(8 * k), anchor="mm", stroke_width=round(0.3 * k), stroke_fill=255)
        draw.ellipse((27 * k, 55.5 * k, 37 * k, 64 * k), fill=255)
        draw.rectangle((29.2 * k, 62 * k, 34.8 * k, 66.5 * k), fill=255)
        for x in (29.9, 34.1):
            draw.ellipse(((x - 1.25) * k, 58.5 * k, (x + 1.25) * k, 61.4 * k), fill=0)
        draw.polygon([(32 * k, 61.6 * k), (31.2 * k, 63.2 * k), (32.8 * k, 63.2 * k)], fill=0)
        for x in (30.6, 32, 33.4):
            draw.line((x * k, 64.3 * k, x * k, 66.5 * k), fill=0, width=round(0.35 * k))
        for flip in (1, -1):
            draw.line(((32 - 7 * flip) * k, 66 * k, (32 + 7 * flip) * k, 71 * k), fill=255, width=round(1.3 * k))

    mark = np.roll(s.stamp(art), round(drop * RES), 0)
    field = smooth(-1.7, -1.9, reach)
    s.mix(field, np.array([0.66, 0.43, 0.05]) * (1 + 0.06 * s.noise(9, 1.5))[..., None], 0.42, 0)
    s.mix(mark * field, (0.045, 0.045, 0.045), 0.5, 0)
    grit = smooth(1.1, 1.8, s.noise(6, 1.2)) * smooth(0.1, -0.2, reach)
    s.mix(0.85 * grit, s.rusty(0.8), 0.9, 0)


def exit_sign(s: Slab) -> None:
    casing(s, [(0, 0, 32, 16), (32, 0, 40, 16), (40, 0, 48, 16), (48, 0, 56, 16), (56, 0, 64, 16)])

    def art(draw: ImageDraw.ImageDraw, k: float) -> None:
        draw.text((16 * k, 8.2 * k), "EXIT", fill=255, font=font(11 * k), anchor="mm", stroke_width=round(0.45 * k), stroke_fill=255)

    glass = s.box(1.6, 1.8, 30.4, 14.2, 1)
    s.sink(glass, -1.3, 0.3)
    s.mix(smooth(-0.1, -0.3, glass), (0.05, 0.004, 0.004), 0.15, 0)
    word = s.stamp(art) * smooth(-0.1, -0.3, glass)
    s.mix(word, RED, 0.2, 0)
    s.glow = np.maximum(s.glow, 0.75 * word)
    s.weather(chips=0.3, rust=0.2, scratches=40)


def button(s: Slab, on: bool, wall: Wall, cx: float, cy: float, half: float, rgb: Rgb, dark: Rgb) -> None:
    """Push button in a small steel box. `rgb` shows when pressed, `dark` before."""
    wall(s)
    s.repaint()
    brush = 1 + 0.05 * s.noise(0.5, 0.5, 1, 0.02)
    x0, y0, x1, y1 = cx - half, cy - 12, cx + half, cy + 12
    with s.window(x0 - 2, y0 - 2, x1 + 2, y1 + 2):
        frame = s.box(x0, y0, x1, y1, 1.5)
        s.z = np.where(frame < 0, -1.2, s.z)
        s.raise_(frame, -0.1, 0.8)
        s.mix(smooth(0.1, -0.1, frame), np.array([0.42, 0.425, 0.43]) * s.view(brush)[..., None], 0.34, 0.9)
        s.glow = np.where(frame < 0, 0, s.glow)
        for bx in (x0 + 2, x1 - 2):
            for by in (y0 + 2, y1 - 2):
                s.bolt(bx, by, 0.7, 0.1)
        well = s.box(x0 + 3.6, y0 + 3.6, x1 - 3.6, y1 - 3.6, 1)
        s.sink(well, -1.8, 0.4)
        cap = s.box(x0 + 4.4, y0 + 4.4, x1 - 4.4, y1 - 4.4, 1)
        s.raise_(cap, -1.3 if on else -0.25, 0.7)
        s.mix(smooth(-0.1, -0.3, well), (0.03, 0.03, 0.03), 0.8, 0)
        s.mix(smooth(0, -0.15, cap), rgb if on else dark, 0.22, 0)
        s.glow = np.maximum(s.glow, smooth(0, -1, cap) * (0.6 if on else 0.05))


def knife(s: Slab, on: bool, wall: Wall, cx: float, cy: float) -> None:
    """Steel plate with a heavy two-armed throw handle."""
    wall(s)
    s.repaint()
    brush = 1 + 0.05 * s.noise(0.5, 0.5, 1, 0.02)
    x0, y0, x1, y1 = cx - 16, cy - 16, cx + 16, cy + 16
    with s.window(x0 - 2, y0 - 2, x1 + 2, y1 + 2):
        frame = s.box(x0, y0, x1, y1, 1.5)
        s.z = np.where(frame < 0, -1.6, s.z)
        s.raise_(frame, -0.8, 0.7)
        s.mix(smooth(0.1, -0.1, frame), np.array([0.42, 0.425, 0.43]) * s.view(brush)[..., None], 0.34, 0.9)
        for bx in (x0 + 2.6, x1 - 2.6):
            for by in (y0 + 2.6, y1 - 2.6):
                s.bolt(bx, by, 0.9, 0.2)
        d = s.box(cx - 10, cy - 3, cx + 10, cy + 3, 1)
        s.sink(d, -2, 0.5)
        s.mix(smooth(-0.1, -0.4, d), (0.03, 0.03, 0.03), 0.8, 0)
        k = -1 if on else 1
        hose(s, [(cx - 7, cy), (cx - 7, cy + 6 * k), (cx - 3, cy + 9 * k), (cx + 3, cy + 9 * k), (cx + 7, cy + 6 * k), (cx + 7, cy)], 1.4, -0.1, (0.3, 0.3, 0.3), 0, 1)
        hose(s, [(cx - 3.5, cy + 9 * k), (cx + 3.5, cy + 9 * k)], 2.1, 0, (0.32, 0.045, 0.03), 0, 0)


def braced(s: Slab) -> None:
    """Small crate-like door: galvanised sheet behind a heavy cross brace."""
    steel_wall(s, 72)
    s.z -= 1.6
    u, v = s.x - 32, s.y - 31
    bars = np.minimum(np.abs(u * 0.68 - v * 0.73), np.abs(u * 0.68 + v * 0.73)) - 4.6
    frame = -s.box(6.5, 6, 57.5, 58, 2)
    shape = np.maximum(np.minimum(np.minimum(bars, frame), s.box(23, 21, 41, 41, 2)), s.box(0.4, 0.4, 63.6, 64.5, 1))
    s.raise_(shape, -0.15, 1)
    tone = np.array([0.42, 0.315, 0.23]) * (1 + 0.05 * s.noise(3, 1.2, 1, 0.1))[..., None]
    s.mix(smooth(0, -0.2, shape), tone, 0.5, 0)
    d = lug(s, 0.4, 65, 63.6, 71.6, -0.3, 1, 0.8)
    del d
    for x in (3.5, 60.5):
        for y in (3.5, 31, 61):
            s.bolt(x, y, 0.9, 0.4)
    s.weather(chips=0.8, rust=0.6, scratches=120)


def panel(s: Slab) -> None:
    """Dark casing with an open board above."""
    casing(s, [(0, 0, 64, 64), (0, 64, 32, 128), (32, 64, 64, 128)])
    circuit(s, 9, 8, 55, 55)
    for x in (3, 61):
        for y in (3, 61, 67, 125):
            s.bolt(x, y, 0.75, 0.3)
    s.weather(chips=0.35, rust=0.12, scratches=60)


def tinted(s: Slab, rgb: Rgb) -> None:
    cladding(s, rgb, None)


def shot_up(s: Slab) -> None:
    """Brown cladding that has seen a fight, with a data slot, a vent and a service hatch."""
    if s.original is not None:
        pixels = s.original.copy()
        for x0, y0, x1, y1 in ((0, 45, 128, 55), (66, 74, 94, 106)):
            pixels[y0:y1, x0:x1] = np.median(pixels[y0:y1, x0:x1].reshape(-1, 3), 0)
        s.original = pixels
    cladding(s, (0.46, 0.335, 0.235), None)
    for x0, y0, x1, y1 in ((2, 46.8, 25, 52.6),):
        d = lug(s, x0 - 1, y0 - 1, x1 + 1, y1 + 1, -0.3, 0.4, 0.4)
        s.mix(smooth(0, -0.1, d), (0.3, 0.3, 0.3), 0.4, 0.9)
        d = s.box(x0, y0, x1, y1, 0.3)
        s.sink(d, -1.8, 0.3)
        s.mix(smooth(0, -0.2, d), (0.045, 0.05, 0.06), 0.3, 0.3)
        lamp(s, 19, 49.5, 0.8, WHITE, 0.5)
    for x in np.arange(33.5, 61, 2.4):
        d = s.box(x, 47.5, x + 1.2, 53.5, 0.3)
        s.sink(d, -3.2, 0.25)
        s.mix(smooth(0, -0.2, d), (0.04, 0.035, 0.03), 0.9, 0)
    for y in (48.6, 52.2):
        d = s.box(98, y - 0.5, 127, y + 0.5, 0.3)
        s.sink(d, -2.6, 0.25)
        s.mix(smooth(0, -0.2, d), (0.05, 0.04, 0.03), 0.9, 0)
    hatch = s.box(68.5, 78, 90.5, 102.5, 0.5)
    s.sink(hatch, -2.6, 0.5)
    s.mix(smooth(0, -0.3, hatch), (0.10, 0.08, 0.06), 0.8, 0)
    door = lug(s, 70, 80, 89, 100.5, -0.9, 0.4, 0.5)
    s.mix(smooth(0, -0.1, door), (0.36, 0.27, 0.19), 0.45, 0.2)
    for y in (81, 96.5):
        d = s.box(70.6, y, 88.4, y + 3, 0.1)
        on = smooth(-0.06, 0.06, np.abs((s.x + s.y) % 5 - 2.5) - 1.25)[..., None]
        s.mix(smooth(0.05, -0.05, d), on * np.array([0.60, 0.05, 0.04]) + (1 - on) * np.array([0.55, 0.55, 0.53]), 0.5, 0)
    for x in np.arange(74, 87, 3.0):
        s.sink(s.box(x - 0.4, 86, x + 0.4, 94.5, 0.3), -1.8, 0.25)
    for x, y in ((26, 38), (42, 58), (49, 63), (57, 76), (4, 88), (12, 91), (24, 87), (36, 85), (3, 96), (19, 97), (28, 96), (36, 95), (45, 97), (49, 90), (53, 99), (38, 105), (66, 89), (80, 75)):
        r = float(s.rng.uniform(0.6, 0.95))
        with s.window(x - 4, y - 4, x + 4, y + 4):
            d = np.hypot(s.x - x, s.y - y)
            s.z += 0.25 * smooth(2.4 * r, 1.3 * r, d) - 2.2 * smooth(1.15 * r, 0.8 * r, d)
            s.z = np.minimum(s.z, 0)
            s.mix(smooth(2.3 * r, 1.5 * r, d), (0.5, 0.5, 0.5), 0.35, 1)
            s.mix(smooth(1.1 * r, 0.9 * r, d), (0.02, 0.02, 0.02), 0.9, 0)


def bay(s: Slab) -> None:
    """Brown cladding with two tall lamps in the upper half."""
    cladding(s, BROWN, None)
    hot = np.zeros_like(s.x)
    for x in (16, 48):
        d = lug(s, x - 9, 1, x + 9, 71, -0.1, 2, 1)
        s.mix(smooth(0, -0.2, d), (0.33, 0.33, 0.335), 0.35, 0.9)
        keep = s.glow.copy()
        with s.window(x - 6, 2, x + 6, 70):
            strip(s, [(x - 5, 4, x + 5, 68)], WHITE, 0, 0)
        hot = np.maximum(hot, np.maximum(s.glow, keep))
    s.glow = hot
    for x in (16, 48):
        for y in (2.8, 69.2):
            for dx in (-7, 7):
                s.bolt(x + dx, y, 0.7, 0.2)


# ---- floors with fittings ----
def console_top(s: Slab, turns: int) -> None:
    """Desk top with a terminal and keypads; `turns` quarter turns."""
    casing(s, [(0, 0, 64, 15), (0, 15, 64, 64)])
    upper = s.y > 15
    s.mix(upper.astype(np.float32), (0.42, 0.425, 0.43), 0.34, 0.9)
    for y in (4, 10):
        for x0, x1 in ((10, 17), (47, 54)):
            with s.window(x0 - 2, y - 3, x1 + 2, y + 3):
                d = s.box(x0, y - 1, x1, y + 1, 0.4)
                s.sink(d, -1.5, 0.3)
                s.mix(smooth(0, -0.2, d), BLUE, 0.15, 0)
                s.glow = np.maximum(s.glow, 0.4 * smooth(-0.1, -0.5, d))
    display(s, 17, 20, 43, 39, "grid")
    rack(s, 47, 19, 57, 41)
    display(s, 7, 19, 13, 25, "trace")
    display(s, 7, 28, 13, 34, "chart")
    display(s, 7, 37, 13, 42, "trace")
    s.weather(chips=0.15, rust=0.15, scratches=160)
    for name in ("z", "rough", "metal", "glow", "gone", "rgb"):
        setattr(s, name, np.rot90(getattr(s, name), turns).copy())


def carpet(s: Slab) -> None:
    """Blue pile with the company mark worked into it."""
    pile = s.noise(0.5, 0.3)
    s.z += -0.6 + 0.06 * pile + 0.05 * s.noise(7, 1.5)
    s.rgb[:] = (0.025, 0.03, 0.20)
    discs = np.minimum(np.hypot(s.x - 21, s.y - 26.5), np.hypot(s.x - 41, s.y - 26.5)) - 11.5
    arrow = np.maximum(21.5 - s.x, np.abs(s.y - 26.5) * 0.94 - (42 - s.x) * 0.35)
    mark = smooth(0.2, -0.2, np.maximum(discs, -arrow) + 0.1 * pile)
    s.mix(mark, (0.05, 0.08, 0.50))
    s.z += 0.15 * mark
    s.tint(0.14 * pile + 0.12 * s.noise(12, 1.5))
    s.rough[:] = 0.97


def trough(s: Slab, rgb: Rgb, box: Rect, ground: Wall) -> None:
    """Rectangular ceiling lamp with a stepped reflector."""
    ground(s)
    x0, y0, x1, y1 = box
    d = s.box(x0, y0, x1, y1, 1)
    s.raise_(s.box(x0 - 2, y0 - 2, x1 + 2, y1 + 2, 1.5), 0, 0.6)
    s.mix(smooth(0.1, -0.1, s.box(x0 - 2, y0 - 2, x1 + 2, y1 + 2, 1.5)), (0.3, 0.3, 0.31), 0.35, 0.9)
    s.sink(d, -1.4, 0.5)
    core = smooth(0, -min(x1 - x0, y1 - y0) / 2, d)
    s.mix(smooth(0.1, -0.2, d), np.asarray(rgb) * (0.7 + 0.3 * core)[..., None] + (0.15 * core**2)[..., None], 0.2, 0)
    grid = 0.7 + 0.3 * smooth(0.25, 0.6, np.minimum(np.abs(s.x % 4 - 2), np.abs(s.y % 4 - 2)))
    s.glow = np.maximum(s.glow, smooth(0, -1, d) * (0.5 + 0.45 * core) * grid)


def acoustic(s: Slab, disc: bool) -> None:
    """Deep blue ribbed ceiling, optionally with a round speaker."""
    s.z += -1.2 + 0.7 * smooth(1.6, 0.7, np.abs(s.x % 4 - 2))
    s.rgb[:] = (0.03, 0.035, 0.17)
    s.rough[:] = 0.6
    s.tint(0.10 * s.noise(16, 1.6) + 0.05 * s.noise(0.7, 0.5))
    if disc:
        r = np.hypot(s.x - 32, s.y - 32)
        s.raise_(r - 22, -0.4, 1.2)
        holes = smooth(0.62, 0.5, np.hypot(s.x % 2 - 1, s.y % 2 - 1)) * smooth(20, 19.5, r)
        s.z -= 1.2 * holes
        s.mix(smooth(22, 21.7, r), (0.05, 0.06, 0.27), 0.42, 0.2)
        s.mix(holes, (0.008, 0.008, 0.03), 0.9)
    s.mix(0.5 * s.hollows(1), (0.015, 0.015, 0.04), 0.9)


def waste(s: Slab, step: int) -> None:
    """Glowing sludge: bright seams between dark skins. Frames differ only in how far the seams have shifted."""
    a, b = s.noise(18, 2.8), s.noise(18, 2.8)
    turn = step * 2 * np.pi / 3
    s.x = s.x + 2.3 * (a * np.cos(turn) + b * np.sin(turn))
    s.y = s.y + 2.3 * (b * np.cos(turn) - a * np.sin(turn))
    big, *_ = s.stones(5, 5, 0.9)
    small, *_ = s.stones(11, 11, 0.9)
    seam = np.clip(0.75 * smooth(4.2, 0.0, big) ** 1.6 + 0.3 * smooth(2.0, 0.0, small) + 0.10 * s.noise(7, 1.8), 0, 1)
    s.z += -1.5 + 0.6 * smooth(0, 4, big)
    s.rgb[:] = (0.030, 0.095, 0.026)
    s.mix(seam, (0.085, 0.33, 0.06))
    s.mix(seam**4 * 0.5, (0.27, 0.60, 0.17))
    s.tint(0.12 * s.noise(4, 1.3))
    s.rough[:] = 0.10
    s.glow[:] = np.clip(0.03 + 0.10 * seam**2, 0, 1)


STONE, SLATE = (0.34, 0.34, 0.335), (0.185, 0.19, 0.195)
LEDGES = [(64, 71.5), (120, 127.6)]
CONCRETE: Wall = partial(cast, rgb=STONE, ledges=LEDGES)
BLOCKS: Wall = partial(masonry, rects=courses(128, 128, 13, 32, 64, (58, 12)), rgb=SLATE, polish=0.7)
NARROW: Wall = partial(masonry, rects=courses(64, 128, 13, 32, 64, (58, 12)), rgb=SLATE, polish=0.5)
PLATES: Wall = partial(hexes, base=(0.13, 0.135, 0.14), centre=(0.215, 0.22, 0.225), stain=0.2, metal=0.7)
PIPES: Wall = partial(pipework, bottom=128, rgb=(0.37, 0.25, 0.165))
SHEETS: Wall = corrugated
MOSSY: Wall = partial(corroded, lugs=(8, 23, 41, 56), top=35.5, moss=0.75, rust=-0.05)
LEVER = {"SW1": False, "SW2": True}
CUT = partial(slant, top=39, bottom=115)
LOW = partial(slant, top=14, bottom=54)


def brace(s: Slab, flip: int) -> Field:
    """Square window crossed by diagonal bars."""
    frame = s.box(10, 11, 54, 53, 1.5)
    bars = 4.2 - np.abs((s.x - 32 + flip * (s.y - 32) + 16) % 32 - 16) * 0.7071
    return np.maximum(frame, bars)


RECIPES: dict[str, tuple[int, int, Wall]] = {
    "BROWNHUG": (64, 128, rusted),
    "NUKE24": (64, 24, partial(rusted, slime=13)),
    "NUKEDGE1": (128, 128, partial(rusted, slime=17)),
    "SLADWALL": (64, 128, scales),
    "NUKESLAD": (64, 128, partial(scales, slime=15)),
    "SLADPOIS": (64, 128, partial(poison, wall=scales)),
    **{f"SLADRIP{i + 1}": (64, 128, partial(outflow, step=i)) for i in range(3)},
    "STONE": (256, 128, CONCRETE),
    "STONPOIS": (64, 128, partial(poison, wall=CONCRETE)),
    "STONE2": (128, 128, BLOCKS),
    "STONE3": (128, 128, partial(masonry, rects=courses(128, 128, 13, 32, 64, (58, 12)), rgb=SLATE, moss=0.85)),
    "GRAYTALL": (128, 128, red_line),
    "GRAY5": (64, 128, partial(cast, rgb=(0.40, 0.40, 0.39), ledges=[(64, 71.5)])),
    "STARTAN2": (128, 128, shot_up),
    "STARG1": (64, 128, partial(tinted, rgb=GREEN)),
    "METAL1": (64, 128, PLATES),
    "BROWNPIP": (128, 128, pipe_base),
    "PIPE2": (256, 128, PIPES),
    "TEKWALL1": (128, 128, partial(machinery, tone=(0.34, 0.345, 0.32))),
    "TEKWALL2": (128, 128, partial(machinery, tone=(0.36, 0.355, 0.30), least=11)),
    "TEKWALL3": (128, 112, partial(machinery, tone=(0.34, 0.33, 0.28))),
    "TEKWALL4": (128, 128, partial(machinery, tone=(0.37, 0.25, 0.165), least=8)),
    "TEKWALL5": (128, 128, partial(machinery, tone=(0.33, 0.345, 0.29), least=12)),
    "EXITDOOR": (128, 72, airlock),
    "EXITSIGN": (64, 16, exit_sign),
    "BRNBIGC": (128, 128, partial(grille, header=34, slots=CUT)),
    "BRNBIGL": (32, 128, partial(grille, header=34, slots=partial(CUT, left=8))),
    "BRNBIGR": (32, 128, partial(grille, header=34, slots=partial(CUT, right=24))),
    "BRNSMALC": (64, 64, partial(grille, header=9, slots=LOW)),
    "BRNSMALL": (32, 64, partial(grille, header=9, slots=partial(LOW, left=8))),
    "BRNSMALR": (32, 64, partial(grille, header=9, slots=partial(LOW, right=24))),
    "BRNSMAL1": (64, 64, partial(grille, header=5, slots=partial(brace, flip=1))),
    "BRNSMAL2": (64, 64, partial(grille, header=5, slots=partial(brace, flip=-1))),
    "PLANET1": (256, 128, partial(monitors, views=[(5, 8, 58, 60, "logo"), (69, 8, 122, 60, "giant"), (133, 8, 186, 60, "chart"), (5, 70, 58, 122, "moon"), (69, 70, 122, 122, "nebula"), (133, 70, 186, 122, "earth")])),
    "COMPSTA1": (128, 128, partial(monitors, views=[(6, 5, 52, 42, "logo"), (57, 5, 87, 42, "bars"), (94, 5, 123, 19, "trace"), (94, 26, 123, 42, "chart")])),
    "COMPSTA2": (128, 128, partial(monitors, views=[(6, 5, 52, 42, "map"), (57, 5, 87, 42, "grid"), (92, 5, 123, 20, "trace"), (92, 27, 123, 42, "chart")])),
    "SHAWN2": (64, 128, steel_wall),
    "COMPUTE1": (128, 128, cabinet),
    "COMP2": (256, 128, control_room),
    "BIGDOOR1": (128, 96, logo_door),
    "PLAT1": (128, 128, lift_face),
    "DOORTRAK": (8, 128, track),
    "STEP2": (32, 8, partial(riser, paint=(0.42, 0.28, 0.16))),
    "STEP3": (32, 8, partial(riser, paint=(0.25, 0.18, 0.11))),
    "STEP4": (32, 16, partial(riser, paint=GREY)),
    "STEP5": (32, 16, partial(riser, paint=(0.30, 0.21, 0.13))),
    "LITE2": (64, 128, bay),
    "LITE4": (16, 128, partial(lightwall, tubes=[*((1, y + 1, 15, y + 7) for y in range(0, 56, 8)), (1, 58, 15, 126)], rgb=WHITE)),
    "LITE5": (16, 128, partial(lightwall, tubes=[(1, y + 1, 15, y + 7) for y in range(0, 128, 8)], rgb=WHITE)),
    "LITEBLU1": (8, 128, partial(lightwall, tubes=[(1, 2, 7, 62), (1, 66, 7, 126)], rgb=BLUE)),
    "LITEBLU4": (16, 128, partial(lightwall, tubes=[(1, y + 1, 15, y + 7) for y in range(0, 128, 8)], rgb=BLUE)),
    "LITEBLU2": (16, 72, partial(lightwall, tubes=[(3, 6, 13, 33), (3, 39, 13, 66)], rgb=BLUE)),
    "LITEBLU3": (16, 128, partial(lightwall, tubes=[(3.5, 1.5, 12.5, 57), (3.5, 60, 12.5, 126.5)], rgb=BLUE)),
    "DOOR1": (64, 72, braced),
    "BRNPOIS": (64, 128, partial(poison, wall=MOSSY, top=61)),
    "BRNPOIS2": (64, 128, partial(poison, wall=lugged, top=58)),
    "DOORBLU": (8, 128, partial(lightwall, tubes=[(1, y + 2, 7, y + 14) for y in range(0, 128, 16)], rgb=(0.26, 0.38, 1.0))),
    "DOORRED": (8, 128, partial(lightwall, tubes=[(1, y + 2, 7, y + 14) for y in range(0, 128, 16)], rgb=RED)),
    "DOORYEL": (8, 128, partial(lightwall, tubes=[(1, y + 2, 7, y + 14) for y in range(0, 128, 16)], rgb=(1, 0.66, 0.08))),
    "REDWALL1": (128, 128, furnace),
    **{f"{k}BRCOM": (128, 128, partial(switch, on=v, wall=lugged, cx=64, cy=88)) for k, v in LEVER.items()},
    **{f"{k}STARG": (128, 128, partial(knife, on=v, wall=partial(cladding, paint=(0.45, 0.46, 0.44), accent=GREEN), cx=64, cy=92)) for k, v in LEVER.items()},
    **{f"{k}GRAY1": (64, 128, partial(button, on=v, wall=partial(cast, rgb=(0.40, 0.40, 0.39), ledges=[(64, 71.5)]), cx=32, cy=91, half=12, rgb=(0.1, 1, 0.25), dark=(0.04, 0.16, 0.06))) for k, v in LEVER.items()},
    **{f"{k}DIRT": (64, 128, partial(switch, on=v, wall=rusted, cx=32, cy=36)) for k, v in LEVER.items()},
    **{f"{k}STON1": (64, 128, partial(switch, on=v, wall=NARROW, cx=32, cy=88)) for k, v in LEVER.items()},
    **{f"{k}STONE": (64, 128, partial(switch, on=v, wall=CONCRETE, cx=32, cy=88)) for k, v in LEVER.items()},
    **{f"{k}COMP": (64, 128, partial(switch, on=v, wall=panel, cx=32, cy=88)) for k, v in LEVER.items()},
    **{f"{k}BROWN": (128, 128, partial(knife, on=v, wall=lugged, cx=64, cy=88)) for k, v in LEVER.items()},
    **{f"{k}PIPE": (128, 128, partial(knife, on=v, wall=PIPES, cx=64, cy=92)) for k, v in LEVER.items()},
    **{f"{k}BRNGN": (64, 128, partial(button, on=v, wall=partial(rusted), cx=32, cy=92, half=12, rgb=(0.1, 1, 0.25), dark=(0.04, 0.16, 0.06))) for k, v in LEVER.items()},
    **{f"{k}METAL": (64, 128, partial(button, on=v, wall=PLATES, cx=32, cy=80, half=12, rgb=(0.1, 1, 0.25), dark=(0.04, 0.16, 0.06))) for k, v in LEVER.items()},
    **{f"{k}SLAD": (64, 128, partial(button, on=v, wall=scales, cx=32, cy=84, half=9, rgb=(0.1, 1, 0.25), dark=(0.85, 0.06, 0.04))) for k, v in LEVER.items()},
    **{f"{k}BRN1": (64, 128, partial(knife, on=v, wall=SHEETS, cx=32, cy=91)) for k, v in LEVER.items()},
    **{f"{k}BRN2": (64, 128, partial(button, on=v, wall=SHEETS, cx=32, cy=91, half=12, rgb=(0.1, 1, 0.25), dark=(0.04, 0.16, 0.06))) for k, v in LEVER.items()},
    **{f"{k}COMM": (64, 72, partial(switch, on=v, wall=partial(steel_wall, bays=72), cx=32, cy=34)) for k, v in LEVER.items()},
    **{f"{k}STON2": (64, 128, partial(button, on=v, wall=NARROW, cx=32, cy=84, half=9, rgb=(0.1, 1, 0.25), dark=(0.85, 0.06, 0.04))) for k, v in LEVER.items()},
    "F:CEIL3_2": (64, 64, partial(trays, rgb=(0.30, 0.215, 0.13))),
    "F:FLAT10": (64, 64, partial(gravel, across=11, rgb=(0.255, 0.165, 0.09), soil=(0.13, 0.082, 0.045), buried=0.35)),
    "F:FLOOR6_2": (64, 64, partial(gravel, across=10, rgb=(0.17, 0.17, 0.175), soil=(0.06, 0.06, 0.062), buried=0.1, spread=0.5)),
    "F:FLOOR6_1": (64, 64, partial(gravel, across=10, rgb=(0.44, 0.04, 0.03), soil=(0.15, 0.01, 0.008), buried=0.1, spread=0.45)),
    "F:FLOOR7_2": (64, 64, cobbles),
    "F:FLAT5_4": (64, 64, partial(screed, rgb=(0.315, 0.315, 0.31))),
    "F:FLAT18": (64, 64, partial(screed, rgb=(0.36, 0.36, 0.355), joints=(0, 32))),
    "F:FLOOR3_3": (64, 64, render_coat),
    "F:FLAT5_5": (64, 64, sacking),
    "F:FLOOR5_3": (64, 64, partial(hexes, base=(0.30, 0.185, 0.085), centre=(0.40, 0.26, 0.135), stain=0.1, metal=0)),
    "F:FLAT5": (64, 64, partial(hexes, base=(0.30, 0.185, 0.085), centre=(0.40, 0.26, 0.135), stain=0, metal=0, zoom=2)),
    "F:FLOOR5_4": (64, 64, partial(masonry, rects=[(x, y + o, x + 16, y + o + 32) for x, o in ((0, 0), (16, 14), (32, 24), (48, 7)) for y in (0, 32)], rgb=(0.33, 0.205, 0.105), polish=0.5)),
    "F:FLOOR0_3": (64, 64, partial(masonry, rects=weave(64, 64, 16), rgb=(0.31, 0.31, 0.315), polish=0.6)),
    "F:FLOOR0_1": (64, 64, partial(masonry, rects=weave(64, 64, 16), rgb=(0.40, 0.28, 0.195), polish=0.6)),
    "F:FLOOR4_6": (64, 64, partial(masonry, rects=weave(64, 64, 8), rgb=(0.37, 0.26, 0.17), polish=0.4, r=0.5, gap=0.3)),
    "F:FLOOR0_6": (64, 64, partial(masonry, rects=courses(64, 64, 8, 32, 32, (8,)), rgb=(0.32, 0.32, 0.32), polish=0.6, gap=0.35)),
    "F:MFLR8_1": (64, 64, partial(masonry, rects=courses(64, 64, 14, 32, 64, (58, 26)), rgb=SLATE, polish=0.8)),
    "F:FLOOR4_1": (64, 64, partial(slotted, rgb=(0.41, 0.285, 0.175), moss=0)),
    "F:FLOOR4_5": (64, 64, partial(slotted, rgb=(0.40, 0.29, 0.19), moss=0.5)),
    "F:CEIL3_1": (64, 64, partial(trays, rgb=(0.335, 0.20, 0.10))),
    "F:CEIL4_2": (64, 64, partial(acoustic, disc=False)),
    "F:CEIL4_3": (64, 64, partial(acoustic, disc=True)),
    "F:STEP1": (64, 64, partial(treads, turned=True)),
    "F:STEP2": (64, 64, partial(treads, turned=False)),
    "F:FLAT23": (64, 64, partial(steel_wall, turned=True)),
    "F:FLAT22": (64, 64, partial(lamps, rgb=BLUE, spots=[(32, 32)], r=27, ground=DARK)),
    "F:FLAT2": (64, 64, partial(trough, rgb=WHITE, box=(16, 19, 48, 43), ground=partial(screed, rgb=(0.30, 0.30, 0.295)))),
    "F:FLOOR1_7": (64, 64, partial(trough, rgb=RED, box=(3, 17, 61, 47), ground=DARK)),
    "F:FLOOR1_1": (64, 64, carpet),
    "F:CONS1_1": (64, 64, partial(console_top, turns=0)),
    "F:CONS1_5": (64, 64, partial(console_top, turns=2)),
    "F:CONS1_7": (64, 64, partial(console_top, turns=1)),
    **{f"F:NUKAGE{i + 1}": (64, 64, partial(waste, step=i)) for i in range(3)},
}
