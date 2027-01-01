//! Builds the per-frame GPU scene: interpolated geometry, billboards, lights and particles.

use std::collections::{HashMap, HashSet};

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec2, Vec3, vec2, vec3};

use crate::actors::{Actors, Look, Role, look};
use crate::assets::Assets;
use crate::engine::{Mobj, Snapshot};
use crate::lamps::{Lamps, sector_at};

const FULLBRIGHT: i32 = 0x8000;
const MF_SHADOW: i32 = 0x40000;
const MF_NOSECTOR: i32 = 0x8;
pub const CELL: f32 = 128.0;
/// Towards the sun.
pub const SUN: Vec3 = vec3(0.42, 0.31, 0.62);

pub const SPR_FULLBRIGHT: u32 = 1;
pub const SPR_PLAYER: u32 = 2;
pub const SPR_NO_SHADOW: u32 = 4;
pub const SPR_FUZZ: u32 = 8;
pub const SPR_WEAPON: u32 = 16;
/// Saturated texels are lamps (barrel ooze, gadget lights) rather than blood or paint.
pub const SPR_GLOW: u32 = 32;
/// Replaced by particles; exists only to carry a light.
pub const SPR_HIDDEN: u32 = 64;
/// Drawn and traced as a solid model rather than a billboard.
pub const SPR_MODEL: u32 = 128;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuSector {
    pub floor: f32,
    pub ceil: f32,
    pub light: f32,
    pub sky: u32, // bit 0: open to the sky
    pub floor_tex: u32,
    pub ceil_tex: u32,
    pub pad: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuSide {
    pub offset: [f32; 2],
    pub top: u32,
    pub bottom: u32,
    pub mid: u32,
    pub sector: u32,
    pub pad: [u32; 2],
}

/// A wall line as the ray tracer meets it, repeated in every grid cell it touches.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuWall {
    pub a: [f32; 2],
    pub b: [f32; 2],
    /// The opening one can look through. Upside down where there is none.
    pub low: f32,
    pub high: f32,
    /// Both sides, 0xffff for none.
    pub sides: u32,
    /// The map's own line flags plus the two below.
    pub flags: u32,
}
/// Has something hanging in its opening: a grate or a railing.
const WALL_GRATE: u32 = 1 << 16;
/// Open to the sky on both sides, so nothing stops a ray above it.
const WALL_SKY: u32 = 1 << 17;

/// A line of the level as the scene builder needs it.
#[derive(Clone, Copy, Default)]
pub struct LineInfo {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub side: [i32; 2],
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuSprite {
    pub pos: [f32; 3],
    pub tex: u32,
    pub prev: [f32; 3],
    pub flags: u32,
    /// left, top, width, height in map units (screen units for weapons).
    pub rect: [f32; 4],
    pub flip: f32,
    pub light: f32,
    /// First capsule and number of capsules standing in for a model.
    pub capsules: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuLight {
    pub pos: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
    /// Sprite index that carries this light and must not shadow it.
    pub owner: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuParticle {
    pub pos: [f32; 3],
    pub size: f32,
    pub color: [f32; 4], // rgb premultiplied radiance, a = coverage
    pub stretch: [f32; 3],
    /// `Glow` as a whole number plus how much of its life is over.
    pub look: f32,
}

/// How a particle is drawn.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Glow {
    #[default]
    Spark = 0,
    Star = 1,
    Smoke = 2,
    /// A soft ball, allowed to fill the view.
    Soft = 3,
}

/// A particle with a shorter life than this is drawn once and then gone.
const SINGLE_FRAME: f32 = 0.01;

#[derive(Clone, Copy)]
pub(crate) struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub color: Vec3,
    pub coverage: f32,
    pub size: f32,
    pub grow: f32,
    pub gravity: f32,
    pub drag: f32,
    pub life: f32,
    pub age: f32,
    pub floor: f32,
    pub glow: Glow,
}

impl Default for Particle {
    /// Nothing at all, and with no floor for it to land on: levels go well below zero.
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            color: Vec3::ZERO,
            coverage: 0.0,
            size: 0.0,
            grow: 0.0,
            gravity: 0.0,
            drag: 0.0,
            life: 0.0,
            age: 0.0,
            floor: f32::NEG_INFINITY,
            glow: Glow::default(),
        }
    }
}

/// Where the frame is seen from, and how much time it covers.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Tangent of the widest angle off the centre line.
    pub spread: f32,
    pub alpha: f32,
    pub dt: f32,
    pub time: f32,
    /// Use sculpted models instead of sprites.
    pub models: bool,
    /// Draw the weapon as a model.
    pub hands: bool,
}

impl View {
    /// Forward, left, up, in the space where z is stretched.
    pub fn basis(&self) -> Mat3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let forward = vec3(cy * cp, sy * cp, sp);
        let (left, up) = (vec3(-sy, cy, 0.0), vec3(-cy * sp, -sy * sp, cp));
        let (sr, cr) = self.roll.sin_cos();
        Mat3::from_cols(forward, left * cr + up * sr, up * cr - left * sr)
    }

    pub fn forward(&self) -> Vec3 {
        let f = self.basis().x_axis;
        vec3(f.x, f.y, f.z / crate::models::PIXEL_ASPECT).normalize()
    }

    /// Might a ball here be on screen?
    pub fn sees(&self, at: Vec3, radius: f32) -> bool {
        let d = at - self.eye;
        let depth = d.dot(self.forward());
        let off = (d.length_squared() - depth * depth).max(0.0).sqrt();
        depth > -radius && off < depth.max(0.0) * self.spread * 1.15 + radius * 2.2
    }
}

#[derive(Default)]
pub struct Scene {
    pub sectors: Vec<GpuSector>,
    pub sides: Vec<GpuSide>,
    pub lines: Vec<LineInfo>,
    /// Cell after cell, those that can block light first.
    pub walls: Vec<GpuWall>,
    pub sprites: Vec<GpuSprite>,
    pub lights: Vec<GpuLight>,
    pub particles: Vec<GpuParticle>,
    /// Four (offset, count) tables per cell, then item lists: sprites, lights, marks. The first table points
    /// into `walls` and has the number of blocking ones in the upper half of its count.
    pub grid: Vec<u32>,
    pub grid_origin: Vec2,
    pub grid_size: [u32; 2],
    /// Number of leading entries in `sprites` that are world billboards; the rest are the weapon.
    pub world_sprites: u32,
    pub eye: Vec3,
    pub yaw: f32,

    pub actors: Actors,
    /// The weapon is a model this frame, so its sprites stay hidden.
    pub solid_weapon: bool,

    pub(crate) line_cells: Vec<Vec<u32>>,
    /// Cells the sun might shine into.
    sunny: Vec<bool>,
    lamps: Lamps,
    /// Index of the first of the level's own lamps in `lights`.
    first_lamp: u32,
    level: i32,
    last_positions: HashMap<i32, Vec3>,
    known: HashMap<i32, (i32, i32)>,
    burst_done: HashSet<i32>,
    last_weapon: Vec2,
    pub(crate) live: Vec<Particle>,
    seed: u32,
}

/// How a sprite family emits light: radius, intensity, flicker, height of the source (0..1).
fn lamp(prefix: [u8; 4], frame: i32, fullbright: bool) -> Option<(f32, f32, f32, f32)> {
    let burst: f32 = [1.0, 0.75, 0.45, 0.2, 0.1][(frame.max(0) as usize).min(4)];
    Some(match &prefix {
        b"BAL1" | b"BAL2" | b"BAL7" if frame < 2 => (240.0, 3.6, 0.15, 0.5),
        b"BAL1" | b"BAL2" | b"BAL7" => (260.0, 4.5 * burst.max(0.3), 0.1, 0.5),
        b"MISL" if frame == 0 => (300.0, 4.5, 0.2, 0.5),
        b"MISL" => (460.0, 12.0 / (frame as f32), 0.1, 0.5),
        b"PLSS" | b"APLS" => (200.0, 5.0, 0.1, 0.5),
        b"PLSE" | b"APBX" => (200.0, 5.0 * burst, 0.1, 0.5),
        b"BFS1" => (460.0, 16.0, 0.1, 0.5),
        b"BFE1" | b"BFE2" => (520.0, 26.0 * burst.max(0.3), 0.1, 0.5),
        b"BEXP" if fullbright => (460.0, 11.0, 0.2, 0.5),
        b"TFOG" | b"IFOG" => (260.0, 6.0, 0.2, 0.5),
        b"FIRE" => (260.0, 7.0, 0.3, 0.4),
        b"TRED" | b"TGRN" | b"TBLU" => (340.0, 5.0, 0.22, 0.85),
        b"SMRT" | b"SMGT" | b"SMBT" => (250.0, 3.4, 0.22, 0.8),
        b"CBRA" => (260.0, 1.7, 0.12, 0.85),
        b"CAND" => (110.0, 1.0, 0.25, 0.8),
        b"COLU" => (300.0, 1.4, 0.0, 0.85),
        b"TLMP" | b"TLP2" => (360.0, 4.0, 0.02, 0.85),
        b"ELEC" | b"CEYE" | b"FSKU" => (220.0, 2.2, 0.1, 0.6),
        b"FCAN" => (320.0, 8.0, 0.35, 0.9),
        b"SKUL" if fullbright => (220.0, 5.0, 0.25, 0.6),
        b"SOUL" | b"MEGA" | b"PINV" | b"PINS" => (180.0, 3.0, 0.05, 0.5),
        b"ARM1" | b"ARM2" | b"BON2" | b"BON1" if fullbright => (70.0, 0.7, 0.0, 0.5),
        b"BKEY" | b"RKEY" | b"YKEY" | b"BSKU" | b"RSKU" | b"YSKU" if fullbright => (110.0, 2.0, 0.0, 0.5),
        b"PUFF" if frame < 2 => (100.0, 1.0, 0.0, 0.5),
        // Monsters light up on their firing frames.
        b"POSS" | b"SPOS" | b"CPOS" | b"SSWV" | b"PLAY" | b"SPID" | b"CYBR" if fullbright => (300.0, 3.0, 0.1, 0.6),
        b"PUFF" | b"BLUD" => return None,
        _ if fullbright => (140.0, 2.0, 0.05, 0.5),
        _ => return None,
    })
}

/// What a thing looks like this frame, for the particles it gives off.
struct Effect {
    prefix: [u8; 4],
    frame: i32,
    at: Vec3,
    moved: bool,
    glow: Vec3,
    /// The sprite or its frame differs from the last rendered one.
    changed: bool,
    /// First frame this thing exists.
    fresh: bool,
}

impl Scene {
    pub(crate) fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    pub(crate) fn rand_dir(&mut self) -> Vec3 {
        let (z, a) = (self.rand() * 2.0 - 1.0, self.rand() * std::f32::consts::TAU);
        let r = (1.0 - z * z).sqrt();
        vec3(r * a.cos(), r * a.sin(), z)
    }

    /// Spatial index of wall lines. Lines never move in Doom, so this is once per level.
    fn index_lines(&mut self, snap: &Snapshot) {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for l in &snap.lines {
            lo = lo.min(vec2(l.x1.min(l.x2), l.y1.min(l.y2)));
            hi = hi.max(vec2(l.x1.max(l.x2), l.y1.max(l.y2)));
        }
        self.grid_origin = lo - 8.0;
        let size = ((hi - lo + 16.0) / CELL).ceil();
        self.grid_size = [size.x as u32, size.y as u32];
        self.line_cells = vec![Vec::new(); (self.grid_size[0] * self.grid_size[1]) as usize];
        for (i, l) in snap.lines.iter().enumerate() {
            let (a, b) = (vec2(l.x1, l.y1) - self.grid_origin, vec2(l.x2, l.y2) - self.grid_origin);
            let (mn, mx) = (a.min(b), a.max(b));
            let normal = (b - a).perp();
            for cy in ((mn.y - 1.0) / CELL) as u32..=((mx.y + 1.0) / CELL) as u32 {
                for cx in ((mn.x - 1.0) / CELL) as u32..=((mx.x + 1.0) / CELL) as u32 {
                    if cx >= self.grid_size[0] || cy >= self.grid_size[1] {
                        continue;
                    }
                    // Conservative: keep the cell unless all corners lie on one side.
                    let c0 = vec2(cx as f32, cy as f32) * CELL - 1.0;
                    let s = CELL + 2.0;
                    let d = [(0.0, 0.0), (s, 0.0), (0.0, s), (s, s)].map(|(x, y)| (c0 + vec2(x, y) - a).dot(normal));
                    if d.iter().any(|v| *v >= 0.0) && d.iter().any(|v| *v <= 0.0) {
                        self.line_cells[(cy * self.grid_size[0] + cx) as usize].push(i as u32);
                    }
                }
            }
        }
        self.lines = snap.lines.iter().map(|l| LineInfo { a: [l.x1, l.y1], b: [l.x2, l.y2], side: l.side, flags: l.flags as u32 }).collect();
    }

    /// Most rooms have no opening to the sky anywhere near, so looking for the sun from there is wasted effort.
    fn find_sun(&mut self, snap: &Snapshot) {
        let open = |sector: usize| (snap.sectors[sector].ceil_pic == snap.frame.sky_flat).then_some(snap.sectors[sector].ceil);
        let lowest = snap.sectors.iter().fold(f32::MAX, |z, s| z.min(s.floor.min(s.old_floor)));
        self.sunny = vec![false; self.line_cells.len()];
        for (c, lines) in self.line_cells.iter().enumerate() {
            let corner = self.grid_origin + vec2((c as u32 % self.grid_size[0]) as f32, (c as u32 / self.grid_size[0]) as f32) * CELL;
            let sides = lines.iter().flat_map(|&i| self.lines[i as usize].side).filter_map(|s| usize::try_from(s).ok());
            let here = sides.map(|s| snap.sides[s].sector as usize).chain(sector_at(snap, corner + CELL * 0.5));
            let Some(top) = here.filter_map(open).max_by(f32::total_cmp) else { continue };
            // Everything from which a ray to the sun could leave through this patch of sky.
            let reach = (top - lowest).max(0.0) / SUN.z + 64.0;
            for k in 0..=(reach / (CELL * 0.25)) as u32 {
                let low = corner - SUN.truncate() * (k as f32 * CELL * 0.25) - 8.0;
                let middle = (low + CELL * 0.5 + 8.0).extend(0.0);
                for cell in self.cells_around(middle, CELL * 0.5 + 8.0) {
                    self.sunny[cell] = true;
                }
            }
        }
    }

    pub(crate) fn cells_around(&self, p: Vec3, r: f32) -> impl Iterator<Item = usize> + use<> {
        let (w, h) = (self.grid_size[0] as i32, self.grid_size[1] as i32);
        let lo = (vec2(p.x - r, p.y - r) - self.grid_origin) / CELL;
        let hi = (vec2(p.x + r, p.y + r) - self.grid_origin) / CELL;
        let xs = (lo.x.floor() as i32).max(0)..=(hi.x.floor() as i32).min(w - 1);
        let ys = (lo.y.floor() as i32).max(0)..=(hi.y.floor() as i32).min(h - 1);
        ys.flat_map(move |y| xs.clone().map(move |x| (y * w + x) as usize))
    }

    pub fn build(&mut self, snap: &Snapshot, assets: &Assets, view: &View) {
        let View { alpha, dt, time, .. } = *view;
        let flat = |pic: i32| (assets.num_textures + pic) as u32;
        if self.level != snap.frame.level_serial || self.lines.len() != snap.lines.len() {
            self.level = snap.frame.level_serial;
            self.last_positions.clear();
            self.known.clear();
            self.burst_done.clear();
            self.live.clear();
            self.actors.forget();
            self.index_lines(snap);
            self.find_sun(snap);
            self.lamps.place(snap, assets, self.grid_origin, self.grid_size);
        }
        let mix = |a: f32, b: f32| a + (b - a) * alpha;
        self.sectors.clear();
        self.sectors.extend(snap.sectors.iter().map(|s| GpuSector {
            floor: mix(s.old_floor, s.floor),
            ceil: mix(s.old_ceil, s.ceil),
            light: (s.light.clamp(0, 255) as f32) / 255.0,
            sky: u32::from(s.ceil_pic == snap.frame.sky_flat) | (u32::from(s.floor_pic == snap.frame.sky_flat) << 1),
            floor_tex: flat(s.floor_pic),
            ceil_tex: flat(s.ceil_pic),
            pad: [0; 2],
        }));
        self.sides.clear();
        self.sides.extend(snap.sides.iter().map(|s| GpuSide {
            offset: [s.xoff, s.yoff],
            top: s.top as u32,
            bottom: s.bottom as u32,
            mid: s.mid as u32,
            sector: s.sector as u32,
            pad: [0; 2],
        }));

        let p = &snap.player;
        (self.eye, self.yaw) = (view.eye, view.yaw);

        self.actors.begin_frame();
        self.sprites.clear();
        self.lights.clear();
        let mut positions = HashMap::with_capacity(snap.mobjs.len());
        let mut known = HashMap::with_capacity(snap.mobjs.len());
        for m in &snap.mobjs {
            let state = (m.sprite, m.frame);
            let before = self.known.get(&m.id);
            let news = (before != Some(&state), before.is_none());
            known.insert(m.id, state);
            let pos = Vec3::from(m.old).lerp(Vec3::from(m.pos), alpha);
            positions.insert(m.id, pos);
            self.add_mobj(m, pos, news, assets, (p.mobj_id, view));
        }
        self.actors.retain(|id| known.contains_key(&id));
        self.last_positions = positions;
        self.known = known;
        self.world_sprites = self.sprites.len() as u32;
        self.solid_weapon = view.hands && p.dead == 0 && self.hold_weapon(snap, assets, view);
        self.add_weapon(snap, assets, time);
        self.first_lamp = self.lights.len() as u32;
        let sectors = &self.sectors;
        self.lights.extend(self.lamps.shine(snap, view.time, |i| (sectors[i].floor, sectors[i].ceil)));
        self.step_debris(&assets.models, view);
        self.step_marks(dt);
        self.step_particles(dt);
        self.build_grid();
        self.hide_models();
    }

    fn add_mobj(&mut self, m: &Mobj, mut pos: Vec3, (changed, fresh): (bool, bool), assets: &Assets, (me, view): (i32, &View)) {
        let fullbright = m.frame & FULLBRIGHT != 0;
        let frame = m.frame & 0x7fff;
        let Some(def) = assets.frames.get(m.sprite as usize).and_then(|f| f.get(frame as usize)) else { return };
        let rot = if def.rotate == 0 {
            0
        } else {
            let to_eye = (self.eye.y - pos.y).atan2(self.eye.x - pos.x);
            let a = (to_eye - m.angle).rem_euclid(std::f32::consts::TAU);
            ((a / std::f32::consts::FRAC_PI_4 + 0.5) as usize) % 8
        };
        let lump = def.lump[rot];
        let Some(meta) = usize::try_from(lump).ok().and_then(|l| assets.sprites.get(l)) else { return };
        let mut flags = 0;
        flags |= if fullbright { SPR_FULLBRIGHT } else { 0 };
        flags |= if m.id == me { SPR_PLAYER } else { 0 };
        flags |= if m.flags & MF_SHADOW != 0 { SPR_FUZZ | SPR_NO_SHADOW } else { 0 };
        let prefix = meta.prefix;
        if matches!(&prefix, b"BAR1" | b"COLU" | b"TLMP" | b"TLP2" | b"ELEC" | b"CEYE" | b"SMIT") {
            flags |= SPR_GLOW;
        }
        let burst = matches!(&prefix, b"PUFF" | b"BLUD" | b"BEXP") || (frame > 0 && &prefix == b"MISL");
        flags |= if burst || (view.models && &prefix == b"BAL1") { SPR_HIDDEN } else { 0 };
        let small_effect = matches!(&prefix, b"PUFF" | b"BLUD" | b"TFOG" | b"IFOG");
        if small_effect || (fullbright && m.flags & MF_NOSECTOR == 0 && meta.h < 24.0) {
            flags |= SPR_NO_SHADOW;
        }
        // Art often hangs a few units below the origin; lift it so floors do not cut feet off.
        let sink = meta.h - meta.top;
        let on_floor = pos.z <= m.floorz + 1.0;
        let lift = if on_floor && sink > 0.0 && sink < 12.0 { sink } else { 0.0 };
        let index = self.sprites.len() as u32;
        let mut prev = self.last_positions.get(&m.id).copied().unwrap_or(pos);
        let mut rect = [meta.left, meta.top, meta.w, meta.h];
        let (mut capsules, mut muzzle) = ([0; 2], None);
        let veiled = flags & SPR_FUZZ != 0;
        let wanted = (view.models && !(veiled && m.id == me)).then(|| look(prefix, frame, self.actors.walking(m.id, view.time))).flatten();
        if let Some(wanted) = wanted {
            // Blown apart just now, as opposed to having lain here since the level began.
            let news = matches!(wanted, Look::Remains) && self.burst_done.insert(m.id);
            if news && !fresh && &prefix != b"POL5" {
                self.burst(&assets.models, pos + vec3(0.0, 0.0, 30.0), m.floorz);
            }
            let pulse = match &prefix {
                b"BAR1" | b"BEXP" => 1.0 + 0.3 * (view.time * 2.6 + m.id as f32).sin(),
                b"BON1" => 1.1 + 0.5 * (view.time * 3.1 + m.id as f32).sin(),
                b"ELEC" => 0.7 + 0.5 * (view.time * 31.0).sin() * (view.time * 13.7).sin(),
                _ => 1.0,
            };
            let role = Role { look: wanted, glow: pulse, sprite: index, veiled, drawn: m.id != me };
            if let Some(placed) = self.actors.place(&assets.models, m, &role, view) {
                flags |= SPR_MODEL;
                (pos, prev) = (placed.pos, placed.pos);
                rect = [placed.reach, placed.top, placed.reach * 2.0, placed.top];
                capsules = if veiled { [0; 2] } else { placed.capsules };
                muzzle = matches!(&prefix, b"POSS" | b"SPOS").then_some(placed.muzzle);
            }
        }
        let lift = if flags & SPR_MODEL != 0 { 0.0 } else { lift };
        self.sprites.push(GpuSprite {
            pos: [pos.x, pos.y, pos.z + lift],
            tex: (assets.sprite_base + lump) as u32,
            prev: [prev.x, prev.y, prev.z + lift],
            flags,
            rect,
            flip: f32::from(u8::from(def.flip[rot] != 0)),
            light: 0.0,
            capsules,
        });
        let bottom = pos.z + lift + meta.top - meta.h;
        if let Some((radius, power, flicker, height)) = lamp(prefix, frame, fullbright) {
            let phase = m.id as f32 * 7.13;
            let wobble = (view.time * 11.0 + phase).sin() * 0.5 + (view.time * 23.0 + phase * 1.7).sin() * 0.5;
            let k = power * (1.0 + flicker * wobble);
            let white = if matches!(&prefix, b"COLU" | b"TLMP" | b"TLP2") { 0.7 } else { 0.15 };
            self.lights.push(GpuLight {
                pos: muzzle.unwrap_or(vec3(pos.x, pos.y, bottom + meta.h * height)).into(),
                radius,
                color: (Vec3::from(meta.glow).lerp(vec3(1.0, 0.95, 0.85), white) * k).into(),
                owner: index,
            });
        }
        let centre = vec3(pos.x, pos.y, bottom + meta.h * 0.5);
        if let Some(tip) = muzzle.filter(|_| changed && frame == 5) {
            let (s, c) = m.angle.sin_cos();
            self.muzzle_flash(tip, vec3(c, s, 0.0), 9.0);
        }
        let moved = prev.distance_squared(pos) > 0.01;
        self.emit(m, &Effect { prefix, frame, at: centre, moved, glow: Vec3::from(meta.glow), changed, fresh }, assets, view);
    }

    fn emit(&mut self, m: &Mobj, effect: &Effect, assets: &Assets, view: &View) {
        let &Effect { prefix, frame, at, moved, glow, changed, fresh } = effect;
        let dt = view.dt;
        let spark = |vel, color, life| Particle {
            pos: at,
            vel,
            color,
            coverage: 0.0,
            size: 0.55,
            grow: 0.0,
            gravity: 420.0,
            drag: 1.0,
            life,
            floor: m.floorz,
            ..Particle::default()
        };
        match &prefix {
            b"PUFF" if changed && frame == 0 => {
                self.bullet_hole(at, m.floorz);
                for _ in 0..14 {
                    let v = (self.rand_dir() + vec3(0.0, 0.0, 0.4)) * (60.0 + self.rand() * 170.0);
                    let life = 0.2 + self.rand() * 0.45;
                    self.live.push(spark(v, vec3(9.0, 4.5, 1.4), life));
                }
                self.smoke(at, 3, 3.0, 0.22, m.floorz);
            }
            b"BLUD" if fresh => {
                self.splatter(at, m.floorz);
                for _ in 0..22 {
                    let v = (self.rand_dir() + vec3(0.0, 0.0, 0.6)) * (30.0 + self.rand() * 90.0);
                    let mut drop = spark(v, vec3(0.16, 0.006, 0.004), 1.2);
                    (drop.coverage, drop.size) = (1.0, 0.4 + self.rand() * 0.8);
                    self.live.push(drop);
                }
                for _ in 0..3 {
                    let mut mist = spark(self.rand_dir() * 14.0, vec3(0.05, 0.002, 0.0015), 0.35);
                    (mist.coverage, mist.size, mist.grow, mist.gravity, mist.glow) = (0.35, 3.0, 16.0, 30.0, Glow::Smoke);
                    self.live.push(mist);
                }
            }
            b"MISL" if frame == 0 => {
                let count = if moved { 2 } else { 0 };
                self.smoke(at, count, 3.5, 0.3, m.floorz);
            }
            b"MISL" | b"BEXP" if changed && frame == 1 => {
                for _ in 0..70 {
                    let v = (self.rand_dir() + vec3(0.0, 0.0, 0.3)) * (80.0 + self.rand() * 380.0);
                    let life = 0.4 + self.rand() * 0.9;
                    let mut p = spark(v, vec3(14.0, 5.5, 1.2), life);
                    p.size = 0.7 + self.rand() * 0.7;
                    self.live.push(p);
                }
                self.fireball(at, m.floorz);
                self.scorch(at, m.floorz);
                if &prefix == b"BEXP" {
                    self.toss(&assets.models, "shard", at, m.floorz, 9, 420.0);
                }
            }
            b"BAL1" if frame < 2 && view.models => self.comet(at, glow, dt),
            b"BAL1" | b"BAL2" | b"BAL7" | b"PLSE" | b"APBX" | b"BFE1"
                if changed && frame == i32::from(prefix[0] == b'B' && prefix[1] == b'A') * 2 =>
            {
                for _ in 0..24 {
                    let v = self.rand_dir() * (40.0 + self.rand() * 160.0);
                    let life = 0.25 + self.rand() * 0.5;
                    self.live.push(spark(v, glow * 7.0, life));
                }
            }
            b"TRED" if view.models => self.blaze(Vec3::from(m.pos) + vec3(0.0, 0.0, 55.0), dt),
            b"TRED" | b"TGRN" | b"TBLU" | b"SMRT" | b"SMGT" | b"SMBT" | b"FCAN" if self.rand() < dt * 9.0 => {
                let v = vec3(self.rand() - 0.5, self.rand() - 0.5, 1.8) * 22.0;
                let life = 0.6 + self.rand();
                let mut ember = spark(v, glow * 5.0, life);
                ember.pos.z = at.z + 24.0;
                (ember.gravity, ember.size) = (-25.0, 0.35);
                self.live.push(ember);
            }
            _ => {}
        }
    }

    /// A ball of burning gas with a tail, redrawn at its new place every frame.
    fn comet(&mut self, at: Vec3, glow: Vec3, dt: f32) {
        let core = |size, color, look| Particle { pos: at, size, color, life: 1e-3, glow: look, ..Particle::default() };
        self.live.push(core(4.2, vec3(20.0, 11.0, 3.5), Glow::Soft));
        self.live.push(core(9.0, glow * 2.2, Glow::Soft));
        let count = (dt * 150.0 + self.rand()) as usize;
        for _ in 0..count {
            let pos = at + self.rand_dir() * 2.6;
            let vel = self.rand_dir() * 12.0 + vec3(0.0, 0.0, 10.0);
            let life = 0.18 + self.rand() * 0.3;
            let size = 2.6 + self.rand() * 2.2;
            self.live.push(Particle {
                pos,
                vel,
                size,
                life,
                color: vec3(9.0, 3.0, 0.55),
                coverage: 0.25,
                grow: -3.0,
                drag: 1.0,
                glow: Glow::Smoke,
                ..Particle::default()
            });
        }
    }

    /// An open fire: tongues of flame that shrink as they rise, and now and then a spark.
    fn blaze(&mut self, at: Vec3, dt: f32) {
        self.live.push(Particle {
            pos: at + vec3(0.0, 0.0, 7.0),
            size: 15.0,
            color: vec3(0.4, 0.1, 0.02),
            life: 1e-3,
            glow: Glow::Soft,
            ..Particle::default()
        });
        for _ in 0..(dt * 70.0 + self.rand()) as usize {
            let (off, heat) = (self.rand_dir() * 2.8, 0.6 + 0.7 * self.rand());
            let (size, life, rise) = (2.4 + self.rand() * 1.8, 0.3 + self.rand() * 0.45, 26.0 + self.rand() * 18.0);
            self.live.push(Particle {
                pos: at + vec3(off.x, off.y, off.z.abs() * 0.6),
                vel: vec3(-off.x * 1.4, -off.y * 1.4, rise),
                size,
                life,
                color: vec3(8.5, 2.7, 0.5) * heat,
                coverage: 0.25,
                grow: -size / life * 0.8,
                drag: 0.4,
                glow: Glow::Smoke,
                ..Particle::default()
            });
        }
        if self.rand() < dt * 5.0 {
            let vel = vec3(self.rand() - 0.5, self.rand() - 0.5, 1.8) * 26.0;
            let life = 0.6 + self.rand();
            self.live.push(Particle { pos: at, vel, size: 0.35, life, color: vec3(9.0, 3.0, 0.6), gravity: -25.0, ..Particle::default() });
        }
    }

    fn fireball(&mut self, at: Vec3, floor: f32) {
        let hot = |size, color, life| Particle { pos: at, size, color, life, glow: Glow::Soft, floor, ..Particle::default() };
        self.live.push(hot(70.0, vec3(9.0, 6.0, 3.0), 0.09));
        for _ in 0..26 {
            let dir = self.rand_dir() + vec3(0.0, 0.0, 0.35);
            let speed = 60.0 + self.rand() * 120.0;
            let life = 0.35 + self.rand() * 0.4;
            let size = 9.0 + self.rand() * 8.0;
            let heat = 0.5 + self.rand() * 0.7;
            self.live.push(Particle {
                pos: at + dir * 6.0,
                vel: dir * speed,
                color: vec3(13.0, 4.6, 0.9) * heat,
                coverage: 0.75,
                size,
                grow: 34.0,
                gravity: -40.0,
                drag: 4.5,
                life,
                floor,
                glow: Glow::Smoke,
                ..Particle::default()
            });
        }
        self.smoke(at, 18, 15.0, 0.5, floor);
    }

    fn smoke(&mut self, at: Vec3, count: usize, size: f32, coverage: f32, floor: f32) {
        for _ in 0..count {
            let v = self.rand_dir() * size * 2.5 + vec3(0.0, 0.0, 14.0);
            let life = 0.8 + self.rand() * 0.9;
            self.live.push(Particle {
                pos: at,
                vel: v,
                color: Vec3::splat(0.05) * coverage,
                coverage,
                size,
                grow: size * 1.4,
                gravity: -10.0,
                drag: 2.0,
                life,
                floor,
                glow: Glow::Smoke,
                ..Particle::default()
            });
        }
    }

    fn step_particles(&mut self, dt: f32) {
        // Particles made for a single frame must survive until they have been drawn once.
        self.live.retain_mut(|p| {
            let unseen = p.age == 0.0;
            p.age += dt.max(1e-5);
            p.vel.z -= p.gravity * dt;
            p.vel *= (1.0 - p.drag * dt).max(0.0);
            p.pos += p.vel * dt;
            p.size += p.grow * dt;
            if p.pos.z < p.floor + 0.3 {
                p.pos.z = p.floor + 0.3;
                p.vel = vec3(p.vel.x * 0.5, p.vel.y * 0.5, if p.coverage == 0.0 { -p.vel.z * 0.35 } else { 0.0 });
            }
            unseen || (p.life >= SINGLE_FRAME && p.age < p.life)
        });
        let excess = self.live.len().saturating_sub(4096);
        self.live.drain(..excess);
        self.particles.clear();
        // Smoke hides what is behind it, so draw from far to near.
        let eye = self.eye;
        self.live.sort_by(|a, b| b.pos.distance_squared(eye).total_cmp(&a.pos.distance_squared(eye)));
        self.particles.extend(self.live.iter().map(|p| {
            let old = (p.age / p.life).clamp(0.0, 0.999);
            let fade = if p.life < SINGLE_FRAME { 1.0 } else { 1.0 - old };
            let c = p.color * fade;
            let streak = if p.coverage == 0.0 && p.glow == Glow::Spark { p.vel * 0.012 } else { Vec3::ZERO };
            GpuParticle {
                pos: p.pos.into(),
                size: p.size.max(0.05),
                color: [c.x, c.y, c.z, p.coverage * fade],
                stretch: streak.into(),
                look: p.glow as u32 as f32 + old,
            }
        }));
    }

    /// Puts the current weapon in the player's hands, if it has a model.
    fn hold_weapon(&mut self, snap: &Snapshot, assets: &Assets, view: &View) -> bool {
        let p = &snap.player;
        let held = p.psprites[0];
        if held.active == 0 {
            return false;
        }
        let Some((_, meta)) = self.sprite_lump(assets, held.sprite, held.frame) else { return false };
        self.place_hands(&assets.models, p, (meta.prefix, held.frame & 0x7fff), view)
    }

    fn add_weapon(&mut self, snap: &Snapshot, assets: &Assets, time: f32) {
        let p = &snap.player;
        let forward = vec3(self.yaw.cos(), self.yaw.sin(), 0.0);
        if p.extralight > 0 {
            // Muzzle flash: the original just brightened the whole map; here it is a real light.
            let k = 1.5 * p.extralight as f32 * (1.0 + 0.1 * (time * 90.0).sin());
            let mut color = [1.0, 0.62, 0.28];
            let flash = p.psprites[1];
            if let Some((_, meta)) = self.sprite_lump(assets, flash.sprite, flash.frame)
                && matches!(&meta.prefix, b"PLSF" | b"BFGF")
            {
                color = meta.glow;
            }
            let owner = self.sprites.iter().position(|s| s.flags & SPR_PLAYER != 0).unwrap_or(0) as u32;
            self.lights.push(GpuLight {
                pos: (self.eye + forward * 22.0 - vec3(0.0, 0.0, 6.0)).into(),
                radius: 560.0,
                color: color.map(|c| c * k),
                owner,
            });
        }
        if self.solid_weapon {
            return;
        }
        // View centre: 84 rows with the status bar, 100 without (see R_DrawPSprite).
        let shift = 100.5 - snap.frame.view_height as f32 * 0.5;
        let mut first = true;
        for ps in p.psprites.iter().filter(|ps| ps.active != 0 && p.dead == 0) {
            let Some((lump, meta)) = self.sprite_lump(assets, ps.sprite, ps.frame) else { continue };
            let at = vec2(ps.sx - meta.left, ps.sy - meta.top - shift);
            let prev = if first { self.last_weapon } else { vec2(ps.sx, ps.sy) };
            let delta = prev - vec2(ps.sx, ps.sy);
            if first {
                self.last_weapon = vec2(ps.sx, ps.sy);
            }
            let mut flags = SPR_WEAPON;
            flags |= if ps.frame & FULLBRIGHT != 0 { SPR_FULLBRIGHT } else { 0 };
            flags |= if p.invis > 128 || p.invis & 8 != 0 { SPR_FUZZ } else { 0 };
            self.sprites.push(GpuSprite {
                pos: [at.x, at.y, if first { 12.0 } else { 11.9 }],
                tex: (assets.sprite_base + lump) as u32,
                prev: [at.x + delta.x, at.y + delta.y, 0.0],
                flags,
                rect: [0.0, 0.0, meta.w, meta.h],
                ..GpuSprite::default()
            });
            first = false;
        }
    }

    fn sprite_lump(&self, assets: &Assets, sprite: i32, frame: i32) -> Option<(i32, crate::assets::SpriteMeta)> {
        let def = assets.frames.get(usize::try_from(sprite).ok()?)?.get((frame & 0x7fff) as usize)?;
        Some((def.lump[0], *assets.sprites.get(usize::try_from(def.lump[0]).ok()?)?))
    }

    /// Leaves out models behind walls: working out their every vertex is most of what they cost.
    fn hide_models(&mut self) {
        let mut draws = std::mem::take(&mut self.actors.draws);
        draws.retain(|d| d.bounds.is_none_or(|(at, reach, top)| self.in_view(at, reach, top)));
        self.actors.draws = draws;
    }

    /// Can any of a few upright slices through a thing be seen past the walls in between?
    fn in_view(&self, at: Vec3, reach: f32, top: f32) -> bool {
        const SLICES: [f32; 11] = [0.0, -1.0, 1.0, -0.5, 0.5, -0.75, 0.75, -0.25, 0.25, -0.9, 0.9];
        let (eye, to) = (self.eye.truncate(), at.truncate() - self.eye.truncate());
        let gap = to.length();
        if gap < reach + 24.0 {
            return true;
        }
        let across = to.perp() / gap * reach;
        // Walls count only up to its near side.
        let near = (gap - reach) / gap;
        let (bottom, top) = (at.z - 4.0 - self.eye.z, at.z + top + 2.0 - self.eye.z);
        let (lowest, highest) = (bottom.min(bottom / near), top.max(top / near));
        SLICES.iter().any(|s| {
            let (low, high) = self.opening(eye, to + across * *s, near);
            low < high && highest > low && lowest < high
        })
    }

    /// The steepest slopes down and up, per length of `d`, at which one can see from `eye` along `d`.
    fn opening(&self, eye: Vec2, d: Vec2, far: f32) -> (f32, f32) {
        let d = Vec2::select(d.abs().cmplt(Vec2::splat(1e-4)), Vec2::splat(1e-4), d);
        let size = vec2(self.grid_size[0] as f32, self.grid_size[1] as f32);
        let (mut low, mut high) = (f32::MIN, f32::MAX);
        let mut cell = ((eye - self.grid_origin) / CELL).floor();
        let (step, delta) = (d.signum(), (CELL / d).abs());
        let mut next = (self.grid_origin + (cell + step.max(Vec2::ZERO)) * CELL - eye) / d;
        while cell.cmpge(Vec2::ZERO).all() && cell.cmplt(size).all() {
            let c = (cell.y * size.x + cell.x) as usize * 8;
            let (first, blocking) = (self.grid[c] as usize, (self.grid[c + 1] >> 16) as usize);
            for w in &self.walls[first..first + blocking] {
                let (a, b) = (Vec2::from(w.a) - eye, Vec2::from(w.b) - eye);
                if (a.perp_dot(d) < 0.0) == (b.perp_dot(d) < 0.0) {
                    continue;
                }
                let t = a.perp_dot(b - a) / d.perp_dot(b - a);
                if t <= 0.0 || t >= far {
                    continue;
                }
                if w.low >= w.high {
                    return (0.0, 0.0);
                }
                low = low.max((w.low - self.eye.z) / t);
                if w.flags & WALL_SKY == 0 {
                    high = high.min((w.high - self.eye.z) / t);
                }
            }
            if low >= high || next.min_element() > far {
                break;
            }
            if next.x < next.y {
                (cell.x, next.x) = (cell.x + step.x, next.x + delta.x);
            } else {
                (cell.y, next.y) = (cell.y + step.y, next.y + delta.y);
            }
        }
        (low, high)
    }

    /// Sorts out which lines a ray has to care about while doors and lifts stand where they do now.
    fn build_walls(&mut self) {
        #[derive(Clone, Copy, PartialEq)]
        enum Kind {
            Blocks,
            /// Light passes, but what lies to either side looks different.
            Divides,
            /// Might as well not be there.
            Idle,
        }
        let of = |side: i32| usize::try_from(side).ok().map(|s| (&self.sides[s], &self.sectors[self.sides[s].sector as usize]));
        let walls: Vec<(Kind, GpuWall)> = self
            .lines
            .iter()
            .map(|l| {
                let sides = l.side.map(|s| u16::try_from(s).unwrap_or(u16::MAX));
                let mut wall = GpuWall {
                    a: l.a,
                    b: l.b,
                    low: f32::MAX,
                    high: f32::MIN,
                    sides: u32::from(sides[0]) | u32::from(sides[1]) << 16,
                    flags: l.flags & 0xffff,
                };
                let (Some((s0, near)), Some((s1, far))) = (of(l.side[0]), of(l.side[1])) else { return (Kind::Blocks, wall) };
                (wall.low, wall.high) = (near.floor.max(far.floor), near.ceil.min(far.ceil));
                let grate = s0.mid != 0 || s1.mid != 0;
                wall.flags |= if grate { WALL_GRATE } else { 0 };
                wall.flags |= if near.sky & far.sky & 1 != 0 { WALL_SKY } else { 0 };
                let level = near.floor == far.floor && near.ceil == far.ceil;
                let same = near.floor_tex == far.floor_tex && near.ceil_tex == far.ceil_tex && near.light == far.light && near.sky == far.sky;
                let kind = match (grate || !level, same) {
                    (true, _) => Kind::Blocks,
                    (false, false) => Kind::Divides,
                    (false, true) => Kind::Idle,
                };
                (kind, wall)
            })
            .collect();
        self.walls.clear();
        for (c, lines) in self.line_cells.iter().enumerate() {
            let first = self.walls.len() as u32;
            let mut add = |kind| {
                self.walls.extend(lines.iter().map(|&i| walls[i as usize]).filter(|w| w.0 == kind).map(|w| w.1));
                self.walls.len() as u32 - first
            };
            let (blocking, all) = (add(Kind::Blocks), add(Kind::Divides));
            self.grid[c * 8] = first;
            self.grid[c * 8 + 1] = all | u32::from(self.sunny[c]) << 15 | blocking << 16;
        }
    }

    fn build_grid(&mut self) {
        let cells = self.line_cells.len();
        let (mut sprites, mut lights, mut marks) = (vec![Vec::new(); cells], vec![Vec::new(); cells], vec![Vec::new(); cells]);
        for (i, s) in self.sprites.iter().take(self.world_sprites as usize).enumerate() {
            if s.flags & SPR_NO_SHADOW == 0 {
                let reach = s.rect[0].max(s.rect[2] - s.rect[0]).max(4.0);
                for c in self.cells_around(Vec3::from(s.pos), reach) {
                    sprites[c].push(i as u32);
                }
            }
        }
        for (i, l) in self.lights.iter().enumerate().take(self.first_lamp as usize) {
            for c in self.cells_around(Vec3::from(l.pos), l.radius) {
                lights[c].push(i as u32);
            }
        }
        for (cell, lamps) in lights.iter_mut().zip(&self.lamps.by_cell) {
            cell.extend(lamps.iter().map(|l| self.first_lamp + l));
        }
        self.marks_by_cell(&mut marks);
        self.grid.clear();
        self.grid.resize(cells * 8, 0);
        self.build_walls();
        for (kind, table) in (1..).zip([&sprites, &lights, &marks]) {
            for (c, items) in table.iter().enumerate() {
                self.grid[c * 8 + kind * 2] = self.grid.len() as u32;
                self.grid[c * 8 + kind * 2 + 1] = items.len() as u32;
                self.grid.extend_from_slice(items);
            }
        }
    }
}
