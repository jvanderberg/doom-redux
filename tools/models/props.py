"""Barrels, lamps and everything you can pick up. Each is authored standing on z = 0."""

from __future__ import annotations

from dataclasses import replace

import numpy as np

import trooper
from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot, t

RIG = Rig([("root", None, (0, 0, 0))])
MATS = {
    **trooper.GUN,
    "drum": Mat((84, 92, 70), metal=0.55, rough=0.45, dirt=0.0, wear=0.9),
    "rust": Mat((104, 56, 30), metal=0.2, rough=0.85, dirt=0.0, wear=0.3),
    "ooze": Mat((58, 132, 40), rough=0.08, glow=0.35, dirt=0),
    "stripe": Mat((190, 150, 30), rough=0.5, wear=0.6),
    "glass": Mat((255, 236, 150), glow=3.2, rough=0.2, dirt=0),
    "case": Mat((186, 184, 176), rough=0.5, wear=0.3),
    "cross": Mat((168, 16, 13), rough=0.45, dirt=0),
    "strap": Mat((48, 42, 36), rough=0.8),
    "potion": Mat((26, 48, 170), rough=0.05, glow=0.35, dirt=0),
    "flask": Mat((90, 120, 190), rough=0.06, glow=0.12, dirt=0),
    "cork": Mat((120, 84, 50), rough=0.9),
    "red": Mat((170, 20, 16), rough=0.45),
    "olive": Mat((52, 70, 38), rough=0.55, metal=0.2, wear=0.7),
    "gold": Mat((150, 108, 54), metal=1.0, rough=0.42, wear=0.5),
    "flame": Mat((255, 170, 60), glow=5.0, dirt=0),
    "wax": Mat((40, 36, 34), rough=0.5),
    "blue": Mat((40, 90, 210), rough=0.35, metal=0.5, wear=0.6),
    "meat": Mat((126, 18, 14), rough=0.22, dirt=0),
    "bone": Mat((196, 180, 150), rough=0.4, dirt=0.8),
    "arc": Mat((200, 225, 255), glow=3.0, dirt=0),
    "arcblue": Mat((70, 130, 255), glow=2.2, dirt=0),
    "leather": Mat((92, 62, 36), rough=0.7, wear=0.3),
    "soul": Mat((22, 44, 190), rough=0.1, glow=0.3, dirt=0, lumps=0.2),
    "soulfire": Mat((170, 205, 255), glow=3.0, dirt=0),
    "rubyshell": Mat((150, 14, 12), rough=0.22, metal=0.5, glow=0.12, wear=0.3, dirt=0),
    "ruby": Mat((255, 26, 18), rough=0.06, glow=1.1, dirt=0),
    "bluecore": Mat((20, 36, 170), rough=0.08, glow=0.3, dirt=0),
    "bluelamp": Mat((70, 110, 255), rough=0.3, glow=1.4, dirt=0),
    "hazard": Mat((150, 152, 150), rough=0.6, cloth=0.8, dirt=0.35, second=(126, 128, 124)),
    "orangeband": Mat((200, 90, 20), rough=0.5, dirt=0.2),
    "rubberboot": Mat((40, 48, 30), rough=0.42, dirt=0.3, lumps=0.3),
    "scope": Mat((6, 70, 20), rough=0.1, glow=0.9, dirt=0, lumps=0),
    "trace": Mat((110, 255, 130), glow=2.2, dirt=0),
    "ember": Mat((255, 90, 20), rough=0.9, glow=1.8, dirt=0),
    "tallow": Mat((188, 174, 142), rough=0.4, dirt=0.1, lumps=0.4),
    "warpaint": Mat((112, 84, 56), rough=0.5, metal=0.15, dirt=0, wear=0.7, lumps=0),
}


def barrel(s: Sculpt) -> None:
    s.layer = "drum"
    s.tube("root", "drum", (0, 0, 0.3), (0, 0, 36.5), 10.1, 0.5)
    for z in (0.9, 12.6, 24.2, 36):
        s.tube("root", "drum", (0, 0, z - 0.9), (0, 0, z + 0.9), 11.0, 0.7, k=0.9)
    for z in (6.5, 18.5, 30.2):
        s.tube("root", "drum", (0, 0, z - 0.3), (0, 0, z + 0.3), 10.45, 0.3, k=0.6)
    s.tube("root", "rust", (0, 0, 31.5), (0, 0, 40), 9.3, 0.3, cut=True, k=0.2)
    s.layer = "ooze"
    s.ball("root", "ooze", (0, 0, 32.2), (9.4, 9.4, 1.5))
    for x, y, r in ((3, 2, 1.6), (-4, 3, 1.1), (-1, -5, 1.9), (5, -3, 0.9)):
        s.ball("root", "ooze", (x, y, 33.1), (r, r, r * 0.8), k=0.8)
    s.layer = "drips"
    for a, drop, r in ((20, 9, 0.75), (47, 5, 0.55), (140, 12, 0.8), (232, 7, 0.65), (305, 4, 0.5)):
        x, y = 10.7 * np.cos(np.radians(a)), 10.7 * np.sin(np.radians(a))
        s.chain("root", "ooze", [(x * 0.9, y * 0.9, 37), (x, y, 36.6), (x * 1.01, y * 1.01, 36.5 - drop)], [r, r, r * 1.25], 0.4)
    s.layer = "label"
    s.box("root", "stripe", (10.05, 0, 18.4), (0.5, 3.6, 3.4), 0.15)
    s.tube("root", "bore", (10.4, 0, 18.4), (10.75, 0, 18.4), 1.0, 0.05)
    for a in (90, 210, 330):
        o = np.array([0, np.cos(np.radians(a)), np.sin(np.radians(a))]) * 2.0
        s.box("root", "bore", (10.5, o[1], 18.4 + o[2]), (0.25, 0.8, 0.75), 0.1, rot(a, 0, 0))


def lamp(s: Sculpt) -> None:
    s.layer = "base"
    s.tube("root", "gunmetal", (0, 0, 0), (0, 0, 1.6), 10.4, 0.6)
    s.cone("root", "gunmetal", (0, 0, 1), (0, 0, 9), 7.5, 4.6, 2.5)
    for i in range(4):
        s.tube("root", "steel", (0, 0, 8.4 + i * 2.1), (0, 0, 9.5 + i * 2.1), 6.3, 0.35)
    s.layer = "post"
    s.tube("root", "gunmetal", (0, 0, 8), (0, 0, 45.5), 4.9, 0.3)
    for i in range(6):
        a = np.radians(i * 60)
        s.tube("root", "", (5.3 * np.cos(a), 5.3 * np.sin(a), 19), (5.3 * np.cos(a), 5.3 * np.sin(a), 43), 0.8, 0.2, cut=True, k=0.2)
    s.tube("root", "steel", (0, 0, 44.6), (0, 0, 46.6), 5.9, 0.4)
    s.layer = "glass"
    s.tube("root", "glass", (0, 0, 46), (0, 0, 53.4), 4.7, 0.5)
    s.layer = "cage"
    for i in range(6):
        a = np.radians(i * 60 + 30)
        s.tube("root", "gunmetal", (5.3 * np.cos(a), 5.3 * np.sin(a), 46), (5.3 * np.cos(a), 5.3 * np.sin(a), 53.6), 0.36, 0.1)
    s.tube("root", "steel", (0, 0, 52.9), (0, 0, 54.6), 5.9, 0.4)
    s.ball("root", "gunmetal", (0, 0, 54.4), (4.6, 4.6, 2.6))


def clip(s: Sculpt) -> None:
    s.layer = "mag"
    s.box("root", "gunmetal", (0, 0, 6), (1.5, 3.6, 5.8), 0.5, rot(8, 0, 0))
    for y in (-1.6, 0, 1.6):
        s.box("root", "", (1.6, y, 5.6), (0.35, 0.35, 3.8), 0.1, rot(8, 0, 0), cut=True)
    s.box("root", "polymer", (0, 0.8, 0.8), (1.9, 4.0, 0.8), 0.3, rot(8, 0, 0))
    s.layer = "rounds"
    s.tube("root", "brass", (0, -3.3, 12.3), (0, 0.8, 12.6), 0.85, 0.1)
    s.cone("root", "steel", (0, 0.8, 12.6), (0, 2.6, 12.7), 0.7, 0.25)


def shells(s: Sculpt) -> None:
    for i, y in enumerate((-5.4, -1.8, 1.8, 5.4)):
        s.layer = f"shell{i}"
        x = 0.5 * (-1) ** i
        s.tube("root", "brass", (x, y, 0), (x, y, 2.6), 1.62, 0.2)
        s.tube("root", "red", (x, y, 2.4), (x, y, 8.0), 1.5, 0.3)
        s.tube("root", "brass", (x, y, 0), (x, y, 0.5), 1.85, 0.15)


def longarm(kind: str):  # noqa: ANN201
    def build(s: Sculpt) -> None:
        # Lying on its side, seen along its length from the front.
        s.place(rot(0, 0, 90) @ rot(78, 0, 0), (0, -8, 2.2))
        trooper.firearm(s, kind, "root", "root")
        s.place()

    return build


def medikit(s: Sculpt) -> None:
    s.layer = "case"
    s.box("root", "case", (0, 0, 8.4), (5.2, 12.6, 8.4), 1.6)
    s.box("root", "", (0, 0, 13.2), (9, 20, 0.25), 0.1, cut=True)
    s.layer = "straps"
    for y in (-7.4, 7.4):
        s.box("root", "strap", (0, y, 8.3), (5.6, 1.1, 8.7), 1.0)
        s.box("root", "steel", (5.6, y, 12.6), (0.5, 1.5, 1.3), 0.25)
    s.box("root", "strap", (0, 0, 17.6), (1.0, 3.4, 1.4), 0.8)
    s.layer = "cross"
    for side in (-1, 1):  # readable from wherever it is found
        s.box("root", "cross", (side * 5.1, 0, 7.4), (0.5, 3.9, 1.3), 0.15)
        s.box("root", "cross", (side * 5.1, 0, 7.4), (0.5, 1.3, 3.9), 0.15)
        s.box("root", "cross", (0, side * 12.5, 7.4), (3.2, 0.5, 1.1), 0.15)
        s.box("root", "cross", (0, side * 12.5, 7.4), (1.1, 0.5, 3.2), 0.15)


def stim(s: Sculpt) -> None:
    s.layer = "case"
    s.box("root", "case", (0, 0, 7.6), (3.4, 6.2, 7.6), 1.2)
    s.box("root", "", (0, 0, 12.0), (9, 20, 0.22), 0.1, cut=True)
    s.layer = "cross"
    for side in (-1, 1):
        s.box("root", "cross", (side * 3.3, 0, 6.2), (0.45, 3.1, 1.05), 0.12)
        s.box("root", "cross", (side * 3.3, 0, 6.2), (0.45, 1.05, 3.1), 0.12)
    s.box("root", "steel", (3.3, 0, 12.0), (0.5, 1.2, 0.9), 0.2)


def potion(s: Sculpt) -> None:
    s.layer = "flask"
    s.ball("root", "potion", (0, 0, 6.4), 5.9)
    s.cone("root", "potion", (0, 0, 10), (0, 0, 14), 2.2, 1.5, 2.0)
    s.cone("root", "flask", (0, 0, 14), (0, 0, 18.4), 1.5, 1.35, 0.8)
    s.tube("root", "flask", (0, 0, 17.8), (0, 0, 18.9), 2.1, 0.4, k=0.4)
    s.layer = "cork"
    s.tube("root", "cork", (0, 0, 18.4), (0, 0, 21), 1.25, 0.3)
    s.layer = "ring"
    s.tube("root", "gold", (0, 0, 11.6), (0, 0, 12.6), 2.5, 0.3)


def helmet(s: Sculpt) -> None:
    import torch

    s.layer = "shell"
    s.shell("root", "olive", (0, 0, 8), (7.4, 6.6, 8.4), 0.6, lambda q: -q[..., 2] - 4.6)
    s.box("root", "", (7, 0, 4.0), (5, 4.4, 4.4), 1.6, cut=True, k=0.4)
    s.tube("root", "gunmetal", (0, 0, 2.9), (0, 0, 4.1), 7.6, 0.4, hole=6.0, k=0.3)
    s.box("root", "", (7, 0, 4.0), (5, 4.2, 4.2), 1.6, cut=True, k=0.1)
    s.box("root", "gunmetal", (-0.3, 0, 16.2), (5.2, 0.9, 0.8), 0.4)
    s.layer = "visor"
    s.shell("root", "blue", (0.2, 0, 8), (6.9, 6.1, 7.9), 0.25, lambda q: torch.maximum(-q[..., 0] + 3.5, (q[..., 2] + 0.6).abs() - 2.6))


def vest(s: Sculpt) -> None:
    """The marine's own breastplate, with nobody in it."""
    worn = trooper.body("marine")
    drop = np.array([0, 0, 38.8])
    for part in worn.parts:
        if part.layer in ("vest", "pauldron", "collar") or (part.layer == "plates" and part.bone == 1):
            lowered = lambda p, f=part.f: f(p + t(drop))  # noqa: E731
            s.parts.append(replace(part, f=lowered, bone=0, centre=part.centre - drop))
    s.mats = {**worn.mats, **s.mats}


def ammo_box(s: Sculpt) -> None:
    s.layer = "box"
    s.box("root", "olive", (0, 0, 7.6), (5.6, 12.4, 7.6), 0.7)
    s.box("root", "", (0, 0, 12.4), (9, 20, 0.25), 0.1, cut=True)
    s.box("root", "gunmetal", (5.7, 0, 12.2), (0.5, 1.8, 1.8), 0.25)
    s.box("root", "olive", (0, 0, 16.4), (1.1, 4.6, 0.8), 0.6)
    s.layer = "stencil"
    for i, y in enumerate((-6.6, -4.4, -2.2, 2.2, 4.4, 6.6)):
        s.box("root", "stripe", (5.5, y, 6.2), (0.25, 0.7, 2.1 - 0.5 * (i % 2)), 0.08)


def shell_box(s: Sculpt) -> None:
    s.layer = "box"
    s.box("root", "case", (0, -2.6, 6.2), (5.4, 11.2, 6.2), 0.8)
    s.box("root", "red", (5.2, -2.6, 6.4), (0.4, 9.4, 2.2), 0.15)
    s.layer = "open"
    s.box("root", "leather", (0, 10.6, 5.6), (5.0, 3.6, 5.6), 0.5)
    for i, x in enumerate((-3.0, 0, 3.0)):
        for y in (9.2, 12.2):
            s.tube("root", "red" if (i + int(y)) % 3 else "brass", (x, y, 9), (x, y, 13.4), 1.25, 0.25)


def backpack(s: Sculpt) -> None:
    s.layer, s.k = "pack", 0.8
    s.box("root", "leather", (0, 0, 15), (5.0, 9.4, 14.6), 3.0)
    s.ball("root", "leather", (0.6, 0, 27), (5.6, 9.4, 5.4))
    for y in (-4.6, 4.6):
        s.box("root", "leather", (5.0, y, 9.4), (2.0, 3.6, 5.4), 1.4, k=0.4)
    s.layer, s.k = "straps", 0
    for y in (-4.6, 4.6):
        s.box("root", "strap", (4.2, y, 22.4), (2.4, 1.0, 7.6), 0.5, rot(0, -8, 0))
        s.box("root", "steel", (7.0, y, 15.8), (0.5, 1.4, 1.1), 0.25)
        s.box("root", "strap", (5.1, y, 9.4), (2.3, 0.7, 5.5), 0.4)


def candelabra(s: Sculpt) -> None:
    s.layer, s.k = "gold", 0.5
    for a in (0, 120, 240):
        x, y = np.cos(np.radians(a)), np.sin(np.radians(a))
        s.chain("root", "gold", [(0, 0, 9), (x * 6, y * 6, 5), (x * 10.5, y * 10.5, 2.0)], [2.2, 1.7, 2.0])
        s.ball("root", "gold", (x * 10.5, y * 10.5, 2.0), 2.4)
    turns = [(1.3 * np.cos(i * 0.75), 1.3 * np.sin(i * 0.75), 9 + i * 1.5) for i in range(26)]
    s.chain("root", "gold", turns, [1.5] * 26)
    s.chain("root", "gold", [(-x, -y, z) for x, y, z in turns], [1.5] * 26)
    s.ball("root", "gold", (0, 0, 48), 3.2)
    for q in (-1, 1):
        s.chain("root", "gold", [(0, 0, 47), (0, q * 5, 45.5), (0, q * 9.6, 47.5), (0, q * 10.6, 53)], [1.3, 1.2, 1.1, 1.1])
    for y, z in ((-10.6, 54), (0, 58), (10.6, 54)):
        s.layer, s.k = "gold", 0.5
        s.cone("root", "gold", (0, y, z - 5), (0, y, z - 1.5), 1.0, 1.2)
        s.tube("root", "gold", (0, y, z - 1.6), (0, y, z - 0.2), 3.1, 0.5)
        s.layer, s.k = "wax", 0
        s.tube("root", "wax", (0, y, z - 0.5), (0, y, z + 6.5), 1.6, 0.5)
        s.layer = "flame"
        s.cone("root", "flame", (0, y, z + 7.8), (0, y, z + 10.8), 0.85, 0.15)


def gibs(s: Sculpt) -> None:
    rng = np.random.default_rng(4)
    s.layer, s.k = "meat", 1.6
    s.ball("root", "meat", (0, 0, 0.2), (15, 12, 1.1))
    for _ in range(26):
        a, d, r = rng.uniform(0, 6.28), rng.uniform(0, 13), rng.uniform(0.9, 3.0)
        s.ball("root", "meat", (np.cos(a) * d * 1.2, np.sin(a) * d, r * 0.4), (r * 1.3, r, r * 0.8), rot(0, 0, rng.uniform(0, 180)))
    s.layer, s.k = "bone", 0.2
    for i in range(5):
        y = -4 + i * 2.1
        s.chain("root", "bone", [(-1, y, 1.2), (2, y + 0.3, 5.2 - abs(i - 2)), (5.5, y + 0.7, 4.6 - abs(i - 2)), (7.2, y + 1, 1.5)], [0.55, 0.5, 0.45, 0.3])
    s.cone("root", "bone", (-9, 5, 1.3), (-3, 9, 1.8), 0.75)


def pillar(s: Sculpt) -> None:
    """Open coil column: a cage around live wires."""
    rng = np.random.default_rng(9)
    s.layer = "base"
    s.tube("root", "gunmetal", (0, 0, 0), (0, 0, 8), 18.5, 1.2)
    s.tube("root", "gunmetal", (0, 0, 6), (0, 0, 38), 14.4, 0.6)
    for i in range(12):
        a = np.radians(i * 30)
        s.tube("root", "", (14.6 * np.cos(a), 14.6 * np.sin(a), 11), (14.6 * np.cos(a), 14.6 * np.sin(a), 34), 1.7, 0.4, cut=True, k=0.4)
    for z in (37.5, 41.5, 45.5):
        s.tube("root", "steel", (0, 0, z), (0, 0, z + 2.4), 16.6, 0.8)
    s.layer = "cap"
    s.tube("root", "gunmetal", (0, 0, 143.5), (0, 0, 153.4), 18.5, 1.2)
    s.tube("root", "steel", (0, 0, 139), (0, 0, 143), 15.6, 0.8)
    s.layer = "cage"
    for i in range(8):
        a = np.radians(i * 45)
        s.cone("root", "steel", (13 * np.cos(a), 13 * np.sin(a), 46), (13 * np.cos(a), 13 * np.sin(a), 141), 1.15)
    for z in (70, 94, 118):
        s.tube("root", "gunmetal", (0, 0, z - 0.9), (0, 0, z + 0.9), 14.2, 0.5, hole=11.6)
    s.layer, s.k = "core", 0.8
    s.cone("root", "bore", (0, 0, 44), (0, 0, 142), 4.6)
    s.layer, s.k = "wires", 0.3
    for i in range(7):
        a, pts = rng.uniform(0, 6.28), []
        for z in np.linspace(44, 142, 16):
            a += rng.uniform(-0.9, 0.9)
            r = rng.uniform(4.6, 7.6)
            pts.append((r * np.cos(a), r * np.sin(a), z))
        s.chain("root", "arc" if i % 2 else "arcblue", pts, [0.55] * len(pts))


def casing(s: Sculpt) -> None:
    s.tube("root", "brass", (-0.45, 0, 0), (0.45, 0, 0), 0.2, 0.05)
    s.tube("root", "bore", (0.3, 0, 0), (0.6, 0, 0), 0.14, 0.01, cut=True)


def hull(s: Sculpt) -> None:
    s.tube("root", "brass", (-1.15, 0, 0), (-0.55, 0, 0), 0.43, 0.06)
    s.tube("root", "red", (-0.6, 0, 0), (1.1, 0, 0), 0.4, 0.06)
    s.tube("root", "bore", (0.6, 0, 0), (1.4, 0, 0), 0.3, 0.02, cut=True)


def chunk(s: Sculpt) -> None:
    s.k = 0.9
    s.ball("root", "meat", (0, 0, 0), (1.9, 1.3, 1.1))
    s.ball("root", "meat", (1.0, 0.8, 0.3), 1.0)
    s.ball("root", "meat", (-1.0, -0.6, -0.2), (1.1, 0.8, 0.9))
    s.cone("root", "bone", (1.0, 0.2, 0.2), (3.0, 0.5, 0.7), 0.42, 0.3, k=0.1)


def shard(s: Sculpt) -> None:
    s.box("root", "drum", (0, 0, 0), (3.0, 1.9, 0.28), 0.15, rot(6, 0, 20))
    s.box("root", "drum", (1.9, 1.2, 0.6), (1.5, 1.2, 0.28), 0.15, rot(-30, 20, 0), k=0.4)


def rocket(s: Sculpt) -> None:
    s.cone("root", "case", (3, 0, 9), (8.5, 0, 9), 1.5, 0.3)
    s.tube("root", "olive", (-7, 0, 9), (3.4, 0, 9), 1.5, 0.3)
    s.tube("root", "red", (1.4, 0, 9), (2.6, 0, 9), 1.62, 0.1)
    s.tube("root", "flame", (-7.6, 0, 9), (-6.6, 0, 9), 1.1, 0.2)
    for a in (45, 135, 225, 315):
        o = np.array([0, np.cos(np.radians(a)), np.sin(np.radians(a))]) * 2.3
        s.box("root", "gunmetal", (-5.6, o[1], 9 + o[2]), (1.6, 1.1, 0.14), 0.1, rot(a, 0, 0))


def carried(s: Sculpt, build, scale: float, turn: np.ndarray, at: tuple) -> None:  # noqa: ANN001
    """A first-person weapon lying on the floor: `scale` map units to each of its own."""
    import hands

    held = Sculpt(hands.RIG.names, hands.MATS)
    build(held)
    m, o = t(turn), t(at)
    for part in held.parts:
        lying = lambda p, f=part.f: f((p - o) @ m / scale) * scale  # noqa: E731
        s.parts.append(replace(part, f=lying, bone=0, k=part.k * scale, centre=turn @ part.centre * scale + np.asarray(at, float), reach=part.reach * scale))
    s.mats = {**held.mats, **{k: v for k, v in s.mats.items() if k not in held.mats}}


ASIDE = rot(0, 0, 90)


def minigun(s: Sculpt) -> None:
    import hands

    def whole(g: Sculpt) -> None:
        hands.chaingun(g)
        g.layer, g.k = "stock", 0
        g.box("root", "black", (-11.5, 0, 2.0), (3.0, 1.7, 2.0), 0.4)
        g.box("root", "wood", (-5.4, 0, -2.4), (2.6, 1.5, 0.9), 0.3)
        for x in (-13.6, -5.0):
            g.box("root", "black", (x, 0, -2.8 if x < -9 else -4.4), (0.7, 0.8, 2.4), 0.3, rot(0, 16, 0))
        g.chain("root", "grey", [(-12.5, 0, 4), (-11.5, 0, 6.6), (-6.5, 0, 6.6), (-5.5, 0, 4)], [0.4, 0.4, 0.4, 0.4])

    carried(s, whole, 1.62, ASIDE @ rot(12, 0, 0), (0, -3, 7.4))


def chainsaw(s: Sculpt) -> None:
    import hands

    carried(s, hands.engine, 2.25, ASIDE @ rot(8, 3, 0), (0, -17, 6.0))


def bazooka(s: Sculpt) -> None:
    import hands

    def whole(g: Sculpt) -> None:
        hands.launcher(g)
        g.layer, g.k = "grips", 0
        for x in (-3.5, 5.5):
            g.box("root", "black", (x, 0, -2.4), (0.75, 0.8, 2.0), 0.3, rot(0, 18, 0))
        g.tube("root", "grey", (-10.5, 0, 2.0), (-7.6, 0, 2.0), 3.4, 0.3, hole=2.4)

    carried(s, whole, 2.1, ASIDE @ rot(70, 0, 0), (0, -3, 7.2))


def soul(s: Sculpt) -> None:
    """A blue orb with a face pressing out of it."""
    s.layer, s.k = "orb", 1.1
    s.ball("root", "soul", (0, 0, 15), 10.4)
    for z, half, out in ((19.3, 6.0, 9.2), (9.0, 2.6, 9.6)):  # brow and chin
        s.ball("root", "soul", (out - 1.4, 0, z), (2.4, half, 1.5))
    s.ball("root", "soul", (9.9, 0, 15.2), (1.9, 1.2, 2.9), rot(0, -12, 0))
    for q in (-1, 1):
        s.ball("root", "soul", (8.2, q * 4.3, 12.9), (2.1, 2.0, 2.4))
        s.ball("root", "", (10.2, q * 3.5, 16.8), (2.0, 2.0, 1.05), rot(q * 14, 0, 0), cut=True, k=0.6)
    s.ball("root", "", (10.6, 0, 10.9), (2.4, 2.5, 1.5), cut=True, k=0.6)
    s.layer, s.k = "light", 0
    for q in (-1, 1):
        s.ball("root", "soulfire", (8.0, q * 3.4, 16.8), (0.9, 1.3, 0.62), rot(q * 14, 0, 0))
    s.ball("root", "soulfire", (7.6, 0, 10.9), (0.9, 1.8, 0.9))


def blur(s: Sculpt) -> None:
    """The sphere of partial invisibility: an eye turning inside two rings."""
    s.layer, s.k = "outer", 0
    for z in (-1.6, 1.6):
        s.tube("root", "rubyshell", (z - 0.8, 0, 15), (z + 0.8, 0, 15), 11.2, 0.5, hole=8.6)
    s.tube("root", "steel", (-0.9, 0, 15), (0.9, 0, 15), 10.9, 0.2, hole=8.9)
    for a in range(0, 360, 45):
        c, d = np.cos(np.radians(a)), np.sin(np.radians(a))
        s.box("root", "steel", (0, 10.9 * c, 15 + 10.9 * d), (3.1, 0.8, 0.8), 0.2, rot(a, 0, 0))
    s.layer = "inner"
    s.ball("root", "bluecore", (0, 0, 15), 7.4)
    for q in (-1, 1):
        s.tube("root", "", (q * 6.0, 0, 15), (q * 9, 0, 15), 4.2, 0.3, cut=True, k=0.3)
    s.layer = "iris"
    for q in (-1, 1):
        s.tube("root", "steel", (q * 5.6, 0, 15), (q * 6.5, 0, 15), 4.1, 0.2, hole=2.9)
        s.ball("root", "ruby", (q * 4.4, 0, 15), (2.0, 2.8, 2.8))


def suit(s: Sculpt) -> None:
    """Radiation suit, standing up by itself."""
    s.grit, s.detail = 0.7, 0.9
    s.layer, s.k = "suit", 2.0
    s.ball("root", "hazard", (0, 0, 43), (4.4, 7.2, 8.0))
    s.ball("root", "hazard", (0.2, 0, 33), (4.3, 6.4, 7.0))
    s.cone("root", "hazard", (0, 0, 49), (0, 0, 52), 4.6, 3.6)
    s.mirrored = True
    s.cone("root", "hazard", (0, 3.3, 28), (0.4, 3.9, 10), 3.9, 3.0)
    s.ball("root", "hazard", (-0.2, 6.6, 46.5), 3.5)
    s.cone("root", "hazard", (-0.2, 7.4, 46), (0.6, 9.0, 27), 2.9, 2.2)
    s.layer, s.k = "bands", 0
    s.tube("root", "orangeband", (0.5, 8.75, 29.6), (0.6, 8.9, 27.4), 2.75, 0.3)
    s.tube("root", "orangeband", (0.3, 3.8, 12.6), (0.4, 3.9, 10.6), 3.5, 0.3)
    s.layer, s.k = "gloves", 0.7
    s.ball("root", "rubberboot", (0.9, 9.1, 23.8), (1.5, 1.3, 3.0))
    s.layer = "boots"
    s.tube("root", "rubberboot", (0.3, 3.9, 2.5), (0.3, 3.9, 11), 3.3, 0.6)
    s.ball("root", "rubberboot", (2.6, 4.1, 2.4), (5.4, 2.9, 2.4))
    s.box("root", "rubberboot", (1.9, 4.1, 0.7), (5.4, 2.9, 0.7), 0.5)
    s.mirrored = False
    s.layer, s.k = "collar", 0
    s.tube("root", "rubberboot", (0, 0, 52.5), (0, 0, 55.5), 4.3, 0.5, hole=3.2)
    s.tube("root", "bore", (0, 0, 52), (0, 0, 54.2), 3.3, 0.1)
    s.layer = "zip"
    s.box("root", "steel", (4.5, 0, 40), (0.35, 0.45, 9.5), 0.15, rot(0, 1, 0))
    s.box("root", "orangeband", (4.5, 3.4, 45), (0.5, 1.7, 1.3), 0.2, rot(0, 0, 18))


def tracker(s: Sculpt) -> None:
    """Computer map: a green scope in a field case."""
    s.layer, s.k = "case", 0
    s.box("root", "olive", (0, 0, 15), (3.6, 13.2, 14.0), 1.6)
    s.box("root", "", (4.2, 0, 15.8), (1.8, 10.6, 10.9), 0.6, cut=True, k=0.3)
    s.box("root", "", (-4.2, 0, 15.8), (1.8, 10.6, 10.9), 0.6, cut=True, k=0.3)
    s.box("root", "gunmetal", (0, 0, 16.2), (2.9, 9.9, 10.0), 0.4)
    s.layer = "trim"
    for q in (-1, 1):
        for y in (-11.6, 11.6):
            for z in (3, 27):
                s.tube("root", "steel", (q * 3.2, y, z), (q * 3.95, y, z), 0.7, 0.15)
        s.tube("root", "steel", (q * 2.6, 0, 17), (q * 3.9, 0, 17), 8.2, 0.3, hole=7.2)
        s.box("root", "ruby", (q * 3.0, 0, 6.6), (0.6, 2.2, 0.8), 0.2)
        for y in (-5.6, 5.6):
            s.box("root", "sight", (q * 3.0, y, 6.6), (0.5, 1.0, 0.5), 0.15)
    s.layer = "scope"
    for q in (-1, 1):
        s.ball("root", "scope", (q * 2.2, 0, 17), (1.0, 7.3, 7.3))
    s.layer = "trace"
    for q in (-1, 1):
        for r in (2.6, 5.2):
            s.tube("root", "trace", (q * 2.8, 0, 17), (q * (3.42 - 0.08 * r), 0, 17), r + 0.14, 0.04, hole=r - 0.14)
        s.box("root", "trace", (q * 2.9, 0, 17), (0.42, 0.14, 6.6), 0.04)
        s.box("root", "trace", (q * 2.9, 0, 17), (0.42, 6.6, 0.14), 0.04)
        for y, z in ((3.1, 19.6), (-2.0, 14.1), (-3.9, 19.0)):
            s.ball("root", "trace", (q * 2.95, y, z), 0.6)
    s.layer = "handle"
    s.chain("root", "polymer", [(0, -6, 28.5), (0, -5, 31.6), (0, 5, 31.6), (0, 6, 28.5)], [0.9] * 4)


def goggles(s: Sculpt) -> None:
    """Light-amplification visor with two red lenses."""
    s.layer, s.k = "body", 0.5
    s.box("root", "steel", (0, 0, 7.6), (4.0, 11.8, 4.2), 1.5)
    s.box("root", "steel", (-1.2, 0, 11.3), (3.4, 9.6, 1.5), 0.8)
    s.ball("root", "", (1.5, 0, 2.6), (6, 2.6, 2.8), cut=True, k=0.5)
    s.box("root", "", (-4.4, 0, 7.4), (3.4, 9.8, 3.2), 1.0, cut=True, k=0.4)
    s.layer, s.k = "barrels", 0.1
    for q in (-1, 1):
        s.tube("root", "gunmetal", (3.0, q * 5.6, 7.3), (6.6, q * 5.6, 7.3), 3.6, 0.4, hole=2.8)
        s.ball("root", "ruby", (4.6, q * 5.6, 7.3), (1.4, 2.95, 2.95))
        s.box("root", "polymer", (-1.5, q * 12.2, 8.2), (2.6, 0.7, 2.0), 0.3)
    s.box("root", "bluelamp", (4.0, 0, 10.0), (0.5, 1.6, 0.5), 0.2)


def key(s: Sculpt) -> None:
    """Security card: a stepped plate with a chip, bright lines let into both faces."""
    s.layer, s.k = "card", 0
    s.box("root", "keybody", (0, -1.6, 9.5), (0.95, 5.4, 9.3), 0.4)
    s.box("root", "keybody", (0, 4.6, 6.4), (0.95, 3.4, 6.2), 0.4, k=0.1)
    for q in (-1, 1):
        s.box("root", "", (q * 1.1, -1.6, 10.0), (0.35, 4.3, 7.9), 0.1, cut=True)
        s.box("root", "", (q * 1.1, 5.0, 6.4), (0.35, 2.2, 4.9), 0.1, cut=True)
    s.layer = "lines"
    for q in (-1, 1):
        for y, z0, z1 in ((-4.9, 3, 17), (-2.9, 6, 17), (-0.9, 3, 12), (1.1, 8, 17)):
            s.box("root", "keylight", (q * 0.78, y, (z0 + z1) / 2), (0.24, 0.42, (z1 - z0) / 2), 0.1)
        for z in (3.4, 5.8, 8.2):
            s.box("root", "keylight", (q * 0.78, 5.0, z), (0.24, 1.7, 0.42), 0.1)
        s.box("root", "gold", (q * 0.78, -0.9, 14.6), (0.3, 1.2, 1.5), 0.1)
    s.box("root", "steel", (0, -1.6, 19.0), (1.15, 2.6, 0.7), 0.2)


def torch_stand(s: Sculpt) -> None:
    """Wrought stand with a brazier of coals; the fire itself is the game's."""
    s.layer, s.k = "foot", 0.5
    s.ball("root", "gold", (0, 0, 2.0), (9.0, 9.0, 3.0))
    for i in range(6):
        a = np.radians(i * 60)
        s.ball("root", "gold", (9.2 * np.cos(a), 9.2 * np.sin(a), 1.7), 2.1)
    s.cone("root", "gold", (0, 0, 3), (0, 0, 9), 4.4, 2.0)
    s.layer, s.k = "pole", 0.2
    for side in (0, np.pi):
        s.chain("root", "rust", [(0.95 * np.cos(i * 0.6 + side), 0.95 * np.sin(i * 0.6 + side), 8 + i * 1.9) for i in range(28)], [1.25] * 28)
    for z in (9, 34, 59):
        s.tube("root", "gold", (0, 0, z), (0, 0, z + 1.8), 2.7, 0.5)
    s.layer, s.k = "bowl", 0
    s.cone("root", "gunmetal", (0, 0, 61), (0, 0, 66), 2.4, 5.6)
    s.tube("root", "", (0, 0, 66), (0, 0, 76), 9, 0.2, cut=True)
    s.ball("root", "", (0, 0, 67), (4.9, 4.9, 3.4), cut=True)
    for i in range(6):
        a = np.radians(i * 60)
        c, d = np.cos(a), np.sin(a)
        s.chain("root", "gunmetal", [(5.0 * c, 5.0 * d, 64), (6.4 * c, 6.4 * d, 68), (5.4 * c, 5.4 * d, 71.5)], [0.75, 0.6, 0.25], k=0.3)
    s.layer, s.k = "coals", 0.3
    rng = np.random.default_rng(3)
    for _ in range(16):
        a, r = rng.uniform(0, 6.28), rng.uniform(0, 3.6)
        s.ball("root", "ember", (r * np.cos(a), r * np.sin(a), 65 + rng.uniform(0, 1.4)), rng.uniform(1.0, 1.7))


def candle(s: Sculpt) -> None:
    s.layer, s.k = "dish", 0.5
    s.tube("root", "gunmetal", (0, 0, 0), (0, 0, 0.9), 7.2, 0.4)
    s.tube("root", "gunmetal", (0, 0, 0.6), (0, 0, 1.9), 7.4, 0.3, hole=6.4)
    s.tube("root", "gunmetal", (0, 0, 0.5), (0, 0, 3.0), 2.9, 0.4)
    s.layer, s.k = "wax", 0.5
    s.tube("root", "tallow", (0, 0, 1), (0, 0, 13.2), 2.0, 0.5)
    for a, drop in ((20, 7), (130, 4), (235, 9)):
        x, y = 1.9 * np.cos(np.radians(a)), 1.9 * np.sin(np.radians(a))
        s.chain("root", "tallow", [(x * 0.8, y * 0.8, 12.9), (x, y, 12.2), (x * 1.06, y * 1.06, 12.4 - drop)], [0.5, 0.5, 0.65])
    s.layer = "wick"
    s.cone("root", "bore", (0, 0, 13), (0, 0, 14.4), 0.25)
    s.layer, s.k = "flame", 0
    s.cone("root", "flame", (0, 0, 14.9), (0, 0, 17.6), 0.85, 0.15)


def warhead(s: Sculpt) -> None:
    """A rocket standing on its fins."""
    s.place(np.column_stack([[0, 0, 1.0], [0, 1.0, 0], [-1.0, 0, 0]]), (0, 0, 15.5))
    s.layer = "rocket"
    s.cone("root", "warpaint", (5, 0, 0), (13.5, 0, 0), 4.2, 0.9)
    s.tube("root", "warpaint", (-11, 0, 0), (5.6, 0, 0), 4.3, 0.5)
    for x in (4.6, -6.2):
        s.tube("root", "steel", (x, 0, 0), (x + 1.1, 0, 0), 4.55, 0.2)
    s.tube("root", "stripe", (0.4, 0, 0), (2.0, 0, 0), 4.42, 0.1)
    s.tube("root", "gunmetal", (-14.5, 0, 0), (-10.6, 0, 0), 3.0, 0.4, hole=2.2)
    s.layer = "fins"
    for a in (45, 135, 225, 315):
        c, d = np.cos(np.radians(a)), np.sin(np.radians(a))
        s.box("root", "olive", (-10.6, 5.4 * c, 5.4 * d), (4.4, 2.0, 0.35), 0.2, rot(a, 0, 0))
    s.place()


def rocket_box(s: Sculpt) -> None:
    s.layer = "box"
    s.box("root", "warpaint", (0, 0, 9.2), (7.0, 20.5, 9.2), 0.8)
    s.box("root", "", (0, 0, 15.4), (12, 30, 0.25), 0.1, cut=True)
    for q in (-1, 1):
        s.box("root", "", (q * 7.2, 0, 7.6), (0.5, 14.6, 5.4), 0.2, cut=True)
    s.box("root", "warpaint", (0, 0, 19.0), (5.6, 19.0, 0.8), 0.5)
    s.layer = "fittings"
    for q in (-1, 1):
        for y in (-10.5, 10.5):
            s.box("root", "steel", (q * 7.0, y, 15.4), (0.6, 1.3, 1.7), 0.25)
        for y in (-18.6, 18.6):
            s.box("root", "olive", (q * 6.9, y, 8.5), (0.6, 1.1, 8.3), 0.25)
        # Three rockets stencilled side by side.
        for y in (-7.5, 0, 7.5):
            s.box("root", "stripe", (q * 6.75, y - 0.9, 7.4), (0.3, 2.2, 0.95), 0.1)
            s.cone("root", "stripe", (q * 6.7, y + 1.2, 7.4), (q * 6.7, y + 3.0, 7.4), 0.95, 0.2)
            s.box("root", "stripe", (q * 6.75, y - 2.9, 7.4), (0.3, 0.6, 1.7), 0.1)


KEYS = {"blue": (24, 60, 255), "red": (255, 24, 16), "yellow": (255, 176, 20)}
KINDS = {
    "rocket": (rocket, 0.3, [((-6, 0, 9), (6, 0, 9), 1.5, "olive")]),
    "pillar": (pillar, 0.85, [((0, 0, 4), (0, 0, 32), 14.0, "gunmetal"), ((0, 0, 46), (0, 0, 138), 6.0, "arcblue"), ((0, 0, 147), (0, 0, 148), 14.0, "gunmetal")]),
    "casing": (casing, 0.07, []),
    "hull": (hull, 0.12, []),
    "chunk": (chunk, 0.3, []),
    "shard": (shard, 0.3, []),
    "barrel": (barrel, 0.55, [((0, 0, 9), (0, 0, 28), 10.3, "drum")]),
    "lamp": (lamp, 0.45, [((0, 0, 3), (0, 0, 4), 7.0, "gunmetal"), ((0, 0, 8), (0, 0, 44), 4.9, "gunmetal")]),
    "clip": (clip, 0.28, [((0, 0, 2), (0, 0, 10), 2.4, "gunmetal")]),
    "shells": (shells, 0.28, [((0, -5, 3), (0, 5, 3), 2.2, "red")]),
    "shotgun": (longarm("shotgun"), 0.36, [((0, -18, 2.4), (0, 14, 2.4), 1.7, "gunmetal")]),
    "rifle": (longarm("rifle"), 0.36, [((0, -18, 2.4), (0, 12, 2.4), 1.7, "gunmetal")]),
    "medikit": (medikit, 0.42, [((0, -6, 7), (0, 6, 7), 6.0, "case")]),
    "stim": (stim, 0.34, [((0, -1.5, 5), (0, 1.5, 9), 4.4, "case")]),
    "potion": (potion, 0.36, [((0, 0, 6.4), (0, 0, 6.5), 5.7, "potion"), ((0, 0, 11), (0, 0, 19), 1.7, "flask")]),
    "helmet": (helmet, 0.36, [((0, 0, 8.5), (-0.5, 0, 9), 6.8, "olive")]),
    "greenarm": (vest, 0.45, [((0, -3.5, 8.5), (0, 3.5, 8.5), 6.0, "olive")]),
    "bluearm": (vest, 0.45, [((0, -3.5, 8.5), (0, 3.5, 8.5), 6.0, "blue")]),
    "ammobox": (ammo_box, 0.42, [((0, -6.5, 7), (0, 6.5, 7), 5.8, "olive")]),
    "shellbox": (shell_box, 0.42, [((0, -7.5, 6), (0, 8, 6), 5.6, "case")]),
    "backpack": (backpack, 0.5, [((0, -2, 9), (0, 2, 22), 8.0, "leather")]),
    "candles": (candelabra, 0.42, [((0, 0, 6), (0, 0, 46), 2.4, "gold"), ((0, -10, 50), (0, 10, 50), 1.6, "gold"), ((0, 0, 3), (0, 0, 4), 7, "gold")]),
    "minigun": (minigun, 0.3, [((0, -20, 7.4), (0, 20, 7.4), 5.0, "gunmetal")]),
    "chainsaw": (chainsaw, 0.3, [((0, -20, 6), (0, 6, 6), 4.5, "gunmetal"), ((0, 6, 7), (0, 27, 7), 2.0, "steel")]),
    "bazooka": (bazooka, 0.3, [((0, -20, 7), (0, 22, 7), 5.5, "gunmetal")]),
    "soul": (soul, 0.3, [((0, 0, 15), (0, 0, 15.1), 10.2, "soul")]),
    "blur": (blur, 0.3, [((0, 0, 15), (0, 0, 15.1), 10.2, "bluecore")]),
    "suit": (suit, 0.4, [((0, 0, 8), (0, 0, 46), 5.0, "hazard")]),
    "tracker": (tracker, 0.3, [((0, -7, 15), (0, 7, 15), 7.0, "scope")]),
    "goggles": (goggles, 0.28, [((0, -7, 7.6), (0, 7, 7.6), 4.4, "steel")]),
    **{f"key{c}": (key, 0.2, [((0, -1.5, 5), (0, -1.5, 14), 4.0, "keybody")]) for c in KEYS},
    "torch": (torch_stand, 0.34, [((0, 0, 2), (0, 0, 3), 7.0, "gold"), ((0, 0, 8), (0, 0, 62), 1.9, "rust"), ((0, 0, 65), (0, 0, 66), 4.6, "ember")]),
    "candle": (candle, 0.24, [((0, 0, 1), (0, 0, 12), 2.0, "tallow")]),
    "warhead": (warhead, 0.3, [((0, 0, 4), (0, 0, 24), 4.2, "warpaint")]),
    "rocketbox": (rocket_box, 0.42, [((0, -12, 9), (0, 12, 9), 7.8, "warpaint")]),
    "gibs": (gibs, 0.45, [((-8, 0, 0.5), (8, 0, 0.5), 2.0, "meat")]),
}


def body(kind: str) -> Sculpt:
    s = Sculpt(RIG.names, dict(MATS))
    if colour := KEYS.get(kind[3:]):
        s.mats["keybody"] = Mat(tuple(c // 3 + 8 for c in colour), rough=0.35, metal=0.4, glow=0.1, wear=0.5, dirt=0)
        s.mats["keylight"] = Mat(colour, rough=0.3, glow=2.2, dirt=0)
    KINDS[kind][0](s)
    if kind == "bluearm":
        s.mats["armor"] = Mat((34, 70, 190), rough=0.35, metal=0.3, wear=0.7)
    return s


def poses(_: float = 0) -> dict[str, Pose]:
    return {"still": RIG.pose()}
