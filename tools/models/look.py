"""Render preview sheets: python tools/models/look.py OUT.png trooper:rifle[@pose,pose] props:barrel ..."""

import importlib
import os
import sys
import time
from functools import cache

import numpy as np
from PIL import Image

from sculpt import preview

CELL = {"trooper": 0.5, "imp": 0.42, "demon": 0.5, "baron": 0.44}


@cache
def load(spec: str):  # noqa: ANN201
    module, _, kind = spec.partition(":")
    mod = importlib.import_module(module)
    cell = CELL.get(module) or mod.KINDS[kind][1]
    return mod, mod.body(kind).mesh(cell, getattr(mod, "FINE", ()), blood=getattr(mod, "BLOOD", 0.0))


if __name__ == "__main__":
    tiles = []
    zoom, lift = (float(v) for v in os.environ.get("ZOOM", "5.2,0").split(","))
    start = time.time()
    for arg in sys.argv[2:]:
        arg, _, turn = arg.partition("^")
        spec, _, names = arg.partition("@")
        mod, mesh = load(spec)
        print(spec, len(mesh["pos"]), "verts", len(mesh["tris"]), f"tris {time.time() - start:.1f}s")
        if names:
            table = mod.poses(13)
            tiles += [preview([table[n].apply(mesh)], float(turn or 35), 8, (380, 400), zoom, (0, 0, 33 + lift)) for n in names.split(",")]
        else:
            lo, hi = mesh["pos"].min(0), mesh["pos"].max(0)
            scale = 340 / max(np.linalg.norm((hi - lo)[:2]), hi[2] - lo[2])
            views = ((168, 24), (100, 15)) if spec.startswith("hands") else ((25, 14),)
            tiles += [preview([mesh], a, b, (380, 400), scale, (lo + hi) / 2) for a, b in views]
    tiles += [np.zeros_like(tiles[0])] * (-len(tiles) % 5)
    Image.fromarray(np.vstack([np.hstack(tiles[i : i + 5]) for i in range(0, len(tiles), 5)])).save(sys.argv[1])
