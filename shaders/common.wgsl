enable wgpu_binding_array;

// Scene data, sampling helpers and the 2.5D ray tracer shared by every pass.
//
// A Doom map is a set of 2D lines separating sectors, each with a floor and a ceiling
// height. That means a ray can be traced *exactly* in 2D: walk a grid, find the lines it
// crosses, and compare its height there with the sectors on either side. Doors and lifts
// are just changed heights, so nothing ever needs rebuilding.

struct Frame {
  view_proj: mat4x4f,
  inv_view_proj: mat4x4f,
  prev_view_proj: mat4x4f,
  eye: vec3f, time: f32,
  prev_eye: vec3f, index: u32,
  forward: vec3f, pitch: f32,
  right: vec3f, yaw: f32,
  size: vec2f, out_size: vec2f,
  jitter: vec2f, grid_origin: vec2f,
  grid_size: vec2u, sky_tex: u32, flags: u32,
  sun_dir: vec3f, ambient: f32,
  sun_color: vec3f, exposure: f32,
  sky_color: vec3f, p0: f32,
  hud: vec4f,          // health, armour, ammo (negative: none), keys held
  hud_more: vec4f,     // ammo limit, opacity, seconds since health changed, crosshair spread
  hud_face: vec4f,     // face shown, face before it, seconds since the change, weapon ready + owned * 16
  hud_stock: vec4f,    // bullets, shells, cells, rockets
  hud_limit: vec4f,
  overlay: vec4f,      // x offset, y offset, width, height of the 320x200 canvas in output px
  tint: vec4f,         // full screen colour tint
  effect: vec4f,       // invulnerability, night vision, wipe progress, map dim
  player_sprite: u32, classic: u32, first_frame: u32, p1: u32,
  // The render targets may be larger than the picture, whose size follows the load.
  full_size: vec2f, prev_size: vec2f,
}
// Where to sample a target for a place given in texels: never beyond the part in use.
fn within(at: vec2f, used: vec2f, whole: vec2f) -> vec2f { return clamp(at, vec2f(0.5), used - 0.5) / whole; }
const FLAG_DEBUG_LIGHT = 1u;
// Owners of lights that belong to the level rather than to a sprite. Must match lamps.rs.
const OWNER_FITTING = 0xfffffffeu;
const OWNER_PANEL = 0xfffffffdu;
const OWNER_TUBE = 0xfffffffcu;
const OWNER_POOL = 0xfffffffbu;
const OWNER_VAULT = 0xfffffffau; // the same stuff overhead

struct Sector { floor: f32, ceil: f32, light: f32, sky: u32, floor_tex: u32, ceil_tex: u32, p0: u32, p1: u32 }
struct Side { offset: vec2f, top: u32, bottom: u32, mid: u32, sector: u32, p0: u32, p1: u32 }
// A line of the map with the opening one can look through, upside down where there is none.
struct Wall { a: vec2f, b: vec2f, low: f32, high: f32, sides: u32, flags: u32 }
const WALL_GRATE = 0x10000u; // something hangs in the opening
const WALL_SKY = 0x20000u;   // open to the sky on both sides
struct Sprite { pos: vec3f, tex: u32, prev: vec3f, flags: u32, rect: vec4f, flip: f32, light: f32, capsules: vec2u }
struct Light { pos: vec3f, radius: f32, color: vec3f, owner: u32 }
struct Particle { pos: vec3f, size: f32, color: vec4f, stretch: vec3f, look: f32 }
struct Instance { bones: u32, prev: u32, sprite: u32, flags: u32, tint: vec4f }
struct Capsule { a: vec3f, radius: f32, b: vec3f, glow: f32, color: vec3f, p0: f32 } // z stretched by 1.2
struct Mark { pos: vec3f, radius: f32, normal: vec3f, kind: u32, seed: f32, strength: f32, p0: f32, p1: f32 }
struct TexInfo { size: vec2f, metal: f32, liquid: f32, average: vec3f, scale: f32, glow: vec3f, listed: f32 }

@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var<storage, read> sectors: array<Sector>;
@group(0) @binding(2) var<storage, read> sides: array<Side>;
@group(0) @binding(3) var<storage, read> walls: array<Wall>; // cell after cell
@group(0) @binding(4) var<storage, read> sprites: array<Sprite>;
@group(0) @binding(5) var<storage, read> lights: array<Light>;
@group(0) @binding(6) var<storage, read> grid: array<u32>;
@group(0) @binding(7) var<storage, read> tex_info: array<TexInfo>;
@group(0) @binding(8) var<storage, read> particles: array<Particle>;
@group(0) @binding(9) var wrap_sampler: sampler;
@group(0) @binding(10) var clamp_sampler: sampler;
@group(0) @binding(11) var<storage, read> bones: array<vec4f>; // three rows per joint
@group(0) @binding(12) var<storage, read> instances: array<Instance>;
@group(0) @binding(13) var<storage, read> capsules: array<Capsule>;
@group(0) @binding(14) var<storage, read> marks: array<Mark>;
@group(1) @binding(0) var color_tex: binding_array<texture_2d<f32>>;
@group(1) @binding(1) var surface_tex: binding_array<texture_2d<f32>>;

const PI = 3.14159265;
// Metalness and glow of a texel. Forged materials (negative metal) keep both in one channel.
fn split_material(metal: f32, last: f32) -> vec2f {
  if (metal >= 0.0) { return vec2f(metal, last); }
  return vec2f(select(min(last * 2.0, 1.0), 0.0, last > 0.53), max(last - 0.55, 0.0) / 0.45);
}
const CELL = 128.0;
const NO_SPRITE = 0xffffffffu;
const SPR_FULLBRIGHT = 1u;
const SPR_PLAYER = 2u;
const SPR_NO_SHADOW = 4u;
const SPR_FUZZ = 8u;
const SPR_WEAPON = 16u;
const SPR_GLOW = 32u;
const SPR_HIDDEN = 64u;
const SPR_MODEL = 128u;

const HIT_NONE = 0u;
const HIT_WALL = 1u;
const HIT_FLOOR = 2u;
const HIT_CEIL = 3u;
const HIT_SKY = 4u;
const HIT_SPRITE = 5u;

struct Hit {
  t: f32,
  kind: u32,
  tex: u32,
  sector: u32,
  uv: vec2f,
  normal: vec3f,
  sprite: u32,
  tangent: vec3f,
  solid: bool,   // wall or floor without holes
  color: vec4f,  // models only: albedo and glow
}

@vertex fn fullscreen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0);
}

// Which pixel of a 2x2 block the half-resolution bounce light looks at this frame.
fn bounce_offset() -> vec2i { let i = F.index & 3u; return vec2i(vec2u(i & 1u, (i ^ (i >> 1u)) & 1u)); }

// Reflections are traced for every other pixel, in a checkerboard that swaps from frame to frame.
fn mirror_pixel(c: vec2i) -> vec2i { return vec2i(c.x * 2 + ((c.y + i32(F.index & 1u)) & 1), c.y); }

// ---- random numbers: PCG hash, decorrelated per pixel and frame
var<private> rng: u32;
fn seed(pixel: vec2u, salt: u32) {
  rng = pixel.x * 1973u + pixel.y * 9277u + F.index * 26699u + salt * 7919u;
}
fn rand() -> f32 {
  rng = rng * 747796405u + 2891336453u;
  let w = ((rng >> ((rng >> 28u) + 4u)) ^ rng) * 277803737u;
  return f32((w >> 22u) ^ w) / 4294967296.0;
}

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn cross2(a: vec2f, b: vec2f) -> f32 { return a.x * b.y - a.y * b.x; }

fn basis(n: vec3f) -> mat3x3f {
  let s = select(-1.0, 1.0, n.z >= 0.0);
  let a = -1.0 / (s + n.z);
  let b = n.x * n.y * a;
  return mat3x3f(vec3f(1.0 + s * n.x * n.x * a, s * b, -s * n.x), vec3f(b, s + n.y * n.y * a, -n.y), n);
}
fn cosine_dir(n: vec3f) -> vec3f {
  let u = rand(); let a = rand() * 2.0 * PI; let r = sqrt(u);
  return basis(n) * vec3f(r * cos(a), r * sin(a), sqrt(max(1.0 - u, 0.0)));
}

// Sector light level to irradiance. Steeper than linear so dark rooms stay dark.
// Lamps dim with the sector they hang in.
fn lamp_level(s: u32) -> f32 { return clamp(pow(sectors[s].light, 2.2) * 2.1, 0.04, 1.3); }
// What is left of the original's flat room brightness: a stand-in for light that bounced many times.
fn sector_light(s: u32) -> f32 {
  return (pow(sectors[s].light, 1.6) * 1.75 + 0.02) * F.ambient;
}

// ---- noise
fn hash3(p: vec3i) -> f32 {
  var h = u32(p.x) * 73856093u ^ u32(p.y) * 19349663u ^ u32(p.z) * 83492791u;
  h = (h ^ (h >> 15u)) * 2246822519u; h = (h ^ (h >> 13u)) * 3266489917u;
  return f32((h ^ (h >> 16u)) & 0xffffu) / 65535.0;
}
fn noise3(p: vec3f) -> f32 {
  let i = vec3i(floor(p)); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  let a = mix(vec4f(hash3(i), hash3(i + vec3i(0, 1, 0)), hash3(i + vec3i(0, 0, 1)), hash3(i + vec3i(0, 1, 1))),
              vec4f(hash3(i + vec3i(1, 0, 0)), hash3(i + vec3i(1, 1, 0)), hash3(i + vec3i(1, 0, 1)), hash3(i + vec3i(1, 1, 1))), u.x);
  let b = mix(a.xz, a.yw, u.y);
  return mix(b.x, b.y, u.z);
}

// Smooth noise in -1..1 with its slope in yzw.
fn noised(p: vec3f) -> vec4f {
  let i = vec3i(floor(p)); let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f); let du = 6.0 * f * (1.0 - f);
  let a = hash3(i); let b = hash3(i + vec3i(1, 0, 0)); let c = hash3(i + vec3i(0, 1, 0)); let d = hash3(i + vec3i(1, 1, 0));
  let e = hash3(i + vec3i(0, 0, 1)); let g = hash3(i + vec3i(1, 0, 1)); let h = hash3(i + vec3i(0, 1, 1)); let j = hash3(i + vec3i(1, 1, 1));
  let k1 = b - a; let k2 = c - a; let k3 = e - a; let k4 = a - b - c + d; let k5 = a - c - e + h; let k6 = a - b - e + g;
  let k7 = b - a + c - d + e - g - h + j;
  return vec4f(2.0 * (a + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z + k6 * u.z * u.x + k7 * u.x * u.y * u.z) - 1.0,
    2.0 * du * (vec3f(k1, k2, k3) + vec3f(k4 * u.y + k6 * u.z, k5 * u.z + k4 * u.x, k6 * u.x + k5 * u.y) + k7 * u.yzx * u.zxy));
}
// Sharp crests where the noise crosses zero.
fn ridged(n: vec4f) -> vec4f { return vec4f(1.0 - 2.0 * abs(n.x), -2.0 * sign(n.x) * n.yzw); }

// ---- plasma: the toxic pits
// How hard a patch of it burns just now. The pool lamps in lamps.rs follow the same waves.
fn swell(p: vec2f) -> f32 {
  return 1.0 + 0.20 * sin(dot(p, vec2f(0.011, 0.007)) + F.time * 1.1) + 0.15 * sin(dot(p, vec2f(-0.006, 0.013)) - F.time * 1.9);
}
const PLASMA_GLOW = vec3f(0.07, 0.30, 0.06); // averaged over a pool. Must match lamps.rs.

// Light welling up at a point on the surface, seen along `d`. Anything finer than `footprint` map units melts into its average.
fn plasma(at: vec2f, d: vec3f, footprint: f32) -> vec3f {
  let t = F.time;
  // Two rounds of swirling make it flow along itself instead of sliding past.
  var q = at / 40.0;
  let w1 = noised(vec3f(q * 0.55, t * 0.10));
  q += vec2f(w1.z, -w1.y) * 0.34;
  let w2 = noised(vec3f(q * 1.25 + 17.0, t * 0.19));
  q += vec2f(w2.z, -w2.y) * 0.16;
  // Glow from further down shifts against the surface as you move.
  let below = q + d.xy / max(abs(d.z), 0.25) * 0.32;
  let depth = noised(vec3f(below * 0.8 + 5.0, t * 0.16)).x * 0.5 + 0.5;
  let clear = smoothstep(16.0, 3.0, footprint); let crisp = smoothstep(5.0, 1.0, footprint);
  // Arcs run where the noise changes sign; finer ones crackle inside the hot areas.
  let arc = 1.0 - abs(noised(vec3f(q * 1.35, t * 0.30)).x);
  let spark = 1.0 - abs(noised(vec3f(q * 3.7 + 9.0, t * 0.62)).x);
  let vein = mix(0.20, pow(arc, 9.0), clear);
  let hair = mix(0.22, pow(spark, 8.0), crisp);
  // Close by: threads finer still, and dark scum torn along the flow.
  let near = smoothstep(1.3, 0.3, footprint);
  let thread = pow(1.0 - abs(noised(vec3f(q * 10.5 + 31.0, t * 0.9)).x), 7.0) * near;
  let scum = smoothstep(0.05, 0.55, noised(vec3f(q * vec2f(5.2, 6.1) + 51.0, t * 0.25)).x + 0.35 * thread) * crisp;
  let hot = smoothstep(0.35, 0.90, depth);
  let heat = (0.025 + 0.20 * hot * hot + vein * (0.22 + 0.62 * hot) + hair * (0.05 + 0.34 * hot) + thread * (0.02 + 0.10 * hot)) * (1.0 - 0.45 * scum * (1.0 - vein)) * swell(at);
  return vec3f(0.035, 0.50, 0.045) * heat + vec3f(0.16, 0.62, 0.09) * heat * heat + vec3f(0.42, 0.50, 0.22) * heat * heat * heat;
}

// ---- 2.5D tracing
fn cell_of(p: vec2f) -> vec2i { return vec2i(floor((p - F.grid_origin) / CELL)); }
fn cell_ok(c: vec2i) -> bool { return all(c >= vec2i(0)) && all(c < vec2i(F.grid_size)); }
fn cell_base(c: vec2i) -> u32 { return (u32(c.y) * F.grid_size.x + u32(c.x)) * 8u; }

// Where row 0 of a wall texture sits. part: 0 middle, 1 upper, 2 lower.
fn wall_top(part: u32, flags: u32, near: Sector, far_floor: f32, far_ceil: f32, h: f32) -> f32 {
  let peg_top = (flags & 8u) != 0u;
  let peg_bottom = (flags & 16u) != 0u;
  if (part == 1u) { return select(far_ceil + h, near.ceil, peg_top); }
  if (part == 2u) { return select(far_floor, near.ceil, peg_bottom); }
  return select(near.ceil, near.floor + h, peg_bottom);
}

// Nearest limb of a model. With `own`, the ray leaves that very model: limbs are slimmer so the
// surface does not shade itself, but an arm still shades the chest.
fn model_hit(i: u32, o: vec3f, d: vec3f, best: f32, own: bool) -> Hit {
  var h: Hit;
  h.kind = HIT_NONE;
  let s = sprites[i];
  let rel = s.pos.xy - o.xy;
  let flat = max(dot(d.xy, d.xy), 1e-8);
  let along = clamp(dot(rel, d.xy) / flat, 0.0, best);
  let miss = rel - d.xy * along;
  if (dot(miss, miss) > s.rect.x * s.rect.x) { return h; }
  let z = o.z + d.z * along - s.pos.z; let slack = abs(d.z) * inverseSqrt(flat) * s.rect.x + 1.0;
  if (z + slack < 0.0 || z - slack > s.rect.y) { return h; }
  let stretch = vec3f(1.0, 1.0, 1.2);
  let ro = o * stretch;
  let inv = inverseSqrt(dot(d * stretch, d * stretch));
  let rd = d * stretch * inv;
  var near = best / inv; var found = NO_SPRITE;
  let slim = select(1.0, 0.78, own);
  // Limbs come after the trunk and head; far from where the ray starts only those matter.
  let count = select(s.capsules.y, min(s.capsules.y, 4u), along * along * flat > 200.0 * 200.0);
  for (var k = s.capsules.x; k < s.capsules.x + count; k++) {
    let c = capsules[k];
    let r = c.radius * slim;
    let ba = c.b - c.a; let oa = ro - c.a;
    let baba = dot(ba, ba); let bard = dot(ba, rd); let baoa = dot(ba, oa);
    let rdoa = dot(rd, oa); let oaoa = dot(oa, oa);
    let a = max(baba - bard * bard, 1e-5);
    var b = baba * rdoa - baoa * bard;
    var q = b * b - a * (baba * oaoa - baoa * baoa - r * r * baba);
    if (q < 0.0) { continue; }
    var t = (-b - sqrt(q)) / a;
    let y = baoa + t * bard;
    if (y <= 0.0 || y >= baba) {
      let oc = select(ro - c.b, oa, y <= 0.0);
      b = dot(rd, oc);
      q = b * b - dot(oc, oc) + r * r;
      if (q < 0.0) { continue; }
      t = -b - sqrt(q);
    }
    if (t > 0.05 && t < near) { near = t; found = k; }
  }
  if (found == NO_SPRITE) { return h; }
  let c = capsules[found];
  let p = ro + rd * near; let ba = c.b - c.a;
  let axis = c.a + ba * clamp(dot(p - c.a, ba) / dot(ba, ba), 0.0, 1.0);
  h.t = near * inv; h.kind = HIT_SPRITE; h.sprite = i; h.color = vec4f(c.color, c.glow);
  h.normal = normalize((p - axis) * stretch);
  h.tangent = vec3f(1.0, 0.0, 0.0);
  return h;
}

fn sprite_hit(i: u32, o: vec3f, d: vec3f, best: f32, lod: f32, own: bool) -> Hit {
  if ((sprites[i].flags & SPR_MODEL) != 0u) { return model_hit(i, o, d, best, own); }
  var h: Hit;
  h.kind = HIT_NONE;
  let s = sprites[i];
  let len = length(d.xy);
  if (len < 1e-4) { return h; }
  let dir = d.xy / len;
  let rel = s.pos.xy - o.xy;
  let t = dot(rel, dir) / len;
  if (t <= 0.02 || t >= best) { return h; }
  let right = vec2f(dir.y, -dir.x); // screen-right as seen along the ray
  let x = -dot(rel, right) + s.rect.x;
  let y = s.pos.z + s.rect.y - (o.z + t * d.z);
  if (x < 0.0 || y < 0.0 || x >= s.rect.z || y >= s.rect.w) { return h; }
  var uv = vec2f(x, y) / s.rect.zw;
  if (s.flip > 0.5) { uv.x = 1.0 - uv.x; }
  if (textureSampleLevel(color_tex[s.tex], clamp_sampler, uv, lod).a < 0.5) { return h; }
  h.t = t; h.kind = HIT_SPRITE; h.tex = s.tex; h.uv = uv; h.sprite = i;
  h.normal = vec3f(-dir, 0.0); h.tangent = vec3f(right, 0.0);
  return h;
}

const PART_MIDDLE = 0u;
const PART_UPPER = 1u;
const PART_LOWER = 2u;
const PART_GRATE = 3u;
const PART_FLOOR = 4u;
const PART_CEIL = 5u;
const PART_SKY = 6u;

// Texture coordinates of a point on a wall, `along` from its left end.
fn wall_uv(part: u32, w: Wall, side: Side, ns: Sector, fs: Sector, along: f32, z: f32, size: vec2f) -> vec2f {
  var top = wall_top(part, w.flags, ns, fs.floor, fs.ceil, size.y);
  if (part == PART_GRATE) { top = select(w.high, w.low + size.y, (w.flags & 16u) != 0u); }
  return vec2f(along + side.offset.x, top + side.offset.y - z) / size;
}

// Nearest surface. `use_sprites` also tests billboards; `skip` is one to ignore.
fn trace(o: vec3f, d: vec3f, tmax: f32, use_sprites: bool, skip: u32, pixel: f32) -> Hit {
  var best = tmax;        // distance of the blocking line crossing
  var found = NO_SPRITE;  // that line, how it blocks, and whether it is met from its front
  var part = 0u; var front = false;
  var sprite_best = tmax;
  var c = cell_of(o.xy);
  let safe = select(d.xy, vec2f(1e-7), abs(d.xy) < vec2f(1e-7));
  let inv = 1.0 / safe;
  let step = vec2i(sign(safe));
  let delta = abs(inv) * CELL;
  var next = (F.grid_origin + (vec2f(c) + max(vec2f(step), vec2f(0.0))) * CELL - o.xy) * inv;
  for (var guard = 0; guard < 400; guard++) {
    if (!cell_ok(c)) { break; }
    let base = cell_base(c);
    let first = grid[base]; let last = first + (grid[base + 1u] & 0x7fffu);
    for (var k = first; k < last; k++) {
      let a = walls[k].a - o.xy; let b = walls[k].b - o.xy;
      // Same arithmetic for a shared vertex gives the same sign: no cracks at corners.
      if ((cross2(a, d.xy) < 0.0) == (cross2(b, d.xy) < 0.0)) { continue; }
      let e = b - a;
      let den = cross2(d.xy, e);
      let t = cross2(a, e) / den;
      if (t <= 0.0 || t >= best) { continue; }
      let z = o.z + t * d.z;
      let w = walls[k];
      if (z >= w.low && z <= w.high && (w.flags & WALL_GRATE) == 0u) { continue; }
      let ahead = den < 0.0;
      let near_i = select(w.sides >> 16u, w.sides & 0xffffu, ahead);
      if (near_i == 0xffffu) { continue; }
      let far_i = select(w.sides & 0xffffu, w.sides >> 16u, ahead);
      let sector = sides[near_i].sector;
      let floor = sectors[sector].floor; let ceil = sectors[sector].ceil;
      var how = PART_MIDDLE;
      if (z < floor) { how = PART_FLOOR; }
      else if (z > ceil) { how = PART_CEIL; }
      else if (far_i != 0xffffu) {
        if (z < w.low) { how = PART_LOWER; }
        else if (z > w.high) { how = select(PART_UPPER, PART_SKY, (w.flags & WALL_SKY) != 0u); }
        else {
          let side = sides[near_i];
          if (side.mid == 0u) { continue; }
          let size = tex_info[side.mid].size;
          let uv = wall_uv(PART_GRATE, w, side, sectors[sector], sectors[sector], distance(o.xy + t * d.xy, select(w.b, w.a, ahead)), z, size);
          if (uv.y < 0.0 || uv.y >= 1.0) { continue; }
          let lod = max(log2(max(t * pixel * tex_info[side.mid].scale, 1.0)), 0.0);
          if (textureSampleLevel(color_tex[side.mid], wrap_sampler, uv, min(lod, 3.0)).a < 0.5) { continue; }
          how = PART_GRATE;
        }
      }
      best = t; found = k; part = how; front = ahead;
    }
    if (use_sprites) {
      let sf = grid[base + 2u]; let sl = sf + grid[base + 3u];
      for (var k = sf; k < sl; k++) {
        let i = grid[k];
        if (i == skip && (sprites[i].flags & (SPR_MODEL | SPR_PLAYER)) != SPR_MODEL) { continue; }
        let h = sprite_hit(i, o, d, sprite_best, 1.0, i == skip);
        if (h.kind == HIT_SPRITE) {
          sprite_best = h.t;
          if (h.t < best) { sprite_found = h; }
        }
      }
    }
    let exit = min(next.x, next.y);
    if (exit > min(best, sprite_best) || exit > tmax) { break; }
    if (next.x < next.y) { c.x += step.x; next.x += delta.x; } else { c.y += step.y; next.y += delta.y; }
  }

  // Only now work out what the surface looks like there.
  var hit: Hit;
  hit.kind = HIT_NONE; hit.t = tmax; hit.sprite = NO_SPRITE;
  if (found != NO_SPRITE) {
    let w = walls[found];
    let side = sides[select(w.sides >> 16u, w.sides & 0xffffu, front)];
    let ns = sectors[side.sector];
    hit.sector = side.sector; hit.t = best;
    if (part == PART_SKY) { hit.kind = HIT_SKY; }
    else if (part >= PART_FLOOR) {
      let up = part == PART_FLOOR;
      hit.t = max((select(ns.ceil, ns.floor, up) - o.z) / d.z, 0.0);
      hit.kind = select(select(HIT_CEIL, HIT_FLOOR, up), HIT_SKY, (ns.sky & select(1u, 2u, up)) != 0u);
      hit.tex = select(ns.ceil_tex, ns.floor_tex, up);
      hit.normal = vec3f(0.0, 0.0, select(-1.0, 1.0, up)); hit.tangent = vec3f(1.0, 0.0, 0.0);
      let p = o.xy + hit.t * d.xy;
      hit.solid = hit.kind != HIT_SKY;
      hit.uv = vec2f(p.x, -p.y) / 64.0;
    } else {
      var fs = ns;
      if (part != PART_MIDDLE) { fs = sectors[sides[select(w.sides & 0xffffu, w.sides >> 16u, front)].sector]; }
      var tex = side.mid;
      if (part == PART_LOWER) { tex = select(side.bottom, fs.floor_tex, side.bottom == 0u); }
      if (part == PART_UPPER) { tex = select(side.top, fs.ceil_tex, side.top == 0u); }
      hit.kind = HIT_WALL; hit.solid = part != PART_GRATE; hit.tex = tex;
      hit.uv = wall_uv(part, w, side, ns, fs, distance(o.xy + best * d.xy, select(w.b, w.a, front)), o.z + best * d.z, tex_info[tex].size);
      let ed = normalize(w.b - w.a) * select(-1.0, 1.0, front);
      hit.normal = vec3f(ed.y, -ed.x, 0.0);
      hit.tangent = vec3f(ed, 0.0);
    }
  }
  if (sprite_best < hit.t && use_sprites) {
    let sector = hit.sector;
    hit = sprite_found;
    hit.sector = sector;
  }
  return hit;
}
var<private> sprite_found: Hit;
// Haze is too soft to show who stands in it, so its rays skip everything but the map.
var<private> map_only: bool = false;

// Is anything between the two points? Cheaper than trace(): order does not matter.
fn occluded(o: vec3f, target_pos: vec3f, skip_a: u32, skip_b: u32) -> bool {
  let d = target_pos - o;
  var c = cell_of(o.xy);
  let end = cell_of(target_pos.xy);
  let safe = select(d.xy, vec2f(1e-5), abs(d.xy) < vec2f(1e-5));
  let inv = 1.0 / safe;
  let step = vec2i(sign(safe));
  let delta = abs(inv) * CELL;
  var next = (F.grid_origin + (vec2f(c) + max(vec2f(step), vec2f(0.0))) * CELL - o.xy) * inv;
  for (var guard = 0; guard < 48; guard++) {
    if (!cell_ok(c)) { return false; }
    let base = cell_base(c);
    let first = grid[base]; let last = first + (grid[base + 1u] >> 16u);
    for (var k = first; k < last; k++) {
      let a = walls[k].a - o.xy; let b = walls[k].b - o.xy;
      if ((cross2(a, d.xy) < 0.0) == (cross2(b, d.xy) < 0.0)) { continue; }
      let e = b - a;
      let den = cross2(d.xy, e);
      let t = cross2(a, e) / den;
      if (t <= 0.0 || t >= 1.0) { continue; }
      let w = walls[k];
      let z = o.z + t * d.z;
      if (z < w.low || (z > w.high && (w.flags & WALL_SKY) == 0u)) { return true; }
      if ((w.flags & WALL_GRATE) != 0u) { // grates throw patterned shadows
        let side = sides[select(w.sides >> 16u, w.sides & 0xffffu, den < 0.0)];
        if (side.mid == 0u) { continue; }
        let size = tex_info[side.mid].size;
        let top = select(w.high, w.low + size.y, (w.flags & 16u) != 0u);
        let uv = vec2f(distance(o.xy + t * d.xy, select(w.b, w.a, den < 0.0)) + side.offset.x, top + side.offset.y - z) / size;
        if (uv.y >= 0.0 && uv.y < 1.0 && textureSampleLevel(color_tex[side.mid], wrap_sampler, uv, 1.0).a > 0.5) { return true; }
      }
    }
    let sf = grid[base + 2u]; let sl = sf + select(grid[base + 3u], 0u, map_only);
    for (var k = sf; k < sl; k++) {
      let i = grid[k];
      if (i == skip_a || (i == skip_b && (sprites[i].flags & (SPR_MODEL | SPR_PLAYER)) != SPR_MODEL)) { continue; }
      if (sprite_hit(i, o, d, 0.98, 1.0, i == skip_b).kind == HIT_SPRITE) { return true; }
    }
    if (all(c == end) || min(next.x, next.y) > 1.0) { return false; }
    if (next.x < next.y) { c.x += step.x; next.x += delta.x; } else { c.y += step.y; next.y += delta.y; }
  }
  return false;
}

// ---- sky
fn sky(d: vec3f, lod: f32) -> vec3f {
  let painted = textureDimensions(color_tex[F.sky_tex]);
  if (painted.x > painted.y * 4u) { // a landscape all the way round; see src/forge/sky.rs
    let high = degrees(atan2(d.z * 1.2, length(d.xy)));
    let v = select(0.3 + (40.0 - high) / 48.0 * 0.7, (90.0 - high) / 50.0 * 0.3, high > 40.0);
    let uv = vec2f(-atan2(d.y, d.x) / (2.0 * PI), clamp(v, 0.002, 0.998));
    return textureSampleLevel(color_tex[F.sky_tex], wrap_sampler, uv, lod + 0.35).rgb * 0.55;
  }
  // The original maps the sky as a cylinder, 256 texels per quarter turn.
  let size = tex_info[F.sky_tex].size;
  let u = -atan2(d.y, d.x) / (2.0 * PI) * 1024.0 / size.x;
  let elevation = d.z * 1.2 / max(length(d.xy), 1e-3);
  let v = (100.0 - elevation * 160.0) / size.y;
  var c = textureSampleLevel(color_tex[F.sky_tex], wrap_sampler, vec2f(u, clamp(v, 0.01, 0.99)), lod).rgb;
  // Above the painting, melt into its own top colour instead of smearing rows.
  let top = textureSampleLevel(color_tex[F.sky_tex], wrap_sampler, vec2f(u, 0.06), 5.0).rgb;
  return mix(c, top, smoothstep(0.12, 0.0, v)) * 0.55;
}

// ---- lighting
fn attenuate(l: Light, d2: f32) -> f32 {
  let x = d2 / (l.radius * l.radius);
  let w = max(1.0 - x * x, 0.0);
  return w * w / (1.0 + d2 / 2600.0);
}

// What reaches a point `to` away. Ceiling lamps shine downwards, so walls beside them do not burn out; pools shine up.
fn arriving(l: Light, to: vec3f, d2: f32) -> f32 {
  if (l.owner == OWNER_POOL || l.owner == OWNER_VAULT) {
    return attenuate(l, d2) * (0.3 + 0.7 * max(select(-to.z, to.z, l.owner == OWNER_VAULT) * inverseSqrt(d2), 0.0));
  }
  let down = select(1.0, 0.12 + 0.88 * max(to.z * inverseSqrt(d2), 0.0), l.owner == OWNER_FITTING || l.owner == OWNER_PANEL);
  return attenuate(l, d2) * down;
}

// Most rooms have no opening to the sky anywhere near; src/scene.rs marks the cells that might.
fn sun_near(p: vec3f) -> bool {
  let c = cell_of(p.xy);
  return cell_ok(c) && (grid[cell_base(c) + 1u] & 0x8000u) != 0u;
}
fn sun_visible(p: vec3f, skip: u32) -> bool {
  let d = normalize(F.sun_dir + (vec3f(rand(), rand(), rand()) - 0.5) * 0.035);
  return trace(p, d, 20000.0, true, skip, 0.0).kind == HIT_SKY;
}

// Waste is plasma wherever a level puts it: in pits, overhead, or down the side of a step.
fn is_plasma(h: Hit) -> bool { return h.kind != HIT_SPRITE && tex_info[h.tex].liquid > 1.5; }
fn plasma_spot(h: Hit, p: vec3f) -> vec2f { return select(p.xy, vec2f(dot(p, h.tangent), p.z), h.kind == HIT_WALL); }

// Typical brightness of the surface's own colour.
fn base_luma(h: Hit) -> f32 {
  if (h.kind == HIT_SPRITE && (sprites[h.sprite].flags & SPR_MODEL) != 0u) { return luma(h.color.rgb); }
  return luma(tex_info[h.tex].average);
}

// Light leaving a surface some secondary ray ran into.
fn radiance(h: Hit, o: vec3f, d: vec3f, lod: f32, with_lights: bool) -> vec3f {
  if (h.kind == HIT_NONE) { return vec3f(0.0); }
  if (h.kind == HIT_SKY) { return sky(d, 3.0); }
  let model = h.kind == HIT_SPRITE && (sprites[h.sprite].flags & SPR_MODEL) != 0u;
  var albedo = h.color.rgb; var glow = 0.0;
  if (!model) {
    albedo = textureSampleLevel(color_tex[h.tex], wrap_sampler, h.uv, lod).rgb;
    glow = split_material(tex_info[h.tex].metal, textureSampleLevel(surface_tex[h.tex], wrap_sampler, h.uv, lod).a).y * 2.0;
  }
  var light = vec3f(sector_light(h.sector));
  if (with_lights) {
    let p = o + d * h.t + h.normal * 0.5;
    // One source stands in for all of them, picked in proportion to what it would add here.
    var total = 0.0; var pick = NO_SPRITE; var add = vec3f(0.0); var u = rand();
    let sun = dot(h.normal, F.sun_dir);
    if ((sectors[h.sector].sky & 1u) != 0u && sun > 0.0) {
      let e = F.sun_color * sun;
      total = luma(e); add = e / max(total, 1e-6);
    }
    let c = cell_of(p.xy);
    if (cell_ok(c)) {
      let base = cell_base(c);
      let first = grid[base + 4u]; let last = first + min(grid[base + 5u], 24u);
      for (var k = first; k < last; k++) {
        let l = lights[grid[k]];
        let to = l.pos - p; let d2 = max(dot(to, to), 1.0); let nl = dot(to, h.normal);
        if (d2 > l.radius * l.radius || nl <= 0.0) { continue; }
        let e = l.color * (nl * inverseSqrt(d2)) * arriving(l, to, d2);
        let w = luma(e);
        total += w;
        let share = w / max(total, 1e-12);
        if (u < share) { pick = grid[k]; add = e / max(w, 1e-6); u /= share; } else { u = (u - share) / (1.0 - share); }
      }
    }
    if (total > 0.004) {
      var clear = false;
      if (pick == NO_SPRITE) { clear = sun_visible(p, h.sprite); }
      else { clear = !occluded(p, lights[pick].pos, lights[pick].owner, h.sprite); }
      if (clear) { light += add * total; }
    }
  }
  if (!model && is_plasma(h)) { // soft rays only ask how bright the pool is overall
    let p = o + d * h.t;
    emitted = PLASMA_GLOW * swell(plasma_spot(h, p));
    if (lod < 4.0) { emitted = plasma(plasma_spot(h, p), d, exp2(lod)); }
    return emitted;
  }
  var emit = glow * 8.0;
  if (!model && tex_info[h.tex].listed > 0.0) { emit *= lamp_level(h.sector); }
  if (model) { emit = h.color.w * 1.6; }
  else if (h.kind == HIT_SPRITE) {
    let f = sprites[h.sprite].flags;
    emit = select(0.0, emit, (f & SPR_GLOW) != 0u) + select(0.0, 2.5, (f & SPR_FULLBRIGHT) != 0u);
  }
  emitted = albedo * emit;
  return albedo * (light + emit);
}
var<private> emitted: vec3f; // the part of the last radiance() that the surface gives off by itself

// Sculpted models, skinned.
struct ModelV {
  @builtin(position) pos: vec4f,
  @location(0) world: vec3f,
  @location(1) normal: vec3f,
  @location(2) bind: vec3f,
  @location(3) color: vec4f,
  @location(4) material: vec4f,
  @location(5) now: vec3f,
  @location(6) before: vec3f,
  @location(7) @interpolate(flat) index: u32,
  @location(8) flesh: f32,
}
fn skin(first: u32, joints: vec4u, weights: vec4f) -> mat3x4f {
  var m = mat3x4f();
  for (var i = 0; i < 4; i++) {
    let b = (first + joints[i]) * 3u;
    m += mat3x4f(bones[b], bones[b + 1u], bones[b + 2u]) * weights[i];
  }
  return m;
}
@vertex fn model_vs(@builtin(instance_index) i: u32, @location(0) pos: vec3f, @location(1) normal: vec4f, @location(2) color: vec4f,
                    @location(3) material: vec4f, @location(4) joints: vec4u, @location(5) weights: vec4f) -> ModelV {
  let inst = instances[i];
  let m = skin(inst.bones, joints, weights);
  let p = vec4f(pos, 1.0) * m;
  var old = p;
  if (inst.prev != inst.bones) { old = vec4f(pos, 1.0) * skin(inst.prev, joints, weights); }
  let clip = F.view_proj * vec4f(p, 1.0);
  var o: ModelV;
  o.pos = vec4f(clip.xy + F.jitter * clip.w, clip.zw);
  o.world = p;
  o.normal = (vec4f(normal.xyz, 0.0) * m) * vec3f(1.0, 1.0, 1.44); // undoes the vertical squash for directions
  o.bind = pos;
  o.flesh = normal.w;
  o.color = color;
  o.material = material;
  o.now = clip.xyw;
  o.before = (F.prev_view_proj * vec4f(old, 1.0)).xyw;
  o.index = i;
  return o;
}
