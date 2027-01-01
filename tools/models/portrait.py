"""The marine on the HUD's monitor: a sculpted helmet, ray-marched once per expression.

    python tools/models/portrait.py assets/faces.png [first last]

Writes a sheet of ten faces a row in the order st_stuff.c numbers them: for each of five stages of health three
glances, turned right and left, struck, grinning, raging; then invulnerable and dead.
"""

from __future__ import annotations

import sys
from dataclasses import dataclass

import numpy as np
import torch
from PIL import Image

from sculpt import DEV, Mat, Sculpt, noise, rot, smin, t

FACE = (192, 240)
FINE = 3  # samples per pixel, each way
MATS = {
    "armour": Mat((54, 63, 40), metal=0.15, rough=0.42, wear=0.8),
    "steel": Mat((104, 106, 110), metal=0.9, rough=0.34, wear=0.5),
    "rubber": Mat((20, 20, 22), rough=0.6),
    "dark": Mat((9, 9, 10), rough=0.8),
    "lamp": Mat((255, 120, 24), rough=0.5, glow=2.2),
    "glass": Mat((8, 9, 11), rough=0.06),
}
NAMES = list(MATS)
GLASS = NAMES.index("glass")


def smax(a: torch.Tensor, b: torch.Tensor, k: float) -> torch.Tensor:
    return -smin(-a, -b, k)


def outline(p: torch.Tensor, grow: float = 0.0) -> torch.Tensor:
    """The visor seen from the front: wide at the brow, drawn in over the cheeks, a notch for the nose guard."""
    y, z = p[..., 1].abs(), p[..., 2]
    top = z - (2.15 + 0.16 * y)
    side = (y - 3.35 + 0.34 * (1.6 - z).clamp(min=0)) * 0.94
    low = (-1.55 + 0.5 * y - z) * 0.9
    nose = (-1.1 - 0.9 * (y - 0.9) - z) * 0.74 * (y < 3).float() + (y >= 3).float() * -9
    return smax(smax(smax(top, side, 0.5), low, 0.5), nose, 0.3) - grow


def marine(hole: bool) -> Sculpt:
    s = Sculpt(["root"], MATS)

    def extra(f, mat: str, k: float = 0.1, cut: bool = False) -> None:  # noqa: ANN001
        s.add(f, "root", mat, k, cut, (0, 0, 0), 9.0)

    both = (-1, 1)
    # Shell: skull, flat cheeks and a jutting jaw, opened for the visor.
    s.layer, s.k = "helmet", 0.9
    s.ball("root", "armour", (-0.3, 0, 1.0), (4.9, 4.2, 4.5))
    s.ball("root", "armour", (-0.6, 0, -1.4), (4.5, 3.9, 3.9))
    s.box("root", "armour", (2.3, 0, -3.3), (1.9, 1.85, 1.35), 0.7, rot(0, 8, 0))
    for q in both:
        s.box("root", "armour", (1.4, q * 3.0, -2.0), (1.9, 0.7, 1.7), 0.45, rot(0, 0, q * -24), k=0.5)
    s.box("root", "", (-1.0, 0, -7.6), (6, 6, 2.1), 0.3, k=0.2, cut=True)
    extra(lambda p: smax(outline(p), -p[..., 0] + 0.6, 0.1), "", 0.12, True)
    for q in both:  # seams over the skull, and the line where the jaw piece meets the shell
        s.box("root", "", (-0.5, q * 1.55, 4.2), (6, 0.07, 2.2), 0.03, rot(q * -6, 0, 0), k=0.06, cut=True)
        s.box("root", "", (2.0, q * 2.35, -3.2), (3.2, 0.07, 1.6), 0.03, rot(q * 14, 0, 0), k=0.06, cut=True)
    # Crest and brow.
    s.layer, s.k = "crest", 0.06
    extra(lambda p: smax(smax(((p - t([-0.3, 0, 1.0])) / t([5.15, 4.45, 4.8])).norm(dim=-1).sub(1).mul(4.4), p[..., 1].abs() - 0.95, 0.15), 2.9 - p[..., 2], 0.15), "armour")
    s.box("root", "", (1.6, 0, 5.5), (2.6, 0.28, 0.9), 0.1, rot(0, 22, 0), cut=True)
    s.layer = "brow"

    def rim(p: torch.Tensor) -> torch.Tensor:
        skull = smin(((p - t([-0.3, 0, 1.0])) / t([4.9, 4.2, 4.5])).norm(dim=-1).sub(1).mul(4.3), ((p - t([-0.6, 0, -1.4])) / t([4.5, 3.9, 3.9])).norm(dim=-1).sub(1).mul(4.0), 0.9)
        ring = smax(outline(p, 0.42), -outline(p, 0.02), 0.1)
        return smax(smax(ring, skull - 0.34, 0.16), 0.6 - p[..., 0], 0.1)

    extra(rim, "steel")
    # Visor.
    s.layer = "visor"

    def pane(p: torch.Tensor) -> torch.Tensor:
        d = ((p - t([-0.45, 0, 0.35])) / t([4.75, 3.95, 4.3])).norm(dim=-1).sub(1).mul(4.2)
        return smax(torch.maximum(d, -0.16 - d), outline(p, 0.1), 0.05)

    extra(pane, "glass")
    if hole:
        edge = [(1.1, 1.0), (1.9, 1.35), (2.35, 0.7), (2.1, 0.35), (2.55, -0.25), (1.75, -0.35), (1.3, -0.9), (1.05, -0.1), (0.35, 0.15)]
        extra(lambda p: smax(polygon(p[..., 1], p[..., 2], edge), -p[..., 0], 0.0), "glass", 0.0, True)
    s.layer = "inside"
    s.ball("root", "dark", (-1.6, 0, 0.3), (3.9, 3.4, 3.7))
    # Breather: a grille between two canisters, hoses running back under the jaw.
    s.layer = "breather"
    s.box("root", "steel", (4.0, 0, -3.15), (0.55, 1.25, 0.95), 0.25, rot(0, 8, 0))
    for i in range(5):
        s.box("root", "", (4.6, 0, -2.6 - i * 0.28), (0.4, 0.95, 0.07), 0.03, rot(0, 8, 0), cut=True, k=0.03)
    for q in both:
        s.tube("root", "steel", (2.6, q * 2.15, -3.5), (4.5, q * 2.5, -3.75), 0.85, 0.16)
        s.tube("root", "rubber", (4.2, q * 2.44, -3.71), (4.68, q * 2.53, -3.77), 0.62, 0.08)
        for i in range(3):
            s.tube("root", "", (4.5, q * 2.5, -3.75), (5, q * 2.6, -3.8), 0.5 - i * 0.16, 0.01, hole=0.42 - i * 0.16, cut=True, k=0.02)
    s.layer, s.k = "hose", 0.05
    for q in both:
        path = [np.array([2.7, q * 2.4, -3.9]), np.array([1.6, q * 3.5, -4.6]), np.array([0.2, q * 4.1, -5.6]), np.array([-1.5, q * 4.3, -7.0])]
        for a, b in zip(path, path[1:]):
            for j in np.arange(0, 1, 0.2):
                s.ball("root", "rubber", a + (b - a) * j, 0.52)
    # Ear pieces with a stub aerial on one, a lamp on the other.
    s.layer, s.k = "ears", 0.04
    for q in both:
        s.tube("root", "steel", (-0.7, q * 3.6, 0.1), (-0.7, q * 4.5, 0.1), 1.35, 0.2)
        s.tube("root", "armour", (-0.7, q * 4.3, 0.1), (-0.7, q * 4.75, 0.1), 0.95, 0.16)
        s.box("root", "steel", (0.9, q * 3.95, 1.9), (0.95, 0.32, 0.36), 0.1, rot(0, 0, q * -18))
    s.tube("root", "lamp", (1.4, 3.85, 1.9), (2.0, 3.68, 1.9), 0.23, 0.05)
    s.tube("root", "rubber", (-1.0, -4.3, 0.4), (-1.3, -4.5, 4.6), 0.15, 0.05)
    return s


def torso() -> Sculpt:
    s = Sculpt(["root"], MATS)
    s.layer, s.k = "neck", 0.2
    for i in range(4):
        s.tube("root", "rubber", (-0.8, 0, -5.0 - i * 0.55), (-0.8, 0, -5.4 - i * 0.55), 2.9 + 0.1 * i, 0.18)
    s.layer = "collar"
    s.tube("root", "steel", (-0.8, 0, -7.3), (-0.5, 0, -6.5), 4.5, 0.25, hole=3.5)
    s.layer, s.k = "chest", 0.5
    s.box("root", "armour", (-0.5, 0, -10.2), (3.4, 6.2, 3.0), 1.0)
    for q in (-1, 1):
        s.box("root", "armour", (1.0, q * 3.3, -9.9), (2.6, 2.7, 2.6), 0.6, rot(0, -14, q * 8))
        s.box("root", "", (3.6, q * 3.3, -8.2), (0.5, 1.6, 0.14), 0.05, rot(0, 0, q * 8), cut=True, k=0.05)
    s.box("root", "", (3.5, 0, -10), (1.2, 0.14, 4), 0.05, cut=True, k=0.08)
    s.layer, s.k = "shoulders", 0.1
    for q in (-1, 1):
        s.ball("root", "armour", (-1.0, q * 8.6, -9.9), (3.7, 3.2, 3.5))
        s.box("root", "", (-1, q * 8.9, -9.5), (6, 0.1, 6), 0.04, rot(q * 24, 0, 0), cut=True, k=0.08)
        s.box("root", "steel", (1.4, q * 6.0, -7.8), (0.5, 0.55, 1.3), 0.15, rot(0, -30, 0))
    return s


def polygon(y: torch.Tensor, z: torch.Tensor, points: list[tuple[float, float]]) -> torch.Tensor:
    """Signed distance to a closed outline."""
    d, inside = torch.full_like(y, 1e9), torch.zeros_like(y, dtype=torch.bool)
    for (ay, az), (by, bz) in zip(points, points[1:] + points[:1]):
        ey, ez = by - ay, bz - az
        h = (((y - ay) * ey + (z - az) * ez) / (ey * ey + ez * ez)).clamp(0, 1)
        d = torch.minimum(d, torch.hypot(y - ay - ey * h, z - az - ez * h))
        inside ^= ((az > z) != (bz > z)) & (y < ey * (z - az) / (ez or 1e-9) + ay)
    return torch.where(inside, -d, d)


@dataclass
class Look:
    turn: float = 0.0
    nod: float = 0.0
    lean: float = 0.0
    hurt: int = 0  # 0 untouched .. 4 nearly dead, 5 dead
    glow: tuple[float, float, float] = (1.0, 0.42, 0.10)  # of the displays inside
    lit: float = 0.5
    gold: float = 0.0
    flash: float = 0.0


def looks() -> list[Look]:
    out = []
    for hurt in range(5):
        nod, lean, lit = hurt * 2.2, [0, -1.5, 3, -4, 6][hurt], [0.5, 0.46, 0.42, 0.34, 0.24][hurt]
        base = {"nod": nod, "lean": lean, "hurt": hurt, "lit": lit}
        out += [Look(turn=-11, **base), Look(**base), Look(turn=11, **base), Look(turn=36, **base), Look(turn=-36, **base)]
        out.append(Look(turn=4, nod=nod - 13, lean=lean + 7, hurt=hurt, lit=0.9, glow=(1, 0.12, 0.06), flash=1))  # struck
        out.append(Look(turn=-6, nod=nod - 5, lean=lean - 5, hurt=hurt, lit=1.3, glow=(0.25, 1.0, 0.55)))  # a new weapon
        out.append(Look(nod=nod + 8, lean=lean, hurt=hurt, lit=1.9, glow=(1, 0.10, 0.04)))  # rage
    out.append(Look(lit=2.4, glow=(1, 0.78, 0.30), gold=1))
    out.append(Look(turn=14, nod=24, lean=17, hurt=5, lit=0.0))
    return out


SOFTBOX = [((0.55, -0.62, 0.55), (0.30, 0.16), (1.0, 0.93, 0.82), 9.0), ((0.35, 0.80, 0.30), (0.10, 0.42), (0.55, 0.75, 1.0), 5.0), ((0.5, 0.15, -0.85), (0.5, 0.12), (1.0, 0.55, 0.28), 1.6)]


def room(d: torch.Tensor, blur: torch.Tensor) -> torch.Tensor:
    """What a surface mirrors: a dark corridor with a lamp overhead, a cold strip to one side and a warm floor."""
    up = d[..., 2:3]
    c = t([0.03, 0.035, 0.045]) * (1.2 + up) + t([0.10, 0.07, 0.045]) * torch.exp(-((up + 0.25) / 0.16) ** 2)
    for way, (wide, high), colour, power in SOFTBOX:
        f = t(way) / t(way).norm()
        side = torch.linalg.cross(t([0, 0, 1.0]), f)
        side = side / side.norm()
        over = torch.linalg.cross(f, side)
        a, b, ahead = (d @ side).abs(), (d @ over).abs(), d @ f
        soft = 0.02 + blur * 0.9
        cover = torch.sigmoid((wide - a) / soft * 3) * torch.sigmoid((high - b) / soft * 3) * (ahead > 0)
        c = c + (cover * power / (1 + blur * 7))[..., None] * t(colour)
    return c


CRACKS = [  # where, how many rays, how long, at which stage it appears
    ((-1.9, 1.15), 7, 1.0, 1), ((1.35, 0.35), 13, 2.6, 2), ((-1.1, -0.35), 11, 2.2, 3), ((1.5, 0.3), 19, 4.2, 4), ((-0.4, 1.3), 17, 3.6, 5),
]  # fmt: skip


def cracks(y: torch.Tensor, z: torch.Tensor, hurt: int) -> tuple[torch.Tensor, torch.Tensor]:
    """Bright fracture lines and the crushed glass round each impact."""
    line, crush = torch.zeros_like(y), torch.zeros_like(y)
    for n, ((cy, cz), rays, reach, stage) in enumerate(CRACKS):
        if hurt < stage:
            continue
        rng = np.random.default_rng(40 + n)
        dy, dz = y - cy, z - cz
        r = torch.hypot(dy, dz)
        a = torch.atan2(dz, dy)
        for i in range(rays):
            way, long = 2 * np.pi * (i + rng.uniform(-0.35, 0.35)) / rays, reach * rng.uniform(0.35, 1.0)
            bend = 0.10 * torch.sin(r * rng.uniform(2, 5) + rng.uniform(0, 6)) + 0.04 * torch.sin(r * rng.uniform(9, 15))
            off = torch.remainder(a - way - bend + np.pi, 2 * np.pi) - np.pi
            width = 0.022 * (1 - r / long).clamp(0, 1) + 0.006
            line = torch.maximum(line, torch.exp(-((off * r) / width) ** 2) * (r < long))
        for i in range(2 + rays // 7):  # broken rings between the rays
            ring = reach * (0.13 + 0.15 * i) * (1 + 0.16 * torch.sin(a * rng.integers(3, 7) + rng.uniform(0, 6)))
            part = (torch.sin(a * rng.integers(2, 5) + rng.uniform(0, 6)) > -0.1).float()
            line = torch.maximum(line, torch.exp(-((r - ring) / 0.014) ** 2) * part * 0.8)
        crush = torch.maximum(crush, torch.exp(-((r / (0.10 * reach)) ** 2)))
    return line, crush


def render(look: Look, size: tuple[int, int] = FACE, fine: int = FINE) -> np.ndarray:
    head, trunk = marine(look.hurt >= 4), torso()
    turn = rot(0, 0, look.turn) @ rot(0, look.nod, 0) @ rot(look.lean, 0, 0)
    pivot = np.array([-1.0, 0, -4.5])
    m, o = t(turn), t(pivot)
    parts = head.parts + trunk.parts

    def inner(p: torch.Tensor) -> torch.Tensor:
        return (p - o) @ m + o

    def dist(p: torch.Tensor) -> torch.Tensor:
        return torch.minimum(head.distance(inner(p)), trunk.distance(p))

    def grad(p: torch.Tensor, e: float) -> torch.Tensor:
        g = torch.stack([dist(p + t(a) * e) - dist(p - t(a) * e) for a in np.eye(3)], -1)
        return g / g.norm(dim=-1, keepdim=True).clamp(min=1e-6)

    w, h = size[0] * fine, size[1] * fine
    ys = (torch.arange(w, device=DEV) + 0.5) / w * 2 - 1
    zs = 1 - (torch.arange(h, device=DEV) + 0.5) / h * 2
    gz, gy = torch.meshgrid(zs, ys, indexing="ij")
    eye = t([34.0, 0, 1.2])
    tall = 6.9
    target = torch.stack([torch.zeros_like(gy), gy * tall * size[0] / size[1], gz * tall - 0.75], -1).reshape(-1, 3)
    ray = target - eye
    ray = ray / ray.norm(dim=-1, keepdim=True)
    far = torch.full((len(ray),), 24.0, device=DEV)
    going = torch.arange(len(ray), device=DEV)
    for _ in range(90):
        step = dist(eye + ray[going] * far[going, None])
        far[going] += step.clamp(max=2) * 0.8
        going = going[(step > 0.003) & (far[going] < 46)]
        if not len(going):
            break
    hit = dist(eye + ray * far[:, None]).abs() < 0.05
    hit &= far < 46
    q = eye + ray[hit] * far[hit][:, None]
    v = -ray[hit]
    n = grad(q, 0.02)
    local = inner(q)
    each = torch.stack([(f.f(local) if i < len(head.parts) else f.f(q)).abs() if f.mat and not (f.cut and f.mat != "glass") else torch.full((len(q),), 1e3, device=DEV) for i, f in enumerate(parts)])
    # A cut leaves the material it was cut into.
    which = torch.tensor([NAMES.index(f.mat) if f.mat else 0 for f in parts], device=DEV)[each.argmin(0)]
    table = t([[*((c / 255) ** 2.2 for c in k.rgb), k.metal, k.rough, k.wear, k.glow] for k in MATS.values()])[which]
    base, metal, rough, wear, glow = table[:, :3], table[:, 3:4], table[:, 4:5], table[:, 5:6], table[:, 6:7]
    glass = which == GLASS

    # Shade from the surroundings, rubbed edges.
    occ = torch.zeros(len(q), device=DEV)
    for step, weight in ((0.2, 0.25), (0.5, 0.3), (1.2, 0.3), (2.6, 0.25)):
        occ += weight * (1 - dist(q + n * step) / step).clamp(0, 1)
    ao = (1 - occ).clamp(0.05, 1)[:, None]
    edge = ((dist(q - n * 0.16) + 0.16) / 0.11).clamp(0, 1)[:, None]
    fine_grain = noise(local, 3.1, 1)[:, None] * 0.5 + noise(local, 9.0, 2)[:, None] * 0.5
    worn = (edge * wear * 1.25 + 0.5 * fine_grain - 0.28).clamp(0, 1)
    nicks = (noise(local * t([1, 1, 2.6]), 2.1, 5)[:, None] + 0.35 * noise(local, 8.0, 6)[:, None] - 0.98 + 0.07 * look.hurt).clamp(0, 1) * 6 * (wear > 0.6)
    bare = torch.maximum(worn, nicks.clamp(0, 1) * 0.8)
    base = base * (1 + 0.22 * fine_grain) * (1 - bare) + t([0.30, 0.30, 0.29]) * bare
    metal, rough = metal + (0.85 - metal) * bare, rough + (0.36 - rough) * bare
    # Grime in the corners, soot and blood as it gets worse.
    dirt = ((1 - ao) * 1.3 + 0.5 * noise(local, 0.7, 8)[:, None] - 0.35 + 0.06 * look.hurt).clamp(0, 0.85) * (~glass)[:, None]
    base = base * (1 - dirt) + t([0.018, 0.013, 0.008]) * dirt
    rough = rough + (0.85 - rough) * dirt * 0.7
    if look.hurt > 1:
        run = local * t([1, 1, 0.28])
        stain = noise(local, 0.34, 21) * 0.6 + noise(run, 1.1, 22) * 0.4 + noise(run, 3.3, 23) * 0.22 + 0.05 * local[:, 1] - 0.05 * local[:, 2]
        cover = ((stain - [0, 0, 0.78, 0.60, 0.42, 0.20][look.hurt]) * 7).clamp(0, 1)[:, None] * 0.93
        base = base * (1 - cover) + t([0.048, 0.003, 0.002]) * cover
        metal, rough = metal * (1 - cover), rough * (1 - cover) + 0.22 * cover
        bloody = cover
    else:
        bloody = torch.zeros_like(rough)

    def lamp(way: list[float], colour: list[float], sharp: bool = True) -> torch.Tensor:
        to = t(way) / t(way).norm()
        shade = torch.ones(len(q), device=DEV)
        if sharp:
            far = torch.full((len(q),), 0.15, device=DEV)
            for _ in range(28):
                d = dist(q + n * 0.03 + to * far[:, None])
                shade = torch.minimum(shade, (d * 9 / far).clamp(0, 1))
                far = far + d.clamp(0.05, 1.2)
        half = v + to
        half = half / half.norm(dim=-1, keepdim=True)
        nl, nh, nv = (n @ to).clamp(0, 1)[:, None], (n * half).sum(-1).clamp(0, 1)[:, None], (n * v).sum(-1).clamp(0.02, 1)[:, None]
        a2 = rough.clamp(0.08) ** 4
        ggx = a2 / (np.pi * (nh * nh * (a2 - 1) + 1) ** 2)
        vis = 0.25 / (nl * (1 - rough / 2) + rough / 2) / (nv * (1 - rough / 2) + rough / 2)
        f0 = 0.04 * (1 - metal) + base * metal
        return (base * (1 - metal) / np.pi + f0 * ggx * vis) * nl * shade[:, None] * t(colour)

    flash = look.flash
    out = lamp([0.6, -0.62, 0.75], [9.0 + 4 * flash, 8.3, 7.2])
    out = out + lamp([-0.55, 0.85, 0.35], [2.6, 3.8, 5.6])
    out = out + lamp([0.3, 0.7, -0.2], [0.9 + 5 * flash, 0.55, 0.35], False) + base * (1 - metal) * ao * (0.10 + 0.07 * n[:, 2:3])
    nv = (n * v).sum(-1).clamp(0, 1)[:, None]
    mirror = 2 * nv * n - v
    f0 = 0.04 * (1 - metal) + base * metal
    fresnel = f0 + (torch.maximum(1 - rough, f0) - f0) * (1 - nv) ** 5
    out = out + room(mirror, rough[:, 0]) * fresnel * ao * (1 - 0.6 * bloody)
    # Visor: a dark mirror over a faint glow from the displays inside, until it breaks.
    y, z = local[:, 1], local[:, 2]
    line, crush = cracks(y, z, look.hurt)
    tint = t([1.0, 0.72, 0.30]) if look.gold else t([0.82, 0.92, 1.0])
    bent = n + 0.10 * (line + crush)[:, None] * torch.stack([noise(local, 4, 31), noise(local, 4, 32), noise(local, 4, 33)], -1)
    bent = bent / bent.norm(dim=-1, keepdim=True)
    mirror = 2 * (bent * v).sum(-1, keepdim=True) * bent - v
    shine = 0.055 + 0.9 * (1 - nv) ** 4 + 0.55 * look.gold
    pane = room(mirror, torch.full_like(y, 0.02)) * shine * tint
    well = torch.exp(-((z + 0.9) / 1.15) ** 2) * (0.35 + 0.65 * torch.exp(-((y.abs() - 1.25) / 0.9) ** 2))
    readout = (torch.sin(z * 24) > 0.1) * torch.exp(-((y - 1.9) / 0.42) ** 2 * 2) * (noise(torch.stack([y * 5, z * 3.82, z * 0], -1), 1, 9) > -0.1) * torch.exp(-((z - 0.6) / 0.75) ** 2)
    sweep = torch.exp(-((z - 0.45 - 0.05 * y * y) / 0.045) ** 2) * (y.abs() < 2.6)
    flicker = 1.0 if look.hurt < 3 else 0.55 + 0.45 * (noise(torch.stack([z * 0, z * 0, z * 2.3], -1), 1, 77) > 0).float()
    pane = pane + ((well * 0.34 + readout * 0.5 + sweep * 0.3) * look.lit * flicker)[:, None] * t(list(look.glow))
    broken = (line * 0.55 + crush * 0.45)[:, None]
    pane = pane + broken * (0.25 + 1.2 * (n @ (t([0.6, -0.5, 0.7]) / 1.05)).clamp(0, 1)[:, None]) * t([0.75, 0.85, 0.95]) * (0.6 if look.hurt < 5 else 0.35)
    pane = pane * (1 - bloody * 0.86) + out * bloody
    out = torch.where(glass[:, None], pane, out)
    out = out + base * glow * (0.3 if look.hurt > 3 else 1.0) * (2.5 if flash else 1.0) * (look.hurt < 5)
    image = t([0.010, 0.012, 0.014]).expand(len(ray), 3).clone()
    halo = torch.exp(-(target[:, 1] ** 2 / 46 + (target[:, 2] - 1) ** 2 / 60))[:, None]
    image = image + halo * t([0.022, 0.028, 0.034]) + halo * flash * t([0.25, 0.03, 0.02])
    image[hit] = out
    image = image.reshape(h, w, 3)
    image = image.reshape(size[1], fine, size[0], fine, 3).clamp(max=3).mean((1, 3))
    a, b, c, d, e = 2.51, 0.03, 2.43, 0.59, 0.14
    x = image * 0.95
    return ((((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0, 1) ** (1 / 2.2)) * 255).round().byte().cpu().numpy()


if __name__ == "__main__":
    # With a first and a last number, just those, in one row.
    every = looks()
    first, last = (int(v) for v in sys.argv[2:4]) if len(sys.argv) > 3 else (0, len(every))
    with torch.no_grad():
        if len(sys.argv) > 3:
            tiles = [render(every[i]) for i in range(first, last)]
            Image.fromarray(np.hstack(tiles)).save(sys.argv[1])
        else:
            sheet = Image.new("RGB", (10 * FACE[0], 5 * FACE[1]))
            for i, look in enumerate(every):
                sheet.paste(Image.fromarray(render(look)), (i % 10 * FACE[0], i // 10 * FACE[1]))
            sheet.save(sys.argv[1], optimize=True)
