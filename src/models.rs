//! Sculpted models: loading, skeletons and pose blending.
//!
//! Models live in a space where z is already stretched by the pixel aspect, so joints turn rigidly.

use std::collections::HashMap;
use std::io::Read;

use anyhow::{Result, ensure};
use glam::{Affine3A, Mat3, Quat, Vec3, vec3};

pub const PIXEL_ASPECT: f32 = 1.2;
pub const VERTEX_SIZE: usize = 32;

/// Written by tools/models/export.py, which also documents the layout.
static DATA: &[u8] = include_bytes!("../assets/models.bin");

#[derive(Clone)]
pub struct Pose {
    pub shift: Vec3,
    pub turns: Vec<Quat>,
}

impl Pose {
    pub fn blend(&self, to: &Self, t: f32) -> Self {
        Self { shift: self.shift.lerp(to.shift, t), turns: self.turns.iter().zip(&to.turns).map(|(a, b)| a.slerp(*b, t)).collect() }
    }
}

/// Simple stand-in for a limb; this is what rays hit.
#[derive(Clone, Copy)]
pub struct Limb {
    pub joint: usize,
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
    pub color: [f32; 3],
    pub glow: f32,
}

/// One level of detail inside the shared vertex and index buffers.
#[derive(Clone, Copy)]
pub struct Level {
    pub base_vertex: i32,
    pub first_index: u32,
    pub indices: u32,
}

pub struct Model {
    parents: Vec<Option<usize>>,
    pivots: Vec<Vec3>,
    poses: HashMap<String, Pose>,
    pub limbs: Vec<Limb>,
    pub levels: Vec<Level>,
}

impl Model {
    /// Unknown names fall back to the bind pose.
    pub fn pose(&self, name: &str) -> Pose {
        self.poses.get(name).cloned().unwrap_or_else(|| Pose { shift: Vec3::ZERO, turns: vec![Quat::IDENTITY; self.pivots.len()] })
    }

    /// Per joint: bind space to model space.
    pub fn skin(&self, pose: &Pose) -> Vec<Affine3A> {
        let mut turns = Vec::with_capacity(self.pivots.len());
        let mut at = Vec::with_capacity(self.pivots.len());
        for (i, &pivot) in self.pivots.iter().enumerate() {
            let (turn, place) = match self.parents[i] {
                Some(p) => {
                    let parent: Quat = turns[p];
                    (parent * pose.turns[i], at[p] + parent * (pivot - self.pivots[p]))
                }
                None => (pose.turns[i], pivot + pose.shift),
            };
            turns.push(turn);
            at.push(place);
        }
        (0..turns.len()).map(|i| Affine3A::from_rotation_translation(turns[i], at[i]) * Affine3A::from_translation(-self.pivots[i])).collect()
    }
}

pub struct Library {
    pub names: HashMap<String, usize>,
    pub models: Vec<Model>,
    pub vertices: Vec<u8>,
    pub indices: Vec<u32>,
}

struct Reader(&'static [u8]);

impl Reader {
    fn take(&mut self, n: usize) -> Result<&'static [u8]> {
        ensure!(n <= self.0.len(), "assets/models.bin is truncated");
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }

    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn vec3(&mut self) -> Result<Vec3> {
        Ok(vec3(self.f32()?, self.f32()?, self.f32()?))
    }

    fn name(&mut self, n: usize) -> Result<String> {
        let raw = self.take(n)?;
        let end = raw.iter().position(|&c| c == 0).unwrap_or(n);
        Ok(String::from_utf8_lossy(&raw[..end]).into_owned())
    }
}

impl Library {
    pub fn load() -> Result<Self> {
        let mut r = Reader(DATA);
        ensure!(r.take(4)? == b"DRMD" && r.u32()? == 2, "assets/models.bin is not a model library; run tools/models/export.py");
        let count = r.u32()?;
        let mut library = Self { names: HashMap::new(), models: Vec::new(), vertices: Vec::new(), indices: Vec::new() };
        for i in 0..count as usize {
            let name = r.name(16)?;
            let model = library.read_model(&mut r)?;
            library.models.push(model);
            library.names.insert(name, i);
        }
        Ok(library)
    }

    fn read_model(&mut self, r: &mut Reader) -> Result<Model> {
        let (joints, poses, limbs, levels) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        let (mut parents, mut pivots) = (Vec::new(), Vec::new());
        for i in 0..joints as usize {
            let parent = usize::try_from(r.u32()?.cast_signed()).ok();
            ensure!(parent.is_none_or(|p| p < i), "joints must follow their parents");
            parents.push(parent);
            pivots.push(r.vec3()?);
        }
        let mut table = HashMap::new();
        for _ in 0..poses {
            let name = r.name(8)?;
            let shift = r.vec3()?;
            let turns = (0..joints).map(|_| Ok(Quat::from_xyzw(r.f32()?, r.f32()?, r.f32()?, r.f32()?).normalize())).collect::<Result<_>>()?;
            table.insert(name, Pose { shift, turns });
        }
        let limbs = (0..limbs)
            .map(|_| {
                let joint = r.u32()? as usize;
                let (a, b, radius) = (r.vec3()?, r.vec3()?, r.f32()?);
                Ok(Limb { joint, a, b, radius, color: r.vec3()?.into(), glow: r.f32()? })
            })
            .collect::<Result<_>>()?;
        let mut out = Vec::new();
        for _ in 0..levels {
            let (vertices, indices, unit, packed) = (r.u32()? as usize, r.u32()?, r.f32()?, r.u32()? as usize);
            out.push(Level {
                base_vertex: i32::try_from(self.vertices.len() / VERTEX_SIZE)?,
                first_index: u32::try_from(self.indices.len())?,
                indices,
            });
            self.unpack(r.take(packed)?, vertices, indices as usize, unit)?;
        }
        Ok(Model { parents, pivots, poses: table, limbs, levels: out })
    }

    /// Everything is stored as byte planes of differences; see tools/models/export.py.
    fn unpack(&mut self, packed: &[u8], vertices: usize, indices: usize, unit: f32) -> Result<()> {
        const AFTER_POSITION: usize = 12;
        let planes = 6 + VERTEX_SIZE - AFTER_POSITION;
        let mut raw = Vec::with_capacity(vertices * planes + indices * 4);
        flate2::read::ZlibDecoder::new(packed).read_to_end(&mut raw)?;
        ensure!(raw.len() == vertices * planes + indices * 4, "assets/models.bin is damaged");
        let first = self.vertices.len();
        self.vertices.resize(first + vertices * VERTEX_SIZE, 0);
        let out = &mut self.vertices[first..];
        for axis in 0..3 {
            let (low, high) = raw[axis * 2 * vertices..][..2 * vertices].split_at(vertices);
            let mut at = 0i16;
            for ((vertex, &l), &h) in out.as_chunks_mut::<VERTEX_SIZE>().0.iter_mut().zip(low).zip(high) {
                at = at.wrapping_add(i16::from_le_bytes([l, h]));
                vertex[axis * 4..][..4].copy_from_slice(&(f32::from(at) * unit).to_le_bytes());
            }
        }
        for (k, plane) in raw[6 * vertices..][..(VERTEX_SIZE - AFTER_POSITION) * vertices].chunks_exact(vertices).enumerate() {
            let mut at = 0u8;
            for (vertex, &step) in out.as_chunks_mut::<VERTEX_SIZE>().0.iter_mut().zip(plane) {
                at = at.wrapping_add(step);
                vertex[AFTER_POSITION + k] = at;
            }
        }
        let raw = &raw[planes * vertices..];
        let mut at = 0u32;
        self.indices.extend((0..indices).map(|i| {
            let zigzag = u32::from_le_bytes([0, 1, 2, 3].map(|b| raw[b * indices + i]));
            at = at.wrapping_add((zigzag >> 1) ^ (zigzag & 1).wrapping_neg());
            at
        }));
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }
}

/// Model space to world space: turn, scale, move, and undo the vertical stretch.
pub fn placement(pos: Vec3, turn: Mat3, scale: f32) -> Affine3A {
    Affine3A::from_translation(pos) * Affine3A::from_scale(vec3(scale, scale, scale / PIXEL_ASPECT)) * Affine3A::from_mat3(turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_loads_and_poses_stand_on_the_floor() {
        let library = Library::load().unwrap();
        for name in ["trooper", "sergeant", "imp", "marine"] {
            let model = &library.models[library.find(name).unwrap()];
            assert_eq!(model.levels.len(), 2, "{name}");
            for pose in ["idle", "walk0", "walk1", "walk2", "walk3", "pain", "die3"] {
                assert!(model.poses.contains_key(pose), "{name} lacks {pose}");
                let skin = model.skin(&model.pose(pose));
                let low = model.limbs.iter().map(|l| skin[l.joint].transform_point3(l.a).z.min(skin[l.joint].transform_point3(l.b).z) - l.radius);
                let low = low.fold(f32::MAX, f32::min);
                assert!((-4.0..4.0).contains(&low), "{name} {pose} is {low} off the floor");
            }
        }
    }
}
