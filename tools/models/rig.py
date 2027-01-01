"""Skeletons and poses: joint tree, limb solving, and the pose tables the game blends."""

from __future__ import annotations

from collections.abc import Sequence

import numpy as np

from sculpt import Vec, rot


def unit(v: Vec) -> np.ndarray:
    v = np.asarray(v, float)
    return v / max(np.linalg.norm(v), 1e-9)


def swing(a: Vec, b: Vec) -> np.ndarray:
    """Smallest rotation taking direction a to direction b."""
    a, b = unit(a), unit(b)
    c, v = float(a @ b), np.cross(a, b)
    if c < -0.9999:
        axis = unit(np.cross(a, [0.3, 0.9, 0.1]))
        return 2 * np.outer(axis, axis) - np.eye(3)
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + k + k @ k / (1 + c)


def quat(m: np.ndarray) -> np.ndarray:
    """Rotation matrix to x, y, z, w."""
    k = np.array(
        [
            [m[0, 0] - m[1, 1] - m[2, 2], 0, 0, 0],
            [m[0, 1] + m[1, 0], m[1, 1] - m[0, 0] - m[2, 2], 0, 0],
            [m[0, 2] + m[2, 0], m[1, 2] + m[2, 1], m[2, 2] - m[0, 0] - m[1, 1], 0],
            [m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], np.trace(m)],
        ]
    )
    _, vec = np.linalg.eigh(k / 3)
    q = vec[:, -1]
    return q if q[3] >= 0 else -q


class Rig:
    def __init__(self, joints: Sequence[tuple[str, str | None, Vec]]) -> None:
        self.names = [j[0] for j in joints]
        self.parent = [self.names.index(j[1]) if j[1] else -1 for j in joints]
        self.pivot = np.array([j[2] for j in joints], float)

    def pose(self, lift: float = 0.0, shift: Vec = (0, 0, 0)) -> Pose:
        return Pose(self, np.asarray(shift, float) + [0, 0, lift])


class Pose:
    """World rotations per joint; anything not set follows its parent."""

    def __init__(self, rig: Rig, shift: np.ndarray) -> None:
        self.rig, self.shift = rig, shift
        self.world: dict[int, np.ndarray] = {}

    def turn(self, name: str, x: float = 0, y: float = 0, z: float = 0) -> Pose:
        """Rotate relative to the parent, in degrees."""
        i = self.rig.names.index(name)
        self.world[i] = self.r(self.rig.parent[i]) @ rot(x, y, z)
        return self

    def face(self, name: str, m: np.ndarray) -> Pose:
        self.world[self.rig.names.index(name)] = m
        return self

    def r(self, i: int) -> np.ndarray:
        if i < 0:
            return np.eye(3)
        return self.world[i] if i in self.world else self.r(self.rig.parent[i])

    def at(self, i: int) -> np.ndarray:
        p = self.rig.parent[i]
        if p < 0:
            return self.rig.pivot[i] + self.shift
        return self.at(p) + self.r(p) @ (self.rig.pivot[i] - self.rig.pivot[p])

    def reach(self, upper: str, lower: str, end: str, target: Vec, pole: Vec) -> Pose:
        """Two-bone solve: put joint `end` at `target`, bending towards `pole`."""
        u, lo, e = (self.rig.names.index(n) for n in (upper, lower, end))
        d0, d1 = self.rig.pivot[lo] - self.rig.pivot[u], self.rig.pivot[e] - self.rig.pivot[lo]
        a, b = np.linalg.norm(d0), np.linalg.norm(d1)
        start = self.at(u)
        line = np.asarray(target, float) - start
        dist = np.clip(np.linalg.norm(line), abs(a - b) + 0.05, (a + b) * 0.998)
        axis = unit(line)
        side = unit(np.asarray(pole, float) - axis * (np.asarray(pole, float) @ axis))
        along = (a * a - b * b + dist * dist) / (2 * dist)
        elbow = axis * along + side * np.sqrt(max(a * a - along * along, 0))
        base = self.r(self.rig.parent[u])
        self.world[u] = swing(base @ d0, elbow) @ base
        self.world[lo] = swing(self.world[u] @ d1, axis * dist - elbow) @ self.world[u]
        return self

    def matrices(self) -> tuple[np.ndarray, np.ndarray]:
        n = len(self.rig.names)
        return np.stack([self.r(i) for i in range(n)]), np.stack([self.at(i) for i in range(n)])

    def export(self) -> np.ndarray:
        """Per joint local quaternion, preceded by the root offset."""
        quats = [quat(self.r(self.rig.parent[i]).T @ self.r(i)) for i in range(len(self.rig.names))]
        return np.concatenate([self.shift, *quats]).astype(np.float32)

    def apply(self, mesh: dict[str, np.ndarray]) -> dict[str, np.ndarray]:
        r, at = self.matrices()
        pos, normal = np.zeros_like(mesh["pos"]), np.zeros_like(mesh["normal"])
        for k in range(4):
            b, w = mesh["bones"][:, k].astype(int), mesh["weights"][:, k : k + 1]
            pos += w * (np.einsum("nij,nj->ni", r[b], mesh["pos"] - self.rig.pivot[b]) + at[b])
            normal += w * np.einsum("nij,nj->ni", r[b], mesh["normal"])
        return {**mesh, "pos": pos, "normal": normal / np.linalg.norm(normal, axis=1, keepdims=True).clip(1e-6)}
