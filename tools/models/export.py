"""Sculpt every model and write assets/models.bin for the game.

Little endian. "DRMD", u32 version, u32 models, then per model:
  char[16] name, u32 joints, poses, capsules, levels
  joints:   i32 parent, f32 x y z
  poses:    char[8] name, f32 offset xyz, then a quaternion xyzw per joint relative to its parent
  capsules: u32 joint, f32 a xyz, f32 b xyz, f32 radius, f32 linear rgb, f32 glow
  levels:   u32 vertices, u32 indices, f32 unit, u32 bytes, deflated bytes
Deflated are, one after the other, the bytes of each of these for all vertices or indices, low byte first and every
value as the difference from the one before it:
  i16 x y z in units, snorm8 normal xyz + flesh, unorm8 rgb + glow/8, unorm8 metal rough cloth hide,
  u8 joints x4, unorm8 weights x4, and zigzag u32 indices
Model space: x forward, y left, z up, in map units with z already stretched by 1.2.
"""

from __future__ import annotations

import struct
import sys
import time
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import baron
import demon
import hands
import imp
import props
import trooper

OUT = Path(__file__).parents[2] / "assets" / "models.bin"
MODELS = [
    ("trooper", trooper, "rifle", 0.5, trooper.BLOOD),
    ("sergeant", trooper, "sergeant", 0.5, trooper.BLOOD),
    ("marine", trooper, "marine", 0.5, trooper.BLOOD),
    ("imp", imp, "", 0.42, imp.BLOOD),
    ("baron", baron, "", 0.44, baron.BLOOD),
    ("demon", demon, "", 0.5, demon.BLOOD),
    *((name, hands, name, spec[1], 0.0) for name, spec in hands.KINDS.items()),
    *((name, props, name, spec[1], 0.0) for name, spec in props.KINDS.items()),
]
FORE = {"rifle": 11.4, "sergeant": 13.0, "marine": 11.4}


def byte(a: np.ndarray) -> np.ndarray:
    return (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)


def steps(a: np.ndarray) -> bytes:
    """Byte planes of the differences along a column."""
    d = np.diff(a, prepend=a.dtype.type(0))
    return d.view(np.uint8).reshape(len(d), a.itemsize).T.tobytes()


def squeeze(pos: np.ndarray, rest: np.ndarray, tris: np.ndarray) -> bytes:
    size = float(np.abs(pos).max()) / 32767
    grid = np.round(pos / size).astype("<i2")
    index = np.diff(tris.astype(np.int64).ravel(), prepend=0)
    zigzag = np.where(index < 0, -2 * index - 1, 2 * index).astype("<u4")
    planes = [steps(grid[:, k].copy()) for k in range(3)] + [steps(rest[:, k].copy()) for k in range(20)]
    data = zlib.compress(b"".join(planes) + zigzag.view(np.uint8).reshape(-1, 4).T.tobytes(), 9)
    return struct.pack("<IIfI", len(pos), tris.size, size, len(data)) + data


def pack(mesh: dict[str, np.ndarray]) -> bytes:
    v = np.zeros((len(mesh["pos"]), 20), np.uint8)
    v[:, 0:3] = np.round(mesh["normal"].clip(-1, 1) * 127).astype(np.int8).view(np.uint8)
    v[:, 3] = (mesh["flesh"] * 127).astype(np.uint8)
    v[:, 4:7] = byte(mesh["rgb"])
    v[:, 7] = byte(mesh["glow"] / 8)
    for i, key in enumerate(("metal", "rough", "cloth", "hide")):
        v[:, 8 + i] = byte(mesh[key])
    v[:, 12:16] = mesh["bones"]
    w = np.floor(mesh["weights"] * 255).astype(int)
    w[:, 0] += 255 - w.sum(1)
    v[:, 16:20] = w
    return squeeze(mesh["pos"], v, mesh["tris"])


def build(name: str, mod, kind: str, cell: float, blood: float) -> bytes:  # noqa: ANN001
    sculpt = mod.body(kind)
    caps = mod.KINDS[kind][2] if mod is props else mod.capsules() if hasattr(mod, "capsules") else []
    caps = [("root", *c) if mod is props else c for c in caps]
    poses = mod.poses(FORE.get(kind, 0))
    levels = [sculpt.mesh(cell, getattr(mod, "FINE", ()), blood=blood)]
    if len(levels[0]["pos"]) > 3000 and mod is not hands:
        levels.append(sculpt.mesh(cell * 2.1, blood=blood))
    rig = mod.RIG
    out = name.encode().ljust(16, b"\0") + struct.pack("<4I", len(rig.names), len(poses), len(caps), len(levels))
    for parent, pivot in zip(rig.parent, rig.pivot):
        out += struct.pack("<i3f", parent, *pivot)
    for pose, p in poses.items():
        out += pose.encode().ljust(8, b"\0") + p.export().tobytes()
    for joint, a, b, r, mat in caps:
        m = sculpt.mats[mat]
        out += struct.pack("<I3f3ff3ff", rig.names.index(joint), *a, *b, r, *((c / 255) ** 2.2 for c in m.rgb), m.glow)
    print(f"{name}: {[len(m['pos']) for m in levels]} vertices", flush=True)
    return out + b"".join(map(pack, levels))


def split(data: bytes) -> dict[str, bytes]:
    """The models of an existing file, still packed."""
    out, at = {}, 12
    for _ in range(struct.unpack_from("<I", data, 8)[0]):
        start = at
        joints, poses, caps, levels = struct.unpack_from("<4I", data, at + 16)
        at += 32 + joints * 16 + poses * (20 + joints * 16) + caps * 48
        for _ in range(levels):
            at += 16 + struct.unpack_from("<I", data, at + 12)[0]
        out[data[start : start + 16].rstrip(b"\0").decode()] = data[start:at]
    return out


if __name__ == "__main__":
    start = time.time()
    # Names on the command line rebuild only those models.
    old = split(OUT.read_bytes()) if len(sys.argv) > 1 else {}
    with ThreadPoolExecutor(3) as pool:
        data = list(pool.map(lambda m: build(*m) if m[0] in sys.argv[1:] or m[0] not in old else old[m[0]], MODELS))
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_bytes(b"DRMD" + struct.pack("<II", 2, len(data)) + b"".join(data))
    print(f"wrote {OUT} ({OUT.stat().st_size / 1e6:.1f} MB) in {time.time() - start:.0f}s", file=sys.stderr)
