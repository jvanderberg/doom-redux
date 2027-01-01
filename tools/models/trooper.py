"""Former humans: one armoured body dressed as rifleman, sergeant or fallen marine."""

from __future__ import annotations

import numpy as np

from rig import Pose, Rig
from sculpt import Mat, Sculpt, rot

JOINTS = [
    ("pelvis", None, (0, 0, 33)),
    ("chest", "pelvis", (0, 0, 38.5)),
    ("head", "chest", (0.4, 0, 53)),
    ("LUarm", "chest", (-0.3, 8.0, 49.3)),
    ("LFore", "LUarm", (-0.8, 10.4, 39.8)),
    ("LHand", "LFore", (0.3, 11.5, 30.8)),
    ("RUarm", "chest", (-0.3, -8.0, 49.3)),
    ("RFore", "RUarm", (-0.8, -10.4, 39.8)),
    ("RHand", "RFore", (0.3, -11.5, 30.8)),
    ("LThigh", "pelvis", (0, 3.8, 32)),
    ("LShin", "LThigh", (0.8, 4.4, 18.4)),
    ("LFoot", "LShin", (-0.5, 4.8, 4.2)),
    ("RThigh", "pelvis", (0, -3.8, 32)),
    ("RShin", "RThigh", (0.8, -4.4, 18.4)),
    ("RFoot", "RShin", (-0.5, -4.8, 4.2)),
    ("gun", "RHand", (0.2, -11.3, 27.6)),
]
RIG = Rig(JOINTS)
GRIP = np.array([0.2, -11.3, 27.6])
# In the rest pose the arm hangs, so the barrel (+x of the gun) points at the floor.
GUN_REST = np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float)

GUN = {
    "gunmetal": Mat((52, 54, 60), metal=0.85, rough=0.38, dirt=0.1, wear=0.8),
    "polymer": Mat((30, 31, 33), rough=0.55, dirt=0.1, wear=0.25),
    "steel": Mat((120, 122, 126), metal=1.0, rough=0.28, dirt=0.1, wear=0.5),
    "wood": Mat((104, 58, 28), rough=0.45, dirt=0.1, wear=0.3),
    "bore": Mat((4, 4, 4), rough=0.9, dirt=0),
    "brass": Mat((196, 150, 62), metal=1.0, rough=0.25, dirt=0),
    "sight": Mat((90, 255, 120), glow=1.0, dirt=0),
}
FLESH = {
    "skin": Mat((150, 118, 98), rough=0.6, dirt=0.4, flesh=1, second=(112, 88, 84)),
    "scalp": Mat((118, 92, 76), rough=0.66, dirt=0.4, flesh=0.8, second=(92, 72, 64)),
    "sunk": Mat((74, 48, 44), rough=0.6, dirt=0.3, flesh=0.8, second=(54, 36, 36)),
    "sore": Mat((96, 32, 27), rough=0.35, dirt=0.6, flesh=0.5, second=(52, 20, 18)),
    "gum": Mat((48, 12, 12), rough=0.3, dirt=0.2),
    "tooth": Mat((148, 132, 96), rough=0.35, dirt=0.4),
    "eye": Mat((176, 62, 38), rough=0.12, glow=0.10, dirt=0),
}
DRESS = {
    "rifle": {
        "armor": Mat((98, 86, 66), rough=0.72, dirt=0.5, wear=0.3, second=(78, 70, 55)),
        "trim": Mat((60, 56, 48), metal=0.4, rough=0.55, dirt=0.4, wear=0.5),
        "cloth": Mat((66, 54, 39), rough=0.95, cloth=1, dirt=0.6, second=(50, 42, 32)),
        "shirt": Mat((60, 62, 48), rough=0.95, cloth=1, dirt=0.5, second=(46, 48, 38)),
        "helmet": Mat((58, 66, 42), rough=0.92, cloth=0.5, dirt=0.35, second=(44, 50, 33)),
    },
    "sergeant": {
        "armor": Mat((38, 38, 41), rough=0.6, dirt=0.45, wear=0.3, second=(28, 28, 31)),
        "trim": Mat((74, 64, 48), metal=0.6, rough=0.5, dirt=0.4, wear=0.5),
        "cloth": Mat((37, 36, 38), rough=0.95, cloth=1, dirt=0.5, second=(27, 26, 29)),
        "shirt": Mat((44, 24, 22), rough=0.95, cloth=1, dirt=0.5, second=(33, 20, 19)),
        "helmet": Mat((38, 39, 43), rough=0.42, dirt=0.3, wear=0.5),
    },
    "marine": {
        "armor": Mat((54, 92, 46), rough=0.58, dirt=0.45, wear=0.4, second=(42, 72, 38)),
        "trim": Mat((66, 70, 62), metal=0.6, rough=0.5, dirt=0.4, wear=0.6),
        "cloth": Mat((64, 60, 50), rough=0.95, cloth=1, dirt=0.5, second=(48, 46, 39)),
        "shirt": Mat((56, 54, 48), rough=0.95, cloth=1, dirt=0.5, second=(42, 41, 37)),
        "helmet": Mat((54, 92, 46), rough=0.55, dirt=0.35, wear=0.4, second=(42, 72, 38)),
    },
}
KIT = {
    "boot": Mat((42, 33, 27), rough=0.66, dirt=0.6, wear=0.15, second=(30, 24, 20)),
    "sole": Mat((22, 21, 20), rough=0.85, dirt=0.5),
    "glove": Mat((58, 38, 29), rough=0.72, dirt=0.6, wear=0.1, second=(40, 27, 22)),
    "strap": Mat((46, 40, 31), rough=0.9, cloth=0.3, dirt=0.5, second=(34, 30, 24)),
    "visor": Mat((24, 30, 34), metal=0.4, rough=0.12, dirt=0.1),
}


def firearm(s: Sculpt, kind: str, pump: str = "gun", bone: str = "gun") -> None:
    """Weapon in its own frame: barrel +x, sights +z, grip at the origin."""
    s.layer, s.k = "gun", 0.0
    s.box(bone, "polymer", (0, 0, -0.3), (0.9, 0.62, 2.4), 0.4, rot(0, 14, 0))
    s.box(bone, "gunmetal", (3.2, 0, 2.9), (5.6, 0.95, 1.35), 0.25, None)
    if kind == "rifle":
        s.box(bone, "polymer", (-5.6, 0, 2.1), (4.4, 0.72, 1.3), 0.5, rot(0, 8, 0))
        s.box(bone, "polymer", (-9.4, 0, 1.2), (0.7, 0.85, 2.3), 0.3, None)
        s.box(bone, "polymer", (11.4, 0, 2.9), (3.9, 1.0, 1.2), 0.45, None)
        for i in range(4):
            s.box(bone, "", (9.2 + i * 1.5, 0, 2.9), (0.42, 2, 0.32), 0.1, None, cut=True)
        s.box(bone, "gunmetal", (4.6, 0, -1.2), (1.25, 0.55, 3.0), 0.2, rot(0, -12, 0))
        s.tube(bone, "gunmetal", (14, 0, 3.1), (20.5, 0, 3.1), 0.42, 0.08)
        s.tube(bone, "gunmetal", (18.8, 0, 3.1), (21.4, 0, 3.1), 0.72, 0.15)
        s.tube(bone, "bore", (21.0, 0, 3.1), (22, 0, 3.1), 0.36, 0.02, cut=True)
        s.box(bone, "gunmetal", (3.4, 0, 4.7), (4.6, 0.42, 0.42), 0.1, None)
        s.tube(bone, "polymer", (1.2, 0, 5.9), (5.4, 0, 5.9), 0.85, 0.2)
        s.tube(bone, "sight", (0.9, 0, 5.9), (1.35, 0, 5.9), 0.5, 0.05)
    else:
        s.chain(bone, "wood", [(-1.5, 0, 2.5), (-5, 0, 1.5), (-10.5, 0, 0.2)], [0.95, 1.1, 1.55], 0.5)
        s.tube(bone, "gunmetal", (8, 0, 3.5), (22.5, 0, 3.5), 0.62, 0.1)
        s.tube(bone, "bore", (21.6, 0, 3.5), (23, 0, 3.5), 0.44, 0.02, cut=True)
        s.tube(bone, "gunmetal", (8, 0, 2.1), (20, 0, 2.1), 0.55, 0.15)
        s.box(pump, "wood", (13, 0, 2.1), (3.3, 1.0, 1.0), 0.6, None)
        for i in range(6):
            s.box(pump, "", (10.9 + i * 0.85, 0, 1.7), (0.14, 2, 1.2), 0.05, None, cut=True)
        s.ball(bone, "brass", (22, 0, 4.3), 0.22)


def glove(s: Sculpt, hand: str, fore: str, k: float = 0.45) -> None:
    """Left fist curled round a fore-and-aft handle through (0.2, 11.3, 27.6)."""
    s.layer, s.k = "glove", k
    s.tube(fore, "glove", (0.1, 11.3, 30.6), (-0.1, 11.1, 34.2), 1.75, 0.4)
    s.box(hand, "glove", (0.2, 12.0, 29.3), (2.0, 0.85, 1.7), 0.75)
    for i in range(4):
        x, r = 1.75 - i * 1.02, 0.62 - 0.04 * i
        s.chain(hand, "glove", [(x, 12.3, 28.3), (x, 12.3, 26.7), (x, 11.0, 26.0), (x, 10.3, 27.2)], [r, r, r * 0.96, r * 0.9], 0.12)
    s.chain(hand, "glove", [(1.5, 11.7, 29.9), (2.6, 10.9, 29.0), (2.3, 10.2, 27.9)], [0.8, 0.66, 0.56], 0.2)


def body(kind: str) -> Sculpt:
    s = Sculpt(RIG.names, {**DRESS[kind], **FLESH, **KIT, **GUN})
    s.grit, s.mud = 0.9, 6.0
    # Clothes under the armour.
    s.layer, s.k = "cloth", 2.2
    s.ball("chest", "shirt", (0, 0, 46), (4.9, 7.6, 7.2))
    s.ball("pelvis", "shirt", (0.3, 0, 39.2), (4.2, 6.0, 5.4))
    s.ball("pelvis", "cloth", (-0.3, 0, 33.6), (4.7, 6.5, 4.3))
    s.mirrored = True
    s.ball("pelvis", "cloth", (-2.0, 2.6, 32.4), (3.2, 3.0, 3.6))
    s.cone("LThigh", "cloth", (0, 3.9, 32), (0.7, 4.4, 19), 3.9, 2.75)
    s.ball("LThigh", "cloth", (1.2, 4.3, 27), (2.9, 2.9, 5.2))
    s.cone("LShin", "cloth", (0.7, 4.4, 18.6), (-0.3, 4.8, 7), 2.6, 2.2)
    s.ball("LShin", "cloth", (-1.2, 4.7, 13.8), (2.5, 2.35, 4.6))
    s.ball("LUarm", "shirt", (-0.3, 8.4, 48.6), 3.0)
    s.cone("LUarm", "shirt", (-0.4, 9.0, 47.5), (-0.7, 10.0, 43.2), 2.75, 2.5)
    # Bare arms.
    s.layer, s.k = "skin", 1.0
    s.cone("LUarm", "skin", (-0.6, 9.8, 44.5), (-0.8, 10.4, 40), 2.1, 1.75)
    s.cone("LFore", "skin", (-0.8, 10.4, 39.8), (0.2, 11.4, 31.5), 1.85, 1.25)
    s.ball("LFore", "skin", (-0.4, 11.0, 37), (1.95, 1.9, 3.2))
    s.cone("LFore", "sore", (1.2, 11.2, 37.5), (1.3, 11.6, 35.2), 0.45, 0.25, 0.5)
    glove(s, "LHand", "LFore")
    # Boots and shin guards.
    s.layer, s.k = "boot", 0.9
    s.tube("LShin", "boot", (-0.5, 4.8, 3.5), (-0.4, 4.8, 9.2), 2.55, 0.5)
    s.cone("LFoot", "boot", (-1.4, 4.8, 2.5), (3.6, 5.2, 2.0), 2.15, 1.75)
    s.ball("LFoot", "boot", (4.2, 5.25, 1.9), (2.1, 2.0, 1.6))
    s.layer, s.k = "sole", 0
    s.box("LFoot", "sole", (1.5, 5.1, 0.62), (4.9, 2.1, 0.62), 0.45)
    for x in (-2.2, 0.2, 2.6, 4.8):
        s.box("LFoot", "", (x, 5.1, 0.1), (0.35, 3, 0.35), 0.05, cut=True)
    s.layer, s.k = "strap", 0
    for z in (4.9, 7.4):
        s.tube("LShin", "strap", (-0.5, 4.8, z), (-0.5, 4.8, z + 0.9), 2.75, 0.2)
    s.layer, s.k = "shin", 0.6
    s.box("LShin", "armor", (1.7, 4.75, 12.6), (1.25, 2.1, 4.1), 1.0, rot(0, 4, 0))
    s.box("LShin", "trim", (2.95, 4.75, 12.6), (0.25, 0.5, 3.4), 0.2, rot(0, 4, 0), k=0)
    s.ball("LShin", "armor", (2.1, 4.5, 18.4), (1.75, 2.3, 2.5))
    s.box("LThigh", "armor", (2.6, 5.0, 26.3), (1.2, 2.2, 3.1), 1.0, rot(0, -3, 12))
    # Shoulder armour: three flat lames riveted to a strap.
    s.layer, s.k = "pauldron", 0
    for dz, out, half, tilt in ((0.0, 0.0, (3.5, 2.5, 1.0), -32), (-2.3, 1.5, (3.3, 1.9, 1.1), -58), (-4.7, 2.1, (3.0, 1.6, 1.0), -74)):
        s.box("LUarm", "armor", (-0.3, 9.2 + out, 51.9 + dz), half, 0.5, rot(tilt, 0, 0))
        s.mirrored = True
        for x in (-2.5, 1.9):
            s.ball("LUarm", "trim", (x, 9.6 + out * 1.12, 52.6 + dz * 0.97), 0.3)
    s.mirrored = False
    # Chest and back plates.
    # Flak vest: hard plates front and back over a padded carrier.
    s.layer, s.k = "vest", 1.2
    s.ball("chest", "shirt", (0.2, 0, 46.0), (5.7, 7.9, 7.4))
    s.box("chest", "shirt", (0.2, 0, 41.0), (4.9, 6.6, 2.4), 1.8)
    s.mirrored = True
    s.ball("chest", "", (0, 9.9, 47.8), (3.9, 3.0, 4.4), cut=True, k=0.6)
    s.mirrored = False
    s.ball("chest", "", (1.4, 0, 54.6), (4.4, 4.2, 3.4), cut=True, k=0.6)
    s.layer, s.k = "plates", 0.25
    s.box("chest", "armor", (4.5, 0, 47.4), (1.45, 5.5, 3.5), 1.1, rot(0, -9, 0))
    s.box("chest", "armor", (4.9, 0, 42.0), (1.15, 4.7, 1.6), 0.8, rot(0, 5, 0))
    s.box("pelvis", "armor", (4.3, 0, 38.6), (1.1, 4.2, 1.5), 0.7, rot(0, 10, 0))
    s.box("chest", "armor", (-4.6, 0, 46.5), (1.3, 5.4, 4.6), 1.0, rot(0, 6, 0))
    s.box("chest", "", (6.1, 0, 47.4), (0.5, 0.16, 5), 0.05, cut=True, k=0.1)
    s.box("chest", "", (5.9, 0, 49.4), (1.0, 8, 0.14), 0.05, cut=True, k=0.1)
    s.mirrored = True
    for y, z in ((4.6, 50.0), (4.6, 44.7), (4.0, 42.0)):
        s.ball("chest", "trim", (5.35 if z > 44 else 5.9, y, z), 0.36)
    s.box("chest", "strap", (2.6, 5.4, 52.0), (3.6, 1.0, 0.45), 0.3, rot(0, 30, 6), k=0)
    s.box("chest", "strap", (0.4, 7.4, 42.6), (4.4, 0.45, 0.8), 0.25, k=0)
    s.box("chest", "trim", (5.0, 5.2, 50.4), (0.4, 0.8, 0.6), 0.15, rot(0, -30, 14), k=0)
    s.mirrored = False
    # Webbing across the chest with a pair of magazines.
    s.layer, s.k = "webbing", 0
    s.cone("chest", "strap", (5.9, -3.9, 50.6), (6.5, 2.4, 43.6), 0.5)
    s.cone("chest", "strap", (6.5, 2.4, 43.6), (3.6, 6.4, 40.2), 0.5)
    for y, z in ((1.5, 44.6), (3.3, 42.7)):
        s.box("chest", "strap", (6.9, y, z), (0.75, 0.85, 1.5), 0.3, rot(-42, 0, 0))
    # Power pack on the back.
    s.layer, s.k = "pack", 0
    s.box("chest", "trim", (-5.9, 0, 46.2), (1.7, 4.3, 4.8), 0.7)
    s.box("chest", "armor", (-7.4, 0, 47.4), (0.7, 3.0, 2.6), 0.4)
    s.mirrored = True
    s.tube("chest", "gunmetal", (-6.6, 3.2, 41), (-6.6, 3.2, 51.6), 1.0, 0.35)
    # Belt and pouches.
    s.layer = "belt"
    s.mirrored = False
    s.ball("pelvis", "strap", (-0.1, 0, 35.6), (5.3, 6.95, 1.5))
    s.box("pelvis", "trim", (5.1, 0, 35.6), (0.5, 1.2, 1.0), 0.25)
    s.mirrored = True
    s.box("pelvis", "strap", (4.0, 3.9, 34.9), (1.2, 1.25, 1.7), 0.4, rot(0, 0, 28))
    s.box("pelvis", "strap", (0.5, 6.9, 34.3), (1.7, 1.0, 2.0), 0.4)
    s.mirrored = False
    # Neck and head: gaunt, sunken eyes, slack jaw.
    bald = "scalp" if kind == "sergeant" else "skin"
    s.layer, s.k = "head", 0.9
    s.cone("head", "skin", (-0.6, 0, 50.8), (0.0, 0, 56.4), 2.9, 2.6)
    s.ball("head", bald, (-0.2, 0, 61.0), (4.1, 3.5, 3.9))
    s.ball("head", "skin", (1.5, 0, 57.8), (2.6, 2.9, 3.2))
    s.cone("head", "skin", (2.75, -1.0, 55.0), (2.75, 1.0, 55.0), 1.1, 1.1, 1.0)
    s.cone("head", "skin", (3.75, 0, 60.5), (4.75, 0, 58.3), 0.48, 0.62, 0.6)
    s.mirrored = True
    s.cone("head", "skin", (3.5, 0.5, 61.1), (2.3, 2.5, 61.05), 0.62, 0.34, 1.2)  # brow
    s.cone("head", "skin", (2.9, 1.8, 58.75), (0.8, 2.85, 59.3), 0.52, 0.34, 1.4)  # cheekbone
    s.cone("head", "skin", (0.2, 2.45, 57.2), (2.7, 1.45, 55.2), 0.95, 0.85, 1.7)  # jaw
    s.ball("head", "skin", (4.5, 0.45, 58.2), (0.5, 0.36, 0.34), k=0.3)
    s.ball("head", "sunk", (4.45, 0.3, 57.95), (0.3, 0.14, 0.12), cut=True, k=0.1)
    s.ball("head", "skin", (-0.5, 3.6, 59.6), (0.95, 0.42, 1.45), rot(0, 0, -16), k=0.3)
    s.ball("head", "sunk", (4.0, 1.4, 60.1), (1.3, 0.92, 0.5), cut=True, k=0.6)
    s.cone("head", "sunk", (4.5, 1.1, 58.1), (3.9, 1.75, 56.3), 0.16, 0.12, 0.5, cut=True)  # fold beside the mouth
    s.ball("head", "sunk", (2.5, 3.4, 57.2), (1.1, 0.6, 1.3), cut=True, k=1.8)
    s.mirrored = False
    s.ball("head", "gum", (4.1, 0, 56.55), (1.2, 1.3, 0.62), cut=True, k=0.3)
    s.chain("head", "sore", [(2.5, 1.7, 62.7), (1.6, 2.6, 62.4), (0.9, 3.1, 61.2), (1.5, 2.9, 60.0)], [0.14, 0.42, 0.42, 0.14], 0.5)
    s.layer, s.k = "eyes", 0
    s.mirrored = True
    s.ball("head", "eye", (2.98, 1.36, 60.05), 0.46)
    for y in (0.24, 0.7):
        s.box("head", "tooth", (3.6 - y * 0.2, y, 57.0), (0.16, 0.2, 0.22), 0.07)
    s.mirrored = False
    s.layer, s.k = "collar", 0.3
    s.tube("chest", "trim", (-0.1, 0, 51.4), (0.5, 0, 53.4), 3.6, 0.4, hole=2.7)
    if kind == "rifle":
        s.layer, s.k = "helmet", 0
        s.shell("head", "helmet", (-0.35, 0, 61.1), (4.95, 4.35, 4.75), 0.3, lambda q: -0.55 - q[..., 2] - 0.16 * q[..., 0].clamp(min=0))
        s.shell("head", "strap", (-0.35, 0, 61.1), (5.1, 4.5, 4.85), 0.28, lambda q: (q[..., 2] - 0.75).abs() - 0.42)
        s.cone("head", "strap", (1.3, -3.7, 60.6), (2.7, -2.1, 55.0), 0.24)
        s.cone("head", "strap", (1.3, 3.7, 60.6), (2.7, 2.1, 55.0), 0.24)
        s.box("head", "trim", (4.6, 0, 62.6), (0.3, 0.7, 0.7), 0.15, rot(0, -14, 0))
    elif kind == "marine":
        s.layer, s.k = "helmet", 0
        s.shell("head", "helmet", (-0.15, 0, 61.2), (4.75, 4.05, 4.5), 0.4, lambda q: torch_max(-3.6 - q[..., 2], q[..., 0] - 3.3))
        s.box("head", "trim", (-0.2, 0, 65.6), (3.4, 0.55, 0.45), 0.25, rot(0, 4, 0))
        s.mirrored = True
        s.tube("head", "trim", (-0.4, 3.6, 60.4), (-0.4, 4.6, 60.4), 1.35, 0.3)
        s.mirrored = False
        s.ball("head", "visor", (2.0, 0, 60.2), (3.2, 3.1, 2.5))
        s.box("head", "helmet", (3.6, 0, 56.8), (1.3, 2.3, 1.4), 0.7)
    if kind != "marine":
        s.place(GUN_REST, GRIP)
        firearm(s, "rifle" if kind == "rifle" else "shotgun")
        s.place()
    return s


def torch_max(a, b):  # noqa: ANN001, ANN201 - tensors
    import torch

    return torch.maximum(a, b)


FINE = ("head", "eyes", "helmet", "gun", "glove", "collar")
BLOOD = 0.5


# ---- poses ----
def hold(p: Pose, grip: tuple, aim: tuple[float, float, float], fore: float, pole: tuple = (-0.5, -0.5, -1)) -> Pose:
    """Put the weapon grip somewhere, point it, and bring both hands to it."""
    gun = rot(*aim)
    hand = gun @ GUN_REST.T
    wrist = np.asarray(grip, float) - hand @ (GRIP - RIG.pivot[RIG.names.index("RHand")])
    p.reach("RUarm", "RFore", "RHand", wrist, pole).face("RHand", hand)
    # Left palm under the barrel, thumb forward.
    left = gun @ np.column_stack([[1, 0, 0], [0, 0.25, -0.97], [0, 0.97, 0.25]])
    palm = np.asarray(grip, float) + gun @ np.array([fore, 0, 1.6])
    wrist = palm - left @ (GRIP * [1, -1, 1] - RIG.pivot[RIG.names.index("LHand")])
    return p.reach("LUarm", "LFore", "LHand", wrist, (-0.3, 0.8, -1)).face("LHand", left)


def legs(p: Pose, left: tuple, right: tuple) -> Pose:
    """Feet as (forward, side, height, pitch)."""
    for side, (x, y, z, tilt), s in (("L", left, 1), ("R", right, -1)):
        p.reach(f"{side}Thigh", f"{side}Shin", f"{side}Foot", (x - 0.5, s * (4.8 + y), z + 4.2), (1, s * 0.15, 0.1))
        p.face(f"{side}Foot", rot(0, tilt, s * 6))
    return p


def poses(fore: float) -> dict[str, Pose]:
    out: dict[str, Pose] = {}

    def upper(p: Pose, lean: float, yaw: float, bob: float = 0.0, aim: bool = False) -> Pose:
        p.turn("chest", 0, lean, yaw).turn("head", 0, -lean * 0.7, -yaw)
        if aim:
            return hold(p, (8.5, -4.6, 44.5 + bob), (0, 0, 3), fore, (-0.4, -1, -0.6))
        return hold(p, (6.5, -6.5, 37 + bob), (0, 14, 32), fore, (-0.8, -0.8, -0.6))

    idle = RIG.pose(-1.0)
    idle.turn("pelvis", 0, 0, -8)
    out["idle"] = upper(legs(idle, (2.5, 0.8, 0, 0), (-2.5, 0.8, 0, 0)), 6, 10)
    for name, left, right, lift, lean, yaw in (
        ("walk0", (9.5, -0.8, 0.2, -14), (-9.0, -0.8, 1.6, 26), -3.0, 11, -12),
        ("walk1", (0.5, -0.6, 0, 0), (-1.5, -0.6, 4.5, 24), -1.2, 9, 0),
        ("walk2", (-9.0, -0.8, 1.6, 26), (9.5, -0.8, 0.2, -14), -3.0, 11, 12),
        ("walk3", (-1.5, -0.6, 4.5, 24), (0.5, -0.6, 0, 0), -1.2, 9, 0),
    ):
        p = RIG.pose(lift)
        p.turn("pelvis", 0, 3, -yaw * 0.7)
        out[name] = upper(legs(p, left, right), lean, yaw, lift)
    for name, lean, back in (("aim", 8, 0.0), ("fire", 1, -2.2)):
        p = RIG.pose(-2.2, (back * 0.4, 0, 0)).turn("pelvis", 0, 0, -22)
        legs(p, (6, 1.0, 0, 0), (-5.5, 1.4, 0.3, 6)).turn("chest", 0, lean, 24).turn("head", 6, -lean, -4)
        out[name] = hold(p, (8.5 + back, -4.8, 46 + back * -0.3), (0, back * 2.4, 2), fore, (-0.4, -1, -0.5))
    p = RIG.pose(-2.5, (-1.5, 0, 0)).turn("pelvis", 4, -8, 10)
    legs(p, (4, 1, 0, -4), (-5, 1, 0.4, 8)).turn("chest", 10, -20, 22).turn("head", 14, -18, 16)
    p.turn("LUarm", -50, -20, 0).turn("LFore", 0, -70, 20)
    p.reach("RUarm", "RFore", "RHand", (3, -14, 36), (-1, -0.4, 0)).face("RHand", rot(0, 50, 0) @ GUN_REST.T)
    out["pain"] = p
    # Death: knocked back, buckles, lands.
    p = RIG.pose(-3.5, (-4, 0, 0)).turn("pelvis", 0, -18, 14)
    legs(p, (4, 1.5, 0.4, -18), (-6, 1.5, 0.4, 10)).turn("chest", -6, -26, 20).turn("head", 0, -30, 10)
    p.turn("LUarm", 62, -30, 0).turn("LFore", 0, -40, 0).turn("RUarm", -58, -42, 0).turn("RFore", 0, -45, 0)
    out["die0"] = p
    p = RIG.pose(-14, (-9, 0, 0)).turn("pelvis", 0, -48, 10)
    legs(p, (6, 3, 0.4, -24), (1, 3, 0.4, -8)).turn("chest", 0, -18, 10).turn("head", 0, 20, 0)
    p.turn("LUarm", 70, -40, 0).turn("LFore", 0, -50, 0).turn("RUarm", -74, -50, 0).turn("RFore", 0, -30, 0)
    out["die1"] = p

    def sprawl(twist: float, drop: float) -> Pose:
        p = RIG.pose(drop - 33, (-16, 0, 0)).turn("pelvis", twist, -87, 0)
        p.turn("chest", 0, -4, 6).turn("head", 0, 8, 42)
        p.turn("LUarm", 64, 8, 0).turn("LFore", 20, 10, 0).turn("RUarm", -48, 10, 0).turn("RFore", -30, 4, 0).turn("RHand", 0, 0, 20)
        p.turn("LThigh", 16, -10, 10).turn("LShin", 0, 22, 0).turn("LFoot", 0, 26, 20)
        return p.turn("RThigh", -24, -34, -10).turn("RShin", 0, 66, 0).turn("RFoot", 0, 20, -10)

    out["die2"], out["die3"] = sprawl(6, 8.5), sprawl(4, 5.6)
    return out


def capsules() -> list[tuple]:
    """Stand-ins the ray tracer uses for shadows and reflections: joint, from, to, radius, material."""
    out = [
        ("chest", (0, -3.5, 47.5), (0, 3.5, 47.5), 5.6, "armor"),
        ("pelvis", (0.2, -2.0, 38), (0.2, 2.0, 38), 4.6, "armor"),
        ("pelvis", (-0.2, -2.6, 33), (-0.2, 2.6, 33), 4.4, "cloth"),
        ("head", (0.4, 0, 57), (0, 0, 61.4), 4.2, "skin"),
        ("chest", (-6.2, 0, 43.5), (-6.2, 0, 49), 3.0, "trim"),
    ]
    for s, q in (("L", 1), ("R", -1)):
        out += [
            (f"{s}Uarm", (-0.3, q * 9.2, 48.5), (-0.7, q * 10.2, 41), 3.0, "armor"),
            (f"{s}Fore", (-0.8, q * 10.5, 39), (0.3, q * 11.6, 28.5), 1.8, "skin"),
            (f"{s}Thigh", (0.3, q * 4, 30), (0.8, q * 4.4, 19), 3.5, "cloth"),
            (f"{s}Shin", (0.6, q * 4.5, 17.5), (-0.3, q * 4.8, 4), 2.7, "cloth"),
            (f"{s}Foot", (-1.2, q * 4.9, 2), (4.2, q * 5.2, 1.8), 1.9, "boot"),
        ]
    return out
