"""Build wall, floor and ceiling materials: shape first, then paint, wear, rust and dirt.

Every surface is built from nothing by a recipe, so that its edges are as sharp as a real one's. The
original lends walls only their colours: its stains and painted stripes are laid over the finished
shape (Slab.repaint). Walls without a recipe, which the shareware episode has none of, fall back on
forging/remaster.py, which works from the baked, upscaled pack. Writes cache/forged.pack (same layout as tools/bake.py),
which the game lays over the baked pack. A negative metal value marks these entries: their last
surface channel holds metalness in its lower half and glow in its upper half.

    python tools/forge.py [NAME ...] [--sheet preview.png]
"""

from __future__ import annotations

import argparse
import hashlib
import re
import struct
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

from forging import base, consoles, doors, episode, remaster
from forging.slab import Slab
from wad import Wad

RECIPES = base.RECIPES | episode.RECIPES | doors.RECIPES | consoles.RECIPES
LIQUIDS = ("F:NUKAGE",)
# Laid out by hand in every detail, or nothing but light: no stains to fetch from the original.
AS_BUILT = re.compile(r"F:|LITE|COMPTILE|COMPSPAN|DOOR(BLU|RED|YEL)|COMPSTA|PLANET|EXITSIGN|SLADRIP|REDWALL|SHAWN")


LUMA = np.array([0.21, 0.72, 0.07])


def averages(wad: Path) -> dict[str, np.ndarray]:
    """Mean linear colour of every wall and flat, so that rooms keep the tone and lightness they were designed with."""
    w = Wad(str(wad))
    shades = (w.palette / 255.0) ** 2.2
    return {i.name: shades[i.index].mean((0, 1)) for i in w.textures()} | {"F:" + i.name: shades[i.index].mean((0, 1)) for i in w.flats()}


def originals(wad: Path) -> dict[str, np.ndarray]:
    """The game's own pixels for walls that are repainted with them."""
    w = Wad(str(wad))
    return {i.name: (w.palette[i.index] / 255.0).astype(np.float32) for i in w.textures() if i.name in RECIPES and i.name not in doors.RECIPES and not AS_BUILT.match(i.name)}


def levelled(colour: np.ndarray, surface: np.ndarray, target: np.ndarray, tone: bool = True) -> np.ndarray:
    """Most of the way to the target brightness, and colour if `tone`. Mostly luminous surfaces are left alone."""
    lit_up = surface[..., 3] > 140
    if lit_up.mean() > 0.06:
        return colour
    plain = colour[~lit_up & (colour[..., 3] > 127)]
    now = ((plain[::7, :3] / 255.0) ** 2.2).mean(0)
    light = (target @ LUMA) / (now @ LUMA)
    hue = np.clip((target + 0.002) / (now + 0.002) / light, 0.5, 2.0) ** 0.75 if tone else 1
    gain = (np.clip(light**0.85, 0.75, 1.8) * hue) ** (1 / 2.2)
    out = colour.copy()
    out[..., :3] = np.where(lit_up[..., None], colour[..., :3], np.clip(colour[..., :3] * gain, 0, 255).astype(np.uint8))
    return out


def build(name: str, source: tuple[np.ndarray, np.ndarray] | None = None, pixels: np.ndarray | None = None) -> tuple[str, np.ndarray, np.ndarray]:
    # Both states of a switch and all frames of an animation must share their wear.
    kin = re.sub(r"^SW2", "SW1", re.sub(r"^(F:NUKAGE|SLADRIP)\d", r"\1", name))
    seed = sum(ord(c) * 31**i for i, c in enumerate(kin)) % 2**31
    if source is not None:
        s = Slab(*remaster.size(source[0]), seed)
        remaster.remaster(s, *source, remaster.FAMILIES[name])
        return name, *s.finish()
    w, h, recipe = RECIPES[name]
    s = Slab(w, h, seed)
    if pixels is not None and pixels.shape[:2] == (h, w):
        s.original = pixels
    recipe(s)
    return name, *s.finish()


def lit(colour: np.ndarray, surface: np.ndarray) -> np.ndarray:
    """Quick raking-light view of a finished material."""
    n = surface[..., :2] / 127.5 - 1
    nz = np.sqrt(np.clip(1 - (n**2).sum(-1), 0.05, 1))
    light, half = np.array([-0.45, 0.62, 0.64]), np.array([-0.25, 0.34, 0.91])
    rough, last = surface[..., 2] / 255, surface[..., 3] / 255
    metal, glow = np.where(last < 0.52, last * 2, 0), np.clip((last - 0.55) / 0.45, 0, 1)
    d = np.clip(n[..., 0] * light[0] + n[..., 1] * light[1] + nz * light[2], 0, 1)
    g = 2 / np.clip(rough, 0.15, 1) ** 4
    spec = np.clip(n[..., 0] * half[0] + n[..., 1] * half[1] + nz * half[2], 0, 1) ** g * (g + 2) / 30
    rgb = (colour[..., :3] / 255) ** 2.2
    out = rgb * ((1 - 0.6 * metal) * (d * 2.0 + 0.3))[..., None] + (0.04 + (rgb - 0.04) * metal[..., None]) * spec[..., None] * 2 + rgb * glow[..., None] * 4
    return ((1 - np.exp(-1.5 * out)) ** (1 / 2.2) * 255).astype(np.uint8)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="rebuild only these, keeping the rest of the pack")
    parser.add_argument("--out", default="cache/forged.pack")
    parser.add_argument("--sheet", help="also write a preview image")
    parser.add_argument("--wad", type=Path, default=Path("wads/doom1.wad"), help="match the brightness of this game's surfaces")
    args = parser.parse_args()
    baked = Path("cache") / f"{hashlib.sha1(args.wad.read_bytes()).hexdigest()[:16]}.pack" if args.wad.exists() else Path()
    sources = remaster.load(baked, remaster.FAMILIES.keys() - RECIPES.keys()) if baked.is_file() else {}
    pixels = originals(args.wad) if args.wad.exists() else {}
    start, out = time.time(), Path(args.out)
    entries: dict[bytes, bytes] = {}
    if args.names and out.exists():
        data, p = out.read_bytes(), 12
        for _ in range(struct.unpack_from("<I", data, 8)[0]):
            w, h = struct.unpack_from("<HH", data, p + 10)
            entries[data[p : p + 10]] = data[p + 10 : p + 22 + w * h * 8]
            p += 22 + w * h * 8
    with ProcessPoolExecutor(8) as pool:
        names = args.names or sorted(RECIPES.keys() | sources.keys())
        built = list(pool.map(build, names, [sources.get(n) for n in names], [pixels.get(n) for n in names]))
    if args.wad.exists():
        wanted = averages(args.wad)
        built = [(name, levelled(colour, surface, wanted[name], name not in pixels and name != "COMPTILE") if name in wanted else colour, surface) for name, colour, surface in built]
    for name, colour, surface in built:
        head = struct.pack("<HHfI", colour.shape[1], colour.shape[0], -1.0, name.startswith(LIQUIDS))
        entries[name.encode().ljust(10, b"\0")] = head + colour.tobytes() + surface.tobytes()
    out.parent.mkdir(exist_ok=True)
    out.write_bytes(b"DRPK" + struct.pack("<II", 1, len(entries)) + b"".join(k + v for k, v in entries.items()))
    print(f"wrote {len(built)} materials to {out} ({out.stat().st_size / 1e6:.0f} MB) in {time.time() - start:.0f}s")
    if args.sheet:
        sheet, x, y, row = Image.new("RGB", (2080, 4200)), 0, 0, 0
        for name, colour, surface in built:
            im = Image.fromarray(lit(colour, surface))
            im = im.resize((im.width // 2, im.height // 2), Image.LANCZOS)
            if x + im.width > sheet.width:
                x, y, row = 0, y + row + 8, 0
            sheet.paste(im, (x, y))
            x, row = x + im.width + 8, max(row, im.height)
        sheet.crop((0, 0, sheet.width, min(y + row, sheet.height))).save(args.sheet)


if __name__ == "__main__":
    main()
