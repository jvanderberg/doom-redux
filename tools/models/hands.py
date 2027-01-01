"""First-person weapons and the hands that hold them, sculpted after the original weapon art.

Gun frame: barrel +x, left +y, sights +z, grip at the origin; one unit is about two centimetres.
Everything here is seen from behind and above at arm's length, so that is the side with the detail.
"""

from __future__ import annotations

import numpy as np
import torch

from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot, smin, t

RIG = Rig([("root", None, (0, 0, 0)), ("slide", "root", (0, 0, 3)), ("left", "root", (12, 1, 2)), ("trigger", "root", (2.2, 0, 1))])
MATS = {
    "blued": Mat((40, 42, 46), metal=0.9, rough=0.3, dirt=0, wear=0.55),
    "black": Mat((21, 22, 24), rough=0.46, dirt=0, wear=0.14, lumps=0),
    "grey": Mat((84, 87, 92), metal=0.75, rough=0.42, dirt=0, wear=0.5),
    "chrome": Mat((136, 139, 146), metal=1.0, rough=0.2, dirt=0, wear=0.2),
    "bore": Mat((4, 4, 4), rough=0.9, dirt=0, lumps=0),
    "wood": Mat((132, 74, 34), rough=0.4, dirt=0, wear=0.3, lumps=0.2),
    "glove": Mat((23, 23, 25), rough=0.72, dirt=0.2, lumps=0.25, crease=0.012),
    "rubber": Mat((16, 16, 17), rough=0.5, dirt=0, lumps=0, wear=0.1),
    "armour": Mat((50, 60, 37), metal=0.25, rough=0.46, dirt=0, lumps=0, wear=0.75),
    "steel": Mat((92, 94, 98), metal=0.85, rough=0.36, dirt=0, lumps=0, wear=0.5),
    "lamp": Mat((255, 120, 24), rough=0.5, dirt=0, lumps=0, glow=1.2),
    "red": Mat((150, 20, 14), rough=0.4, dirt=0, lumps=0, wear=0.4),
    "orange": Mat((206, 96, 18), rough=0.42, dirt=0, lumps=0, wear=0.5),
    "brass": Mat((196, 150, 62), metal=1.0, rough=0.25, dirt=0),
}
FLIP = np.diag([1.0, -1.0, 1.0])


def smax(a: torch.Tensor, b: torch.Tensor, k: float) -> torch.Tensor:
    return -smin(-a, -b, k)


def unit(v: np.ndarray) -> np.ndarray:
    return v / np.linalg.norm(v)


def frame(x: tuple, z: tuple) -> np.ndarray:
    """Axes of a hand whose fingers point along x, with the thumb side towards z."""
    a = unit(np.asarray(x, float))
    c = np.asarray(z, float)
    c = unit(c - a * (a @ c))
    return np.column_stack([a, np.cross(c, a), c])


def plate(s: Sculpt, bone: str, c: np.ndarray, along: np.ndarray, out: np.ndarray, size: tuple[float, float], thick: float = 0.11, wing: float = 0.3, mat: str = "armour") -> None:
    """Armour over a limb: a flat top between two sloping sides. `along` and `out` are its length and its outside."""
    d = unit(np.asarray(along, float))
    n = unit(np.asarray(out, float) - d * (np.asarray(out, float) @ d))
    w = np.cross(d, n)
    turn = np.column_stack([d, n, w])
    half, wide = size
    c = np.asarray(c, float)
    s.box(bone, mat, c, (half, thick, wide), 0.05, turn, k=0.03)
    for q in (-1, 1):
        lean = np.radians(48)
        slope = w * q * np.cos(lean) - n * np.sin(lean)
        face = n * np.cos(lean) + w * q * np.sin(lean)
        s.box(bone, mat, c + w * q * (wide - 0.02) + slope * wing, (half * 0.94, thick, wing), 0.05, np.column_stack([d, face, np.cross(d, face)]), k=0.03)


def bracer(s: Sculpt, bone: str, start: float, end: float, ra: float, rb: float, tag: str) -> None:
    """Eight-sided forearm guard in two overlapping sections, in a frame whose x runs to the elbow."""

    def prism(mat: str, x0: float, x1: float, grow: float, cut: bool = False) -> None:
        a, m = t(s.to((0, 0, 0))), t(s.m)

        def f(p: torch.Tensor) -> torch.Tensor:
            q = (p - a) @ m
            r = ra + (rb - ra) * (q[..., 0] - start) / (end - start) + grow
            y, z = q[..., 1].abs() * 1.12, q[..., 2].abs()
            sides = smax(smax(y, z, 0.1), (y + z) * 0.74, 0.1) - r
            return smax(sides, torch.maximum(x0 - q[..., 0], q[..., 0] - x1), 0.12) * 0.9

        centre = s.to(((x0 + x1) / 2, 0, 0))
        s.add(f, bone, mat, 0.03, cut, centre, (x1 - x0) / 2 + rb * 1.3 + grow)

    s.layer, s.k = f"{tag}bracer", 0.0
    prism("armour", start, start + 2.9, 0.12)
    prism("", start - 0.3, start + 0.9, -0.2, cut=True)
    prism("steel", start + 7.9, start + 8.35, 0.26)
    prism("steel", start + 2.7, start + 3.15, 0.0)
    prism("armour", start + 3.05, end, 0.16)
    mid = ra + (rb - ra) * 1.5 / (end - start)
    for axis in (np.array([0.0, 1, 0]), np.array([0.0, 0, 1])):
        for q in (-1, 1):
            up = axis * q
            side = np.cross([1.0, 0, 0], up)
            turn = np.column_stack([[1.0, 0, 0], up, side])
            r = mid / (1.12 if axis[1] else 1.0)
            at = np.array([start + 1.55, 0, 0]) + up * (r + 0.16)
            s.box(bone, "armour", at, (0.95, 0.13, 0.42), 0.06, turn, k=0.02)  # raised panel with a lamp let into it
            s.box(bone, "", at + up * 0.17, (0.7, 0.12, 0.17), 0.03, turn, cut=True, k=0.02)
            s.layer = f"{tag}bar"
            s.box(bone, "lamp", at + up * 0.06, (0.62, 0.08, 0.11), 0.05, turn)
            s.layer = f"{tag}bracer"
            for x in (0.35, 2.55):
                b = np.array([start + x, 0, 0]) + up * r
                s.tube(bone, "steel", b + up * 0.05, b + up * 0.22, 0.14, 0.04)
            # Further up: a steel rail on studs, with a slot either side.
            grow = (rb - ra) / (end - start)
            lie = turn @ rot(0, 0, np.degrees(np.arctan(grow)))
            at = np.array([start + 5.4, 0, 0]) + up * ((ra + grow * 5.4 + 0.16) / (1.12 if axis[1] else 1.0))
            s.box(bone, "steel", at + up * 0.1, (1.7, 0.14, 0.2), 0.05, lie)
            for x in (-1.25, 0, 1.25):
                b = at + lie @ np.array([x, 0.1, 0])
                s.tube(bone, "rubber", b, b + up * 0.24, 0.11, 0.03)
            for e in (-1, 1):
                s.box(bone, "", at + side * 0.55 * e, (1.5, 0.2, 0.09), 0.03, lie, cut=True, k=0.03)


def hand(
    s: Sculpt,
    bone: str,
    at: tuple,
    elbow: tuple,
    turn: np.ndarray | None = None,
    right: bool = False,
    trigger: bool = False,
    r: float = 0.75,
    cuff: float = 1.1,
    tag: str = "",
) -> None:
    """A gauntlet closed on a handle of radius `r`, whose axis is z and centre the origin: knuckles towards +x, palm behind.

    Plates ride on a black glove that shows at every joint. `elbow` is where the arm comes from; `cuff` how far up
    the wrist the forearm guard begins.
    """
    m = np.eye(3) if turn is None else turn
    if right:
        m = m @ FLIP
    at = np.asarray(at, float)
    s.place(m, at)
    g = r - 0.75
    rows = [1.62, 0.55, -0.52, -1.52]
    for i, z in enumerate(rows):
        big = [0.56, 0.58, 0.55, 0.49][i]
        out = [0.10, 0.25, 0.12, -0.18][i]
        knuckle = (0.15 + out, 1.95 + g, z * 0.98)
        if trigger and i == 0:
            joints = [knuckle, (2.25, 1.45, z - 0.25), (3.0, 0.45, z - 0.5), (2.55, -0.35, z - 0.55)]
        else:
            joints = [knuckle, (1.95 + out * 0.6 + g, 1.05 + g * 0.7, z), (1.95 + out * 0.4 + g, -0.35, z), (0.95 + g * 0.6, -1.2 - g, z + 0.02)]
        joints = [np.array(j, float) for j in joints]
        s.layer, s.k = f"{tag}finger{i}", 0.1
        s.chain(bone, "glove", joints, [big, big * 0.92, big * 0.86, big * 0.78])
        s.layer, s.k = f"{tag}plates{i}", 0.0
        for j, (a, b) in enumerate(zip(joints, joints[1:])):
            d = unit(b - a)
            n = np.cross([0, 0, 1.0], d)
            n = -n if n @ (a + b - np.array([0.6, 0, z]) * 2) < 0 else n
            length = np.linalg.norm(b - a)
            lift = big * (0.98 - 0.07 * j)
            tuck = d + n * -0.10  # the near end stands higher, over the next plate
            plate(s, bone, (a + b) / 2 + d * (0.16 if j == 0 else 0.04) + n * lift, tuck, n, (length / 2 - (0.34 if j == 0 else 0.17), big * 0.36), wing=big * 0.33)
        # Knuckle cap.
        n = unit(np.array([0.42, 0.9, 0]))
        plate(s, bone, joints[0] + n * big * 1.06 + [-0.08, 0, 0], [0.9, -0.42, 0], n, (0.34, big * 0.40), 0.16, big * 0.32, "steel")
    wrist = np.array([-4.3, 1.15, -0.55])
    # Palm: the glove under the plates, the heel of the hand and the web under the thumb.
    s.layer, s.k = f"{tag}palm", 0.7
    for i, z in enumerate(rows):
        s.cone(bone, "glove", wrist + [0.3, 0.1, 0.36 * (1.5 - i)], (0.1, 1.66 + g, z * 0.93), 0.88, 0.6)
    s.ball(bone, "glove", (-1.9, 0.5, 0.0), (1.95, 1.05, 1.62))
    s.ball(bone, "glove", (-1.9, 0.0, 0.8), (1.6, 0.9, 1.0), rot(0, -24, 0))
    s.cone(bone, "glove", (-1.6, 0.0, 1.4), (0.0, 1.35, 1.52), 0.5, 0.45)
    s.tube(bone, "", (0, 0, -6), (0, 0, 6), r * 0.94, 0.05, cut=True, k=0.1)
    # Back of the hand: one broad plate with a ridge, another over the side that faces up.
    s.layer, s.k = f"{tag}back", 0.0
    slope = np.array([2.9, 0.42, 0.0])
    plate(s, bone, (-1.85, 2.2 + g * 0.7, 0.0), slope, (0, 1, 0), (1.38, 1.02), 0.15, 0.5)
    plate(s, bone, (-1.95, 2.37 + g * 0.7, 0.0), slope, (0, 1, 0), (0.95, 0.36), 0.15, 0.2)
    s.box(bone, "", (-1.9, 2.52 + g * 0.7, 0.0), (0.62, 0.12, 0.12), 0.03, rot(0, 0, 8), cut=True, k=0.02)
    plate(s, bone, (-1.75, 0.95, 2.02), (2.6, 0.5, 0.25), (0, 0.15, 1), (0.95, 0.42), 0.13, 0.34)
    plate(s, bone, (-1.9, 0.9, -1.82), (2.6, 0.5, 0.1), (0, 0.15, -1), (1.05, 0.42), 0.13, 0.34)
    # Thumb.
    s.layer, s.k = f"{tag}thumb", 0.16
    thumb = [np.array(q, float) for q in [(-2.7, -0.25, 0.75), (-1.35, -1.05 - g * 0.5, 1.55), (0.35, -1.45 - g, 1.75), (1.65, -1.3 - g, 1.55)]]
    s.chain(bone, "glove", thumb, [0.88, 0.68, 0.58, 0.46])
    s.layer, s.k = f"{tag}thumbplates", 0.0
    for j, (a, b) in enumerate(zip(thumb, thumb[1:])):
        big = [0.74, 0.62, 0.52][j]
        n = np.array([-0.25, -0.62, 0.78])
        d = unit(b - a)
        n = unit(n - d * (n @ d))
        length = np.linalg.norm(b - a)
        plate(s, bone, (a + b) / 2 + n * big * 1.02 + d * 0.05, d - n * 0.1, n, (length / 2 - [0.2, 0.2, 0.1][j], big * 0.42), 0.12, big * 0.4)
    # From the wrist on, shapes follow the forearm.
    w = s.to(wrist)
    back = unit(np.asarray(elbow, float) - w)
    flat = m @ np.array([0.0, 1.0, 0.0])
    side = unit(flat - back * (flat @ back))
    s.place(np.column_stack([back, side, np.cross(back, side)]), w)
    length = float(np.linalg.norm(np.asarray(elbow, float) - w))
    # Ribbed rubber at the wrist, where it has to bend.
    s.layer, s.k = f"{tag}wrist", 0.12
    s.cone(bone, "glove", (-0.6, 0, 0), (cuff + 1.5, 0, 0), 1.0, 1.08)
    for i in range(4):
        x = -0.15 + i * 0.42
        s.tube(bone, "rubber", (x, 0, 0), (x + 0.22, 0, 0), 1.22 + 0.03 * i, 0.1)
    bracer(s, bone, cuff, length, 1.42, 1.5 + 0.075 * length, tag)
    s.place()


def near(s: Sculpt, gun: float, flesh: float = 0.1) -> None:
    """Mesh sizes: metal is meshed fine enough to keep its edges."""
    s.cells = {q.layer: gun if q.layer in ("gun", "slide", "guts") else flesh for q in s.parts}
    hard = ("plates", "back", "bracer", "bar")
    s.cells |= {q.layer: 0.05 if "bar" in q.layer else 0.09 if "bracer" in q.layer else 0.07 for q in s.parts if any(h in q.layer for h in hard)}


def pistol(s: Sculpt) -> None:
    """Service pistol with an open-topped slide and safety wings."""
    s.layer, s.k = "gun", 0.0
    lean = rot(0, 15, 0)
    s.box("root", "black", (-0.55, 0, -0.9), (1.05, 0.66, 3.3), 0.3, lean)
    s.box("root", "black", (-0.55, 0, -0.9), (0.62, 0.82, 2.6), 0.18, lean)
    s.box("root", "blued", (2.5, 0, 2.3), (4.6, 0.74, 0.55), 0.1)
    s.box("root", "blued", (-2.3, 0, 2.35), (0.85, 0.52, 0.3), 0.22, rot(0, 12, 0))
    s.chain("root", "blued", [(1.3, 0, 0.0), (3.3, 0, -0.25), (4.0, 0, 1.7)], [0.27, 0.27, 0.27])
    s.box("trigger", "blued", (2.2, 0, 0.95), (0.16, 0.2, 0.75), 0.1, rot(0, -14, 0))
    s.tube("root", "chrome", (0.2, 0, 4.18), (8.35, 0, 4.18), 0.47, 0.08)
    s.tube("root", "bore", (7.6, 0, 4.18), (8.6, 0, 4.18), 0.3, 0.02, cut=True)
    s.tube("root", "blued", (3.0, 0, 3.15), (7.9, 0, 3.15), 0.33, 0.05)
    # Hammer, standing behind the slide.
    s.box("root", "blued", (-2.95, 0, 3.55), (0.34, 0.2, 0.62), 0.1, rot(0, -28, 0))
    s.tube("root", "blued", (-3.12, -0.22, 4.1), (-3.12, 0.22, 4.1), 0.36, 0.06, hole=0.15)
    s.layer = "slide"
    s.box("slide", "blued", (2.55, 0, 3.75), (5.15, 1.0, 1.0), 0.09)
    for q in (-1, 1):
        s.box("slide", "", (2.6, q * 1.06, 4.86), (6.5, 0.42, 0.42), 0.02, rot(q * 45, 0, 0), cut=True)
        s.box("slide", "", (3.3, q * 1.12, 3.15), (6.5, 0.24, 0.16), 0.03, cut=True)
        for i in range(7):
            s.box("slide", "", (-2.15 + i * 0.3, q * 1.05, 3.75), (0.07, 0.18, 0.85), 0.02, cut=True)
        # Safety lever: pivot and a ribbed wing.
        s.tube("slide", "blued", (-1.35, q * 0.9, 4.0), (-1.35, q * 1.22, 4.0), 0.4, 0.06)
        s.box("slide", "blued", (-0.95, q * 1.3, 4.12), (0.62, 0.22, 0.2), 0.08, rot(0, -14, q * -9))
        s.box("slide", "blued", (-0.45, q * 1.42, 4.24), (0.16, 0.22, 0.26), 0.06, rot(0, -14, q * -9))
    # The cut-away top, running almost to the muzzle.
    s.box("slide", "", (3.6, 0, 4.85), (3.0, 0.6, 0.92), 0.12, cut=True)
    s.box("slide", "bore", (1.45, -0.7, 4.45), (0.95, 0.55, 0.5), 0.08, cut=True)
    s.tube("slide", "", (6, 0, 4.18), (9, 0, 4.18), 0.53, 0.02, cut=True)
    s.box("slide", "blued", (-1.15, 0, 4.72), (1.35, 0.5, 0.12), 0.05)
    for i in range(9):
        s.box("slide", "", (-0.95 + i * 0.16, 0, 4.88), (0.035, 0.6, 0.06), 0.01, cut=True)
    s.box("slide", "", (-2.62, 0, 3.55), (0.25, 0.3, 0.75), 0.06, cut=True)
    # Sights: a square notch and a blade.
    s.box("slide", "black", (-2.0, 0, 4.98), (0.3, 0.68, 0.25), 0.05, rot(0, 10, 0))
    s.box("slide", "", (-2.0, 0, 5.2), (1, 0.17, 0.24), 0.01, cut=True)
    s.box("slide", "black", (6.95, 0, 5.0), (0.36, 0.11, 0.3), 0.04, rot(0, -14, 0))
    hand(s, "root", (-0.35, 0, -0.35), (-11.5, 4.0, -9.5), turn=rot(0, 0, -4), trigger=True, r=0.85)
    near(s, 0.07, 0.085)


def shotgun(s: Sculpt) -> None:
    """Pump shotgun: a broad dark receiver running out to a long ribbed barrel."""
    s.layer, s.k = "gun", 0
    s.box("root", "blued", (2.6, 0, 3.0), (5.2, 1.45, 1.5), 0.34)
    s.box("root", "", (2.6, 0, 4.62), (4.7, 0.28, 0.2), 0.04, cut=True)  # sighting groove
    for x in (-1.3, 0.1, 6.6):
        s.tube("root", "chrome", (x, -1.52, 2.4), (x, 1.52, 2.4), 0.2, 0.04)
    s.box("root", "bore", (4.1, -1.05, 3.95), (1.75, 0.6, 0.75), 0.1, cut=True)
    s.box("slide", "chrome", (4.1, -0.8, 3.65), (1.7, 0.3, 0.5), 0.08)
    s.box("root", "black", (-3.2, 0, 2.95), (1.4, 1.3, 1.22), 0.35)
    s.box("root", "chrome", (-2.38, 0, 3.05), (0.16, 1.5, 1.52), 0.1)
    s.box("root", "", (-2.35, 0, 4.72), (0.5, 0.45, 0.42), 0.1, cut=True)
    # Stock, mostly seen end on.
    s.chain("root", "black", [(-4.0, 0, 2.7), (-7.0, 0, 1.7), (-9.5, 0, 1.0)], [1.2, 1.3, 1.4], 0.4)
    s.box("root", "black", (-1.9, 0, 0.0), (0.85, 0.72, 2.3), 0.45, rot(0, 24, 0))
    s.chain("root", "blued", [(-0.3, 0, 1.5), (0.1, 0, 0.1), (2.3, 0, 0.1), (3.0, 0, 1.5)], [0.24, 0.24, 0.24, 0.24])
    s.box("trigger", "blued", (1.2, 0, 0.85), (0.14, 0.18, 0.65), 0.08)
    s.tube("root", "blued", (7.0, 0, 3.85), (26, 0, 3.85), 0.78, 0.08)
    s.tube("root", "bore", (25, 0, 3.85), (27, 0, 3.85), 0.58, 0.02, cut=True)
    s.box("root", "blued", (16.4, 0, 4.7), (9.3, 0.24, 0.16), 0.04)
    for i in range(21):
        s.box("root", "", (8.2 + i * 0.84, 0, 4.62), (0.26, 0.5, 0.07), 0.02, cut=True)
    s.box("root", "blued", (25.3, 0, 4.95), (0.5, 0.1, 0.32), 0.04, rot(0, -12, 0))
    s.tube("root", "blued", (7.0, 0, 2.35), (22.6, 0, 2.35), 0.58, 0.08)
    s.tube("root", "chrome", (22.5, 0, 2.35), (23.3, 0, 2.35), 0.64, 0.16)
    s.box("root", "blued", (21.2, 0, 3.1), (0.3, 0.72, 1.15), 0.16)
    # Fore-end: grooved wood in steel collars, with its action bars.
    s.layer = "slide"
    s.cone("slide", "wood", (11.0, 0, 2.15), (17.0, 0, 2.15), 1.12, 1.0)
    s.box("slide", "wood", (14.0, 0, 2.5), (3.5, 1.16, 0.62), 0.25)
    for i in range(11):
        s.tube("slide", "", (11.2 + i * 0.55, 0, 2.15), (11.36 + i * 0.55, 0, 2.15), 1.35, 0.02, hole=1.03, cut=True)
    s.tube("slide", "", (9.0, 0, 3.85), (19, 0, 3.85), 0.86, 0.02, cut=True)
    for x in (10.1, 17.6):
        s.tube("slide", "grey", (x, 0, 2.25), (x + 0.4, 0, 2.25), 1.05, 0.08)
    for q in (-1, 1):
        s.box("slide", "chrome", (8.0, q * 0.76, 2.55), (2.4, 0.08, 0.22), 0.04)
    # Left hand under the fore-end, right hand on the grip.
    hand(s, "slide", (14.0, 0.05, 2.0), (0.5, 6.4, -9.0), turn=frame((0.6, -0.8, 0.05), (0.8, 0.6, 0.1)), r=1.08, tag="l")
    hand(s, "root", (-1.75, 0, 0.35), (-13, -5.8, -6.5), turn=rot(0, 10, 6), right=True, trigger=True, r=0.95, tag="r")
    near(s, 0.085, 0.1)


def fist(s: Sculpt) -> None:
    """Both gauntlets, the leading one with spikes across the knuckles. Knuckles towards +x."""
    lead = rot(52, -6, -10)
    hand(s, "root", (0, 0, 0), (-17, 5.0, -5.5), turn=lead, r=0.62, tag="a")
    hand(s, "left", (-3.5, -9.0, -2.5), (-20, -14, -9), turn=rot(-48, -6, 12), right=True, r=0.62, tag="b")
    s.place(lead)
    s.layer, s.k = "gun", 0.08
    rows = [1.6, 0.54, -0.51, -1.49]
    for i, z in enumerate(rows):  # a plate across the fingers, one spike to each
        s.tube("root", "grey", (0.78, 1.78 - 0.06 * i, z), (1.4, 1.46 - 0.06 * i, z), 0.84, 0.12, k=0.1)
        s.cone("root", "chrome", (1.45, 2.2 - 0.06 * i, z), (2.0, 3.0 - 0.06 * i, z), 0.36, 0.05)
    s.place()
    near(s, 0.07, 0.09)


def chaingun(s: Sculpt) -> None:
    """A block of bright barrels between ribbed collars. The cluster turns; the housing does not."""
    z0 = 1.5
    s.layer, s.k = "gun", 0
    s.tube("root", "grey", (-9, 0, z0), (-2.3, 0, z0), 3.25, 0.5)
    for i in range(18):  # fluted housing
        a = np.radians(i * 20 + 10)
        s.cone("root", "", (-7.2, 3.42 * np.sin(a), z0 + 3.42 * np.cos(a)), (-3.7, 3.42 * np.sin(a), z0 + 3.42 * np.cos(a)), 0.34, cut=True, k=0.08)
    for x, r in ((-8.3, 3.42), (-2.9, 3.5), (-1.9, 3.3)):
        s.tube("root", "chrome", (x, 0, z0), (x + 0.55, 0, z0), r, 0.16)
    for i in range(12):
        a = np.radians(i * 30 + 15)
        s.ball("root", "chrome", (-2.28, 2.92 * np.sin(a), z0 + 2.92 * np.cos(a)), (0.2, 0.22, 0.22))
    s.box("root", "grey", (-5.4, 0, z0 + 3.3), (1.9, 0.62, 0.55), 0.2)
    s.layer = "slide"
    s.tube("slide", "blued", (-1.5, 0, z0), (15, 0, z0), 1.25, 0.1)
    for i in range(6):
        a = np.radians(i * 60)
        y, z = 2.02 * np.sin(a), z0 + 2.02 * np.cos(a)
        s.tube("slide", "chrome", (-1.5, y, z), (17.5, y, z), 0.84, 0.14)
        s.tube("slide", "bore", (16.5, y, z), (18, y, z), 0.55, 0.02, cut=True)
        for x in (0.1, 7.1):  # domed sleeves
            s.cone("slide", "chrome", (x, y, z), (x + 2.3, y, z), 1.02, 0.84, k=0.1)
    for x, r in ((5.2, 3.12), (6.0, 2.95), (12.6, 3.05)):
        s.tube("slide", "chrome", (x, 0, z0), (x + 0.6, 0, z0), r, 0.2)
    s.tube("slide", "blued", (5.7, 0, z0), (6.1, 0, z0), 2.8, 0.05)
    near(s, 0.1)


def launcher(s: Sculpt) -> None:
    """A fat ringed tube of dark steel."""
    z0 = 2.0
    s.layer, s.k = "gun", 0
    s.tube("root", "grey", (-7, 0, z0), (11, 0, z0), 2.75, 0.3)
    s.tube("root", "grey", (-8, 0, z0), (1.2, 0, z0), 3.0, 0.35)
    for i in range(6):
        s.tube("root", "grey", (4.3 + i * 0.8, 0, z0), (4.72 + i * 0.8, 0, z0), 3.08, 0.2)
    s.tube("root", "grey", (9.4, 0, z0), (13, 0, z0), 3.35, 0.7)
    s.tube("root", "chrome", (12.7, 0, z0), (13.3, 0, z0), 3.1, 0.2)
    s.tube("root", "bore", (9, 0, z0), (15, 0, z0), 2.5, 0.1, cut=True)
    for x in (-3.2, 2.9):  # vents with a raised lip
        s.box("root", "chrome", (x, 0, z0 + 2.95), (0.72, 1.3, 0.24), 0.22)
        s.box("root", "bore", (x, 0, z0 + 3.1), (0.42, 0.98, 1.0), 0.3, cut=True)
    for q in (-1, 1):  # trunnions and side plates
        s.box("root", "black", (6.3, q * 3.25, z0 - 0.3), (1.3, 0.5, 1.15), 0.15)
        s.box("root", "black", (1.2, q * 3.35, z0 - 0.5), (2.1, 0.55, 1.35), 0.18)
        for x in (0.0, 2.4):
            s.tube("root", "chrome", (x, q * 3.7, z0 - 0.2), (x, q * 4.02, z0 - 0.2), 0.24, 0.05)
        s.cone("root", "", (-6, q * 1.9, z0 + 2.75), (-0.5, q * 1.9, z0 + 2.75), 0.28, cut=True, k=0.08)
    s.box("root", "grey", (11.0, 0, z0 + 3.45), (0.9, 0.62, 0.42), 0.12)
    s.box("root", "", (11.0, 0, z0 + 3.9), (2, 0.26, 0.4), 0.04, cut=True)
    near(s, 0.1)


def engine(s: Sculpt) -> None:
    """Chainsaw: engine block low in front, a broad black hand guard over it, the bar standing out beyond."""
    s.layer, s.k = "gun", 0
    s.box("root", "black", (-1.0, -0.6, -0.6), (4.2, 2.3, 1.9), 0.35)
    s.box("root", "orange", (-1.4, -2.9, -0.2), (3.6, 0.7, 1.7), 0.35)
    s.box("root", "blued", (-2.6, -0.4, 1.35), (1.9, 1.5, 0.55), 0.25)
    for i in range(6):
        s.box("root", "", (-3.9 + i * 0.5, -0.4, 1.9), (0.12, 1.1, 0.28), 0.04, cut=True)
    s.tube("root", "chrome", (1.3, -0.4, 1.0), (1.3, -0.4, 2.3), 1.05, 0.15)
    for z in (1.35, 1.65, 1.95):
        s.tube("root", "", (1.3, -0.4, z), (1.3, -0.4, z + 0.1), 1.3, 0.02, hole=0.85, cut=True)
    s.tube("root", "chrome", (1.3, -0.4, 2.2), (1.3, -0.4, 2.75), 0.3, 0.08)
    s.tube("root", "blued", (-0.4, 1.7, 0.3), (-0.4, 2.5, 0.3), 1.0, 0.15)
    for i in range(6):
        a = np.radians(i * 60)
        s.tube("root", "chrome", (-0.4 + 0.72 * np.cos(a), 2.4, 0.3 + 0.72 * np.sin(a)), (-0.4 + 0.72 * np.cos(a), 2.62, 0.3 + 0.72 * np.sin(a)), 0.13, 0.03)
    # Chrome cross-handle the left hand closes on.
    s.tube("root", "chrome", (0.2, 1.6, 1.15), (-0.4, 9.2, 1.15), 0.48, 0.12)
    # Guard: a flat strap in an arch from one side to the other.
    arch = [(1.0, 9.4, 0.9), (1.2, 9.6, 2.6), (1.5, 8.6, 4.1), (1.8, 6.2, 4.9), (2.0, 2.0, 5.2), (2.0, -1.8, 5.1), (1.8, -3.9, 4.3), (1.4, -4.5, 2.6), (1.0, -4.2, 0.2)]
    for a, b in zip(arch, arch[1:]):
        a, b = np.array(a), np.array(b)
        d = unit(b - a)
        up = unit(np.cross([1, 0, 0.0], d))
        s.box("root", "black", (a + b) / 2, (0.28, np.linalg.norm(b - a) / 2 + 0.25, 0.62), 0.2, np.column_stack([np.cross(d, up), d, up]), k=0.15)
    s.box("root", "grey", (1.72, 3.4, 5.1), (0.1, 1.5, 0.32), 0.04, rot(0, 0, 3))
    # Bar and chain.
    y = -1.5
    s.place(rot(0, -7, 0), (0, 0, 0.5))
    s.box("root", "blued", (3.9, y, 0.6), (1.4, 0.9, 1.6), 0.25)
    s.box("root", "grey", (11.5, y, 1.1), (8.0, 0.16, 1.35), 0.1)
    s.tube("root", "grey", (19.3, y - 0.16, 1.1), (19.3, y + 0.16, 1.1), 1.35, 0.08)
    s.box("root", "bore", (11.5, y, 1.1), (5.5, 0.3, 0.22), 0.1, cut=True)
    s.layer = "slide"
    for i in range(21):
        for z, q in ((2.58, 1), (-0.38, -1)):
            x = 4.6 + i * 0.7
            s.box("slide", "blued", (x, y, z), (0.33, 0.2, 0.16), 0.05)
            s.box("slide", "chrome", (x + 0.1, y + (0.16 if i % 2 else -0.16), z + q * 0.24), (0.17, 0.12, 0.26), 0.04, rot(0, 24 * q, 0))
    for a in range(-80, 81, 27):
        c, d = np.cos(np.radians(a)), np.sin(np.radians(a))
        s.box("slide", "chrome", (19.3 + 1.62 * c, y, 1.1 + 1.62 * d), (0.3, 0.2, 0.22), 0.05, rot(0, -a, 0))
    s.place()
    near(s, 0.09)


def saw(s: Sculpt) -> None:
    engine(s)
    hand(s, "root", (-0.15, 5.6, 1.15), (-9.5, 12.5, -5.0), turn=frame((0.85, 0.05, 0.5), (0.08, -1, 0)), r=0.62, cuff=0.5, tag="l")
    hand(s, "root", (-4.3, -1.9, -0.9), (-13, -6.5, -7), turn=rot(0, 20, 4), right=True, trigger=True, r=0.85, tag="r")
    near(s, 0.09, 0.1)


KINDS = {"pistol": (pistol, 0.1), "pumpgun": (shotgun, 0.1), "fist": (fist, 0.1), "chaingun": (chaingun, 0.1), "launcher": (launcher, 0.1), "saw": (saw, 0.1)}


def body(kind: str) -> Sculpt:
    s = Sculpt(RIG.names, MATS)
    s.detail = 0.3
    KINDS[kind][0](s)
    return s


def poses(_: float = 0) -> dict[str, Pose]:
    return {"still": RIG.pose()}
