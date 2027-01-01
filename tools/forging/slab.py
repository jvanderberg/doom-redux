"""The surface every material is carved from: a height field with paint, roughness, metal and glow.

Lengths are map units, x to the right and y downwards. Height 0 is the front, DEPTH the back.
"""

from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from contextlib import contextmanager

import numpy as np
from PIL import Image, ImageDraw

DEPTH = 4.0
RES = 8  # texels per map unit
Rgb = Sequence[float]
Field = np.ndarray


def smooth(lo: float, hi: float, x: Field) -> Field:
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


class Slab:
    """One tiling surface being worked on."""

    def __init__(self, w: int, h: int, seed: int) -> None:
        self.w, self.h = w, h
        self.nx, self.ny = w * RES, h * RES
        self.corner = (0, 0)
        self.x, self.y = np.meshgrid((np.arange(self.nx, dtype=np.float32) + 0.5) / RES, (np.arange(self.ny, dtype=np.float32) + 0.5) / RES)
        self.rng = np.random.default_rng(seed)
        self.fx, self.fy = np.meshgrid(np.fft.rfftfreq(self.nx) * RES, np.fft.fftfreq(self.ny) * RES)
        flat = np.zeros_like(self.x)
        self.z, self.rough, self.metal, self.glow = flat.copy(), flat + 0.6, flat.copy(), flat.copy()
        self.gone = flat.copy()  # 1 where the surface is cut right through
        self.rgb = np.full((self.ny, self.nx, 3), 0.5, np.float32)
        self.original: Field | None = None  # the game's own pixels, one per map unit, whose stains and colours to keep
        self.depth_of_shade = 0.6

    # ---- fields ----
    def noise(self, size: float, beta: float = 1.6, sx: float = 1, sy: float = 1) -> Field:
        """Tiling fractal noise, mean 0, deviation 1. `size` is the largest feature; sx, sy below 1 draw it out that way."""
        f = np.hypot(self.fx / sx, self.fy / sy) * size
        gain = np.where(f > 0, 1 / np.maximum(1, f) ** beta, 0) * (f > 0.35)
        white = np.fft.rfft2(self.rng.standard_normal(self.x.shape).astype(np.float32))
        out = np.fft.irfft2(white * gain, s=self.x.shape).astype(np.float32)
        return out / (out.std() + 1e-9)

    def blur(self, a: Field, r: float) -> Field:
        return np.fft.irfft2(np.fft.rfft2(a) * np.exp(-2 * (np.pi * r) ** 2 * (self.fx**2 + self.fy**2)), s=a.shape).astype(np.float32)

    def box(self, x0: float, y0: float, x1: float, y1: float, r: float = 0.5) -> Field:
        """Distance to a rounded rectangle, negative inside, wrapping round the tile."""
        cx, cy, hx, hy = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 - r, (y1 - y0) / 2 - r
        dx = np.abs((self.x - cx + self.w / 2) % self.w - self.w / 2) - hx
        dy = np.abs((self.y - cy + self.h / 2) % self.h - self.h / 2) - hy
        return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - r

    def disc(self, cx: float, cy: float, r: float) -> Field:
        return self.box(cx - r, cy - r, cx + r, cy + r, r)

    def lines(self, count: int, length: tuple[float, float], width: float, angle: tuple[float, float]) -> Field:
        """Random scratches, 0..1."""
        im = Image.new("L", (self.nx, self.ny))
        draw = ImageDraw.Draw(im)
        for _ in range(count):
            x, y, a = self.rng.uniform(0, self.nx), self.rng.uniform(0, self.ny), np.radians(self.rng.uniform(*angle))
            reach = self.rng.uniform(*length) * RES
            tone = int(self.rng.uniform(60, 255))
            for ox in (-self.nx, 0, self.nx):
                for oy in (-self.ny, 0, self.ny):
                    draw.line((x + ox, y + oy, x + ox + np.cos(a) * reach, y + oy + np.sin(a) * reach), fill=tone, width=max(1, round(width * RES)))
        return self.blur(np.asarray(im, np.float32) / 255, 0.07)

    def stones(self, across: int, down: int, loose: float = 0.9) -> tuple[Field, Field, Field, Field]:
        """Irregular cells: distance to the edge, offsets from the cell's centre, and a random 0..1 per cell."""
        jx, jy = self.rng.uniform(0.5 - loose / 2, 0.5 + loose / 2, (2, down, across)).astype(np.float32)
        tone = self.rng.random((down, across)).astype(np.float32)
        u, v = self.x / self.w * across, self.y / self.h * down
        iu, iv = np.floor(u).astype(int), np.floor(v).astype(int)
        sx, sy = self.w / across, self.h / down
        first, second = np.full_like(u, 1e9), np.full_like(u, 1e9)
        ox, oy, own = np.zeros_like(u), np.zeros_like(u), np.zeros_like(u)
        near = []
        for b in (-1, 0, 1):
            for a in (-1, 0, 1):
                i, j = (iu + a) % across, (iv + b) % down
                dx, dy = (u - iu - a - jx[j, i]) * sx, (v - iv - b - jy[j, i]) * sy
                near.append((dx, dy))
                d = dx * dx + dy * dy
                hit = d < first
                first, ox, oy, own = np.where(hit, d, first), np.where(hit, dx, ox), np.where(hit, dy, oy), np.where(hit, tone[j, i], own)
        for dx, dy in near:  # distance to the line halfway between the two nearest centres
            gx, gy = ox - dx, oy - dy
            gap = np.hypot(gx, gy)
            second = np.where(gap > 1e-3, np.minimum(second, gap / 2 - (ox * gx + oy * gy) / np.maximum(gap, 1e-3)), second)
        return second, ox, oy, own

    def stamp(self, draw: Callable[[ImageDraw.ImageDraw, float], None]) -> Field:
        """Draw flat artwork in map units (scaled by the second argument) and get a soft mask of it."""
        k = RES * 2
        im = Image.new("L", (self.w * k, self.h * k))
        draw(ImageDraw.Draw(im), k)
        full = np.asarray(im.resize((self.nx, self.ny), Image.LANCZOS), np.float32) / 255
        return self.view(full)

    def drip(self, source: Field, reach: float) -> Field:
        """Carry a stain downwards, fading over `reach` units."""
        keep = np.exp(-1 / (reach * RES))
        out, row = np.empty_like(source), np.zeros(self.nx, np.float32)
        for lap in range(2):
            for i in range(self.ny):
                row = np.maximum(row * keep, source[i])
                if lap:
                    out[i] = row
        return out

    @contextmanager
    def window(self, x0: float, y0: float, x1: float, y1: float) -> Iterator[None]:
        """Work on a small part only. Nothing that needs noise or blur may run inside."""
        a, b = self.corner
        i0, j0 = max(0, int(x0 * RES) - a), max(0, int(y0 * RES) - b)
        cut = np.s_[j0 : max(j0 + 1, int(y1 * RES) + 1 - b), i0 : max(i0 + 1, int(x1 * RES) + 1 - a)]
        names = ("x", "y", "z", "rough", "metal", "glow", "gone", "rgb")
        whole, corner = {k: getattr(self, k) for k in names}, self.corner
        self.corner = (corner[0] + i0, corner[1] + j0)
        for k in names:
            setattr(self, k, whole[k][cut].copy())
        yield
        for k in names:
            whole[k][cut] = getattr(self, k)
            setattr(self, k, whole[k])
        self.corner = corner

    def view(self, whole: Field) -> Field:
        """The part of a full-size field that the current window covers."""
        j, i = self.corner[1], self.corner[0]
        return whole[j : j + self.z.shape[0], i : i + self.z.shape[1]]

    def level(self, x: float, y: float) -> float:
        j, i = int(y * RES) - self.corner[1], int(x * RES) - self.corner[0]
        return float(self.z[min(max(j, 0), self.z.shape[0] - 1), min(max(i, 0), self.z.shape[1] - 1)])

    # ---- shaping ----
    def raise_(self, d: Field, top: float, edge: float, bulge: float = 0) -> None:
        """Lift the inside of a shape to `top` with a rounded edge; `bulge` pillows it."""
        t = np.clip(-d / edge, 0, 1)
        t = np.sqrt(1 - (1 - t) ** 2)
        pillow = bulge * (1 - np.exp(np.minimum(d, 0) / (edge * 3)))
        self.z = np.where(d < 0, self.z + (top + pillow - bulge - self.z) * t, self.z)

    def sink(self, d: Field, depth: float, edge: float) -> None:
        """Cut a recess with crisp sides."""
        self.z = self.z + (np.minimum(self.z, depth) - self.z) * smooth(0, -edge, d)

    def bolt(self, cx: float, cy: float, r: float = 0.9, up: float = 0.5) -> None:
        """Round-headed bolt on a washer."""
        d = np.hypot((self.x - cx + self.w / 2) % self.w - self.w / 2, (self.y - cy + self.h / 2) % self.h - self.h / 2)
        here = self.level(cx % self.w, cy % self.h)
        self.z = np.where(d < r * 1.5, np.maximum(self.z, here + up * 0.25 * smooth(r * 1.5, r * 1.35, d)), self.z)
        self.z = np.where(d < r, here + up * (0.35 + 0.65 * np.sqrt(np.clip(1 - (d / r) ** 2, 0, 1))), self.z)

    # ---- colouring ----
    def mix(self, mask: Field, rgb: Rgb | Field | None = None, rough: float | Field | None = None, metal: float | Field | None = None) -> None:
        m = np.clip(mask, 0, 1)
        if rgb is not None:
            self.rgb += (np.asarray(rgb, np.float32) - self.rgb) * m[..., None]
        if rough is not None:
            self.rough = self.rough + (rough - self.rough) * m
        if metal is not None:
            self.metal = self.metal + (metal - self.metal) * m

    def tint(self, amount: Field) -> None:
        self.rgb *= (1 + amount)[..., None]

    def hollows(self, r: float) -> Field:
        return np.clip((self.blur(self.z, r) - self.z) / r, 0, 1)

    def ridges(self, r: float) -> Field:
        return np.clip((self.z - self.blur(self.z, r)) / r, 0, 1)

    def rusty(self, k: float = 1.0) -> Field:
        """Colour of rust: dark scale to powdery orange."""
        n = np.clip(0.45 + 0.22 * self.noise(7, 1.3) + 0.1 * self.noise(0.9, 0.6), 0, 1)[..., None]
        return ((1 - n) * np.array([0.17, 0.09, 0.055]) + n * np.array([0.47, 0.25, 0.115])) * k

    def repaint(self) -> None:
        """Lay the original's colours over what has been built, as paint and stain with broken edges.

        Only colour crosses over, never shape: the pixels are far too coarse to say anything about that. Their borders
        are frayed by noise finer than a pixel, and every detail smaller than a stain stays the surface's own.
        """
        if self.original is None:
            return
        pixels, self.original = self.original, None
        fray = [0.42 * self.noise(0.9, 0.6) + 0.5 * self.noise(4, 1.2) for _ in range(2)]
        u, v = self.x - 0.5 + fray[0], self.y - 0.5 + fray[1]
        i, j = np.floor(u).astype(int), np.floor(v).astype(int)
        a, b = smooth(0.15, 0.85, u - i)[..., None], smooth(0.15, 0.85, v - j)[..., None]
        at = lambda dy, dx: pixels[(j + dy) % self.h, (i + dx) % self.w]  # noqa: E731
        stain = ((at(0, 0) * (1 - a) + at(0, 1) * a) * (1 - b) + (at(1, 0) * (1 - a) + at(1, 1) * a) * b).astype(np.float32)
        luma = np.array([0.21, 0.72, 0.07], np.float32)
        own = np.dstack([self.blur(self.rgb[..., c], 1.3) for c in range(3)]).clip(0.01)
        soft = np.dstack([self.blur(stain[..., c], 0.25) for c in range(3)]).clip(0.01)
        light, mine = soft @ luma, own @ luma
        # The surface gives up most of its own hue: laid over each other the two would clash.
        bright = self.rgb @ luma
        plain = bright[..., None] * (self.rgb / np.maximum(bright, 0.01)[..., None]) ** 0.25
        base = own / mine[..., None]
        hue = (soft + 0.015) / (light + 0.015)[..., None] / base**0.25
        # Single columns of pixels were drawn to suggest grain; patches of light and dark are real.
        patch = self.blur(light, 1.1)
        shade = (patch / patch.mean()) / (self.blur(mine, 2) / mine.mean())
        vivid = smooth(0.18, 0.5, soft.max(-1) - soft.min(-1))
        self.rgb = np.clip(plain * np.clip(hue, 0.3, 3) * (np.clip(shade, 0.25, 2.2) ** self.depth_of_shade)[..., None], 0.004, 1)
        self.metal = self.metal * (1 - 0.8 * vivid)

    def weather(self, chips: float = 1, rust: float = 1, grime: float = 1, steel: Rgb = (0.50, 0.51, 0.52), scratches: int = 120, runs: float = 14) -> None:
        """Age a painted metal surface: what stands out is rubbed bare, what lies deep rusts and bleeds."""
        self.repaint()
        ragged = 0.5 * self.noise(3, 1.1) + 0.25 * self.noise(0.7, 0.7)
        proud = self.ridges(0.55) * 3.2 + self.ridges(2.2) * 1.2
        wear = smooth(0.78, 0.92, proud * 0.5 + 0.34 * ragged + 0.2 * self.noise(16, 1.8)) * min(1, chips)
        patches = smooth(2.15, 2.3, self.noise(9, 1.2) + 0.35 * ragged) * chips
        bare = np.clip(wear + patches, 0, 1)
        ring = np.clip(smooth(0.02, 0.5, self.blur(bare, 0.35)) - bare, 0, 1)
        cut = self.lines(int(scratches * self.w * self.h / 16384), (1, 9), 0.1, (-35, 215)) if scratches else np.zeros_like(self.z)
        self.z -= 0.07 * bare * (1 - wear) + 0.05 * cut
        # Rust gathers in the joints and round the chips, then runs.
        joints = self.hollows(0.9) * 1.7 + self.hollows(2.5)
        seat = smooth(0.50, 0.95, joints * 0.9 + 0.22 * ragged + 0.16 * self.noise(24, 2) - 0.15) * rust
        seat = np.clip(seat + 0.75 * ring * rust, 0, 1)
        thread = np.clip(0.42 + 0.34 * self.noise(1.6, 1.0, 1, 0.03) + 0.28 * self.noise(14, 1.6, 1, 0.2), 0, 1)
        runs_ = self.drip(seat * smooth(0.45, 0.95, thread), runs) * smooth(0.25, 0.9, thread)
        colour = self.rusty()
        dirt = np.clip(joints * 0.8 + 0.25 * self.hollows(6) + 0.1 * self.noise(18, 1.8), 0, 1) * grime
        self.mix(0.62 * runs_ * rust, np.array([0.40, 0.215, 0.10]), 0.75, 0)
        self.mix(0.66 * dirt, (0.075, 0.068, 0.06), 0.85, 0)
        self.mix(seat * 0.92, colour, 0.92, 0)
        self.mix(bare, np.array(steel) * (1 + 0.10 * self.noise(0.5, 0.5, 0.3, 2))[..., None], 0.34 + 0.05 * ragged, 1)
        self.mix(cut * 0.7, steel, 0.38, 0.9)
        self.z += 0.05 * seat * self.noise(0.6, 0.8)
        self.rough = np.clip(self.rough + 0.05 * self.noise(5, 1.2), 0.12, 1)

    def finish(self) -> tuple[np.ndarray, np.ndarray]:
        self.repaint()
        z = np.clip(self.z, -DEPTH, 0)
        gx = (np.roll(z, -1, 1) - np.roll(z, 1, 1)) * RES / 2
        gy = (np.roll(z, -1, 0) - np.roll(z, 1, 0)) * RES / 2
        length = np.sqrt(1 + gx * gx + gy * gy)
        nx, ny = -gx / length, gy / length
        limit = np.minimum(1, 0.94 / np.maximum(np.hypot(nx, ny), 1e-4))
        shade = 1 - 0.6 * np.clip(self.hollows(0.5) * 0.8 + self.hollows(1.6) + 0.6 * self.hollows(4), 0, 1)
        rgb = self.rgb * np.where(self.glow > 0.05, 1, shade)[..., None]
        last = np.where(self.glow > 0.02, 0.55 + 0.45 * np.clip(self.glow, 0, 1), 0.5 * np.clip(self.metal, 0, 1))
        byte = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)  # noqa: E731
        colour = byte(np.dstack([rgb, np.where(self.gone > 0.5, 0, 0.502 + 0.498 * (1 + z / DEPTH))]))
        return colour, byte(np.dstack([nx * limit * 0.5 + 0.5, ny * limit * 0.5 + 0.5, self.rough, last]))
