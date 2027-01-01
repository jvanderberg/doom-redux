"""Sculpting toolkit: signed-distance shapes in, skinned and shaded meshes out.

Space is rigid "screen" space: x forward, y left, z up, one unit = one map unit across.
(Doom shows the world 1.2 times taller than wide, so the renderer divides z by 1.2.)
"""

from __future__ import annotations

from collections.abc import Callable, Sequence
from dataclasses import dataclass, field

import numpy as np
import torch

DEV = "mps" if torch.backends.mps.is_available() else "cpu"
Vec = Sequence[float]
Field = Callable[[torch.Tensor], torch.Tensor]


@dataclass(frozen=True)
class Mat:
    """Surface description. `cloth` adds weave and folds, `dirt` is how readily it stains."""

    rgb: tuple[int, int, int]
    metal: float = 0.0
    rough: float = 0.7
    cloth: float = 0.0
    dirt: float = 0.3
    glow: float = 0.0
    wear: float = 0.0  # how much raised edges are rubbed bright
    lumps: float = 1.0  # unevenness of anything that is neither metal nor cloth
    crease: float = 0.0  # fine wrinkles, as in worn leather
    hair: float = 0.0
    flesh: float = 0.0  # human skin: pores, veins, blotches
    hide: float = 0.0  # thick animal skin: ropes of muscle and cracked creases
    second: tuple[int, int, int] | None = None  # colour the surface is mottled with


def t(v: Vec | np.ndarray) -> torch.Tensor:
    return torch.as_tensor(np.asarray(v, np.float32), device=DEV)


def rot(x: float = 0, y: float = 0, z: float = 0) -> np.ndarray:
    """Degrees about x, then y, then z."""
    a, b, c = np.radians([x, y, z])
    rx = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    ry = np.array([[np.cos(b), 0, np.sin(b)], [0, 1, 0], [-np.sin(b), 0, np.cos(b)]])
    rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    return rz @ ry @ rx


def noise(p: torch.Tensor, freq: float, seed: int = 0) -> torch.Tensor:
    """Smooth value noise, -1..1."""
    q = p * freq + seed * 17.3
    i = torch.floor(q)
    f = q - i
    u = f * f * (3 - 2 * f)
    total = torch.zeros_like(p[..., 0])
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                c = i + torch.tensor([dx, dy, dz], device=p.device, dtype=p.dtype)
                h = torch.sin((c * t([127.1, 311.7, 74.7])).sum(-1)) * 43.5453
                h = h - torch.floor(h)
                w = (u[..., 0] if dx else 1 - u[..., 0]) * (u[..., 1] if dy else 1 - u[..., 1])
                total = total + h * w * (u[..., 2] if dz else 1 - u[..., 2])
    return total * 2 - 1


def smin(a: torch.Tensor, b: torch.Tensor, k: float) -> torch.Tensor:
    if k <= 0:
        return torch.minimum(a, b)
    h = torch.clamp(k - (a - b).abs(), min=0) / k
    return torch.minimum(a, b) - h * h * k * 0.25


@dataclass
class Part:
    f: Field
    bone: int
    mat: str
    k: float  # blend radius with earlier parts of the same layer
    layer: str
    cut: bool = False
    centre: np.ndarray = field(default_factory=lambda: np.zeros(3))
    reach: float = 0.0


class Sculpt:
    def __init__(self, bones: Sequence[str], mats: dict[str, Mat]) -> None:
        self.bones = list(bones)
        self.mats = mats
        self.parts: list[Part] = []
        self.layer = "body"
        self.k = 0.0
        self.mirrored = False
        self.detail = 1.0  # size of shading detail: smaller for things held close to the eye
        self.cells: dict[str, float] = {}  # mesh size of particular layers
        self.grit = 0.0  # how used the whole figure looks: sinew, crumpled cloth, grime, old blood
        self.bury = 1.6  # how deep inside another layer a surface is before it is thrown away
        self.mud = 0.0  # height up to which it has waded through filth
        self.place()

    def place(self, m: np.ndarray | None = None, o: Vec = (0, 0, 0)) -> None:
        """Following shapes are authored in a frame rotated by `m` and moved by `o`."""
        self.m, self.o = np.eye(3) if m is None else m, np.asarray(o, float)

    def to(self, p: Vec) -> np.ndarray:
        return self.m @ np.asarray(p, float) + self.o

    def way(self, turn: np.ndarray | None) -> np.ndarray:
        return self.m if turn is None else self.m @ turn

    # ---- shapes ----
    def add(self, f: Field, bone: str, mat: str, k: float | None, cut: bool, centre: Vec, reach: float) -> None:
        k = self.k if k is None else k
        c = np.asarray(centre, float)
        self.parts.append(Part(f, self.bones.index(bone), mat, k, self.layer, cut, c, reach))
        if self.mirrored:
            flip = t([1, -1, 1])
            other = "R" + bone[1:] if bone[0] == "L" and "R" + bone[1:] in self.bones else bone
            self.parts.append(Part(lambda p: f(p * flip), self.bones.index(other), mat, k, self.layer, cut, c * [1, -1, 1], reach))

    def cone(self, bone: str, mat: str, a: Vec, b: Vec, ra: float, rb: float | None = None, k: float | None = None, cut: bool = False) -> None:
        """Capsule whose radius runs from ra to rb."""
        rb = ra if rb is None else rb
        a, b = self.to(a), self.to(b)
        pa, pb = t(a), t(b)

        def f(p: torch.Tensor) -> torch.Tensor:
            d = pb - pa
            h = torch.clamp(((p - pa) * d).sum(-1) / torch.clamp((d * d).sum(), min=1e-6), 0, 1)
            return (p - pa - d * h[..., None]).norm(dim=-1) - (ra + (rb - ra) * h)

        a_, b_ = np.asarray(a, float), np.asarray(b, float)
        self.add(f, bone, mat, k, cut, (a_ + b_) / 2, float(np.linalg.norm(a_ - b_)) / 2 + max(ra, rb))

    def chain(self, bone: str, mat: str, points: Sequence[Vec], radii: Sequence[float], k: float | None = None) -> None:
        for i in range(len(points) - 1):
            self.cone(bone, mat, points[i], points[i + 1], radii[i], radii[i + 1], k)

    def ball(self, bone: str, mat: str, c: Vec, r: float | Vec, turn: np.ndarray | None = None, k: float | None = None, cut: bool = False) -> None:
        radii = t([r] * 3 if isinstance(r, int | float) else r)
        c = self.to(c)
        pc, m = t(c), t(self.way(turn))

        def f(p: torch.Tensor) -> torch.Tensor:
            q = (p - pc) @ m
            a = (q / radii).norm(dim=-1)
            b = (q / (radii * radii)).norm(dim=-1)
            return a * (a - 1) / torch.clamp(b, min=1e-5)

        self.add(f, bone, mat, k, cut, c, float(radii.max()))

    def box(
        self, bone: str, mat: str, c: Vec, half: Vec, r: float = 0.3, turn: np.ndarray | None = None, k: float | None = None, cut: bool = False
    ) -> None:
        c = self.to(c)
        pc, m, hv = t(c), t(self.way(turn)), t(half) - r

        def f(p: torch.Tensor) -> torch.Tensor:
            q = ((p - pc) @ m).abs() - hv
            return torch.clamp(q, min=0).norm(dim=-1) + torch.clamp(q.amax(-1), max=0) - r

        self.add(f, bone, mat, k, cut, c, float(np.linalg.norm(half)))

    def tube(
        self, bone: str, mat: str, a: Vec, b: Vec, r: float, bevel: float = 0.15, hole: float = 0.0, k: float | None = None, cut: bool = False
    ) -> None:
        """Flat-ended cylinder, optionally hollow."""
        a, b = self.to(a), self.to(b)
        pa, pb = t(a), t(b)

        def f(p: torch.Tensor) -> torch.Tensor:
            d = pb - pa
            length = d.norm()
            axis = d / length
            h = ((p - pa) * axis).sum(-1)
            radial = (p - pa - axis * h[..., None]).norm(dim=-1)
            rr = radial - r
            if hole:
                rr = torch.maximum(rr, hole - radial)
            q = torch.stack([rr, (h - length / 2).abs() - length / 2], -1) + bevel
            return torch.clamp(q, min=0).norm(dim=-1) + torch.clamp(q.amax(-1), max=0) - bevel

        a_, b_ = np.asarray(a, float), np.asarray(b, float)
        self.add(f, bone, mat, k, cut, (a_ + b_) / 2, float(np.linalg.norm(a_ - b_)) / 2 + r)

    def sleeve(self, bone: str, mat: str, a: Vec, b: Vec, ra: float, rb: float, depth: float, flat: float = 1.0, k: float | None = None) -> None:
        """Soft tapering tube whose folds run round it, deepest at `a` and smoothing out towards `b`."""
        a_, b_ = self.to(a), self.to(b)
        pa, axis, length = t(a_), t((b_ - a_) / np.linalg.norm(b_ - a_)), float(np.linalg.norm(b_ - a_))
        thin = t(self.m[:, 1])

        def f(p: torch.Tensor) -> torch.Tensor:
            q = p - pa
            h = (q * axis).sum(-1)
            s = (h / length).clamp(0, 1)
            side = (q * thin).sum(-1)
            d = q - axis * (h.clamp(0, length))[..., None] + thin * (side * (1 / flat - 1))[..., None]
            lean = 0.55 * noise(q, 0.45, 51) + 0.22 * side
            fold = torch.sin((h + lean) * 5.2 + 1.3 * noise(q, 0.7, 52)) * (0.65 + 0.35 * noise(q, 0.9, 53))
            return (d.norm(dim=-1) - (ra + (rb - ra) * s) - depth * (1 - s) ** 3 * fold) * 0.8

        self.add(f, bone, mat, k, False, (a_ + b_) / 2, length / 2 + max(ra, rb) + depth)

    def shell(self, bone: str, mat: str, c: Vec, r: Vec, thick: float, keep: Field, turn: np.ndarray | None = None, k: float | None = None) -> None:
        """Ellipsoid shell limited to where `keep` is negative: pauldrons, helmets, plates."""
        c = self.to(c)
        radii, pc, m = t(r), t(c), t(self.way(turn))

        def f(p: torch.Tensor) -> torch.Tensor:
            q = (p - pc) @ m
            a = (q / radii).norm(dim=-1)
            b = (q / (radii * radii)).norm(dim=-1)
            d = (a * (a - 1) / torch.clamp(b, min=1e-5)).abs() - thick
            e = keep(q)
            return smin(-d, -e, 0.5).neg()

        self.add(f, bone, mat, k, False, c, max(r) + thick)

    # ---- evaluation ----
    def distance(self, p: torch.Tensor, only: set[str] | None = None) -> torch.Tensor:
        layers: dict[str, torch.Tensor] = {}
        for part in self.parts:
            if only is not None and part.layer not in only:
                continue
            d = part.f(p)
            old = layers.get(part.layer)
            if part.cut:
                if old is not None:
                    layers[part.layer] = -smin(-old, d, part.k)
            else:
                layers[part.layer] = d if old is None else smin(old, d, part.k)
        return torch.stack(list(layers.values())).amin(0)

    def relief(self, p: torch.Tensor, cloth: torch.Tensor, skin: torch.Tensor, crease: torch.Tensor, hide: torch.Tensor) -> torch.Tensor:
        """Sculpted surface detail: folds in cloth, lumps in flesh, wrinkles in leather."""
        warp = p + 1.2 * torch.stack([noise(p, 0.22, 3), noise(p, 0.22, 4), noise(p, 0.22, 5)], -1)
        folds = (1 - noise(warp * t([1, 1, 0.55]), 0.42, 1).abs() * 2).clamp(min=-0.4)
        lumps = noise(p, 0.5, 7) * 0.6 + noise(p, 1.1, 8) * 0.4
        out = cloth * folds * 0.28 + skin * lumps * 0.12
        if self.grit:
            # Cloth creases run slantwise round a limb, sinew runs along it.
            pull = 1 - noise(warp * t([0.8, 0.8, 1.7]), 0.62, 61).abs() * 2.4
            fine = 1 - noise(warp * t([1, 1, 1.5]), 1.25, 62).abs() * 2.4
            out = out + self.grit * cloth * (pull.clamp(min=-0.3) * 0.2 + fine.clamp(min=-0.3) * 0.08)
            rope = 1 - noise(warp * t([1, 1, 0.3]), 0.85, 63).abs() * 2.6
            thin = 1 - noise(warp * t([1, 1, 0.34]), 1.9, 64).abs() * 2.4
            out = out + self.grit * hide * (rope.clamp(min=-0.5) * 0.34 + thin.clamp(min=-0.4) * 0.12)
        if bool((crease > 0).any()):
            bent = p + 0.35 * torch.stack([noise(p, 1.1, 31), noise(p, 1.1, 32), noise(p, 1.1, 33)], -1)
            lines = (1 - noise(bent * t([1.5, 0.8, 0.8]), 1.5, 34).abs() * 4).clamp(min=0) + 0.5 * (1 - noise(bent, 3.4, 35).abs() * 4).clamp(min=0)
            out = out - crease * lines
        return out

    def mesh(self, cell: float, fine: Sequence[str] = (), relief: float = 1.0, blood: float = 0.0) -> dict[str, np.ndarray]:
        """Layers named in `fine` are meshed at half the cell size. Buried surfaces are dropped."""
        layers = list(dict.fromkeys(q.layer for q in self.parts))
        # One closed shell per layer, so plates slide over each other instead of stretching.
        pieces = [self.piece(self.cells.get(g, cell / 2 if g in fine else cell), {g}, relief, blood) for g in layers]
        offsets = np.cumsum([0] + [len(m["pos"]) for m in pieces])
        out = {k: np.concatenate([m[k] for m in pieces]) for k in pieces[0] if k != "tris"}
        out["tris"] = np.concatenate([m["tris"] + o for m, o in zip(pieces, offsets)]).astype(np.uint32)
        return out

    def piece(self, cell: float, only: set[str], relief: float, blood: float) -> dict[str, np.ndarray]:
        solid = [q for q in self.parts if not q.cut and q.layer in only]
        lo = np.min([q.centre - q.reach for q in solid], 0) - cell * 3
        hi = np.max([q.centre + q.reach for q in solid], 0) + cell * 3
        n = np.ceil((hi - lo) / cell).astype(int) + 1
        axes = [torch.arange(int(k), device=DEV, dtype=torch.float32) * cell + float(o) for k, o in zip(n, lo)]
        slabs = []
        for xs in axes[0].split(16):  # bounded memory
            g = torch.stack(torch.meshgrid(xs, axes[1], axes[2], indexing="ij"), -1)
            slabs.append(self.distance(g, only).cpu())
        v = torch.cat(slabs).numpy()
        verts, tris = surface_nets(v)
        p = t(verts * cell + lo)
        for _ in range(4):  # settle onto the true surface
            d, g = self.gradient(p, cell * 0.3, only)
            p = p - g * d[..., None].clamp(-cell, cell) * 0.9
        buried = (self.distance(p, layers - only if (layers := {q.layer for q in self.parts}) - only else only) < -self.bury * self.detail).cpu().numpy()
        if layers - only:
            keep = ~buried[tris].all(1)
            used, tris = np.unique(tris[keep], return_inverse=True)
            tris, p = tris.reshape(-1, 3).astype(np.uint32), p[torch.as_tensor(used.astype(np.int64), device=DEV)]
        # Nearest part decides the material; all nearby bones share the vertex.
        dist = torch.stack([torch.full(p.shape[:1], 1e3, device=DEV) if (q.cut and not q.mat) or q.layer not in only else q.f(p).abs() for q in self.parts])
        owner = dist.argmin(0).cpu().numpy()
        names = list(self.mats)
        table = np.array([[*[c / 255 for c in m.rgb], m.glow, m.metal, m.rough, m.cloth, m.dirt, m.wear, m.lumps, m.crease, m.hair, m.flesh, m.hide, *[c / 255 for c in m.second or m.rgb]] for m in self.mats.values()], np.float32)
        ids = np.array([names.index(q.mat) if q.mat else 0 for q in self.parts])[owner]
        mat = table[ids]
        if self.grit:
            # Soft tissue has no outlines: neighbouring colours bleed into each other.
            every = t(table[[names.index(q.mat) if q.mat else 0 for q in self.parts]])
            plain = ((every[:, 3] == 0) & (every[:, 4] == 0) & (every[:, 6] == 0) & (every[:, 8] == 0)).float()[:, None]
            share = torch.exp(-(dist - dist.amin(0)) / 0.3) * plain
            soft = (share.T @ every / share.sum(0)[:, None].clamp(min=1e-6)).cpu().numpy()
            mat = np.where(plain.cpu().numpy()[owner] > 0, soft, mat)
        cloth = t(mat[:, 6])
        skin = t(((mat[:, 4] < 0.2) & (mat[:, 6] == 0) & (mat[:, 3] == 0)) * mat[:, 9])
        crease, hide = t(mat[:, 10]), t(mat[:, 13])

        def shaped(q: torch.Tensor) -> torch.Tensor:
            return self.distance(q, only) - self.relief(q, cloth, skin, crease, hide) * relief

        e = cell * 0.45
        g = torch.stack([shaped(p + t(a) * e) - shaped(p - t(a) * e) for a in np.eye(3)], -1)
        normal = g / g.norm(dim=-1, keepdim=True).clamp(min=1e-6)
        p = p + normal * (self.relief(p, cloth, skin, crease, hide) * relief)[..., None]
        # Cavities darken, exposed edges wear.
        occ = torch.zeros(len(p), device=DEV)
        for step, w in ((0.5, 0.3), (1.2, 0.3), (2.6, 0.25), (5.0, 0.15)):
            step *= self.detail
            occ += w * (1 - self.distance(p + normal * step) / step).clamp(0, 1)
        probe = 0.7 * self.detail
        edge = (self.distance(p - normal * probe) + probe).clamp(0, 0.72 * probe) / (0.72 * probe)
        ao = (1 - occ.cpu().numpy() * 0.85).clip(0.12, 1)
        rub = (edge.cpu().numpy() * mat[:, 8]).clip(0, 1)
        grain = noise(p, 0.9 / self.detail, 11).cpu().numpy() * 0.5 + noise(p, 0.25, 12).cpu().numpy() * 0.5
        even = np.where(mat[:, 10] > 0, 0.25, 1.0)  # leather and skin close up are not mottled
        base = mat[:, :3]
        if self.grit:
            patch = noise(p, 0.3, 71).cpu().numpy() * 0.6 + noise(p, 0.85, 72).cpu().numpy() * 0.4 + noise(p, 2.2, 73).cpu().numpy() * 0.25
            base = base + (mat[:, 14:17] - base) * (patch * 1.5 + 0.5).clip(0, 1)[:, None]
        rgb = base * (1 + 0.16 * (even * grain)[:, None]) * (1 - (1 - ao[:, None]) * (1 - mat[:, 3:4].clip(0, 1)))
        rgb = rgb + (np.maximum(rgb, 0.1) * 1.3 + 0.16 - rgb) * (rub * (0.6 + 0.4 * grain))[:, None].clip(0, 1)
        furry = mat[:, 11]
        if furry.any():
            strands = noise(p * t([1.6, 10, 10]), 1.0, 41).cpu().numpy() * 0.5 + noise(p * t([2, 14, 14]), 1.0, 42).cpu().numpy() * 0.5
            blotch = noise(p, 0.8, 43).cpu().numpy()
            rgb = rgb * (1 - (furry * (strands + 0.3).clip(0, 0.9) * 0.42)[:, None]) * (1 + np.array([0.02, -0.03, -0.04]) * (furry * blotch)[:, None])
        if self.grit:
            # Cavities collect dirt rather than just shade, and everything near the floor is caked in it.
            z = p[:, 2].cpu().numpy()
            soil = (1 - ao) * 1.1 + 0.35 * grain + (0.9 * np.exp(-z / self.mud) if self.mud else 0)
            soil = (soil * self.grit * mat[:, 7] * 1.6).clip(0, 0.8)[:, None]
            rgb = rgb * (1 - soil) + np.array([0.155, 0.125, 0.095]) * (0.6 + 0.4 * ao[:, None]) * soil
        if blood and self.grit:
            # Old blood: soaked in, run downwards, rusty at the edges.
            run = p * t([1, 1, 0.22])
            stain = noise(p, 0.17, 21).cpu().numpy() * 0.6 + noise(run, 0.75, 22).cpu().numpy() * 0.35 + noise(run, 2.4, 23).cpu().numpy() * 0.25 + noise(p, 5.0, 24).cpu().numpy() * 0.1
            level = (stain - 0.72 + blood * mat[:, 7]) * 3
            cover, thick = level.clip(0, 1)[:, None], (level - 0.5).clip(0, 1)[:, None]
            colour = np.array([0.24, 0.085, 0.06]) * (1 - thick) + np.array([0.21, 0.022, 0.018]) * thick
            rgb = rgb * (1 - cover * 0.88) + colour * (0.45 + 0.55 * ao[:, None]) * cover * 0.88
            mat[:, 5] = mat[:, 5] * (1 - thick[:, 0]) + 0.36 * thick[:, 0]
        elif blood:
            stain = noise(p, 0.16, 21).cpu().numpy() * 0.6 + noise(p, 0.5, 22).cpu().numpy() * 0.3 + noise(p, 1.3, 23).cpu().numpy() * 0.2
            stain = ((stain - 0.62 + blood * mat[:, 7]) * 5).clip(0, 1)
            rgb = rgb + (np.array([0.20, 0.018, 0.015]) * (0.5 + 0.5 * ao[:, None]) - rgb) * stain[:, None] * 0.9
            mat[:, 5] = mat[:, 5] * (1 - stain) + 0.28 * stain
        if self.grit:
            rgb = rgb * 1.16  # the game adds its own shadow to every one of these creases
        rough = (mat[:, 5] - rub * 0.2 + 0.08 * grain).clip(0.05, 1)
        # Skin weights from distance to each bone's own shapes.
        per_bone = torch.full((len(self.bones), len(p)), 1e3, device=DEV)
        for q, d in zip(self.parts, dist):
            if not q.cut:
                per_bone[q.bone] = torch.minimum(per_bone[q.bone], d)
        soft = torch.exp(-(per_bone - per_bone.amin(0)) / 0.55)
        hard = np.isin([names.index(q.mat) if q.mat else 0 for q in self.parts], [i for i, m in enumerate(self.mats.values()) if m.metal > 0.2 or m.wear > 0])[owner]
        weights, which = torch.topk(soft, min(4, len(self.bones)), dim=0)
        weights, which = weights.T.cpu().numpy(), which.T.cpu().numpy()
        if which.shape[1] < 4:
            pad = 4 - which.shape[1]
            weights, which = np.pad(weights, ((0, 0), (0, pad))), np.pad(which, ((0, 0), (0, pad)))
        owner_bone = np.array([q.bone for q in self.parts])[owner]
        which[hard] = np.stack([owner_bone[hard]] + [np.zeros(hard.sum(), int)] * 3, 1)
        weights[hard] = [1, 0, 0, 0]
        weights = weights / weights.sum(1, keepdims=True)
        return {
            "pos": p.cpu().numpy(),
            "normal": normal.cpu().numpy(),
            "rgb": rgb.clip(0, 1),
            "glow": mat[:, 3],
            "metal": mat[:, 4],
            "rough": rough,
            "cloth": mat[:, 6],
            "flesh": mat[:, 12],
            "hide": mat[:, 13],
            "bones": which.astype(np.uint8),
            "weights": weights.astype(np.float32),
            "tris": tris,
        }

    def gradient(self, p: torch.Tensor, e: float, only: set[str]) -> tuple[torch.Tensor, torch.Tensor]:
        g = torch.stack([self.distance(p + t(a) * e, only) - self.distance(p - t(a) * e, only) for a in np.eye(3)], -1)
        return self.distance(p, only), g / g.norm(dim=-1, keepdim=True).clamp(min=1e-6)


def surface_nets(v: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """One vertex per cell the surface passes through, one quad per crossed grid edge."""
    inside = v < 0
    shape = np.array(v.shape) - 1
    corners = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    take = lambda a, c: a[c[0] : c[0] + shape[0], c[1] : c[1] + shape[1], c[2] : c[2] + shape[2]]  # noqa: E731
    count = sum(take(inside, c).astype(np.int8) for c in corners)
    active = (count > 0) & (count < 8)
    index = np.full(active.shape, -1, np.int64)
    cells = np.argwhere(active)
    index[active] = np.arange(len(cells))
    total, weight = np.zeros((len(cells), 3)), np.zeros(len(cells))
    values = {c: take(v, c)[active] for c in corners}
    for a in corners:
        for axis in range(3):
            if a[axis]:
                continue
            b = tuple(1 if i == axis else a[i] for i in range(3))
            va, vb = values[a], values[b]
            crossing = (va < 0) != (vb < 0)
            s = np.where(crossing, va / np.where(crossing, va - vb, 1), 0)
            point = np.tile(np.array(a, float), (len(cells), 1))
            point[:, axis] = s
            total += point * crossing[:, None]
            weight += crossing
    verts = cells + total / weight[:, None]
    quads = []
    for axis in range(3):
        u, w = [(1, 2), (2, 0), (0, 1)][axis]
        lead = [slice(1, -1)] * 3
        lead[axis] = slice(0, -1)
        nxt = [slice(1, -1)] * 3
        nxt[axis] = slice(1, None)
        a, b = inside[tuple(lead)], inside[tuple(nxt)]
        at = np.argwhere(a != b) + [0 if i == axis else 1 for i in range(3)]
        flip = a[a != b]

        def cell(du: int, dw: int) -> np.ndarray:
            c = at.copy()
            c[:, u] -= du
            c[:, w] -= dw
            return index[c[:, 0], c[:, 1], c[:, 2]]

        q = np.stack([cell(1, 1), cell(0, 1), cell(0, 0), cell(1, 0)], 1)
        q[~flip] = q[~flip][:, ::-1]
        quads.append(q)
    q = np.concatenate(quads)
    return verts, np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]).astype(np.uint32)


def preview(meshes: Sequence[dict[str, np.ndarray]], yaw: float, pitch: float, size: tuple[int, int], scale: float, centre: Vec) -> np.ndarray:
    """Small software rasteriser with a studio light, for judging sculpts."""
    w, h = size[0] * 2, size[1] * 2
    scale *= 2
    cam = rot(0, pitch, 0) @ rot(0, 0, -yaw)
    image, depth = np.full((h * w, 3), 0.05), np.full(h * w, -1e9)
    for m in meshes:
        p = (m["pos"] - np.asarray(centre)) @ cam.T
        n = m["normal"] @ cam.T
        tri = m["tris"]
        # Barycentric samples dense enough to leave no holes.
        edge = np.percentile(np.linalg.norm(p[tri[:, 0]] - p[tri[:, 2]], axis=1), 97) * scale
        steps = min(int(np.ceil(edge * 1.1)) + 1, 14)
        bary = [(i / steps, j / steps) for i in range(steps + 1) for j in range(steps + 1 - i)]
        key, fill, rim = [np.array(v) / np.linalg.norm(v) for v in ([0.6, 0.55, 0.75], [0.5, -0.9, 0.1], [-0.8, -0.3, 0.6])]
        lin = m["rgb"] ** 2.2
        for a, b in bary:
            c = 1 - a - b
            mix = lambda k: k[tri[:, 0]] * a + k[tri[:, 1]] * b + k[tri[:, 2]] * c  # noqa: E731
            q, nn = mix(p), mix(n)
            nn /= np.linalg.norm(nn, axis=1, keepdims=True) + 1e-9
            xs, ys = (w / 2 - q[:, 1] * scale).astype(int), (h / 2 - q[:, 2] * scale).astype(int)
            ok = (xs >= 0) & (xs < w) & (ys >= 0) & (ys < h) & (nn[:, 0] > -0.2)
            i = ys[ok] * w + xs[ok]
            q, nn = q[ok], nn[ok]
            col, metal, rough, glow = mix(lin)[ok], mix(m["metal"])[ok][:, None], mix(m["rough"])[ok][:, None], mix(m["glow"])[ok][:, None]
            lit = (nn @ key).clip(0)[:, None] * 2.4 + (nn @ fill).clip(0)[:, None] * np.array([0.25, 0.35, 0.6]) + 0.22
            lit = lit + (nn @ rim).clip(0)[:, None] * np.array([1.0, 0.6, 0.35])
            half = key + np.array([1, 0, 0])
            half /= np.linalg.norm(half)
            gloss = 2 / rough.clip(0.15) ** 4
            spec = (nn @ half).clip(0)[:, None] ** gloss * (gloss + 2) / 12
            shade = col * (1 - metal * 0.6) * lit + (0.04 * (1 - metal) + col * metal) * spec * 2.5 + col * glow * 4
            order = np.argsort(q[:, 0])
            i, z, shade = i[order], q[order, 0], shade[order]
            front = z > depth[i]
            depth[i[front]] = z[front]
            image[i[front]] = shade[front]
    image = image.reshape(h // 2, 2, w // 2, 2, 3).mean((1, 3))
    return ((1 - np.exp(-image * 1.2)) ** (1 / 2.2) * 255).clip(0, 255).astype(np.uint8)
