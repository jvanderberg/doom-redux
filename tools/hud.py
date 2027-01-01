"""Artwork for the HUD: armoured plates and enamel numerals, forged like the walls (assets/hud.png).

    python tools/hud.py
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

from forge import RES, Slab, lit, smooth

PLATE = (140, 38)  # map units; RES texels each
ATLAS = (2048, 640)
LETTERS = {
    "A": "01110 10001 11111 10001 10001", "E": "11111 10000 11110 10000 11111", "H": "10001 10001 11111 10001 10001",
    "L": "10000 10000 10000 10000 11111", "M": "10001 11011 10101 10001 10001", "O": "01110 10001 10001 10001 01110",
    "R": "11110 10001 11110 10010 10001", "S": "01111 10000 01110 00001 11110", "T": "11111 00100 00100 00100 00100",
}  # fmt: skip


def word(s: Slab, text: str, cx: float, y: float, dot: float = 0.62) -> None:
    """Stencilled lettering, punched through the plate."""
    x = cx - (len(text) * 6 - 1) * dot / 2
    mask = np.zeros_like(s.x)
    for ch in text:
        for j, row in enumerate(LETTERS[ch].split()):
            for i, on in enumerate(row):
                if on == "1":
                    mask = np.maximum(mask, smooth(0.05, -0.05, s.box(x + i * dot, y + j * dot, x + (i + 1) * dot, y + (j + 1) * dot, 0.05)))
        x += 6 * dot
    s.z -= 0.35 * mask
    s.mix(mask, (0.88, 0.84, 0.72), 0.6, 0)


def plate(wells: list[tuple[float, float, float, float]], words: list[tuple[str, float]], flip: bool) -> np.ndarray:
    w, h = PLATE
    s = Slab(w, h, 77 + flip)
    x = w - s.x if flip else s.x
    # Outline: a slab with its inner top corner cut away.
    outline = np.maximum(s.box(0.6, 0.6, w - 0.6, h - 0.6, 1.2), (x - s.y * 0.9 - (w - 14)) * 0.743)
    outline = np.maximum(outline, (x + s.y * 0.9 - (w + 22)) * 0.743)
    s.z -= 2.5
    s.raise_(outline, 0, 1.3)
    inner = outline + 2.0
    s.z -= 0.35 * smooth(0, -0.3, inner)
    for x0, y0, x1, y1 in wells:
        d = s.box(x0, y0, x1, y1, 1.2)
        s.raise_(s.box(x0 - 1.1, y0 - 1.1, x1 + 1.1, y1 + 1.1, 1.8), 0, 0.6)
        s.sink(d, -2.4, 0.5)
    s.z += 0.02 * s.noise(10, 2)
    for bx in (3.4, w - 3.4):
        for by in (3.4, h - 3.4):
            if outline[int(by * RES), int(bx * RES)] < -1.5:
                s.bolt(bx, by, 1.0, 0.35)
    s.rgb[:] = (0.265, 0.27, 0.28)
    s.rough[:] = 0.42
    s.metal[:] = 0.55
    s.tint(0.07 * s.noise(18, 1.8) + 0.04 * s.noise(1.2, 0.8, 1, 0.08))
    for text, cx in words:
        word(s, text, cx, 31.6)
    s.weather(chips=1, rust=0.45, grime=0.8, scratches=240)
    for x0, y0, x1, y1 in wells:
        well = smooth(0, -0.6, s.box(x0, y0, x1, y1, 1.2))
        s.mix(well, (0.022, 0.023, 0.026), 0.6, 0)
        s.z += (-2.4 - s.z) * smooth(-0.4, -0.8, s.box(x0, y0, x1, y1, 1.2))
    rgb = lit(*s.finish())
    return np.dstack([rgb, (smooth(0.06, -0.06, outline) * 255).astype(np.uint8)])


def digit(n: int) -> np.ndarray:
    """Chunky cast numeral with cut corners, in red enamel. 12 x 16 units."""
    s = Slab(12, 16, n + 5)
    a, b, c, t = 1.0, 11.0, 8.0, 3.1  # left, right, middle, stroke
    bar = {
        0: (a, 1, b, 1 + t), 1: (b - t, 1, b, c + t / 2), 2: (b - t, c - t / 2, b, 15), 3: (a, 15 - t, b, 15),
        4: (a, c - t / 2, a + t, 15), 5: (a, 1, a + t, c + t / 2), 6: (a, c - t / 2, b, c + t / 2),
    }  # fmt: skip
    shape = [0x3F, 0, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F][n]
    boxes = [(4.6, 1, 8.0, 15), (2.4, 2.6, 6, 5.4), (2.2, 12.2, 10.4, 15)] if n == 1 else [v for k, v in bar.items() if shape >> k & 1]
    d = np.min([s.box(*q, 0.15) for q in boxes], 0)
    corner = np.abs(s.x - 6) + np.abs(s.y - 8) - 10.9
    d = np.maximum(d, corner * 0.7) if n != 1 else d
    s.z -= 2
    t = np.clip(-d / 1.15, 0, 1)
    s.z = np.where(d < 0, -2 + 2 * t, s.z)
    s.rgb[:] = (0.62, 0.035, 0.025)
    s.rough[:] = 0.3
    s.tint(0.10 * s.noise(7, 1.4) + 0.18 * (8 - s.y) / 8)
    s.mix(smooth(1.1, 1.6, s.noise(1.6, 0.9)) * 0.6, (0.28, 0.02, 0.015), 0.7)
    rgb = lit(*s.finish())
    rgb = np.where((d < 0)[..., None], rgb, np.array([18, 2, 2], np.uint8))
    return np.dstack([rgb, (smooth(0.75, 0.5, d) * 255).astype(np.uint8)]).astype(np.uint8)


def forge_art(out: Path) -> None:
    atlas = np.zeros((ATLAS[1], ATLAS[0], 4), np.uint8)
    left = plate([(4, 4, 31, 34), (36, 4, 84, 29.5), (89, 4, 127, 29.5)], [("HEALTH", 60), ("ARMOR", 108)], False)
    right = plate([(13, 4, 45, 29.5), (50, 4, 92, 29.5), (97, 4, 136, 34)], [("ARMS", 29), ("AMMO", 71)], True)
    atlas[:304, :1120], atlas[304:608, :1120] = left, right
    for n in range(10):
        x, y = 1152 + n % 5 * 96, n // 5 * 128
        atlas[y : y + 128, x : x + 96] = digit(n)
    Image.fromarray(atlas).save(out, optimize=True)
    print(f"wrote {out} ({out.stat().st_size / 1e3:.0f} kB)")


if __name__ == "__main__":
    forge_art(Path("assets/hud.png"))
