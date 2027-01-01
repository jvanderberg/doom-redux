//! Solid things: animated creatures and props, debris, marks left on the world, and the player's hands.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec2, Vec3, vec2, vec3};

use crate::engine::{Mobj, Player};
use crate::game::TIC;
use crate::models::{Level, Library, PIXEL_ASPECT, Pose, placement};
use crate::scene::{Glow, Particle, Scene, View};

const INSTANCE_WEAPON: u32 = 1;
/// Beyond this many map units the coarse version of a model is indistinguishable.
const COARSE_BEYOND: f32 = 380.0;
const MAX_MARKS: usize = 384;
const MAX_DEBRIS: usize = 160;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuInstance {
    /// Index of the first joint this frame and last frame.
    bones: u32,
    prev: u32,
    /// Sprite slot this stands in for, or `u32::MAX`.
    sprite: u32,
    flags: u32,
    /// Colour multiplier, then glow multiplier.
    tint: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuCapsule {
    a: [f32; 3],
    radius: f32,
    b: [f32; 3],
    glow: f32,
    color: [f32; 3],
    pad: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuMark {
    pub pos: [f32; 3],
    pub radius: f32,
    normal: [f32; 3],
    kind: u32,
    seed: f32,
    strength: f32,
    pad: [f32; 2],
}

/// The first three rows of an affine matrix.
pub type Bone = [[f32; 4]; 3];

#[derive(Clone, Copy)]
pub struct Draw {
    pub level: Level,
    pub instance: u32,
    /// Where it stands and how far it reaches sideways and up; nothing for what is always in view.
    pub bounds: Option<(Vec3, f32, f32)>,
}

#[derive(Clone, Copy)]
pub enum MarkKind {
    Bullet = 0,
    Blood = 1,
    Scorch = 2,
}

struct Mark {
    pos: Vec3,
    normal: Vec3,
    kind: MarkKind,
    radius: f32,
    seed: f32,
    age: f32,
    /// Seconds to reach full size.
    spread: f32,
}

struct Debris {
    model: usize,
    pos: Vec3,
    vel: Vec3,
    turn: Quat,
    spin: Vec3,
    scale: f32,
    /// Half thickness: how high the centre rests.
    rest: f32,
    floor: f32,
    age: f32,
    life: f32,
    bleeds: bool,
    last: Option<Affine3A>,
}

/// One animated thing, remembered between frames.
struct Body {
    model: usize,
    goal: &'static str,
    from: Pose,
    pose: Pose,
    t: f32,
    span: f32,
    start: Vec3,
    target: Vec3,
    glide: f32,
    glide_span: f32,
    yaw: f32,
    moved_at: f32,
    age: f32,
    last: Vec<Affine3A>,
}

/// What moves on a weapon when it is used.
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Slide,
    Pump,
    Spin,
    Launch,
    Punch,
    Saw,
}

/// How a weapon is carried. Positions are forward, left, up from the eye.
struct Carry {
    model: &'static str,
    hold: Vec3,
    muzzle: Vec3,
    action: Action,
    /// Speed given to the recoil spring, and how hard the view is thrown.
    kick: f32,
    jolt: f32,
    flash: f32,
    /// Casing thrown out, and how long after the shot.
    casing: Option<(&'static str, f32)>,
}

const HAND_SCALE: f32 = 0.5;

fn carry(prefix: [u8; 4]) -> Option<Carry> {
    let gun = |model, hold, muzzle, action, kick, jolt, flash, casing| Carry { model, hold, muzzle, action, kick, jolt, flash, casing };
    Some(match &prefix {
        b"PISG" => gun("pistol", vec3(7.6, 0.0, -5.3), vec3(8.4, 0.0, 4.18), Action::Slide, 17.0, 0.35, 3.3, Some(("casing", 0.0))),
        b"SHTG" => gun("pumpgun", vec3(7.2, 0.0, -6.1), vec3(26.2, 0.0, 3.85), Action::Pump, 34.0, 1.0, 5.2, Some(("hull", 0.5))),
        b"CHGG" => gun("chaingun", vec3(5.0, 0.0, -5.2), vec3(17.8, 0.0, 3.5), Action::Spin, 9.0, 0.16, 4.2, Some(("casing", 0.0))),
        b"MISG" => gun("launcher", vec3(6.6, 0.0, -5.8), vec3(13.5, 0.0, 2.0), Action::Launch, 40.0, 1.2, 6.5, None),
        b"PUNG" => gun("fist", vec3(9.0, 1.9, -4.9), Vec3::ZERO, Action::Punch, 0.0, 0.1, 0.0, None),
        b"SAWG" => gun("saw", vec3(8.6, -0.6, -5.2), Vec3::ZERO, Action::Saw, 0.0, 0.0, 0.0, None),
        _ => return None,
    })
}

/// First-person weapon state: everything here is a smoothed offset from the resting hold.
#[derive(Default)]
struct Hands {
    model: Option<usize>,
    kick: f32,
    kick_speed: f32,
    /// Seconds since the last shot. Drives the action continuously, whatever the sprite frames do.
    since: f32,
    lower: f32,
    sway: Vec2,
    bob: f32,
    tilt: f32,
    /// Barrel angle and speed, wind-up of a punch or pressure on a saw.
    spin: f32,
    spin_speed: f32,
    press: f32,
    /// Sprite frames of weapon and flash last time, to notice shots.
    seen: [i32; 2],
    ejected: bool,
    last_look: Vec2,
    last: Vec<Affine3A>,
}

#[derive(Default)]
pub struct Actors {
    pub bones: Vec<Bone>,
    pub instances: Vec<GpuInstance>,
    pub capsules: Vec<GpuCapsule>,
    pub marks: Vec<GpuMark>,
    pub draws: Vec<Draw>,
    pub veils: Vec<Draw>,
    bodies: HashMap<i32, Body>,
    debris: Vec<Debris>,
    left: Vec<Mark>,
    hands: Hands,
    /// Camera reactions, read by the game when it aims the next frame's view.
    pub recoil: f32,
    pub shake: f32,
}

/// What a sprite frame turns into.
pub enum Look {
    Pose(&'static str, &'static str, f32),
    Prop(&'static str),
    Remains,
}

/// Which model and pose stand in for a sprite frame. `None` keeps the sprite.
pub fn look(prefix: [u8; 4], frame: i32, walking: bool) -> Option<Look> {
    let person = |model, step: f32, dies: [i32; 2], gibs: i32| {
        let die = ["die0", "die1", "die2", "die3"];
        let walk = ["walk0", "walk1", "walk2", "walk3"];
        Some(match frame {
            0..=3 if walking => Look::Pose(model, walk[frame as usize], step * TIC),
            0..=3 => Look::Pose(model, "idle", 0.35),
            f if f >= gibs => Look::Remains,
            f if f >= dies[0] => {
                // Spread four key poses over however many death frames there are.
                let k = (f - dies[0]) * 3 / (dies[1] - dies[0]).max(1);
                Look::Pose(model, die[k.clamp(0, 3) as usize], 0.16)
            }
            _ if model == "demon" => match frame {
                4 => Look::Pose(model, "bite0", 0.2),
                5 => Look::Pose(model, "bite1", 0.1),
                6 => Look::Pose(model, "bite2", 0.06),
                _ => Look::Pose(model, "pain", 0.07),
            },
            _ if model == "imp" || model == "baron" => match frame {
                4 => Look::Pose(model, "throw0", 0.2),
                5 => Look::Pose(model, "throw1", 0.16),
                6 => Look::Pose(model, "throw2", 0.08),
                _ => Look::Pose(model, "pain", 0.07),
            },
            4 => Look::Pose(model, "aim", 0.16),
            5 => Look::Pose(model, "fire", 0.035),
            _ => Look::Pose(model, "pain", 0.07),
        })
    };
    Some(Look::Prop(match &prefix {
        b"POSS" => return person("trooper", 8.0, [7, 11], 12),
        b"SPOS" => return person("sergeant", 6.0, [7, 11], 12),
        b"TROO" => return person("imp", 6.0, [8, 12], 13),
        b"SARG" => return person("demon", 4.0, [8, 13], 99),
        b"BOSS" => return person("baron", 6.0, [8, 14], 99),
        b"PLAY" => return person("marine", 4.0, [7, 11], 14),
        b"BAR1" => "barrel",
        b"BEXP" if frame == 0 => "barrel",
        b"COLU" => "lamp",
        b"ELEC" => "pillar",
        b"CBRA" => "candles",
        b"CLIP" => "clip",
        b"AMMO" => "ammobox",
        b"SHEL" => "shells",
        b"SBOX" => "shellbox",
        b"SHOT" => "shotgun",
        b"MEDI" => "medikit",
        b"STIM" => "stim",
        b"BON1" => "potion",
        b"BON2" => "helmet",
        b"ARM1" => "greenarm",
        b"ARM2" => "bluearm",
        b"BPAK" => "backpack",
        b"POL5" => "gibs",
        b"MISL" if frame == 0 => "rocket",
        b"MGUN" => "minigun",
        b"CSAW" => "chainsaw",
        b"LAUN" => "bazooka",
        b"ROCK" => "warhead",
        b"BROK" => "rocketbox",
        b"SUIT" => "suit",
        b"TRED" => "torch",
        b"CAND" => "candle",
        b"SOUL" => "soul",
        b"PINS" => "blur",
        b"PMAP" => "tracker",
        b"PVIS" => "goggles",
        b"BKEY" => "keyblue",
        b"RKEY" => "keyred",
        b"YKEY" => "keyyellow",
        _ => return None,
    }))
}

/// Worth crossing a room for: these hover and turn.
fn hovers(model: &str) -> bool {
    model.starts_with("key") || matches!(model, "soul" | "blur" | "tracker" | "goggles")
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn rows(m: &Affine3A) -> Bone {
    let (r, t) = (m.matrix3.transpose(), m.translation);
    [r.x_axis.extend(t.x).into(), r.y_axis.extend(t.y).into(), r.z_axis.extend(t.z).into()]
}

/// How a thing appears this frame.
pub struct Role {
    pub look: Look,
    /// Multiplier on glowing parts.
    pub glow: f32,
    /// Its slot in the sprite list.
    pub sprite: u32,
    /// Nearly invisible: bends the light instead of being lit.
    pub veiled: bool,
    /// False for the player's own body, which only casts shadows and shows in reflections.
    pub drawn: bool,
}

/// Solid bounds of a placed model: sprite-style reach and height, and its range of capsules.
pub struct Placed {
    pub pos: Vec3,
    pub reach: f32,
    pub top: f32,
    pub capsules: [u32; 2],
    /// Where the barrel of a held gun ends, if it has one.
    pub muzzle: Vec3,
}

impl Actors {
    pub fn begin_frame(&mut self) {
        self.bones.clear();
        self.instances.clear();
        self.capsules.clear();
        self.draws.clear();
        self.veils.clear();
    }

    pub fn forget(&mut self) {
        *self = Self::default();
    }

    pub fn walking(&self, id: i32, time: f32) -> bool {
        self.bodies.get(&id).is_some_and(|b| time - b.moved_at < 0.3)
    }

    pub fn retain(&mut self, alive: impl Fn(i32) -> bool) {
        self.bodies.retain(|id, _| alive(*id));
    }

    fn push(&mut self, bones: &[Affine3A], last: &[Affine3A], instance: GpuInstance) -> u32 {
        let at = self.bones.len() as u32;
        self.bones.extend(bones.iter().map(rows));
        let still = bones == last;
        if !still {
            self.bones.extend(last.iter().map(rows));
        }
        self.instances.push(GpuInstance { bones: at, prev: if still { at } else { at + bones.len() as u32 }, ..instance });
        self.instances.len() as u32 - 1
    }

    fn push_solid(&mut self, bones: &[Affine3A], last: &[Affine3A], instance: GpuInstance, level: Level, bounds: Option<(Vec3, f32, f32)>) {
        let instance = self.push(bones, last, instance);
        self.draws.push(Draw { level, instance, bounds });
    }

    /// Advances and places one thing.
    pub fn place(&mut self, library: &Library, m: &Mobj, role: &Role, view: &View) -> Option<Placed> {
        let &Role { ref look, glow, sprite, veiled, drawn } = role;
        let (name, goal, span) = match look {
            Look::Pose(model, pose, span) => (*model, *pose, *span),
            Look::Prop(model) => (*model, "still", 1.0),
            Look::Remains => ("gibs", "still", 1.0),
        };
        let index = library.find(name)?;
        let model = &library.models[index];
        let target = Vec3::from(m.pos);
        let is_prop = goal == "still";
        // Pickups would otherwise all face the same way, which looks stamped.
        let facing = if is_prop { m.angle + (m.id as f32 * 2.399).sin() * 0.7 } else { m.angle };
        let body = self.bodies.entry(m.id).or_insert_with(|| {
            let pose = model.pose(goal);
            Body {
                model: index,
                goal,
                from: pose.clone(),
                pose,
                t: 1.0,
                span: 1.0,
                start: target,
                target,
                glide: 1.0,
                glide_span: TIC,
                yaw: facing,
                moved_at: -1.0,
                age: 10.0,
                last: Vec::new(),
            }
        });
        if body.model != index {
            let pose = model.pose(goal);
            (body.model, body.goal, body.from, body.pose, body.t, body.age) = (index, goal, pose.clone(), pose, 1.0, 0.0);
            body.last.clear();
        }
        if body.goal != goal {
            (body.goal, body.from, body.t, body.span) = (goal, body.pose.clone(), 0.0, span.max(1e-3));
        }
        body.age += view.dt;
        if body.t < 1.0 {
            body.t = (body.t + view.dt / body.span).min(1.0);
            // Steps flow into each other; everything else eases out.
            let k = if goal.starts_with("walk") { body.t } else { 1.0 - (1.0 - body.t) * (1.0 - body.t) };
            body.pose = body.from.blend(&model.pose(goal), k);
        }
        // The game moves walkers in hops of several tics; glide between them instead.
        let now = body.start.lerp(body.target, body.glide.min(1.0));
        if body.target != target {
            if body.target.distance_squared(target) > 90.0 * 90.0 {
                (body.start, body.glide) = (target, 1.0);
            } else {
                let walker = goal.starts_with("walk") || goal == "idle";
                if vec2(target.x - body.target.x, target.y - body.target.y).length_squared() > 0.5 {
                    body.moved_at = view.time;
                }
                (body.start, body.glide) = (now, 0.0);
                body.glide_span = if walker && m.tics > 0 { (m.tics + 1).min(8) as f32 * TIC } else { TIC };
            }
            body.target = target;
        }
        body.glide = (body.glide + view.dt / body.glide_span).min(1.0);
        let pos = body.start.lerp(body.target, body.glide);
        if !goal.starts_with("die") {
            body.yaw += wrap(facing - body.yaw) * (1.0 - (-view.dt * 9.0).exp());
        }
        let scale = if matches!(look, Look::Remains) { 0.25 + 0.75 * (body.age * 5.0).min(1.0) } else { 1.0 };
        let (pos, yaw) = if hovers(name) {
            let phase = m.id as f32 * 1.7;
            (pos + vec3(0.0, 0.0, 7.0 + 1.6 * (view.time * 1.9 + phase).sin()), view.time * 1.1 + phase)
        } else {
            (pos, body.yaw)
        };
        let base = placement(pos, Mat3::from_rotation_z(yaw), scale);
        let bones: Vec<Affine3A> = model.skin(&body.pose).iter().map(|s| base * *s).collect();
        let last = if body.last.len() == bones.len() { std::mem::replace(&mut body.last, bones.clone()) } else { bones.clone() };
        body.last.clone_from(&bones);

        let first = self.capsules.len() as u32;
        let (mut reach, mut top) = (4.0f32, 4.0f32);
        let stretch = vec3(1.0, 1.0, PIXEL_ASPECT);
        for limb in &model.limbs {
            let (a, b) = (bones[limb.joint].transform_point3(limb.a), bones[limb.joint].transform_point3(limb.b));
            let radius = limb.radius * scale;
            for p in [a, b] {
                reach = reach.max(vec2(p.x - pos.x, p.y - pos.y).length() + radius);
                top = top.max(p.z - pos.z + radius);
            }
            self.capsules.push(GpuCapsule {
                a: (a * stretch).into(),
                radius,
                b: (b * stretch).into(),
                glow: limb.glow * glow,
                color: limb.color,
                pad: 0.0,
            });
        }
        let muzzle = match name {
            "trooper" => vec3(3.3, -11.3, 6.0),
            "sergeant" => vec3(3.7, -11.3, 4.0),
            _ => vec3(0.0, 0.0, 30.0),
        };
        let muzzle = bones[bones.len() - 1].transform_point3(muzzle);
        if drawn && view.sees(pos + vec3(0.0, 0.0, top * 0.5), reach.max(top)) {
            let far = pos.distance(view.eye) > COARSE_BEYOND;
            let level = model.levels[usize::from(far).min(model.levels.len() - 1)];
            let instance = self.push(&bones, &last, GpuInstance { sprite, tint: [1.0, 1.0, 1.0, glow], ..GpuInstance::default() });
            if veiled { &mut self.veils } else { &mut self.draws }.push(Draw { level, instance, bounds: Some((pos, reach, top)) });
        }
        Some(Placed { pos, reach, top, capsules: [first, self.capsules.len() as u32 - first], muzzle })
    }
}

/// What a moving point ran into.
pub struct Contact {
    pub at: Vec3,
    pub normal: Vec3,
}

impl Scene {
    /// Follows a short move through the map. Updates `floor` to the height under the end point.
    pub fn sweep(&self, a: Vec3, b: Vec3, floor: &mut f32) -> Option<Contact> {
        let (p, d) = (vec2(a.x, a.y), vec2(b.x - a.x, b.y - a.y));
        let mut crossed: Vec<(f32, &crate::scene::LineInfo, bool)> = Vec::new();
        let middle = (a + b) * 0.5;
        for cell in self.cells_around(middle, d.length() * 0.5 + 1.0) {
            for &i in &self.line_cells[cell] {
                let line = &self.lines[i as usize];
                let (la, e) = (Vec2::from(line.a) - p, Vec2::from(line.b) - Vec2::from(line.a));
                let den = d.perp_dot(e);
                if den.abs() < 1e-6 {
                    continue;
                }
                let (t, u) = (la.perp_dot(e) / den, la.perp_dot(d) / den);
                if (0.0..=1.0).contains(&t) && (-1e-4..=1.0001).contains(&u) {
                    crossed.push((t, line, den < 0.0));
                }
            }
        }
        crossed.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (t, line, front) in crossed {
            let z = a.z + (b.z - a.z) * t;
            let (near, far) = if front { (line.side[0], line.side[1]) } else { (line.side[1], line.side[0]) };
            let e = Vec2::from(line.b) - Vec2::from(line.a);
            let n = vec2(e.y, -e.x).normalize_or_zero() * if front { 1.0 } else { -1.0 };
            let blocked = far < 0 || {
                let (s, o) = (self.sector_of(near), self.sector_of(far));
                z < o.floor || (z > o.ceil && s.sky & o.sky & 1 == 0)
            };
            if z < *floor {
                break;
            }
            if blocked {
                return Some(Contact { at: a.lerp(b, t), normal: n.extend(0.0) });
            }
            *floor = self.sector_of(far).floor;
        }
        (b.z < *floor).then(|| {
            let t = ((a.z - *floor) / (a.z - b.z).max(1e-4)).clamp(0.0, 1.0);
            Contact { at: a.lerp(b, t), normal: Vec3::Z }
        })
    }

    fn sector_of(&self, side: i32) -> crate::scene::GpuSector {
        usize::try_from(side).ok().and_then(|s| self.sides.get(s)).and_then(|s| self.sectors.get(s.sector as usize)).copied().unwrap_or_default()
    }

    pub fn mark(&mut self, contact: &Contact, kind: MarkKind, radius: f32, spread: f32) {
        let seed = self.rand();
        let marks = &mut self.actors.left;
        if marks.len() >= MAX_MARKS {
            marks.remove(0);
        }
        marks.push(Mark { pos: contact.at, normal: contact.normal, kind, radius, seed, age: 0.0, spread });
    }

    /// A bullet struck here. The shot came from the player unless nothing lies that way.
    pub fn bullet_hole(&mut self, at: Vec3, floor: f32) {
        let away = (at - self.eye).normalize_or(Vec3::X);
        let around = (0..8).map(|i| vec3((i as f32 * PI / 4.0).cos(), (i as f32 * PI / 4.0).sin(), 0.0) * 14.0);
        let tries: Vec<Vec3> = std::iter::once(away * 26.0).chain(around).collect();
        for reach in tries {
            let mut ground = floor;
            if let Some(contact) = self.sweep(at - away * 2.0, at + reach, &mut ground) {
                let radius = 1.7 + self.rand() * 0.7;
                self.mark(&contact, MarkKind::Bullet, radius, 0.0);
                return;
            }
        }
    }

    /// Blood flies on the way the bullet was going, and some of it just falls.
    pub fn splatter(&mut self, at: Vec3, floor: f32) {
        let away = (at - self.eye).normalize_or(Vec3::X);
        let spread = vec3(self.rand() - 0.5, self.rand() - 0.5, self.rand() * 0.5 - 0.35) * 0.6;
        let mut ground = floor;
        if let Some(contact) = self.sweep(at, at + (away + spread) * 110.0, &mut ground) {
            let radius = 7.0 + self.rand() * 9.0;
            self.mark(&contact, MarkKind::Blood, radius, 0.05);
        }
        let near = vec3(at.x + (self.rand() - 0.5) * 34.0, at.y + (self.rand() - 0.5) * 34.0, floor);
        let radius = 4.0 + self.rand() * 7.0;
        self.mark(&Contact { at: near, normal: Vec3::Z }, MarkKind::Blood, radius, 0.12);
    }

    /// Soot on the floor and on any wall close to an explosion.
    pub fn scorch(&mut self, at: Vec3, floor: f32) {
        if at.z - floor < 60.0 {
            self.mark(&Contact { at: vec3(at.x, at.y, floor), normal: Vec3::Z }, MarkKind::Scorch, 46.0, 0.0);
        }
        for i in 0..8 {
            let a = i as f32 * PI / 4.0;
            let mut ground = floor;
            if let Some(contact) = self.sweep(at, at + vec3(a.cos(), a.sin(), 0.0) * 42.0, &mut ground) {
                self.mark(&contact, MarkKind::Scorch, 34.0, 0.0);
            }
        }
        let near = 1.0 - at.distance(self.eye) / 700.0;
        self.actors.shake = self.actors.shake.max(near.max(0.0));
    }

    pub fn toss(&mut self, library: &Library, name: &str, at: Vec3, floor: f32, count: usize, speed: f32) {
        let Some(model) = library.find(name) else { return };
        for _ in 0..count {
            let vel = (self.rand_dir() + vec3(0.0, 0.0, 0.9)) * speed * (0.35 + self.rand() * 0.65);
            let spin = self.rand_dir() * (4.0 + self.rand() * 16.0);
            let scale = 0.6 + self.rand() * 0.9;
            let meat = name == "chunk";
            self.actors.debris.push(Debris {
                model,
                pos: at,
                vel,
                turn: Quat::IDENTITY,
                spin,
                scale,
                rest: if meat { 0.9 * scale } else { 0.35 },
                floor,
                age: 0.0,
                life: 45.0,
                bleeds: meat,
                last: None,
            });
        }
    }

    pub fn burst(&mut self, library: &Library, at: Vec3, floor: f32) {
        self.toss(library, "chunk", at, floor, 16, 330.0);
        for _ in 0..5 {
            self.splatter(at, floor);
        }
    }

    pub fn step_debris(&mut self, library: &Library, view: &View) {
        let dt = view.dt;
        let mut debris = std::mem::take(&mut self.actors.debris);
        let excess = debris.len().saturating_sub(MAX_DEBRIS);
        debris.drain(..excess);
        for d in &mut debris {
            d.age += dt;
            let still = d.vel == Vec3::ZERO;
            if !still && dt > 0.0 {
                d.vel.z -= 900.0 * dt;
                let mut left = dt;
                for _ in 0..3 {
                    let step = d.vel * left;
                    let goal = d.pos + step - vec3(0.0, 0.0, d.rest);
                    let Some(hit) = self.sweep(d.pos - vec3(0.0, 0.0, d.rest), goal, &mut d.floor) else {
                        d.pos += step;
                        break;
                    };
                    let into = d.vel.dot(hit.normal);
                    d.pos = hit.at + hit.normal * 0.05 + vec3(0.0, 0.0, d.rest);
                    d.vel -= hit.normal * into * if d.bleeds { 1.15 } else { 1.4 };
                    d.vel *= if d.bleeds { 0.55 } else { 0.72 };
                    d.spin *= 0.6;
                    left *= 0.5;
                    if d.bleeds && into < -90.0 && self.rand() < 0.6 {
                        let radius = 3.0 + self.rand() * 6.0;
                        self.mark(&hit, MarkKind::Blood, radius, 0.1);
                    }
                    if hit.normal.z > 0.5 && d.vel.length_squared() < 22.0 * 22.0 {
                        (d.vel, d.spin) = (Vec3::ZERO, Vec3::ZERO);
                        // Settle flat rather than balanced on an edge.
                        let (yaw, _, _) = d.turn.to_euler(EulerRot::ZYX);
                        d.turn = Quat::from_rotation_z(yaw);
                        break;
                    }
                }
                d.turn = (Quat::from_scaled_axis(d.spin * dt) * d.turn).normalize();
            }
            let fade = ((d.life - d.age) * 2.0).clamp(0.0, 1.0);
            let world = placement(d.pos, Mat3::from_quat(d.turn), d.scale * fade);
            let last = d.last.replace(world).unwrap_or(world);
            if view.sees(d.pos, 4.0) && d.pos.distance(view.eye) < 1400.0 {
                let instance = GpuInstance { sprite: u32::MAX, tint: [1.0; 4], ..GpuInstance::default() };
                self.actors.push_solid(&[world], &[last], instance, library.models[d.model].levels[0], Some((d.pos - vec3(0.0, 0.0, 4.0), 4.0, 8.0)));
            }
        }
        debris.retain(|d| d.age < d.life);
        // Anything thrown while stepping was appended to the emptied list.
        debris.append(&mut self.actors.debris);
        self.actors.debris = debris;
    }

    pub fn step_marks(&mut self, dt: f32) {
        let actors = &mut self.actors;
        actors.marks.clear();
        for m in &mut actors.left {
            m.age += dt;
            let grown = if m.spread > 0.0 { (m.age / m.spread).min(1.0) } else { 1.0 };
            let radius = m.radius * (0.25 + 0.75 * (1.0 - (1.0 - grown) * (1.0 - grown)));
            actors.marks.push(GpuMark {
                pos: m.pos.into(),
                radius,
                normal: m.normal.into(),
                kind: m.kind as u32,
                seed: m.seed,
                strength: 1.0,
                pad: [0.0; 2],
            });
        }
        actors.shake *= (-dt * 5.5).exp();
    }

    /// Returns true when the weapon in hand has a model.
    pub fn place_hands(&mut self, library: &Library, p: &Player, weapon: ([u8; 4], i32), view: &View) -> bool {
        let Some((carry, index)) = carry(weapon.0).and_then(|c| library.find(c.model).map(|i| (c, i))) else {
            self.actors.hands.model = None;
            return false;
        };
        let (dt, action) = (view.dt, carry.action);
        let h = &mut self.actors.hands;
        let flash = if p.psprites[1].active != 0 { p.psprites[1].frame & 0x7fff } else { -1 };
        let seen = [weapon.1, flash];
        if h.model != Some(index) {
            *h =
                Hands { model: Some(index), lower: 1.0, since: 10.0, ejected: true, seen, last_look: vec2(view.yaw, view.pitch), ..Hands::default() };
        }
        let towards = |rate: f32| 1.0 - (-dt * rate).exp();
        let before = std::mem::replace(&mut h.seen, seen);
        let fired = match action {
            Action::Punch => seen[0] == 2 && before[0] == 1,
            Action::Saw => false,
            // Every round of a burst shows the other flash picture.
            Action::Spin => flash >= 0 && flash != before[1],
            // The rocket leaves a moment after the flash starts.
            Action::Launch => flash >= 1 && before[1] < 1,
            _ => flash >= 0 && before[1] < 0,
        };
        if fired {
            h.kick_speed += carry.kick;
            h.ejected = false;
        }
        // Stiff spring, slightly underdamped, stepped finely enough to stay stable.
        for _ in 0..4 {
            let step = dt / 4.0;
            h.kick_speed += (-h.kick * 330.0 - h.kick_speed * 24.0) * step;
            h.kick += h.kick_speed * step;
        }
        h.since = if fired { 0.0 } else { h.since + dt };
        // Share of the way through a stretch of the firing cycle, eased at both ends.
        let during = |from: f32, to: f32| {
            let t = ((h.since - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let slide = match action {
            Action::Pump => during(0.38, 0.52) - during(0.58, 0.74),
            Action::Slide => during(0.0, 0.028) - during(0.05, 0.15),
            _ => 0.0,
        };
        // The gun swings up across the view to be pumped, then settles back on target.
        let pump = if action == Action::Pump { during(0.16, 0.44) - during(0.66, 1.0) } else { 0.0 };
        let punch = if action == Action::Punch { during(0.0, 0.075) - during(0.11, 0.42) } else { 0.0 };
        let trigger = 0.35 * (during(-0.01, 0.01) - during(0.08, 0.2));
        let ready = during(0.3, 0.7);
        let speed = if h.since < 0.2 { 34.0 } else { 0.0 };
        h.spin_speed += (speed - h.spin_speed) * towards(if speed > 0.0 { 14.0 } else { 2.2 });
        h.spin = (h.spin + h.spin_speed * dt) % TAU;
        let pressing = match action {
            Action::Saw => weapon.1 < 2,
            Action::Punch => weapon.1 == 1 && h.since > 0.3,
            _ => false,
        };
        h.press += (f32::from(u8::from(pressing)) - h.press) * towards(13.0);
        h.lower += (((p.psprites[0].sy - 32.0) / 96.0).clamp(0.0, 1.0) - h.lower) * towards(16.0);
        let look = vec2(view.yaw, view.pitch);
        let turned = vec2(wrap(look.x - h.last_look.x), look.y - h.last_look.y);
        h.last_look = look;
        if dt > 0.0 {
            let aim = (turned / dt * 0.014).clamp(Vec2::splat(-0.11), Vec2::splat(0.11));
            h.sway += (-aim - h.sway) * towards(10.0);
        }
        let moved = vec2(p.pos[0] - p.old[0], p.pos[1] - p.old[1]) / TIC;
        let right = vec2(view.yaw.sin(), -view.yaw.cos());
        h.bob += ((moved.length() / 500.0).min(1.0) * ready - h.bob) * towards(8.0);
        h.tilt += ((moved.dot(right) / 500.0).clamp(-1.0, 1.0) - h.tilt) * towards(7.0);

        let phase = view.time * 35.0 / 64.0 * TAU;
        let bob = vec2(phase.cos(), (phase.sin().abs() - 0.5) * 1.1) * h.bob * 0.42;
        let breathe = (view.time * 1.7).sin() * 0.035;
        let mut offset = carry.hold
            + vec3(-h.kick * 1.7 - h.lower * 1.5, bob.x - h.sway.x * 7.0, -bob.y + breathe + h.sway.y * 5.0)
            + vec3(0.0, 0.0, -h.lower * 8.0 + h.kick * 0.25)
            + vec3(3.4, 0.9, -2.0) * pump;
        let mut turn = Quat::from_rotation_z(h.sway.x * 1.2 + pump * 0.12)
            * Quat::from_rotation_y(-h.kick * 0.22 + h.lower * 0.7 - h.sway.y - pump * 0.85)
            * Quat::from_rotation_x(-h.tilt * 0.09 + h.sway.x * 0.8 - pump * 0.95);
        if action == Action::Saw {
            // The engine never stops shaking; biting into something shakes it harder.
            let buzz = 0.03 + 0.05 * h.press;
            offset += vec3((view.time * 190.0).sin() * buzz, (view.time * 157.0).sin() * buzz, (view.time * 223.0).sin() * buzz);
            offset += vec3(1.9, 0.5, 0.7) * h.press;
            turn *= Quat::from_rotation_y(-0.06 * h.press);
        }
        let model = &library.models[index];
        let base = placement(view.eye, view.basis(), 1.0)
            * Affine3A::from_rotation_translation(turn, offset)
            * Affine3A::from_scale(Vec3::splat(HAND_SCALE));
        let about = |pivot: Vec3, turn: Quat| Affine3A::from_translation(pivot) * Affine3A::from_quat(turn) * Affine3A::from_translation(-pivot);
        // Joints: body, moving action, left arm, trigger.
        let mut joints = [Affine3A::IDENTITY; 4];
        match action {
            Action::Slide => joints[1] = Affine3A::from_translation(vec3(-2.3 * slide, 0.0, 0.0)),
            Action::Pump => joints[1] = Affine3A::from_translation(vec3(-4.2 * slide, 0.0, 0.0)),
            Action::Spin => joints[1] = about(vec3(0.0, 0.0, 1.5), Quat::from_rotation_x(h.spin)),
            Action::Saw => joints[1] = Affine3A::from_translation(vec3((view.time * 9.0).fract() * 0.7, 0.0, 0.0)),
            Action::Punch => {
                // Draw back, drive through the middle of the view, and bring the guard in.
                let jab = vec3(15.0, 5.5, 4.0) * punch + vec3(-4.0, -1.0, -1.0) * h.press * (1.0 - punch);
                let roll = Quat::from_rotation_x(0.9 * punch) * Quat::from_rotation_z(0.28 * punch);
                joints[0] = Affine3A::from_translation(jab) * about(vec3(-12.0, 0.0, -2.0), roll);
                joints[2] = Affine3A::from_translation(vec3(-3.5, 1.5, -2.0) * punch);
            }
            Action::Launch => {}
        }
        joints[3] = about(vec3(2.2, 0.0, 1.0), Quat::from_rotation_y(trigger));
        let bones: Vec<Affine3A> = joints.iter().map(|j| base * *j).collect();
        let last = if h.last.len() == bones.len() { h.last.clone() } else { bones.clone() };
        h.last.clone_from(&bones);
        let casing = carry.casing.filter(|c| !h.ejected && h.since >= c.1);
        h.ejected |= casing.is_some();
        let instance = GpuInstance { sprite: u32::MAX, flags: INSTANCE_WEAPON, tint: [1.0; 4], ..GpuInstance::default() };
        // Invisible hands are only seen by how they bend the light, like a spectre.
        if p.invis > 128 || p.invis & 8 != 0 {
            let instance = self.actors.push(&bones, &last, instance);
            self.actors.veils.push(Draw { level: model.levels[0], instance, bounds: None });
        } else {
            self.actors.push_solid(&bones, &last, instance, model.levels[0], None);
        }

        if fired {
            self.actors.recoil += carry.jolt;
            if carry.flash > 0.0 {
                self.muzzle_flash(base.transform_point3(carry.muzzle), view.forward(), carry.flash);
            }
        }
        if let Some(model) = casing.and_then(|c| library.find(c.0)) {
            let side = vec3(right.x, right.y, 0.0);
            let vel = side * (70.0 + self.rand() * 45.0) + vec3(0.0, 0.0, 62.0 + self.rand() * 34.0) + moved.extend(0.0) + view.forward() * 22.0;
            let spin = self.rand_dir() * 24.0;
            self.actors.debris.push(Debris {
                model,
                pos: base.transform_point3(vec3(3.0, -1.2, 4.0)),
                vel,
                turn: Quat::from_rotation_z(view.yaw),
                spin,
                scale: 0.45,
                rest: 0.15,
                floor: self.eye.z - 41.0,
                age: 0.0,
                life: 60.0,
                bleeds: false,
                last: None,
            });
        }
        true
    }

    /// Star of burning gas plus a wisp of smoke at the end of a barrel.
    pub fn muzzle_flash(&mut self, at: Vec3, forward: Vec3, size: f32) {
        let flame = |pos, size, life, glow, color| Particle { pos, size, life, glow, color, ..Particle::default() };
        self.live.push(flame(at + forward * size * 0.35, size, 0.055, Glow::Star, vec3(16.0, 9.0, 3.2)));
        self.live.push(flame(at + forward * size * 0.2, size * 0.55, 0.05, Glow::Soft, vec3(26.0, 17.0, 8.0)));
        for _ in 0..4 {
            let drift = self.rand_dir() * 7.0 + forward * (20.0 + self.rand() * 45.0);
            let life = 0.35 + self.rand() * 0.45;
            self.live.push(Particle {
                pos: at + forward * size * 0.3,
                vel: drift,
                color: Vec3::splat(0.012),
                coverage: 0.14,
                size: size * 0.28,
                grow: size * 1.7,
                gravity: -14.0,
                drag: 3.5,
                life,
                glow: Glow::Smoke,
                ..Particle::default()
            });
        }
    }

    pub fn marks_by_cell(&self, cells: &mut [Vec<u32>]) {
        for (i, m) in self.actors.marks.iter().enumerate() {
            for c in self.cells_around(Vec3::from(m.pos), m.radius) {
                cells[c].push(i as u32);
            }
        }
    }
}
