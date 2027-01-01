"""Baron: the imp's big relation. Horned, bare to the waist, goat from there down."""

from __future__ import annotations

import imp
from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot

SIZE = 1.27  # sculpted and posed at the imp's size, then enlarged
RIG = Rig([(n, None if p < 0 else imp.RIG.names[p], at * SIZE) for n, p, at in zip(imp.RIG.names, imp.RIG.parent, imp.RIG.pivot)])
MATS = {
    "hide": Mat((122, 62, 54), rough=0.55, dirt=0.28, hide=0.6, second=(92, 42, 38)),
    "dark": Mat((88, 40, 36), rough=0.55, dirt=0.35, hide=0.7, second=(62, 30, 28)),
    "pale": Mat((150, 84, 72), rough=0.52, dirt=0.28, hide=0.5, second=(112, 54, 48)),
    "fur": Mat((98, 66, 38), rough=0.92, dirt=0.45, hide=1, second=(66, 43, 25)),
    "palm": Mat((104, 84, 50), rough=0.5, dirt=0.3, hide=0.6, second=(80, 76, 42)),
    "horn": Mat((74, 70, 64), rough=0.38, dirt=0.35, second=(38, 35, 32)),
    "claw": Mat((60, 54, 46), rough=0.4, dirt=0.3, second=(38, 33, 28)),
    "gum": Mat((110, 20, 15), rough=0.22, dirt=0.1, second=(66, 11, 9)),
    "tooth": Mat((178, 162, 122), rough=0.32, dirt=0.35, second=(128, 100, 58)),
    "eye": Mat((110, 220, 60), rough=0.12, glow=0.5, dirt=0),
}
FINE = ("head", "jaw", "eyes", "hand", "horns", "spikes")
BLOOD = 0.25


class Large(Sculpt):
    def mesh(self, *args, **kind):  # noqa: ANN002, ANN003, ANN201
        out = super().mesh(*args, **kind)
        return {**out, "pos": out["pos"] * SIZE}


def body(_: str = "") -> Sculpt:
    s = Large(RIG.names, MATS)
    s.grit, s.mud = 1.0, 6.0
    imp.frame(s, "fur")
    # Shaggy hips and hocks over cloven hooves.
    s.layer, s.k = "fur", 1.8
    s.mirrored = False
    s.ball("pelvis", "fur", (-0.4, 0, 34.6), (5.9, 8.2, 5.2))
    s.cone("pelvis", "fur", (4.4, 0, 36), (4.0, 0, 29.5), 1.7, 0.5)
    s.mirrored = True
    s.cone("LThigh", "fur", (-0.2, 5.3, 34), (1.0, 5.7, 21), 5.9, 4.3)
    s.ball("LThigh", "fur", (-3.6, 5.8, 24), (2.4, 2.8, 5.2), rot(0, 14, 0))
    s.ball("LShin", "fur", (-1.4, 5.8, 9.6), (3.6, 3.3, 4.6))
    for x, y in ((1.4, 4.0), (1.8, 6.4), (-0.4, 8.0), (-3.4, 6.9), (-3.6, 4.6)):
        s.cone("LShin", "fur", (x * 0.8 - 0.3, y, 7.6), (x * 1.15 - 0.4, y * 1.04, 2.9), 1.5, 0.35, 0.9)
    s.layer, s.k = "horns", 0.5
    for side in (-1, 1):
        s.cone("LFoot", "horn", (-1.2, 5.7 + side * 1.0, 3.4), (3.0, 5.9 + side * 1.5, 1.5), 2.2, 1.5, 0.3 if side < 0 else 0.05)
    s.box("LFoot", "", (0, 6, -1.0), (9, 9, 1.0), 0.05, cut=True, k=0)
    imp.hands(s, "palm")
    s.mirrored = False
    # Head: bull skull with a snout.
    s.layer, s.k = "head", 1.1
    s.place(None, (1.4, 0, 4.9))
    s.cone("head", "hide", (-0.6, 0, 52.6), (2.2, 0, 57.5), 4.6, 3.7)
    s.ball("head", "hide", (2.6, 0, 60.4), (4.6, 4.0, 4.2))
    s.cone("head", "hide", (4.6, 0, 60.0), (8.2, 0, 57.4), 3.0, 2.1)
    s.mirrored = True
    s.cone("head", "hide", (6.0, 0.7, 62.0), (3.6, 3.5, 62.9), 1.25, 1.2, 0.9)
    s.cone("head", "hide", (5.6, 2.6, 58.9), (2.2, 3.7, 59.2), 1.1, 1.0, 1.0)
    s.ball("head", "dark", (6.1, 1.95, 60.5), (1.3, 1.0, 0.55), rot(-22, 0, 18), cut=True, k=0.4)
    s.ball("head", "pale", (9.5, 1.0, 57.9), (0.9, 0.8, 0.8), k=0.5)
    s.ball("head", "dark", (10.2, 0.95, 57.8), (0.6, 0.38, 0.4), cut=True, k=0.2)
    s.chain("head", "hide", [(1.4, 3.8, 60.4), (0.2, 6.0, 60.6), (-1.0, 7.6, 59.6)], [0.9, 0.75, 0.2], 0.6)  # ears
    for i in range(3):
        s.cone("head", "", (8.6 - i * 1.0, 0.2, 59.5 + i * 0.75), (7.4 - i * 1.0, 2.0, 59.4 + i * 0.75), 0.2, 0.12, 0.3, cut=True)
    s.mirrored = False
    s.ball("head", "gum", (7.4, 0, 54.9), (3.2, 2.0, 1.5), cut=True, k=0.4)
    s.layer, s.k = "jaw", 0.9
    s.mirrored = True
    s.cone("jaw", "hide", (2.9, 3.0, 57.0), (7.2, 1.5, 53.4), 1.4, 1.2)
    s.mirrored = False
    s.ball("jaw", "hide", (5.4, 0, 53.2), (3.0, 2.2, 1.2))
    s.cone("jaw", "dark", (7.6, 0, 52.8), (8.6, 0, 49.8), 1.0, 0.2)  # beard of gristle
    s.layer, s.k = "horns", 0.4
    s.mirrored = True
    s.chain("head", "horn", [(2.0, 2.8, 63.4), (1.4, 6.0, 65.0), (1.9, 8.3, 67.8), (3.6, 8.5, 71.0), (5.0, 7.4, 73.0)], [1.9, 1.75, 1.35, 0.8, 0.1])
    s.layer, s.k = "eyes", 0
    s.ball("head", "eye", (5.55, 1.95, 60.45), 0.5)
    for y, n in ((0.5, 0.8), (1.25, 1.6)):
        s.cone("head", "tooth", (8.8 - y * 0.6, y, 56.3), (8.9 - y * 0.6, y, 56.0 - n), 0.34, 0.07)
        s.cone("jaw", "tooth", (8.3 - y * 0.6, y, 54.0), (8.5 - y * 0.6, y, 54.3 + n * 1.2), 0.34, 0.07)
    s.mirrored = False
    s.place()
    return s


def poses(_: float = 0) -> dict[str, Pose]:
    """The imp's moves, held more upright."""
    out = imp.poses()
    for p in out.values():
        p.rig, p.shift = RIG, p.shift * SIZE
    return out


def capsules() -> list[tuple]:
    return [(j, tuple(v * SIZE for v in a), tuple(v * SIZE for v in b), r * SIZE, "fur" if "Thigh" in j or "Shin" in j else m) for j, a, b, r, m in imp.capsules()]
