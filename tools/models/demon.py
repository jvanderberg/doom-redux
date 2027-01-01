"""Demon: a slab of muscle on two legs with its head slung between the shoulders, all jaw."""

from __future__ import annotations

import numpy as np

from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot

# The rest shape is already hunched: the spine runs forward, not up.
RIG = Rig(
    [
        ("pelvis", None, (-11, 0, 39)),
        ("chest", "pelvis", (-6, 0, 44)),
        ("head", "chest", (8, 0, 47)),
        ("LUarm", "chest", (1, 12.5, 51)),
        ("LFore", "LUarm", (-3, 17.6, 39)),
        ("LHand", "LFore", (4.6, 18.4, 28.5)),
        ("RUarm", "chest", (1, -12.5, 51)),
        ("RFore", "RUarm", (-3, -17.6, 39)),
        ("RHand", "RFore", (4.6, -18.4, 28.5)),
        ("LThigh", "pelvis", (-10, 7.5, 37)),
        ("LShin", "LThigh", (1, 10.0, 22)),
        ("LFoot", "LShin", (-7, 10.2, 8.5)),
        ("RThigh", "pelvis", (-10, -7.5, 37)),
        ("RShin", "RThigh", (1, -10.0, 22)),
        ("RFoot", "RShin", (-7, -10.2, 8.5)),
        ("jaw", "head", (12, 0, 37.5)),
    ]
)
MATS = {
    "hide": Mat((126, 68, 58), rough=0.56, dirt=0.3, hide=0.8, second=(84, 42, 36)),
    "dark": Mat((80, 39, 34), rough=0.56, dirt=0.4, hide=0.9, second=(62, 30, 27)),
    "pale": Mat((146, 92, 76), rough=0.54, dirt=0.3, hide=0.6, second=(108, 58, 49)),
    "horn": Mat((120, 114, 102), rough=0.4, dirt=0.35, second=(70, 62, 52)),
    "gum": Mat((110, 20, 16), rough=0.2, dirt=0.1, second=(66, 10, 9)),
    "tooth": Mat((170, 150, 98), rough=0.32, dirt=0.35, second=(116, 86, 42)),
    "eye": Mat((226, 170, 30), rough=0.12, glow=0.35, dirt=0),
    "pupil": Mat((8, 6, 4), rough=0.1, dirt=0),
}
FINE = ("head", "jaw", "eyes", "hand", "horns")
BLOOD = 0.3


def body(_: str = "") -> Sculpt:
    s = Sculpt(RIG.names, MATS)
    s.grit, s.mud, s.bury = 1.0, 6.0, 4.5
    s.layer, s.k = "flesh", 3.6
    s.ball("chest", "hide", (1, 0, 48.5), (12.5, 11.8, 11.0), rot(0, 12, 0))
    s.ball("chest", "hide", (-4, 0, 52.0), (10.5, 10.5, 8.0), rot(0, -8, 0))
    s.ball("pelvis", "hide", (-11.5, 0, 42.5), (8.0, 9.0, 8.5), rot(0, -28, 0))
    s.ball("chest", "pale", (2, 0, 41.5), (9.0, 8.0, 6.0), rot(0, 10, 0))
    s.cone("chest", "hide", (4, 0, 48.5), (13, 0, 44.5), 9.0, 7.6, 4)
    s.mirrored = True
    s.ball("chest", "hide", (2.5, 9.0, 54.5), (6.2, 6.0, 5.2), rot(18, 0, 0), k=2.4)  # shoulder hump
    s.ball("chest", "hide", (-6.0, 6.0, 55.0), (6.0, 4.6, 4.4), rot(20, 0, 10), k=1.6)
    s.ball("chest", "hide", (-10.5, 5.6, 49.8), (5.0, 4.4, 5.6), rot(0, -20, 0), k=1.6)
    s.ball("chest", "hide", (-3.5, 9.6, 46.5), (5.8, 3.0, 6.5), k=1.8)
    for i in range(5):  # ribs
        s.cone("chest", "hide", (4.5 - i * 2.4, 9.6 - i * 0.25, 45.5 - i * 0.2), (1.5 - i * 2.5, 7.6, 38.8 + i * 0.4), 1.0, 0.8, 1.2)
    # Arms: short for the bulk, held back.
    s.ball("LUarm", "hide", (1.0, 13.8, 50.5), (5.0, 4.4, 5.8), rot(-18, 0, 0))
    s.cone("LUarm", "hide", (0.6, 14.8, 48), (-2.8, 17.5, 39.5), 4.0, 2.9)
    s.ball("LUarm", "hide", (1.4, 16.4, 44.6), (2.7, 2.6, 4.2), rot(-16, 20, 0), k=1.3)
    s.cone("LFore", "hide", (-3.0, 17.6, 39), (3.8, 18.3, 30), 3.0, 2.0)
    s.ball("LFore", "hide", (-1.6, 18.2, 36.6), (2.9, 2.9, 4.4), rot(0, -36, 0), k=1.3)
    # Legs: haunch, bent knee, long hock.
    s.ball("LThigh", "hide", (-9.5, 7.6, 36), (6.4, 5.2, 7.4), rot(0, -30, 0))
    s.cone("LThigh", "hide", (-9, 7.8, 36), (0.2, 9.9, 23), 6.0, 4.0)
    s.ball("LThigh", "hide", (-2.6, 9.9, 30.6), (4.4, 4.0, 7.4), rot(0, -34, 0), k=1.6)
    s.ball("LThigh", "hide", (-8.0, 9.4, 30.4), (3.6, 3.2, 6.4), rot(0, -36, 0), k=1.6)
    s.ball("LShin", "hide", (1.4, 10.0, 22.2), (3.3, 3.2, 3.2), k=1.6)
    s.cone("LShin", "hide", (0.4, 10.0, 21.6), (-6.6, 10.2, 9.5), 3.7, 2.3)
    s.ball("LShin", "hide", (-4.6, 10.1, 17.0), (3.0, 2.9, 5.2), rot(0, 32, 0), k=1.5)
    s.cone("LFoot", "hide", (-7.2, 10.2, 8.6), (-2.2, 10.3, 3.2), 2.5, 2.6, 1.5)
    s.ball("LFoot", "hide", (-8.2, 10.2, 8.0), (1.9, 1.7, 2.6), k=1.2)
    for y, x in ((-2.6, 2.2), (0.0, 3.8), (2.6, 2.2)):
        s.cone("LFoot", "dark", (-2.6, 10.3 + y * 0.6, 3.0), (x, 10.3 + y * 1.25, 1.9), 2.0, 1.6, 0.8)
    s.mirrored = False
    # A ridge of knuckled spine from the brow to the tail bone.
    for x, z, r, bone in ((9, 53.6, 1.5, "chest"), (5, 57.6, 1.6, "chest"), (1, 59.8, 1.7, "chest"), (-3.4, 60.3, 1.7, "chest"), (-7.6, 58.7, 1.6, "chest"), (-11.4, 55.4, 1.5, "chest"), (-14.6, 51.4, 1.4, "pelvis"), (-17.0, 47.0, 1.3, "pelvis")):
        s.ball(bone, "dark", (x, 0, z), (r * 1.35, r * 0.8, r), k=1.5)
    # Hands.
    s.layer, s.k = "hand", 0.7
    s.mirrored = True
    s.cone("LFore", "hide", (3.0, 18.2, 31.2), (4.4, 18.4, 28.8), 2.0, 2.0)
    s.ball("LHand", "hide", (5.4, 18.5, 27.2), (2.4, 1.6, 2.6), rot(0, -34, 0))
    for i, y in enumerate((-1.3, 0.0, 1.3)):
        s.chain("LHand", "dark", [(6.2, 18.5 + y, 26.0), (8.4, 18.6 + y * 1.5, 24.0), (8.6, 18.4 + y * 1.6, 21.8)], [1.05, 0.9, 0.7], 0.3)
    s.chain("LHand", "dark", [(4.6, 17.2, 27.4), (6.4, 15.8, 25.8), (6.8, 15.4, 24.0)], [1.0, 0.85, 0.65], 0.3)
    s.layer, s.k = "horns", 0
    for y in (-1.3, 0.0, 1.3):
        s.chain("LHand", "horn", [(8.6, 18.4 + y * 1.6, 22.0), (8.2, 18.3 + y * 1.6, 20.2), (7.2, 18.1 + y * 1.6, 19.0)], [0.66, 0.44, 0.06], 0.1)
    for y, x in ((-2.6, 2.2), (0.0, 3.8), (2.6, 2.2)):
        s.ball("LFoot", "horn", (x + 1.0, 10.3 + y * 1.3, 1.5), (2.3, 1.45, 1.6), rot(0, 14, y * 4))
    s.chain("head", "horn", [(14.0, 7.0, 47.4), (14.8, 11.4, 48.6), (17.6, 14.6, 49.2), (21.4, 15.6, 50.4)], [2.3, 1.9, 1.25, 0.12], 0.4)
    s.mirrored = False
    # Head.
    s.layer, s.k = "head", 1.8
    s.cone("head", "hide", (5, 0, 46.5), (13, 0, 43.5), 8.4, 7.8)
    s.ball("head", "hide", (15.5, 0, 43.2), (9.0, 8.6, 7.6), rot(0, 14, 0))
    s.ball("head", "hide", (20.5, 0, 39.4), (5.4, 6.6, 4.6), rot(0, 10, 0))
    s.mirrored = True
    s.cone("head", "hide", (23.6, 1.3, 42.5), (17.0, 7.6, 46.2), 1.8, 2.0, 1.2)  # brow
    s.ball("head", "hide", (14.2, 7.6, 46.6), (3.0, 2.4, 2.8), k=1.2)  # horn root
    s.ball("head", "hide", (16.5, 7.0, 39.6), (4.4, 2.6, 3.6), rot(0, 10, 0), k=1.4)  # cheek
    s.cone("head", "pale", (25.0, 1.4, 37.8), (20.6, 6.2, 36.6), 1.3, 1.3, 1.2)  # upper lip
    s.ball("head", "dark", (21.6, 4.3, 41.6), (2.2, 1.9, 1.15), rot(-20, 0, 26), cut=True, k=0.7)
    s.ball("head", "dark", (26.0, 0.95, 39.6), (0.9, 0.5, 0.8), cut=True, k=0.3)
    for i in range(3):  # wrinkles over the snout
        s.cone("head", "", (24.8 - i * 1.5, 0.2, 41.4 + i * 0.5), (22.6 - i * 1.4, 3.4, 41.8 + i * 0.5), 0.22, 0.12, 0.35, cut=True)
    s.mirrored = False
    s.ball("head", "gum", (20.5, 0, 31.4), (9.0, 5.4, 6.4), cut=True, k=0.8)
    for x, z, r in ((20.5, 46.2, 1.0), (17, 49.2, 1.2), (13, 51.4, 1.3)):
        s.ball("head", "dark", (x, 0, z), (r * 1.6, r * 0.8, r), k=1.1)
    s.layer, s.k = "jaw", 1.3
    s.mirrored = True
    s.cone("jaw", "hide", (11.0, 6.6, 37.5), (19.5, 5.0, 26.6), 2.5, 2.2)
    s.ball("jaw", "hide", (13.0, 6.6, 34.0), (3.0, 1.9, 4.2), rot(0, -30, 0))
    s.cone("jaw", "pale", (19.5, 4.8, 26.6), (23.4, 1.6, 25.6), 2.1, 1.9)
    s.mirrored = False
    s.ball("jaw", "hide", (15.5, 0, 27.6), (7.4, 5.4, 2.6), rot(0, 20, 0))
    s.ball("jaw", "gum", (17.0, 0, 29.6), (5.8, 3.9, 1.7), rot(0, 20, 0), k=0.8)
    s.layer, s.k = "eyes", 0.0
    s.ball("jaw", "gum", (17.6, 0, 30.9), (5.0, 2.2, 1.1), rot(0, 12, 0))  # tongue
    s.mirrored = True
    s.ball("head", "eye", (20.9, 4.25, 41.35), 0.92)
    s.ball("head", "pupil", (21.66, 4.5, 41.3), (0.3, 0.22, 0.5))
    for x, y, n in ((24.9, 0.9, 1.5), (24.1, 2.6, 2.1), (22.6, 4.2, 2.9), (20.4, 5.3, 2.0), (18.0, 5.9, 1.5)):
        s.cone("head", "tooth", (x, y, 36.6), (x + 0.1, y * 0.94, 36.1 - n), 0.72, 0.12)
    for x, y, n in ((24.0, 0.95, 1.9), (23.2, 2.5, 3.6), (21.6, 4.0, 2.4), (19.6, 4.9, 2.9), (17.4, 5.6, 1.9)):
        s.cone("jaw", "tooth", (x, y, 27.0), (x + 0.3, y * 0.93, 28.4 + n), 0.85, 0.14)
    s.mirrored = False
    return s


def feet(p: Pose, left: tuple, right: tuple) -> Pose:
    """Feet as (forward of rest, out, height, pitch)."""
    for side, (x, y, z, tilt), s in (("L", left, 1), ("R", right, -1)):
        ankle = rot(0, tilt, 0) @ np.array([-7.0, 0, 7.0]) + [x, s * (10.2 + y), z + 1.5]
        p.reach(f"{side}Thigh", f"{side}Shin", f"{side}Foot", ankle, (1, s * 0.25, 0.25))
        p.face(f"{side}Foot", rot(0, tilt, s * 5))
    return p


def arms(p: Pose, left: tuple, right: tuple) -> Pose:
    for side, (x, y, z, pitch), s in (("L", left, 1), ("R", right, -1)):
        p.reach(f"{side}Uarm", f"{side}Fore", f"{side}Hand", (x, s * y, z), (-1, s * 0.5, 0.1))
        p.face(f"{side}Hand", p.r(RIG.names.index(f"{side}Fore")) @ rot(0, pitch, 0))
    return p


def poses(_: float = 0) -> dict[str, Pose]:
    out: dict[str, Pose] = {}

    def stance(lift: float, pitch: float, yaw: float, left: tuple, right: tuple, head: float = 0, jaw: float = 0, shift: float = 0) -> Pose:
        p = RIG.pose(lift, (shift, 0, 0)).turn("pelvis", 0, pitch * 0.4, -yaw * 0.6)
        feet(p, left, right)
        return p.turn("chest", yaw * 0.25, pitch * 0.6, yaw).turn("head", 0, head, -yaw * 0.6).turn("jaw", 0, jaw, 0)

    out["idle"] = arms(stance(-1, 0, 3, (3, 0.5, 0, 0), (-4, 0.5, 0, 0), 0, -8), (5, 19, 28, 0), (4, 19, 28, 0))
    for name, left, right, lift, yaw, jaw, la, ra in (
        ("walk0", (15, -1, 0.3, -10), (-15, -1, 2.0, 30), -3.0, -9, 0, (-4, 19, 33, 0), (13, 18, 31, -10)),
        ("walk1", (1, 0, 0, 0), (-3, 0, 7.0, 26), 0.5, 0, -10, (4, 19, 29, 0), (4, 19, 29, 0)),
        ("walk2", (-15, -1, 2.0, 30), (15, -1, 0.3, -10), -3.0, 9, 0, (13, 18, 31, -10), (-4, 19, 33, 0)),
        ("walk3", (-3, 0, 7.0, 26), (1, 0, 0, 0), 0.5, 0, -10, (4, 19, 29, 0), (4, 19, 29, 0)),
    ):
        out[name] = arms(stance(lift, 4, yaw, left, right, -4, jaw), la, ra)
    out["bite0"] = arms(stance(-4, -12, 0, (4, 2, 0, 0), (-4, 2, 0, 0), -14, 8, -4), (2, 20, 32, 0), (2, 20, 32, 0))
    out["bite1"] = arms(stance(-3, 10, 0, (5, 2, 0, 0), (-5, 2, 0.4, 6), -16, 20, 7), (-4, 22, 34, 0), (-4, 22, 34, 0))
    out["bite2"] = arms(stance(-4, 14, 0, (5, 2, 0, 0), (-5, 2, 0.4, 6), 6, -24, 8), (-2, 21, 32, 0), (-2, 21, 32, 0))
    out["pain"] = arms(stance(-3, -14, 14, (3, 2, 0, 0), (-5, 2, 0, 6), -16, -14, -3).turn("head", 14, -12, 16), (8, 20, 40, 0), (2, 24, 44, 0))
    p = stance(-5, -18, -16, (5, 3, 0.3, -6), (-7, 3, 0.3, 10), -24, 12, -4).turn("head", -12, -24, -14)
    out["die0"] = arms(p, (6, 26, 52, 0), (-8, 26, 36, 0))
    p = stance(-13, -8, -12, (6, 5, 0.3, -6), (-2, 6, 0.3, 4), 16, 14, -7).turn("chest", 10, -4, -10)
    out["die1"] = arms(p, (2, 27, 30, 0), (-6, 27, 28, 0))

    def heap(lift: float, pitch: float, roll: float) -> Pose:
        p = RIG.pose(lift, (-3, 0, 0)).turn("pelvis", roll * 0.5, pitch * 0.5, 0)
        feet(p, (6, 9, 0.4, 0), (-2, 9, 0.4, 0)).turn("chest", roll * 0.5, pitch * 0.5, 8).turn("head", roll * 0.5, 18, 10).turn("jaw", 0, 10, 0)
        return arms(p, (10, 25, 5, 0), (4, 27, 5, 0))

    out["die2"], out["die3"] = heap(-24, 4, 10), heap(-30.5, 8, 16)
    return out


def capsules() -> list[tuple]:
    out = [
        ("chest", (4, -3, 48), (4, 3, 48), 10.0, "hide"),
        ("chest", (-5, -3, 50), (-5, 3, 50), 8.8, "hide"),
        ("pelvis", (-12, -2, 42), (-12, 2, 42), 7.2, "hide"),
        ("head", (12, 0, 44), (18, 0, 42.5), 7.0, "hide"),
        ("jaw", (14, 0, 31), (21, 0, 27), 3.4, "hide"),
    ]
    for s, q in (("L", 1), ("R", -1)):
        out += [
            (f"{s}Uarm", (0.8, q * 14, 50), (-2.6, q * 17.4, 40), 3.8, "hide"),
            (f"{s}Fore", (-2.6, q * 17.8, 38.5), (4.6, q * 18.4, 28), 2.5, "hide"),
            (f"{s}Thigh", (-8.5, q * 8, 35), (0, q * 9.8, 24), 5.0, "hide"),
            (f"{s}Shin", (0.4, q * 10, 21.5), (-6.6, q * 10.2, 10), 3.0, "hide"),
            (f"{s}Foot", (-6.4, q * 10.2, 6.5), (2.6, q * 10.4, 2.2), 2.3, "dark"),
        ]
    return out
