//! Where a level's light comes from.
//!
//! Doom only stores a brightness per sector. Here that number is the power of actual lamps: glowing
//! walls and ceiling panels where the map has them, and a fitting in the ceiling of every room that
//! has none. Positions are worked out once per level; power follows the sector every frame, so
//! blinking rooms have blinking lamps.

use glam::{Vec2, Vec3, vec2};

use crate::assets::{Assets, TexInfo};
use crate::engine::{Line, Snapshot};
use crate::scene::{CELL, GpuLight};

/// Owners that are not sprites. Must match common.wgsl.
const FITTING: u32 = 0xffff_fffe;
const PANEL: u32 = 0xffff_fffd;
const TUBE: u32 = 0xffff_fffc;
const POOL: u32 = 0xffff_fffb;
const VAULT: u32 = 0xffff_fffa;

/// Light a toxic pit gives off, averaged over its surface. Must match common.wgsl.
const PLASMA_GLOW: Vec3 = Vec3::new(0.07, 0.30, 0.06);
/// From overhead it is all the light a room has, so it is paler: pure green would turn red floors brown.
const VAULT_GLOW: Vec3 = Vec3::new(0.27, 0.27, 0.13);
/// Stretch of a pit one lamp stands for, and the grid its surface is measured on.
const POOL_SPACING: f32 = 144.0;
const POOL_STEP: f32 = 32.0;
/// How far light from walls and pits carries.
const POOL_REACH: f32 = 420.0;
/// The picture is exposed for dim rooms, so a pit has to shine harder than it looks.
const POOL_GAIN: f32 = 2.3;

/// Distance between lamps that can see each other.
const SPACING: f32 = 256.0;
/// Low passages need them closer, or the next one is out of sight.
const SPACING_LOW: f32 = 160.0;
const MAX_PER_CELL: usize = 14;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Hangs in the ceiling; `owner` tells fittings (drawn by us) from panels (part of the ceiling).
    Ceiling(u32),
    /// A glowing stretch of wall: side, and which part of it.
    Wall(usize, Part),
    /// A patch of glowing waste, shining up from the floor or down from overhead.
    Pool { overhead: bool },
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Middle,
    Top,
    Bottom,
}

struct Lamp {
    at: Vec2,
    sector: usize,
    other: Option<usize>,
    kind: Kind,
    color: Vec3,
    /// How much of the light below this lamp is its own; the rest spills over from its neighbours.
    share: f32,
    /// Marks a door. It shines, but nobody meant it to light the room.
    signal: bool,
}

#[derive(Default)]
pub struct Lamps {
    lamps: Vec<Lamp>,
    /// Lamps that can reach each grid cell, strongest first.
    pub by_cell: Vec<Vec<u32>>,
}

/// How much light a sector asks for. Even the brightest room is lit by lamps, not floodlights.
pub fn demand(light: i32) -> f32 {
    (light.clamp(0, 255) as f32 / 255.0).powf(1.5) * 0.36
}

fn reach(height: f32) -> f32 {
    340.0 + height * 0.9
}

fn room_height(snap: &Snapshot, sector: usize) -> f32 {
    let s = &snap.sectors[sector];
    (s.ceil - s.floor).clamp(56.0, 280.0)
}

fn crosses(l: &Line, a: Vec2, b: Vec2) -> bool {
    let (c, d) = (vec2(l.x1, l.y1), vec2(l.x2, l.y2));
    let side = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p) > 0.0;
    side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
}

fn distance(l: &Line, p: Vec2) -> f32 {
    let (a, b) = (vec2(l.x1, l.y1), vec2(l.x2, l.y2));
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-3)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}

/// The sector a point lies in: the one facing it on the nearest line to its right.
pub fn sector_at(snap: &Snapshot, p: Vec2) -> Option<usize> {
    let mut best = (f32::MAX, -1);
    for l in &snap.lines {
        if (l.y1 > p.y) == (l.y2 > p.y) {
            continue;
        }
        let x = l.x1 + (p.y - l.y1) / (l.y2 - l.y1) * (l.x2 - l.x1);
        if x > p.x && x < best.0 {
            // Facing east, a line running north has us on its left, which is its back.
            best = (x, l.side[usize::from(l.y2 > l.y1)]);
        }
    }
    Some(snap.sides.get(usize::try_from(best.1).ok()?)?.sector as usize)
}

impl Lamps {
    pub fn place(&mut self, snap: &Snapshot, assets: &Assets, origin: Vec2, size: [u32; 2]) {
        let flat = |pic: i32| assets.info.get((assets.num_textures + pic) as usize).copied().unwrap_or_default();
        let solid: Vec<&Line> = snap.lines.iter().filter(|l| l.side[1] < 0).collect();
        let clear = |a: Vec2, b: Vec2| !solid.iter().any(|l| crosses(l, a, b));
        self.lamps.clear();
        for l in &snap.lines {
            self.wall_lamps(l, snap, assets);
        }

        // Ceilings. Candidates sit on a 32 unit grid; flats repeat every 64, so tile centres look deliberate.
        let edges: Vec<&Line> = snap
            .lines
            .iter()
            .filter(|l| {
                let sector = |i: usize| snap.sides.get(l.side[i].max(0) as usize).map(|s| &snap.sectors[s.sector as usize]);
                l.side[1] < 0 || matches!((sector(0), sector(1)), (Some(a), Some(b)) if (a.ceil - b.ceil).abs() > 0.5 || a.ceil_pic != b.ceil_pic)
            })
            .collect();
        let (w, h) = ((size[0] as f32 * CELL / 32.0) as i32, (size[1] as f32 * CELL / 32.0) as i32);
        let start = (origin / 32.0).ceil() * 32.0;
        let mut spots = Vec::new();
        for j in 0..h {
            for i in 0..w {
                let p = start + vec2(i as f32, j as f32) * 32.0;
                let Some(sector) = sector_at(snap, p + vec2(0.13, 0.37)) else { continue };
                let s = &snap.sectors[sector];
                let room = edges.iter().map(|l| distance(l, p)).fold(f32::MAX, f32::min);
                if s.ceil_pic == snap.frame.sky_flat || s.ceil - s.floor < 56.0 || room < 15.0 || flat(s.ceil_pic).liquid > 1.5 {
                    continue;
                }
                let centred = p.x.rem_euclid(64.0) == 32.0 && p.y.rem_euclid(64.0) == 32.0;
                let panel = flat(s.ceil_pic);
                let score = (room.min(112.0) / 16.0) as i32 + 2 * i32::from(centred) + 100 * i32::from(panel.listed > 0.0);
                spots.push((score, p, sector, panel));
            }
        }
        spots.sort_by_key(|s| -s.0);
        for (_, at, sector, panel) in spots {
            let lit = panel.listed > 0.0;
            let gap = if lit { 120.0 } else { (room_height(snap, sector) * 1.8).clamp(SPACING_LOW, SPACING) };
            // A dim lamp next door, or a tube on the wall, does not do for a room meant to be much brighter.
            let serves = |l: &Lamp| match l.kind {
                Kind::Ceiling(_) => snap.sectors[l.sector].light + 48 >= snap.sectors[sector].light,
                Kind::Wall(..) => !l.signal && l.at.distance(at) < 112.0,
                Kind::Pool { .. } => false,
            };
            if self.lamps.iter().any(|l| l.at.distance(at) < gap && (l.sector == sector || clear(l.at, at)) && serves(l)) {
                continue;
            }
            let (owner, color) = if lit { (PANEL, hue(&panel) * 0.75) } else { (FITTING, Vec3::new(1.0, 0.93, 0.83)) };
            self.lamps.push(Lamp { at, sector, other: None, kind: Kind::Ceiling(owner), color, share: 1.0, signal: false });
        }
        // Without this, halls with many lamps come out far brighter than closets with one.
        let shares: Vec<f32> = self
            .lamps
            .iter()
            .map(|a| {
                let height = room_height(snap, a.sector);
                let near =
                    self.lamps.iter().filter(|b| matches!(b.kind, Kind::Ceiling(_)) && b.at.distance(a.at) < reach(height) && clear(a.at, b.at));
                let received: f32 = near
                    .map(|b| {
                        let (flat, h) = (a.at.distance_squared(b.at), room_height(snap, b.sector));
                        let d2 = flat + h * h;
                        let fade = (1.0 - (d2 / reach(h).powi(2)).powi(2)).max(0.0).powi(2);
                        (1.0 + h * h / 2600.0) / (1.0 + d2 / 2600.0) * fade * (h * h / d2)
                    })
                    .sum();
                1.0 / received.max(1.0)
            })
            .collect();
        for (lamp, share) in self.lamps.iter_mut().zip(shares) {
            lamp.share = share;
        }
        for overhead in [false, true] {
            self.pools(snap, assets, (origin, size), overhead, clear);
        }
        self.index(snap, origin, size, clear);
    }

    /// Lamps just off every stretch of waste on the floors, or the ceilings, each as strong as the surface it stands for.
    fn pools(&mut self, snap: &Snapshot, assets: &Assets, (origin, size): (Vec2, [u32; 2]), overhead: bool, clear: impl Fn(Vec2, Vec2) -> bool) {
        let burns = |sector: usize| {
            let s = &snap.sectors[sector];
            let pic = assets.num_textures + if overhead { s.ceil_pic } else { s.floor_pic };
            assets.info.get(pic as usize).is_some_and(|i| i.liquid > 1.5)
        };
        let (w, h) = ((size[0] as f32 * CELL / POOL_STEP) as i32, (size[1] as f32 * CELL / POOL_STEP) as i32);
        let mut spots: Vec<(f32, Vec2, usize)> = (0..h)
            .flat_map(|j| (0..w).map(move |i| origin + vec2(i as f32 + 0.5, j as f32 + 0.5) * POOL_STEP))
            .filter_map(|p| {
                let sector = sector_at(snap, p + vec2(0.13, 0.37)).filter(|&s| burns(s))?;
                Some((snap.lines.iter().map(|l| distance(l, p)).fold(f32::MAX, f32::min), p, sector))
            })
            .collect();
        spots.sort_by(|a, b| b.0.total_cmp(&a.0));
        let first = self.lamps.len();
        for (_, at, sector) in spots {
            // Light received falls off as area over pi d^2; the renderer's lamps reach that at 2600 / d^2.
            let patch = if overhead { VAULT_GLOW } else { PLASMA_GLOW } * POOL_STEP * POOL_STEP / (std::f32::consts::PI * 2600.0);
            let near = self.lamps[first..].iter_mut().filter(|l| l.at.distance(at) < POOL_SPACING && clear(l.at, at));
            if let Some(lamp) = near.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))) {
                lamp.color += patch;
            } else {
                self.lamps.push(Lamp { at, sector, other: None, kind: Kind::Pool { overhead }, color: patch, share: 1.0, signal: false });
            }
        }
    }

    fn wall_lamps(&mut self, l: &Line, snap: &Snapshot, assets: &Assets) {
        let (a, b) = (vec2(l.x1, l.y1), vec2(l.x2, l.y2));
        let long = a.distance(b);
        for front in [true, false] {
            let Ok(index) = usize::try_from(l.side[usize::from(!front)]) else { continue };
            let side = &snap.sides[index];
            let other = usize::try_from(l.side[usize::from(front)]).ok().map(|i| snap.sides[i].sector as usize);
            for (part, pic) in [(Part::Middle, side.mid), (Part::Top, side.top), (Part::Bottom, side.bottom)] {
                let info = assets.info.get(pic.max(0) as usize).copied().unwrap_or_default();
                if pic <= 0 || info.listed == 0.0 || other.is_some() == (part == Part::Middle) {
                    continue;
                }
                let normal = (b - a).perp().normalize_or_zero() * if front { -1.0 } else { 1.0 };
                let pieces = (long / 96.0).ceil().max(1.0);
                for i in 0..pieces as i32 {
                    let at = a + (b - a) * ((i as f32 + 0.5) / pieces) + normal * 6.0;
                    // Light received from a glowing patch falls off with distance as its area over pi d^2;
                    // the renderer's lamps reach that at 2600 / d^2. Real tubes outshine what a screen can show.
                    let color = Vec3::from(info.glow) * (long / pieces) / (std::f32::consts::PI * 2600.0) * 3.0;
                    self.lamps.push(Lamp {
                        at,
                        sector: side.sector as usize,
                        other,
                        kind: Kind::Wall(index, part),
                        color,
                        share: 1.0,
                        signal: info.listed < 1.0,
                    });
                }
            }
        }
    }

    /// Lists for every cell the lamps that can shine into it, so no rays are wasted on neighbours behind walls.
    fn index(&mut self, snap: &Snapshot, origin: Vec2, size: [u32; 2], clear: impl Fn(Vec2, Vec2) -> bool) {
        let mut table: Vec<Vec<(f32, u32)>> = vec![Vec::new(); (size[0] * size[1]) as usize];
        for (i, lamp) in self.lamps.iter().enumerate() {
            let height = room_height(snap, lamp.sector);
            let radius = if matches!(lamp.kind, Kind::Ceiling(_)) { reach(height) } else { POOL_REACH };
            for cy in 0..size[1] {
                for cx in 0..size[0] {
                    let low = origin + vec2(cx as f32, cy as f32) * CELL;
                    let d = lamp.at.distance(lamp.at.clamp(low, low + CELL));
                    if d > radius {
                        continue;
                    }
                    let inside = (0..25).any(|k| clear(lamp.at, low + vec2((k % 5) as f32, (k / 5) as f32) * (CELL / 4.0)));
                    if d < 1.0 || inside {
                        let weight = lamp.color.max_element() * (1.0 + height * height / 2600.0) / (1.0 + d * d / 2600.0);
                        table[(cy * size[0] + cx) as usize].push((weight, i as u32));
                    }
                }
            }
        }
        self.by_cell = table
            .into_iter()
            .map(|mut c| {
                c.sort_by(|a, b| b.0.total_cmp(&a.0));
                c.truncate(MAX_PER_CELL);
                c.into_iter().map(|(_, i)| i).collect()
            })
            .collect();
    }

    /// This frame's lights, in the order `by_cell` counts them.
    pub fn shine<'a>(&'a self, snap: &'a Snapshot, time: f32, heights: impl Fn(usize) -> (f32, f32) + 'a) -> impl Iterator<Item = GpuLight> + 'a {
        self.lamps.iter().map(move |lamp| {
            let s = &snap.sectors[lamp.sector];
            let (floor, ceil) = heights(lamp.sector);
            match lamp.kind {
                Kind::Ceiling(owner) => {
                    let tall = (ceil - floor).clamp(56.0, 280.0);
                    let power = demand(s.light) * 1.45 * lamp.share * (1.0 + tall * tall / 2600.0) * smooth((ceil - floor) / 40.0);
                    GpuLight { pos: [lamp.at.x, lamp.at.y, ceil - 6.0], radius: reach(tall), color: (lamp.color * power).into(), owner }
                }
                Kind::Pool { overhead } => {
                    // The same waves as `swell` in common.wgsl, so a room brightens as its pit flares up.
                    let swell = 1.0
                        + 0.20 * (lamp.at.dot(vec2(0.011, 0.007)) + time * 1.1).sin()
                        + 0.15 * (lamp.at.dot(vec2(-0.006, 0.013)) - time * 1.9).sin();
                    let color = lamp.color * POOL_GAIN * swell * smooth((ceil - floor) / 40.0);
                    let (z, owner) = if overhead { (ceil - 12.0, VAULT) } else { (floor + 12.0, POOL) };
                    GpuLight { pos: [lamp.at.x, lamp.at.y, z], radius: POOL_REACH, color: color.into(), owner }
                }
                Kind::Wall(_, part) => {
                    let (f2, c2) = lamp.other.map_or((floor, floor), &heights);
                    let (low, high) = match part {
                        Part::Middle => (floor, ceil),
                        Part::Top => (c2.max(floor), ceil),
                        Part::Bottom => (floor, f2.min(ceil)),
                    };
                    let tall = (high - low).clamp(0.0, 128.0);
                    let power = tall * (demand(s.light) / 0.55).min(1.0);
                    // A long tube is never as harsh close by as a point of the same strength.
                    let color = lamp.color * power;
                    let color = color / (1.0 + color.max_element() / 4.5);
                    GpuLight { pos: [lamp.at.x, lamp.at.y, (low + high) * 0.5], radius: 420.0, color: color.into(), owner: TUBE }
                }
            }
        })
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Colour of a lamp's light: paler than its lens, or everything else in the room would lose its colour.
fn hue(info: &TexInfo) -> Vec3 {
    let c = Vec3::from(info.glow);
    (c / c.max_element().max(1e-3)).lerp(Vec3::new(1.0, 0.95, 0.88), 0.4)
}
