"""Walls that keep the layout and colours of the original, rebuilt as real surfaces.

The paint comes from the locally baked, upscaled texture (tools/bake.py). Light that was painted on
is taken down, because lamps do that now; depth, grain, scratches, worn edges, dirt and the way each
material shines are added here. What this makes derives from the WAD and stays in cache/.
"""

from __future__ import annotations

import struct
from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np
from PIL import Image

from forging.episode import slime_foot
from forging.slab import DEPTH, RES, Field, Slab, smooth

LUMA = np.array([0.2126, 0.7152, 0.0722], np.float32)


@dataclass(frozen=True)
class Finish:
    rough: float
    metal: float = 0  # of the bright, bare parts
    relief: float = 1  # of the broad shapes
    strokes: float = 0.25  # how far paint strokes stand out; stains on sheet metal hardly do
    slime: float = 0  # height of the glowing waste creeping up from the floor
    pressed: bool = False  # sheet steel pressed into the panels of the STAR walls
    grain: float = 0.05  # upright brushing and run marks
    pitting: float = 0  # coarse crust of rust, slime or stone
    chips: float = 0
    scratches: int = 0
    grime: float = 0.3
    faint: float = 0.3  # how much of the faint brushwork is kept; all of it makes steel and stone look like planks


PAINT = Finish(0.46, grain=0.02, chips=0.4, scratches=70, strokes=0.1)
SHEET = replace(PAINT, relief=0.15, strokes=0.06, pressed=True)
STEEL = Finish(0.36, metal=0.85, grain=0.05, chips=0.2, scratches=120, strokes=0.08)
RUST = Finish(0.64, metal=0.3, grain=0.02, pitting=0.045, chips=0.2, scratches=35, faint=0.2)
SLIMY = Finish(0.56, faint=0.25, grain=0.02, pitting=0.05, relief=0.8, strokes=0.16, grime=0.4)
STONE = Finish(0.84, grain=0.0, pitting=0.05, relief=0.8, strokes=0.16, faint=0.1)
TECH = Finish(0.40, metal=0.75, grain=0.02, scratches=30, relief=1.2, strokes=0.8, grime=0.4, faint=1)
CASE = Finish(0.42, metal=0.3, grain=0.02, chips=0.25, scratches=60, strokes=0.35, faint=0.9)

FAMILIES: dict[str, Finish] = {
    "STARTAN1": SHEET, "STARTAN2": replace(SHEET, strokes=0.3, relief=0.4), "STARTAN3": SHEET, "STARG1": SHEET, "STARG2": SHEET, "STARG3": SHEET,
    "STARGR1": SHEET, "STARGR2": SHEET, "STARBR2": SHEET, "BIGDOOR1": PAINT, "BIGDOOR2": PAINT, "BIGDOOR4": PAINT, "EXITDOOR": PAINT, "DOOR1": PAINT, "PLAT1": STEEL, "SUPPORT2": STEEL, "DOOR3": STEEL,
    "BROWN1": RUST, "BROWN96": RUST, "BROWN144": RUST, "BROWNHUG": RUST, "BROWNPIP": RUST, "PIPE2": RUST, "PIPE4": RUST, "PIPE1": RUST,
    "BROWNGRN": SLIMY, "SLADWALL": SLIMY, "SLADPOIS": SLIMY, "METAL1": RUST, "NUKEPOIS": SLIMY, "NUKESLAD": replace(SLIMY, slime=7), "NUKE24": replace(RUST, slime=9), "NUKEDGE1": replace(RUST, slime=9),
    "STONE": STONE, "STONE2": STONE, "STONE3": STONE, "STONPOIS": STONE, "BRNBIGL": RUST, "BRNBIGR": RUST, "BRNBIGC": RUST,
    "TEKWALL1": TECH, "TEKWALL2": TECH, "TEKWALL3": TECH, "TEKWALL4": TECH, "TEKWALL5": TECH,
    "COMPTILE": CASE, "COMPSPAN": CASE, "COMPTALL": CASE, "COMPUTE2": CASE, "COMPUTE1": CASE, "COMPOHSO": CASE, "COMP2": CASE,
    "DOORBLU": STEEL, "DOORRED": STEEL, "DOORYEL": STEEL, "DOORBLU2": STEEL, "DOORRED2": STEEL, "DOORYEL2": STEEL, "DOORTRAK": STEEL, "DOORSTOP": STEEL,
    "BRNPOIS": RUST, "BRNPOIS2": RUST, "BRNSMALC": RUST, "BRNSMALL": RUST, "BRNSMALR": RUST, "BRNSMAL1": RUST, "BRNSMAL2": RUST, "GRAYTALL": STEEL, "GRAY5": STEEL,
    "REDWALL1": PAINT,
    "STEP1": PAINT, "STEP2": PAINT, "STEP3": PAINT, "STEP4": PAINT, "STEP5": PAINT, "STEP6": PAINT,
}  # fmt: skip
SWITCHES = {
    "STRTN": SHEET, "STARG": SHEET, "STON1": STONE, "STONE": STONE, "SLAD": SLIMY, "BRCOM": RUST, "BRN1": RUST, "BRN2": RUST, "BRNGN": SLIMY, "BROWN": RUST,
    "PIPE": RUST, "COMM": CASE, "COMP": CASE, "METAL": STEEL, "EXIT": CASE, "GRAY": STEEL, "GRAY1": STEEL, "DIRT": RUST, "VINE": STONE,
}  # fmt: skip
FAMILIES |= {f"SW{state}{wall}": replace(finish, strokes=0.3) for wall, finish in SWITCHES.items() for state in (1, 2)}


def load(pack: Path, wanted: set[str]) -> dict[str, tuple[np.ndarray, np.ndarray]]:
    """Colour and surface images of some entries of a material pack."""
    out, data, p = {}, pack.read_bytes(), 12
    for _ in range(struct.unpack_from("<I", data, 8)[0]):
        name = data[p : p + 10].rstrip(b"\0").decode("latin-1")
        w, h = struct.unpack_from("<HH", data, p + 10)
        p += 22
        if name in wanted:
            both = np.frombuffer(data, np.uint8, w * h * 8, p).reshape(2, h, w, 4)
            out[name] = both[0].copy(), both[1].copy()
        p += w * h * 8
    return out


def grow(a: np.ndarray, nx: int, ny: int) -> Field:
    """Enlarge a tiling 8-bit channel smoothly."""
    pad = 8
    h, w = a.shape
    k, m = nx // w, ny // h
    big = Image.fromarray(np.pad(a, pad, mode="wrap")).resize(((w + 2 * pad) * k, (h + 2 * pad) * m), Image.BICUBIC)
    return np.asarray(big, np.float32)[pad * m : pad * m + ny, pad * k : pad * k + nx] / 255


def press(s: Slab) -> None:
    """Two courses of pillowed panels, 32 wide, with plain rolled bands under them."""
    bed = s.z.copy()
    s.z = np.full_like(s.z, -1.5)
    for x in range(0, s.w, 32):
        for y0, y1, lift in ((0.6, 11.6, 0.15), (13.0, 43.2, 0), (56.4, 67.0, 0.15), (68.2, 110.2, 0)):
            s.raise_(s.box(x + 0.5, y0, x + 31.5, y1, 2.6), -0.45 + lift, 3.2, 0.35)
    for y0, y1 in ((44.6, 55.2), (111.6, 127.4)):
        s.raise_(np.maximum(y0 - s.y, s.y - y1), -0.75, 1.6, 0.1)
    for x in range(0, s.w, 32):
        for y in (49.9, 119.5):
            for dx in (3.5, 28.5):
                s.bolt(x + dx, y, 0.8, 0.35)
    s.z += bed - bed.max() + 0.04 * s.noise(16, 2.4)


def remaster(s: Slab, colour: np.ndarray, surface: np.ndarray, f: Finish) -> None:
    rgb = np.dstack([grow(colour[..., c], s.nx, s.ny) for c in range(3)])
    solid = colour[..., 3].min() >= 128
    glow = grow(surface[..., 3], s.nx, s.ny) * 2
    lum = rgb @ LUMA
    # Crisper edges than the upscaler leaves, without touching the hue.
    fine = lum - s.blur(lum, 0.35)
    # Upright brushwork was how 1993 drew "metal". Lines and edges stay, the faint streaks between them mostly go.
    soft = s.blur(lum, 1.6)
    step = lum - soft
    limit = 0.045 + 0.12 * soft
    kept = np.sign(step) * np.maximum(np.abs(step) - limit, 0) * 1.25 + f.faint * np.clip(step, -limit, limit)
    even = np.clip(soft + kept + 0.45 * fine * max(f.faint, 0.3), 0.004, 1)
    rgb = np.clip(rgb * (even / np.maximum(lum, 0.012))[..., None], 0, 1)
    # Painted shading goes half way towards even; colour stays exactly where it was.
    broad = s.blur(lum, 5)
    rgb *= np.clip((broad.mean() / np.maximum(broad, 0.03)) ** 0.45, 0.72, 1.3)[..., None]
    lum = rgb @ LUMA
    rgb = rgb / (1 + 0.45 * np.maximum(lum - 0.5, 0))[..., None]  # no paint is as white as a 1993 highlight
    s.rgb[:] = rgb

    grain, crust, cloud = s.noise(2.5, 1.1, 1, 0.04), s.noise(2.2, 1.0), s.noise(18, 1.7)
    if solid:
        shape = s.blur(grow(colour[..., 3], s.nx, s.ny), 0.22)
        s.z[:] = np.clip(((shape - 0.502) / 0.498 - 1) * DEPTH * f.relief, -DEPTH, 0)
        if f.pressed:
            press(s)
    else:
        s.gone = np.where(grow(colour[..., 3], s.nx, s.ny) < 0.5, 1.0, 0.0)
    # Strokes of paint become the small steps they stand for.
    stroke = s.blur(lum, 0.25) - s.blur(lum, 1.2)
    s.z += f.strokes * 4 * np.clip(stroke, -0.15, 0.15) + 0.006 * grain + f.pitting * (0.7 * crust + 0.35 * s.noise(0.7, 0.7))
    s.z -= s.z.max()

    bright = smooth(0.30, 0.62, lum) * smooth(0.34, 0.14, rgb.max(-1) - rgb.min(-1))  # pale and grey: bare metal
    s.metal[:] = f.metal * (0.25 + 0.75 * bright)
    s.rough[:] = f.rough + 0.05 * grain + 0.06 * cloud - 0.10 * f.metal * bright + 0.5 * f.pitting * crust
    s.tint(f.grain * grain + 0.05 * cloud + 0.03 * s.noise(0.5, 0.4) + 1.2 * f.pitting * crust)
    if f.pitting > 0:  # wet or polished patches among the crust
        s.rough -= 0.16 * smooth(0.5, 1.6, s.noise(11, 1.5, 1, 0.35))

    steel = np.array([0.50, 0.505, 0.51], np.float32)
    proud = s.ridges(0.5) * 2.6 + s.ridges(1.8)
    ragged = 0.5 * s.noise(3, 1.1) + 0.3 * s.noise(0.7, 0.7)
    wear = smooth(0.95, 1.25, proud + 0.42 * ragged) * f.chips
    flakes = smooth(2.25, 2.4, s.noise(7, 1.15) + 0.3 * ragged) * f.chips
    bare = np.clip(wear + flakes, 0, 1) * (glow < 0.1)
    ring = np.clip(smooth(0.02, 0.5, s.blur(bare, 0.3)) - bare, 0, 1)
    s.z -= 0.06 * flakes
    s.mix(0.6 * ring, s.rusty(0.8), 0.85, 0)
    s.mix(0.8 * bare, steel * (1 + 0.1 * grain)[..., None], 0.36, 0.9)
    if f.scratches:
        cut = s.lines(int(f.scratches * s.w * s.h / 16384), (1, 8), 0.1, (-35, 215)) * (glow < 0.1)
        s.z -= 0.04 * cut
        s.mix(0.35 * cut, steel, 0.4, 0.7)
    dirt = np.clip(1.3 * s.hollows(0.8) + 0.8 * s.hollows(2.5) + 0.12 * cloud, 0, 1)
    s.mix(f.grime * dirt, (0.07, 0.063, 0.055), 0.85, 0)
    if f.slime:
        slime_foot(s, f.slime)
    s.glow = np.where(glow > 0.12, np.clip(glow * 0.8, 0, 0.8), s.glow)
    s.rough = np.clip(s.rough, 0.16, 1)


def size(colour: np.ndarray) -> tuple[int, int]:
    """Map units covered by a baked texture (4 texels each)."""
    return colour.shape[1] // 4, colour.shape[0] // 4


assert RES % 4 == 0
