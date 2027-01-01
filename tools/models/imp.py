"""Imp: hunched, spined, all shoulders and mouth."""

from __future__ import annotations

import numpy as np

from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot
from trooper import legs as plant

RIG = Rig(
    [
        ("pelvis", None, (0, 0, 35)),
        ("chest", "pelvis", (0, 0, 42)),
        ("head", "chest", (2.5, 0, 58)),
        ("LUarm", "chest", (-0.8, 11.0, 54.5)),
        ("LFore", "LUarm", (-2.0, 14.6, 43.0)),
        ("LHand", "LFore", (0.2, 15.8, 31.0)),
        ("RUarm", "chest", (-0.8, -11.0, 54.5)),
        ("RFore", "RUarm", (-2.0, -14.6, 43.0)),
        ("RHand", "RFore", (0.2, -15.8, 31.0)),
        ("LThigh", "pelvis", (0, 4.8, 34)),
        ("LShin", "LThigh", (1.4, 5.6, 19.0)),
        ("LFoot", "LShin", (-1.2, 5.7, 4.2)),
        ("RThigh", "pelvis", (0, -4.8, 34)),
        ("RShin", "RThigh", (1.4, -5.6, 19.0)),
        ("RFoot", "RShin", (-1.2, -5.7, 4.2)),
        ("jaw", "head", (4.6, 0, 61.6)),
    ]
)
MATS = {
    "hide": Mat((98, 67, 42), rough=0.7, dirt=0.25, hide=0.5, second=(66, 44, 27)),
    "dark": Mat((62, 43, 28), rough=0.66, dirt=0.35, hide=0.55, second=(44, 31, 21)),
    "pale": Mat((112, 80, 52), rough=0.66, dirt=0.25, hide=0.45, second=(84, 57, 37)),
    "spike": Mat((158, 150, 134), rough=0.42, dirt=0.35, second=(112, 98, 80)),
    "gum": Mat((132, 22, 16), rough=0.24, dirt=0.1, second=(70, 12, 10)),
    "tooth": Mat((184, 172, 138), rough=0.34, dirt=0.35, second=(138, 112, 72)),
    "eye": Mat((226, 38, 12), rough=0.15, glow=0.7, dirt=0),
    "claw": Mat((92, 86, 76), rough=0.4, dirt=0.3, second=(54, 46, 38)),
}
FINE = ("head", "jaw", "eyes", "hand", "spikes")
BLOOD = 0.3


def frame(s: Sculpt, legs: str) -> None:
    """Heavy trunk, arms and legs shared by the larger demons, down to wrists and ankles. Leaves mirroring on."""
    s.layer, s.k = "flesh", 2.4
    s.ball("chest", "hide", (-0.9, 0, 50.5), (6.2, 9.4, 8.0))
    s.ball("pelvis", "hide", (-0.3, 0, 41.4), (5.5, 8.2, 6.8))
    s.ball("pelvis", "hide", (-0.4, 0, 35.2), (5.0, 7.2, 4.6))
    s.cone("chest", "hide", (-2.0, 0, 55.5), (2.2, 0, 61.5), 5.2, 4.2, 2.5)
    for z, r in ((57, 1.2), (53, 1.35), (49, 1.35), (45, 1.2), (41, 1.1)):  # spine
        s.ball("chest" if z > 43 else "pelvis", "dark", (-6.7 + abs(z - 50) * 0.14, 0, z), (1.1, 0.8, r), k=1.1)
    s.mirrored = True
    s.cone("chest", "hide", (-1.6, 2.6, 60.0), (-1.4, 9.8, 55.6), 3.5, 3.0)  # traps, right up to the skull
    s.ball("chest", "hide", (3.1, 4.2, 51.8), (3.2, 5.0, 3.5), rot(14, 0, -10), k=1.0)  # pecs
    s.ball("chest", "hide", (-2.8, 6.8, 49.0), (3.8, 3.4, 6.8), rot(-12, 0, 0))  # lats
    s.ball("chest", "hide", (-4.4, 4.0, 52.0), (2.4, 3.6, 4.4), rot(-20, 0, 0), k=1.2)  # shoulder blades
    for i, z in enumerate((47.2, 44.6, 42.0, 39.3)):  # stomach
        s.ball("chest" if z > 43 else "pelvis", "hide", (4.35 - i * 0.12, 1.75, z), (1.1, 1.75, 1.3), k=0.7)
    for i in range(4):  # ribs
        s.cone("chest", "hide", (3.4, 5.0, 47.0 - i * 1.9), (0.0, 7.7 - i * 0.3, 48.2 - i * 1.7), 0.7, 0.75, 1.0)
    s.ball("LUarm", "hide", (-0.8, 11.9, 53.6), (4.5, 3.9, 4.8), rot(-16, 0, 0))
    s.cone("LUarm", "hide", (-0.9, 12.5, 52), (-2.0, 14.6, 43.6), 3.5, 2.5)
    s.ball("LUarm", "hide", (1.1, 13.4, 48.4), (2.4, 2.4, 4.0), rot(-14, 8, 0), k=1.2)
    s.ball("LUarm", "hide", (-3.2, 13.6, 48.6), (2.4, 2.5, 4.3), rot(-14, 4, 0), k=1.2)
    s.cone("LFore", "hide", (-2.0, 14.6, 43.0), (0.1, 15.7, 32), 2.7, 1.9)
    s.ball("LFore", "hide", (-0.8, 15.3, 39.6), (3.0, 2.8, 4.4), rot(-6, -10, 0))
    s.ball("pelvis", "hide", (-2.9, 3.4, 34.2), (3.7, 3.6, 4.2))
    s.cone("LThigh", legs, (0, 5.1, 34), (1.2, 5.6, 20), 5.4, 3.8)
    s.ball("LThigh", legs, (2.3, 6.4, 28.2), (3.7, 3.7, 6.6), rot(0, -4, 0), k=1.3)
    s.ball("LThigh", legs, (-2.1, 5.4, 27.4), (3.5, 3.6, 6.2), k=1.3)
    s.ball("LShin", legs, (2.1, 5.6, 19.2), (2.3, 2.4, 2.4), k=1.2)
    s.cone("LShin", legs, (1.2, 5.6, 18.8), (-1.1, 5.7, 5), 3.3, 2.4)
    s.ball("LShin", legs, (-1.9, 5.7, 13.8), (3.4, 3.2, 4.9), k=1.3)


def hands(s: Sculpt, palm: str) -> None:
    """Thick, hooked fingers."""
    s.layer, s.k = "hand", 0.6
    s.place(None, (-0.5, 2.4, 2.4))
    s.ball("LHand", palm, (0.8, 13.5, 27.0), (2.3, 1.35, 2.5))
    s.cone("LFore", "hide", (0.2, 13.2, 31.5), (0.7, 13.4, 28.4), 1.8, 1.7)
    for i, x in enumerate((2.1, 1.0, -0.1, -1.1)):
        drop = (0.0, 0.5, 0.4, -0.2)[i]
        s.chain("LHand", palm, [(x, 13.7, 26), (x * 1.15, 13.9, 23.8 - drop), (x * 1.2, 13.0, 21.9 - drop), (x * 1.2, 11.9, 20.8 - drop)], [0.92, 0.82, 0.72, 0.58], 0.2)
    s.chain("LHand", palm, [(1.9, 13.0, 27.4), (3.3, 12.3, 25.6), (3.5, 11.4, 23.9)], [1.0, 0.82, 0.64], 0.3)
    s.layer, s.k = "spikes", 0
    for i, x in enumerate((2.1, 1.0, -0.1, -1.1)):
        drop = (0.0, 0.5, 0.4, -0.2)[i]
        s.cone("LHand", "claw", (x * 1.2, 12.0, 20.9 - drop), (x * 1.2, 10.8, 19.8 - drop), 0.46, 0.06)
    s.cone("LHand", "claw", (3.5, 11.5, 24.0), (3.4, 10.5, 22.6), 0.5, 0.06)
    s.place()

def body(_: str = "") -> Sculpt:
    s = Sculpt(RIG.names, MATS)
    s.grit, s.mud = 1.0, 7.0
    frame(s, "hide")
    s.ball("LFoot", "hide", (-1.5, 5.7, 2.7), (2.4, 2.1, 2.2), k=1.2)
    s.cone("LFoot", "hide", (-0.8, 5.7, 3.2), (3.2, 6.0, 1.9), 2.2, 2.0, 1.2)
    for y, x in ((-1.7, 5.4), (0.1, 6.2), (1.8, 5.4)):
        s.chain("LFoot", "dark", [(2.6, 6.0 + y * 0.8, 1.9), (x - 0.9, 6.0 + y * 1.1, 2.0), (x, 6.0 + y * 1.2, 1.1)], [1.15, 1.0, 0.8], 0.4)
    hands(s, "dark")
    for y, x in ((-1.7, 5.4), (0.1, 6.2), (1.8, 5.4)):
        s.cone("LFoot", "claw", (x, 6.0 + y * 1.2, 1.2), (x + 1.5, 6.0 + y * 1.3, 0.3), 0.62, 0.1)
    # Thorns: few, short, and growing out of the flesh. (from, bend, tip, root radius)
    for bone, a, m, b, r in (
        ("LUarm", (-1.6, 12.0, 55.0), (-2.2, 14.6, 58.0), (-2.4, 15.8, 61.2), 0.95),
        ("LUarm", (-0.8, 14.6, 53.0), (-0.9, 17.2, 54.2), (-1.0, 18.8, 56.2), 0.75),
        ("LFore", (-3.6, 14.8, 43.0), (-5.6, 15.4, 43.8), (-7.2, 15.8, 45.4), 0.75),
        ("chest", (-5.6, 4.0, 55.2), (-7.4, 4.8, 57.0), (-8.2, 5.2, 59.2), 0.65),
        ("chest", (-6.0, 3.4, 49.6), (-7.6, 4.0, 50.6), (-8.5, 4.2, 52.2), 0.5),
        ("chest", (5.6, 5.0, 53.2), (6.4, 5.3, 53.5), (7.1, 5.6, 54.0), 0.42),
        ("LShin", (3.8, 5.7, 19.8), (5.4, 5.8, 20.4), (6.5, 5.9, 21.6), 0.62),
    ):
        s.chain(bone, "spike", [a, m, b], [r, r * 0.6, 0.06], 0.15)
        s.layer, s.k = "flesh", 2.4
        s.cone(bone, "dark", a, (np.array(a) * 0.72 + np.array(m) * 0.28).tolist(), r * 1.35, r * 1.05, 0.8)
        s.layer, s.k = "spikes", 0
    s.mirrored = False
    # Head: heavy brow, no nose to speak of, mouth far too big, cords running down into the shoulders.
    s.layer, s.k = "head", 0.9
    s.place(None, (1.0, 0, 4.6))
    s.cone("head", "hide", (-0.4, 0, 53), (2.4, 0, 57), 4.0, 3.5)
    s.ball("head", "hide", (2.7, 0, 60.8), (5.0, 4.1, 4.2))
    s.ball("head", "hide", (4.9, 0, 59.0), (2.9, 3.1, 3.0))
    s.cone("head", "hide", (7.3, 0, 61.0), (7.8, 0, 59.2), 0.6, 0.95, 0.7)
    s.mirrored = True
    s.cone("head", "hide", (7.25, 0.5, 61.3), (5.0, 3.5, 62.1), 1.2, 1.0, 0.8)  # brow
    s.cone("head", "hide", (6.3, 2.5, 59.3), (3.0, 3.8, 59.6), 1.0, 1.0, 0.9)  # cheekbone
    s.ball("head", "dark", (7.1, 1.75, 60.3), (1.3, 1.0, 0.5), rot(-18, 0, 0), cut=True, k=0.4)
    s.ball("head", "dark", (8.25, 0.45, 59.1), (0.5, 0.28, 0.36), cut=True, k=0.15)
    for i, (x, y, z) in enumerate(((2.9, 3.5, 60.4), (1.3, 3.9, 60.8), (-0.4, 3.5, 61.4), (-1.6, 2.3, 61.8))):
        s.chain("head", "dark" if i % 2 else "hide", [(x, y, z), (x - 0.5, y + 0.9, z - 4), (x - 1.3, y + 1.6, z - 8)], [0.8, 0.95, 0.6], 0.5)
    s.mirrored = False
    s.ball("head", "hide", (3.2, 0, 56.0), (3.3, 3.4, 3.4))
    for x, y, z, r in ((1.5, 0, 64.8, 0.5), (3.6, 0, 64.8, 0.45), (-0.4, 0, 64.0, 0.5)):  # skull ridge
        s.ball("head", "dark", (x, y, z), (1.2, 0.5, r), k=0.7)
    s.ball("head", "gum", (7.0, 0, 55.9), (3.7, 2.5, 2.4), cut=True, k=0.4)
    s.layer, s.k = "jaw", 0.8
    s.mirrored = True
    s.cone("jaw", "hide", (3.2, 2.9, 57.0), (6.2, 1.8, 53.0), 1.4, 1.1)
    s.mirrored = False
    s.cone("jaw", "hide", (6.3, -1.5, 52.7), (6.3, 1.5, 52.7), 1.25)
    s.ball("jaw", "gum", (4.9, 0, 53.4), (2.6, 1.9, 0.8), k=0.4)
    s.layer, s.k = "eyes", 0
    s.ball("jaw", "gum", (5.4, 0, 54.0), (2.1, 1.0, 0.5), rot(0, -12, 0))
    s.mirrored = True
    s.ball("head", "eye", (6.5, 1.68, 60.35), 0.46)
    for y, n in ((0.35, 0.7), (1.0, 0.85), (1.65, 1.5)):
        s.cone("head", "tooth", (7.5 - y * 0.55, y, 58.0), (7.6 - y * 0.55, y * 0.97, 57.9 - n), 0.32, 0.07)
        s.cone("jaw", "tooth", (6.9 - y * 0.5, y, 53.5), (7.05 - y * 0.5, y * 0.97, 53.7 + n), 0.32, 0.07)
    s.mirrored = False
    s.place()
    return s


def claws(p: Pose, left: tuple, right: tuple) -> Pose:
    for side, (x, y, z, pitch, curl), s in (("L", left, 1), ("R", right, -1)):
        p.reach(f"{side}Uarm", f"{side}Fore", f"{side}Hand", (x, s * y, z), (-1, s * 0.7, -0.1))
        p.face(f"{side}Hand", p.r(RIG.names.index(f"{side}Fore")) @ rot(0, pitch, s * curl))
    return p


def poses(_: float = 0) -> dict[str, Pose]:
    out: dict[str, Pose] = {}

    def stance(lift: float, hunch: float, yaw: float, left: tuple, right: tuple, hips: float = 14) -> Pose:
        p = plant2(RIG.pose(lift).turn("pelvis", 0, hips, -yaw * 0.6), left, right)
        return p.turn("chest", 0, hunch, yaw * 1.6).turn("head", 0, -hunch * 0.9 - hips, -yaw).turn("jaw", 0, 9, 0)

    def plant2(p: Pose, left: tuple, right: tuple) -> Pose:
        return plant(p, left, right)

    p = stance(-4.5, 24, 4, (3.5, 1.5, 0, 0), (-3.5, 1.5, 0, 0))
    out["idle"] = claws(p, (11, 18.0, 32.7, -20, 0), (10, 18.0, 31.6, -20, 0))
    for name, left, right, lift, yaw, la, ra in (
        ("walk0", (10.5, 0.4, 0.2, -14), (-9.5, 0.4, 2.2, 32), -6.0, -12, (3, 18.0, 31.6), (15, 16.8, 34.9)),
        ("walk1", (0.5, 0.6, 0, 0), (-1.5, 0.6, 6.0, 26), -3.8, 0, (9, 19.2, 31.1), (9, 19.2, 31.1)),
        ("walk2", (-9.5, 0.4, 2.2, 32), (10.5, 0.4, 0.2, -14), -6.0, 12, (15, 16.8, 34.9), (3, 18.0, 31.6)),
        ("walk3", (-1.5, 0.6, 6.0, 26), (0.5, 0.6, 0, 0), -3.8, 0, (9, 19.2, 31.1), (9, 19.2, 31.1)),
    ):
        out[name] = claws(stance(lift, 26, yaw, left, right), (*la, -20, 0), (*ra, -20, 0))
    p = stance(-5, 6, -34, (8, 1.5, 0, 0), (-7, 1.5, 0.6, 10), 4)
    out["throw0"] = claws(p.turn("jaw", 0, 14, 0), (16, 11.0, 45.8, -10, 0), (-9, 20.3, 63.2, -50, 0))
    p = stance(-5.5, 12, -18, (8, 1.5, 0, 0), (-7, 1.5, 0.6, 10), 6)
    out["throw1"] = claws(p.turn("jaw", 0, 16, 0), (14, 14.5, 41.4, -10, 0), (2, 18.0, 71.9, -60, 0))
    p = stance(-6.5, 30, 26, (9, 1.5, 0, 0), (-8, 1.5, 1.4, 22), 12)
    out["throw2"] = claws(p.turn("jaw", 0, 10, 0), (0, 19.2, 37.1, -10, 0), (22, 6.4, 43.6, 20, 0))
    p = stance(-5, -16, 18, (5, 1.5, 0, -6), (-6, 1.5, 0.5, 10), -6)
    out["pain"] = claws(p.turn("head", 16, -14, 20).turn("jaw", 0, 18, 0), (10, 11.0, 43.6, 20, 0), (-4, 23.8, 50.1, 0, 0))
    p = RIG.pose(-5, (-4, 0, 0)).turn("pelvis", 0, -18, -12)
    plant(p, (4, 2, 0.4, -18), (-6, 2, 0.4, 10)).turn("chest", 6, -26, -18).turn("head", 0, -26, -10).turn("jaw", 0, 20, 0)
    p.turn("LUarm", 64, -40, 0).turn("LFore", 0, -50, 0).turn("RUarm", -66, -30, 0).turn("RFore", 0, -40, 0)
    out["die0"] = p
    p = RIG.pose(-15, (-9, 0, 0)).turn("pelvis", 0, -50, -8)
    plant(p, (6, 3, 0.4, -24), (1, 3, 0.4, -8)).turn("chest", 0, -18, -8).turn("head", 0, 16, 0).turn("jaw", 0, 20, 0)
    p.turn("LUarm", 74, -50, 0).turn("LFore", 0, -36, 0).turn("RUarm", -70, -44, 0).turn("RFore", 0, -52, 0)
    out["die1"] = p

    def sprawl(twist: float, height: float) -> Pose:
        p = RIG.pose(height - 35, (-15, 0, 0)).turn("pelvis", twist, -86, 0)
        p.turn("chest", 0, -6, -8).turn("head", 0, 4, -46).turn("jaw", 0, 20, 0)
        p.turn("LUarm", 52, 12, 0).turn("LFore", 34, 8, 0).turn("RUarm", -72, 10, 0).turn("RFore", -24, -12, 0)
        p.turn("LThigh", 26, -40, 10).turn("LShin", 0, 74, 0).turn("LFoot", 0, 20, 10)
        return p.turn("RThigh", -14, -8, -10).turn("RShin", 0, 18, 0).turn("RFoot", 0, 28, -20)

    out["die2"], out["die3"] = sprawl(-8, 9.6), sprawl(-5, 6.6)
    return out


def capsules() -> list[tuple]:
    out = [
        ("chest", (-0.6, -4.0, 51.5), (-0.6, 4.0, 51.5), 6.4, "hide"),
        ("pelvis", (-0.2, -2.0, 42), (-0.2, 2.0, 42), 5.2, "hide"),
        ("pelvis", (-0.3, -2.8, 35.5), (-0.3, 2.8, 35.5), 4.6, "hide"),
        ("head", (2.6, 0, 61.5), (4.4, 0, 65.4), 4.1, "hide"),
        ("jaw", (5.2, 0, 59.5), (7.0, 0, 57.8), 1.9, "hide"),
    ]
    for s, q in (("L", 1), ("R", -1)):
        out += [
            (f"{s}Uarm", (-0.8, q * 12.0, 53.5), (-1.8, q * 14.4, 44), 3.6, "hide"),
            (f"{s}Fore", (-1.8, q * 14.8, 42.5), (0.2, q * 15.8, 32), 2.6, "hide"),
            (f"{s}Hand", (0.4, q * 15.9, 30), (0.8, q * 15.2, 24.5), 1.8, "dark"),
            (f"{s}Thigh", (0.2, q * 5.0, 33), (1.2, q * 5.6, 20), 4.2, "hide"),
            (f"{s}Shin", (1.1, q * 5.6, 18.5), (-1.1, q * 5.7, 4.8), 2.7, "hide"),
            (f"{s}Foot", (-1.2, q * 5.7, 2.5), (4.2, q * 6.1, 1.7), 1.8, "dark"),
        ]
    return out
