"""Material notes: what each texture is *depicting*, written by looking at it.

The networks recover detail but have no idea that a grey gradient is brushed steel
or that a red square is a lamp. These notes supply that. First match wins; names
are shell patterns and flats are prefixed with "F:".
"""

from __future__ import annotations

from dataclasses import dataclass
from fnmatch import fnmatch


@dataclass(frozen=True)
class Material:
    metal: float = 0.0  # how strongly reflections take the surface colour
    rough: tuple[float, float] = (0.55, 0.95)  # range the roughness network is mapped into
    relief: float = 1.0  # normal map strength
    glow: str = "none"  # none | hue (saturated lamps/screens) | white (tubes) | all
    glow_gain: float = 1.0
    deglare: float = 0.0  # remove painted-on highlights so real ones can replace them
    liquid: bool = False


STEEL = Material(metal=0.85, rough=(0.22, 0.5), relief=0.8, glow="hue", deglare=0.7)
PAINTED = Material(metal=0.35, rough=(0.35, 0.75), relief=1.2, glow="hue")
RUST = Material(metal=0.25, rough=(0.5, 0.95), relief=1.3, glow="hue")
STONE = Material(rough=(0.6, 0.98), relief=1.5, glow="hue")
TILE = Material(rough=(0.25, 0.7), relief=1.3)
TECH = Material(metal=0.5, rough=(0.3, 0.7), relief=1.2, glow="hue", glow_gain=1.2)
TUBE = Material(metal=0.2, rough=(0.2, 0.5), relief=0.6, glow="white", glow_gain=1.6)
LAMP = Material(rough=(0.3, 0.7), glow="white", glow_gain=1.6)
SLIME = Material(rough=(0.03, 0.12), relief=0.5, glow="all", glow_gain=0.8, liquid=True)
WATER = Material(rough=(0.02, 0.08), relief=0.4, liquid=True)
LAVA = Material(rough=(0.4, 0.8), relief=1.0, glow="all", glow_gain=2.0, liquid=True)

NOTES: list[tuple[str, Material]] = [
    ("F:NUKAGE*", SLIME), ("F:SLIME0*", SLIME), ("F:LAVA*", LAVA),
    ("F:FWATER*", WATER), ("F:BLOOD*", WATER),
    ("F:TLITE*", LAMP), ("F:FLAT2", LAMP), ("F:FLAT17", LAMP), ("F:FLOOR1_7", LAMP),
    ("F:CEIL1_2", LAMP), ("F:CEIL1_3", LAMP), ("F:CEIL3_4", LAMP), ("F:GRNLITE1", LAMP),
    ("F:FLAT22", Material(metal=0.3, rough=(0.1, 0.4), glow="hue", glow_gain=1.3)),
    ("F:CONS1_*", TECH), ("F:CEIL4_*", TILE), ("F:FLAT14", TILE), ("F:FLOOR1_1", TILE),
    ("F:FLAT23", STEEL), ("F:FLAT20", PAINTED), ("F:STEP*", RUST),
    ("F:FLOOR4_8", PAINTED), ("F:FLOOR5_*", RUST), ("F:FLOOR0_*", TILE), ("F:FLOOR4_*", TILE),
    ("F:FLOOR6_*", STONE), ("F:CEIL5_*", RUST), ("F:CEIL3_*", PAINTED), ("F:*", STONE),
    ("LITE*", TUBE), ("DOORBLU*", TUBE), ("DOORRED*", TUBE), ("DOORYEL*", TUBE),
    ("SW?COMM", STEEL), ("SHAWN*", STEEL), ("SUPPORT*", STEEL), ("DOOR3", STEEL),
    ("DOORSTOP", STEEL), ("BIGDOOR1", STEEL), ("PLANET1", TECH), ("EXIT*", TECH),
    ("COMP*", TECH), ("TEKWALL*", TECH), ("PLAT1", PAINTED), ("BIGDOOR*", PAINTED),
    ("REDWALL*", Material(rough=(0.2, 0.5), glow="hue", glow_gain=1.2)),
    ("SLADRIP*", Material(metal=0.2, rough=(0.3, 0.85), relief=1.3, glow="hue", glow_gain=1.3)),
    ("NUKE*", RUST), ("*STON*", STONE), ("GRAY*", STONE), ("BRICK*", STONE),
    ("START*", PAINTED), ("STARG*", PAINTED), ("METAL*", PAINTED), ("SKY*", Material(relief=0.0)),
    ("BR*", RUST), ("PIPE*", RUST), ("*", PAINTED),
]


def material_for(name: str) -> Material:
    return next(m for pattern, m in NOTES if fnmatch(name, pattern))
