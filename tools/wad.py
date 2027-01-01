"""Minimal reader for classic Doom WAD graphics (textures, flats, sprites)."""

from __future__ import annotations

import struct
from dataclasses import dataclass
from pathlib import Path

import numpy as np


@dataclass
class Lump:
    name: str
    offset: int
    size: int


@dataclass
class Image:
    """Palette-indexed picture with coverage and its Doom origin offsets."""

    name: str
    index: np.ndarray  # uint8 [h, w]
    alpha: np.ndarray  # bool  [h, w]
    left: int = 0
    top: int = 0


class Wad:
    def __init__(self, path: str | Path) -> None:
        self.data = Path(path).read_bytes()
        magic, count, directory = struct.unpack_from("<4sii", self.data, 0)
        if magic not in (b"IWAD", b"PWAD"):
            raise ValueError(f"{path} is not a WAD file")
        self.lumps: list[Lump] = []
        for i in range(count):
            offset, size, raw = struct.unpack_from("<ii8s", self.data, directory + i * 16)
            self.lumps.append(Lump(raw.split(b"\0")[0].decode("latin-1").upper(), offset, size))
        self.by_name = {lump.name: i for i, lump in enumerate(self.lumps)}
        self.palette = np.frombuffer(self.read("PLAYPAL")[:768], np.uint8).reshape(256, 3)

    def read(self, key: str | int) -> bytes:
        lump = self.lumps[self.by_name[key] if isinstance(key, str) else key]
        return self.data[lump.offset : lump.offset + lump.size]

    def has(self, name: str) -> bool:
        return name in self.by_name

    def between(self, start: str, end: str) -> list[int]:
        first, last = self.by_name[start], self.by_name[end]
        return [i for i in range(first + 1, last) if self.lumps[i].size > 0]

    def picture(self, key: str | int) -> Image:
        data = self.read(key)
        name = key if isinstance(key, str) else self.lumps[key].name
        width, height, left, top = struct.unpack_from("<hhhh", data, 0)
        index = np.zeros((height, width), np.uint8)
        alpha = np.zeros((height, width), bool)
        for x, start in enumerate(struct.unpack_from(f"<{width}i", data, 8)):
            pos = start
            while data[pos] != 0xFF:
                row, length = data[pos], data[pos + 1]
                index[row : row + length, x] = np.frombuffer(data, np.uint8, length, pos + 3)
                alpha[row : row + length, x] = True
                pos += length + 4
        return Image(name, index, alpha, left, top)

    def sprites(self) -> list[Image]:
        return [self.picture(i) for i in self.between("S_START", "S_END")]

    def flats(self) -> list[Image]:
        solid = np.ones((64, 64), bool)
        return [
            Image(self.lumps[i].name, np.frombuffer(self.read(i), np.uint8).reshape(64, 64), solid)
            for i in self.between("F_START", "F_END")
            if self.lumps[i].size == 4096
        ]

    def textures(self) -> list[Image]:
        raw = self.read("PNAMES")
        names = [
            raw[4 + i * 8 : 12 + i * 8].split(b"\0")[0].decode("latin-1").upper()
            for i in range(struct.unpack_from("<i", raw)[0])
        ]
        cache: dict[str, Image] = {}
        out: list[Image] = []
        for lump in ("TEXTURE1", "TEXTURE2"):
            if not self.has(lump):
                continue
            data = self.read(lump)
            count = struct.unpack_from("<i", data)[0]
            for offset in struct.unpack_from(f"<{count}i", data, 4):
                raw_name, _, width, height, _, patches = struct.unpack_from("<8sihhih", data, offset)
                index = np.zeros((height, width), np.uint8)
                alpha = np.zeros((height, width), bool)
                for p in range(patches):
                    ox, oy, patch_id = struct.unpack_from("<hhh", data, offset + 22 + p * 10)
                    patch_name = names[patch_id]
                    if patch_name not in cache:
                        cache[patch_name] = self.picture(patch_name)
                    patch = cache[patch_name]
                    ph, pw = patch.index.shape
                    x0, y0 = max(ox, 0), max(oy, 0)
                    x1, y1 = min(ox + pw, width), min(oy + ph, height)
                    if x0 >= x1 or y0 >= y1:
                        continue
                    src = (slice(y0 - oy, y1 - oy), slice(x0 - ox, x1 - ox))
                    mask = patch.alpha[src]
                    index[y0:y1, x0:x1][mask] = patch.index[src][mask]
                    alpha[y0:y1, x0:x1] |= mask
                name = raw_name.split(b"\0")[0].decode("latin-1").upper()
                out.append(Image(name, index, alpha))
        return out
