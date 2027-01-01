"""Bake a 4x material pack from a WAD you own. Output stays local (cache/).

Pack layout, little endian: "DRPK", u32 version, u32 count, then per entry
  char[10] name (flats "F:", sprites "S:"), u16 w, u16 h, f32 metal, u32 liquid,
  w*h*4 bytes colour (sRGB + coverage; 128..255 is height on textures without holes), w*h*4 bytes surface (nx, ny, roughness, glow)
w and h are the upscaled size.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import time
from pathlib import Path

import numpy as np
import torch
from PIL import Image as Pil

from materials import Material, material_for
from neural import DEVICE, Net
from wad import Image, Wad

SCALE = 4
SPRITE = Material(metal=0.0, rough=(0.45, 0.85), relief=1.0, glow="hue", glow_gain=1.0)


def blur(a: np.ndarray, radius: float, wrap: bool = True) -> np.ndarray:
    """Separable Gaussian. Pads in steps so the radius may exceed the image size."""
    reach = int(radius * 3) + 1
    x = np.arange(-reach, reach + 1, dtype=np.float32)
    kernel = np.exp(-(x**2) / (2 * radius**2))
    kernel /= kernel.sum()
    padded = np.pad(a.astype(np.float32), reach, mode="wrap" if wrap else "edge")
    t = torch.from_numpy(padded)[None, None].to(DEVICE)
    k = torch.from_numpy(kernel).to(DEVICE)
    t = torch.nn.functional.conv2d(t, k.view(1, 1, -1, 1))
    t = torch.nn.functional.conv2d(t, k.view(1, 1, 1, -1))
    return t[0, 0].cpu().numpy()


def bleed(rgb: np.ndarray, alpha: np.ndarray) -> np.ndarray:
    """Extend colours past the silhouette so cut-out edges do not pick up black."""
    out, known = rgb * alpha[..., None], alpha.astype(np.float32)
    for _ in range(12):
        if known.all():
            break
        acc, weight = np.zeros_like(out), np.zeros_like(known)
        padded, pk = np.pad(out, ((1, 1), (1, 1), (0, 0))), np.pad(known, 1)
        h, w = known.shape
        for dy in range(3):
            for dx in range(3):
                acc += padded[dy : dy + h, dx : dx + w] * pk[dy : dy + h, dx : dx + w, None]
                weight += pk[dy : dy + h, dx : dx + w]
        fill = (known == 0) & (weight > 0)
        out[fill] = acc[fill] / weight[fill][:, None]
        known[fill] = 1
    return out


def glow_mask(rgb: np.ndarray, mat: Material) -> np.ndarray:
    high, low = rgb.max(-1), rgb.min(-1)
    sat = (high - low) / np.maximum(high, 1e-3)
    if mat.glow == "all":
        mask = high
    elif mat.glow == "white":
        mask = np.clip((high - 0.55) / 0.3, 0, 1)
    elif mat.glow == "hue":
        # Lamps and screens use near-primary colours; rust and brown paint never do.
        r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
        red = (r > 0.5) & (np.maximum(g, b) < r * 0.35)
        green = (g > 0.4) & (np.maximum(r, b) < g * 0.72)
        blue = (b > 0.45) & (np.maximum(r, g) < b * 0.5)
        mask = (red | green | blue) * np.clip(high * 1.2, 0, 1) * sat
    else:
        mask = np.zeros_like(high)
    return np.clip(mask * mat.glow_gain * 0.5, 0, 1)  # 0.5: headroom, undone in the shader


DEPTH = 4.0  # map units between the deepest and the highest texel; matches RELIEF_DEPTH in the shader


def height_from(nx: np.ndarray, ny: np.ndarray) -> np.ndarray:
    """Surface whose slopes match a normal map, 0 (deepest) to 1. Textures tile, so this is exact in frequency space."""
    nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0.05, 1))
    gx, gy = -nx / nz, ny / nz  # rise per texel to the right and downwards, in map units * SCALE
    h, w = nx.shape
    fx, fy = np.meshgrid(np.fft.fftfreq(w) * 2 * np.pi * SCALE, np.fft.fftfreq(h) * 2 * np.pi * SCALE)
    # Very wide slopes are shading errors, not shape.
    square = fx * fx + fy * fy + (2 * np.pi / 40) ** 2
    spectrum = (-1j * fx * np.fft.fft2(gx) - 1j * fy * np.fft.fft2(gy)) / square
    z = np.real(np.fft.ifft2(spectrum)) * 1.6
    return np.clip(1 + (z - np.percentile(z, 92)) / DEPTH, 0, 1)


def add_height(pack: Path) -> None:
    """Give an existing pack a height channel without running the networks again."""
    data = bytearray(pack.read_bytes())
    p, done = 12, 0
    for _ in range(struct.unpack_from("<I", data, 8)[0]):
        name = bytes(data[p : p + 10])
        w, h = struct.unpack_from("<HH", data, p + 10)
        p += 22
        n = w * h * 4
        if not name.startswith(b"S:"):
            colour = np.frombuffer(data, np.uint8, n, p).reshape(h, w, 4)
            if colour[..., 3].min() >= 128:
                s = np.frombuffer(data, np.uint8, n, p + n).reshape(h, w, 4).astype(np.float32) / 255
                new = colour.copy()
                new[..., 3] = (127.5 + 127.5 * height_from(s[..., 0] * 2 - 1, s[..., 1] * 2 - 1)).round()
                new[..., 3] = new[..., 3].clip(128, 255)
                data[p : p + n] = new.tobytes()
                done += 1
        p += 2 * n
    partial = pack.with_suffix(".partial")
    partial.write_bytes(data)
    partial.rename(pack)
    print(f"added height to {done} textures in {pack}")


def bake(image: Image, palette: np.ndarray, nets: dict[str, Net], mat: Material, sprite: bool) -> bytes:
    rgb = palette[image.index].astype(np.float32) / 255
    cutout = not image.alpha.all()
    if cutout:
        rgb = bleed(rgb, image.alpha)
    wrap = not sprite
    up = nets["upscale"](rgb, wrap=wrap)
    h, w = up.shape[:2]
    # Keep the WAD's own colours: take only the high frequencies from the network.
    base = np.asarray(Pil.fromarray((rgb * 255).astype(np.uint8)).resize((w, h), Pil.BICUBIC), np.float32) / 255
    drift = np.dstack([blur(base[..., c] - up[..., c], 6, wrap) for c in range(3)])
    up = np.clip(up + drift, 0, 1)

    normal = nets["normal"](up, wrap=wrap) * 2 - 1
    rough = nets["rough"](up, wrap=wrap).mean(-1)
    glow_src = np.asarray(
        Pil.fromarray((glow_mask(rgb, mat) * 255).astype(np.uint8)).resize((w, h), Pil.BICUBIC), np.float32
    ) / 255

    lum = up.mean(-1)
    # Fine relief from the recovered detail itself (the normal net only sees broad shapes).
    detail = blur(lum, 0.8, wrap) - blur(lum, 5, wrap)
    if wrap:
        gx = np.roll(detail, -1, 1) - np.roll(detail, 1, 1)
        gy = np.roll(detail, -1, 0) - np.roll(detail, 1, 0)
    else:
        gy, gx = np.gradient(detail)
    nx = normal[..., 0] * mat.relief - gx * 2.5 * mat.relief
    ny = normal[..., 1] * mat.relief + gy * 2.5 * mat.relief

    if mat.deglare:
        broad = blur(lum, 20, wrap)
        flat = np.clip(broad.mean() / np.maximum(broad, 0.05), 0.5, 1.8)
        keep = np.clip(glow_src * 4, 0, 1)
        gain = 1 + (flat - 1) * mat.deglare * (1 - keep)
        up = np.clip(up * gain[..., None], 0, 1)

    if cutout:
        mask = image.alpha.astype(np.float32)
        soft = np.asarray(Pil.fromarray(mask).resize((w, h), Pil.BICUBIC))
        soft = blur(soft, 1.2, wrap)
        alpha = np.clip((soft - 0.5) * 4 + 0.5, 0, 1)
        if sprite:
            # Billboards have no volume: puff the silhouette so light wraps around it.
            dome = np.sqrt(np.clip(blur(alpha, max(2.0, min(h, w) * 0.10), False) * 2 - 0.9, 0, 1))
            dy, dx = np.gradient(blur(dome, 3, False))
            nx, ny = nx * 0.7 - dx * 9, ny * 0.7 + dy * 9
    else:
        alpha = np.ones((h, w), np.float32)

    length = np.sqrt(nx * nx + ny * ny)
    limit = np.minimum(1, 0.9 / np.maximum(length, 1e-4))
    nx, ny = nx * limit, ny * limit
    lo, hi = mat.rough
    rough = lo + (hi - lo) * np.clip(rough, 0, 1)
    if not cutout and wrap:
        alpha = (0.502 + 0.498 * height_from(nx, ny)).astype(np.float32)
    colour = np.dstack([up, alpha])
    surface = np.dstack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, rough, glow_src])
    to8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8).tobytes()  # noqa: E731
    return struct.pack("<HHfI", w, h, mat.metal, int(mat.liquid)) + to8(colour) + to8(surface)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("wad")
    parser.add_argument("--models", default="models")
    parser.add_argument("--out", help="defaults to cache/<wad sha1>.pack")
    parser.add_argument("--only", help="only names containing this (for testing)")
    parser.add_argument("--height-only", action="store_true", help="add relief to an existing pack")
    args = parser.parse_args()
    if args.height_only:
        add_height(Path(args.out or f"cache/{hashlib.sha1(Path(args.wad).read_bytes()).hexdigest()[:16]}.pack"))
        return
    wad = Wad(args.wad)
    models = Path(args.models)
    nets = {
        "upscale": Net(models / "4x-PBRify-UpscalerV4.safetensors"),
        "normal": Net(models / "1x-PBRify_NormalV3.pth"),
        "rough": Net(models / "1x-PBRify_RoughnessV2.pth"),
    }
    jobs = [(i.name, i, False) for i in wad.textures()]
    jobs += [("F:" + i.name, i, False) for i in wad.flats()]
    jobs += [("S:" + i.name, i, True) for i in wad.sprites()]
    if args.only:
        jobs = [j for j in jobs if args.only in j[0]]
    digest = hashlib.sha1(wad.data).hexdigest()[:16]
    out = Path(args.out or f"cache/{digest}.pack")
    out.parent.mkdir(parents=True, exist_ok=True)
    start = time.time()
    partial = out.with_suffix(".partial")
    with partial.open("wb") as file:
        file.write(b"DRPK" + struct.pack("<II", 1, len(jobs)))
        for n, (name, image, sprite) in enumerate(jobs):
            mat = SPRITE if sprite else material_for(name)
            file.write(name.encode("latin-1").ljust(10, b"\0"))
            file.write(bake(image, wad.palette, nets, mat, sprite))
            if n % 25 == 0:
                print(f"[{n + 1}/{len(jobs)}] {name}  {time.time() - start:.0f}s", flush=True)
    partial.rename(out)
    print(f"wrote {out} ({out.stat().st_size / 1e6:.0f} MB) in {time.time() - start:.0f}s")


if __name__ == "__main__":
    main()
