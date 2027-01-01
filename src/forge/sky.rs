//! The sky of the first episode: steep wooded mountains standing in mist under heavy cloud, all the way round.
//!
//! The original paints a quarter of the horizon and shows it four times. This is a landscape, drawn column by
//! column from the nearest hill to the farthest.

use glam::{Vec2, Vec3, vec2, vec3};

use crate::assets::Material;

const W: usize = 8192;
const H: usize = 1024;
/// Where the picture changes scale: it is finer below this row, which shows `RISE` above the horizon.
const BREAK: f32 = 0.3;
const RISE: f32 = 40.0;
const FALL: f32 = -8.0;
/// Where the light comes from, as in `Game::frame`.
const SUN: Vec3 = vec3(0.42, 0.31, 0.62);

/// Elevation in radians of a row. The shader has the inverse (`sky` in common.wgsl).
fn elevation(row: f32) -> f32 {
    let v = row / H as f32;
    (if v < BREAK { 90.0 - v / BREAK * (90.0 - RISE) } else { RISE - (v - BREAK) / (1.0 - BREAK) * (RISE - FALL) }).to_radians()
}

fn row_of(elevation: f32) -> f32 {
    let e = elevation.to_degrees();
    (if e > RISE { (90.0 - e) / (90.0 - RISE) * BREAK } else { BREAK + (RISE - e) / (RISE - FALL) * (1.0 - BREAK) }) * H as f32
}

fn hash(x: i32, y: i32, z: i32) -> u32 {
    let mut h =
        x.cast_unsigned().wrapping_mul(0x8da6_b343) ^ y.cast_unsigned().wrapping_mul(0xd816_3841) ^ z.cast_unsigned().wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn unit(h: u32) -> f32 {
    (h & 0xff_ffff) as f32 / 16_777_216.0
}

/// Smooth noise, -1 to 1.
fn noise(p: Vec2, seed: i32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (x, y) = (cell.x as i32, cell.y as i32);
    let corner = |i: i32, j: i32| {
        let (s, c) = (unit(hash(x + i, y + j, seed)) * std::f32::consts::TAU).sin_cos();
        (f - vec2(i as f32, j as f32)).dot(vec2(c, s))
    };
    let (a, b) = (corner(0, 0) + (corner(1, 0) - corner(0, 0)) * u.x, corner(0, 1) + (corner(1, 1) - corner(0, 1)) * u.x);
    (a + (b - a) * u.y) * 1.5
}

fn fractal(mut p: Vec2, octaves: usize, seed: i32) -> f32 {
    let (mut sum, mut size) = (0.0, 0.5);
    for i in 0..octaves {
        sum += noise(p, seed + i as i32) * size;
        p = Vec2::from_angle(0.6).rotate(p) * 2.03;
        size *= 0.5;
    }
    sum
}

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Height of the land: a flat valley round the base, then blunt towers of rock that grow with distance.
fn land(p: Vec2, octaves: usize) -> f32 {
    const CELL: f32 = 2.6;
    let bent = p + vec2(fractal(p * 0.55, 3, 11), fractal(p * 0.55, 3, 17)) * 0.9;
    let at = (bent / CELL).floor();
    let (mut high, mut low) = (0.0f32, 0.0f32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (x, y) = (at.x as i32 + i, at.y as i32 + j);
            let r = |k: i32| unit(hash(x, y, 100 + k));
            let middle = vec2(x as f32 + 0.15 + 0.7 * r(0), y as f32 + 0.15 + 0.7 * r(1)) * CELL;
            let away = middle.length();
            let wide = CELL * (0.42 + 0.34 * r(2));
            let tall = (0.55 + 1.25 * r(3) * r(3)) * ramp(1.9, 4.2, away) * (1.0 + 0.055 * away);
            let d = (bent - middle).length() / wide;
            let tower = tall * (1.0 - ramp(0.25, 1.15, d)) * (1.0 - 0.18 * d * d).max(0.0);
            low = low.max(tower.min(high));
            high = high.max(tower);
        }
    }
    let base = high + 0.35 * low;
    let rough = fractal(p * 1.9, octaves, 31);
    let ridge = 1.0 - fractal(p * 1.1, octaves.min(5), 47).abs() * 2.2;
    base + (rough * 0.34 + (ridge - 0.5) * 0.17) * (0.12 + base.min(1.2) * 0.62) - 0.12
}

/// Cloud cover and its light in a direction above the horizon.
fn heaven(d: Vec3) -> Vec3 {
    let sun = SUN.normalize();
    let flat = vec2(d.x, d.y) / (d.z.max(0.0) + 0.16);
    let bend = vec2(fractal(flat * 0.7, 4, 61), fractal(flat * 0.7, 4, 71)) * 0.55;
    // Heaped cloud: rounded from below, so each octave is folded at zero.
    let (mut heaps, mut size, mut q) = (0.0, 0.55, flat * 0.62 + bend);
    for i in 0..7 {
        heaps += (1.0 - 2.2 * noise(q, 81 + i).abs()) * size;
        q = Vec2::from_angle(0.7).rotate(q) * 2.07 + vec2(3.1, 1.7);
        size *= 0.52;
    }
    let banks = fractal(flat * 0.33, 4, 95);
    let thick = (0.28 + heaps * 0.62 + banks * 0.9).clamp(0.0, 1.0);
    let toward = vec2(d.x, d.y).normalize_or_zero().dot(vec2(sun.x, sun.y).normalize()) * 0.5 + 0.5;
    let low = (-d.z.max(0.0) * 4.5).exp();
    let glow = toward.powi(6) * (0.25 + 0.75 * low) + d.dot(sun).max(0.0).powi(14) * 0.35;
    // Undersides are dark; edges and thin places let the light through.
    let lit = 0.045 + 0.30 * (1.0 - thick).powf(1.7) + 0.035 * heaps;
    let cloud = vec3(0.92, 0.97, 1.04) * lit.max(0.015);
    let haze = vec3(0.215, 0.225, 0.235);
    cloud.lerp(haze, low * 0.80) + vec3(0.30, 0.205, 0.125) * glow * (1.15 - 0.8 * thick)
}

/// Light from one point of the land.
fn ground(way: Vec2, h: f32, r: f32, mist: Vec3) -> Vec3 {
    let p = way * r;
    let e = 0.004 + 0.0012 * r;
    let detail = if r < 9.0 { 8 } else { 6 };
    let at = |q: Vec2| land(q, detail);
    let slope = vec2(at(p + vec2(e, 0.0)) - at(p - vec2(e, 0.0)), at(p + vec2(0.0, e)) - at(p - vec2(0.0, e))) / (2.0 * e);
    let normal = vec3(-slope.x, -slope.y, 1.0).normalize();
    // Hollows are darker than crests.
    let wide = 0.10;
    let around = [vec2(wide, 0.0), vec2(-wide, 0.0), vec2(0.0, wide), vec2(0.0, -wide)].iter().map(|o| land(p + *o, 4)).sum::<f32>() / 4.0;
    let open = (0.62 + (land(p, 4) - around) * 7.0).clamp(0.22, 1.0);
    let steep = 1.0 - normal.z;
    // Patterns follow the face of a cliff upwards, not only along the ground.
    let face = p + way * h * 1.4;
    let fine = (22.0 / r.max(1.0)).min(9.0);
    let crowns = fractal(face * 4.0 * fine, 4, 131);
    let woods = ramp(0.74, 0.44, steep + 0.42 * fractal(face * 2.6, 5, 121));
    let bands = fractal(vec2(h * 9.0 + 1.6 * fractal(face * 1.3, 4, 151), fractal(p * 0.5, 2, 161) * 2.0), 4, 141);
    let chips = fractal(face * 9.0, 5, 171);
    let rock = vec3(0.062, 0.059, 0.055) * (1.0 + 0.45 * bands + 0.9 * chips);
    let leaves = vec3(0.0145, 0.0200, 0.0105) * (1.0 + 2.0 * crowns);
    let colour = rock.lerp(leaves, woods).max(Vec3::splat(0.002));
    let sun = normal.dot(SUN.normalize()).max(0.0);
    let light = (vec3(0.80, 0.90, 1.0) * (0.35 + 0.65 * normal.z) + vec3(1.5, 1.2, 0.9) * sun) * open;
    // Air between, thickest in the valleys.
    let veil = 1.0 - (-(r - 1.5).max(0.0) * 0.060 - ramp(0.85, -0.1, h - 0.02 * r) * (r - 2.2).max(0.0) * 0.17).exp();
    (colour * light * 1.15).lerp(mist, veil.clamp(0.0, 1.0))
}

fn encode(c: Vec3) -> [u8; 4] {
    let b = |v: f32| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8;
    [b(c.x), b(c.y), b(c.z), 255]
}

/// One column, top to bottom.
fn column(x: usize) -> Vec<[u8; 4]> {
    let angle = -(x as f32 + 0.5) / W as f32 * std::f32::consts::TAU;
    let way = Vec2::from_angle(angle);
    let toward = |e: f32| (way * e.cos()).extend(e.sin());
    let mist = heaven(toward(0.02));
    let mut out: Vec<Option<Vec3>> = vec![None; H];
    // March outwards; whatever stands higher in view than all before it is visible.
    let (mut covered, mut r, mut last) = (H as f32, 0.9f32, (0.9f32, -0.3f32));
    while r < 46.0 && covered > 1.0 {
        let h = land(way * r, 6);
        const EYE: f32 = 0.10;
        let row = row_of(((h - EYE) / r).atan());
        if row < covered {
            let last_row = row_of(((last.1 - EYE) / last.0).atan()).max(covered);
            let rows = (row.ceil().max(0.0) as usize)..(covered.ceil() as usize).min(H);
            for (y, pixel) in out.iter_mut().enumerate().take(rows.end).skip(rows.start) {
                let t = ((last_row - y as f32) / (last_row - row).max(1e-3)).clamp(0.0, 1.0);
                let (hit, high) = (last.0 + (r - last.0) * t, last.1 + (h - last.1) * t);
                *pixel = Some(ground(way, high, hit, mist));
            }
            covered = row;
        }
        last = (r, h);
        r *= 1.0042;
    }
    let grain = |y: usize| (unit(hash(x as i32, y as i32, 7)) - 0.5) * 0.004;
    out.iter().enumerate().map(|(y, c)| encode(c.unwrap_or_else(|| heaven(toward(elevation(y as f32 + 0.5)))) + Vec3::splat(grain(y)))).collect()
}

pub fn panorama() -> Material {
    let workers = std::thread::available_parallelism().map_or(4, usize::from);
    let share = W.div_ceil(workers);
    let columns: Vec<Vec<[u8; 4]>> = std::thread::scope(|scope| {
        let parts: Vec<_> =
            (0..workers).map(|i| scope.spawn(move || (i * share..((i + 1) * share).min(W)).map(column).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
    });
    let mut color = Vec::with_capacity(W * H * 4);
    for y in 0..H {
        color.extend(columns.iter().flat_map(|c| c[y]));
    }
    Material { w: W as u32, h: H as u32, metal: 0.0, liquid: false, color, surface: [128, 128, 255, 0].repeat(W * H) }
}
