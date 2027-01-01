//! The floor of the last level: a horned face in polished green marble under an inlaid star, on four tiles.

use super::episode::STONE;
use super::field::{Field, dim, smooth};
use super::slab::{Slab, WEAR, Wear};

type Point = [f32; 2];

const SIZE: f32 = 128.0;
/// Corners of the star, in the order a pen would draw it.
const STAR: [Point; 5] = [[1.5, 2.0], [126.5, 83.5], [1.5, 83.5], [126.5, 2.0], [64.0, 127.0]];

fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// Distance from the middle of an ellipse, 1 at its edge. `turn` lowers its outer end.
fn oval(u: f32, y: f32, [cx, cy]: Point, [rx, ry]: Point, turn: f32) -> f32 {
    let (s, c) = turn.sin_cos();
    let (dx, dy) = (u - cx, y - cy);
    ((dx * c + dy * s) / rx).hypot((dy * c - dx * s) / ry)
}

fn dome(u: f32, y: f32, at: Point, size: Point, turn: f32, high: f32) -> f32 {
    high * (1.0 - oval(u, y, at, size, turn).powi(2)).max(0.0).sqrt()
}

/// A horn: round in section, tapering along its points and ringed.
fn horn(u: f32, y: f32, points: &[Point], [thick, tip]: [f32; 2], rings: f32) -> f32 {
    let parts = points.len() as f32 - 1.0;
    points.windows(2).enumerate().fold(0.0, |best: f32, (i, ab)| {
        let (dx, dy) = (ab[1][0] - ab[0][0], ab[1][1] - ab[0][1]);
        let t = (((u - ab[0][0]) * dx + (y - ab[0][1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let along = (i as f32 + t) / parts;
        let r = thick + (tip - thick) * along;
        let d = (u - ab[0][0] - t * dx).hypot(y - ab[0][1] - t * dy) / r;
        let ring = 1.0 - 0.13 * (along * rings * std::f32::consts::TAU).sin().abs().powi(6);
        best.max((1.0 - d * d).max(0.0).sqrt() * r.min(3.4) * 0.72 * ring)
    })
}

/// Height of the relief over the slab. `u` is the distance from the middle line.
fn relief(u: f32, y: f32) -> f32 {
    let mut z = dome(u, y, [0.0, 36.0], [29.0, 29.0], 0.0, 1.5);
    let mut add = |high: f32, k: f32| z = smax(z, high, k);
    add(horn(u, y, &[[20.0, 27.0], [31.0, 27.0], [42.0, 21.0], [52.0, 12.0], [59.0, 4.0]], [8.0, 1.2], 6.0), 0.22);
    add(dome(u, y, [33.0, 42.0], [14.0, 5.0], -0.75, 1.5), 0.17); // ears
    add(dome(u, y, [0.0, 34.0], [5.5, 21.0], 0.0, 2.0), 0.44);
    add(dome(u, y, [11.0, 31.0], [5.0, 15.0], 0.2, 1.8), 0.39);
    add(dome(u, y, [16.0, 53.0], [17.0, 5.6], -0.42, 2.9), 0.33); // brow
    add(dome(u, y, [0.0, 58.0], [6.5, 12.0], 0.0, 2.7), 0.44);
    add(dome(u, y, [24.0, 71.0], [8.5, 12.0], 0.35, 2.2), 0.44); // cheeks
    add(dome(u, y, [0.0, 76.0], [10.0, 17.0], 0.0, 2.9), 0.44); // snout
    add(dome(u, y, [6.5, 86.0], [6.5, 5.5], -0.2, 3.2), 0.28);
    add(dome(u, y, [0.0, 101.0], [23.0, 14.0], 0.0, 2.1), 0.44); // muzzle
    add(dome(u, y, [25.0, 93.0], [4.5, 18.0], 0.2, 2.1), 0.28);
    add(dome(u, y, [0.0, 117.0], [9.0, 7.0], 0.0, 2.3), 0.33); // chin
    add(dome(u, y, [14.0, 113.0], [3.0, 9.0], -0.4, 1.6), 0.22);
    // Folds fan out from the corner of the eye, and run down the snout.
    let (fx, fy) = (u - 20.0, y - 60.0);
    let fan = (fy.atan2(fx) * 9.0).sin().abs().powi(8) * smoothstep(7.0, 11.0, fx.hypot(fy)) * smoothstep(25.0, 14.0, fx.hypot(fy));
    let pleats = (y * 0.95).sin().abs().powi(6) * smoothstep(10.0, 4.0, u) * smoothstep(58.0, 64.0, y) * smoothstep(82.0, 76.0, y);
    z - 0.42 * fan * z.min(1.0) - 0.35 * pleats
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn cut(d: f32) -> f32 {
    smoothstep(1.0, 0.72, d)
}

fn eye(u: f32, y: f32) -> f32 {
    oval(u, y, [17.0, 60.5], [8.5, 3.7], -0.36)
}

fn mouth(u: f32, y: f32) -> f32 {
    let smile = y + u * u * 0.014;
    oval(u, smile, [0.0, 104.0], [20.5, 7.2], 0.0)
}

/// Two rows of fangs that close into each other, the outer ones long.
fn teeth(u: f32, y: f32) -> f32 {
    const WIDE: f32 = 4.6;
    let smile = y + u * u * 0.014;
    let fang = |middle: f32, root: f32, down: f32, long: f32| {
        let along = (smile - root) * down / long;
        let half = WIDE * 0.5 * (1.0 - along.max(0.0)).max(0.0).powf(0.7);
        if along < -0.3 || half < 0.05 { 0.0 } else { (1.0 - ((u - middle) / half).powi(2)).max(0.0).sqrt() * (1.0 - 0.35 * along) }
    };
    let (k, j) = ((u / WIDE).round(), (u / WIDE).floor());
    let upper = fang(k * WIDE, 97.6, 1.0, if k > 2.5 && k < 3.5 { 12.5 } else { 6.2 - 0.3 * k });
    let lower = fang((j + 0.5) * WIDE, 110.6, -1.0, if j > 1.5 && j < 2.5 { 9.5 } else { 5.6 });
    upper.max(lower * 0.92)
}

fn segment([ax, ay]: Point, [bx, by]: Point, x: f32, y: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - ax - t * dx).hypot(y - ay - t * dy)
}

/// One of the four tiles, `right` and `low` being 0 or 1.
pub fn tile(s: &mut Slab, right: f32, low: f32) {
    let over = |f: &dyn Fn(f32, f32) -> f32| s.x.zip(&s.y, |x, y| f(x + right * 64.0, y + low * 64.0));
    let half = |f: fn(f32, f32) -> f32| over(&|x, y| f((x - SIZE / 2.0).abs(), y));
    let high = half(relief);
    let (socket, lips) = (half(|u, y| cut(eye(u, y))), half(|u, y| cut(mouth(u, y))));
    let nostril = half(|u, y| cut(oval(u, y, [5.6, 86.5], [1.7, 3.9], 0.75)));
    let pupil = half(|u, y| smoothstep(1.0, 0.5, oval(u, y, [16.0, 61.0], [4.2, 1.15], -0.36)));
    let teeth = half(teeth) * &lips;
    let line = over(&|x, y| {
        let star = (0..5).map(|i| segment(STAR[i], STAR[(i + 1) % 5], x, y)).fold(f32::MAX, f32::min);
        star.min(((x - 64.0).hypot(y - 64.0) - 52.0).abs())
    });
    let edge = s.x.min(&s.y).min((64.0 - &s.x).min(64.0 - &s.y));

    s.z += -3.7 + 1.12 * &high + 0.05 * s.noise(20.0, 2.0) + 0.012 * s.noise(0.8, 0.7);
    s.z = &s.z * (1.0 - &lips) - 3.9 * &lips;
    s.z = s.z.max((-3.9 + 2.7 * &teeth).or(teeth.gt(0.02), &s.z));
    s.z -= 1.9 * &socket + 1.9 * &nostril;
    s.z += 0.8 * &pupil;
    // The star is let into the stone wherever the face leaves room, and only scored across the face.
    let free = smooth(1.3, 0.5, &high);
    let groove = smooth(1.35, 1.05, &line);
    s.z -= &groove * (0.14 + 0.36 * &free) * (1.0 - &lips);
    s.z -= 1.2 * smooth(0.5, 0.15, &edge);

    // Marble: veins folded into a cloudy ground.
    let green = [0.150, 0.172, 0.112];
    s.fill(green);
    let (fold, cloud) = (s.noise(22.0, 1.7), s.noise(26.0, 1.5));
    let vein = |s: &Slab, size: f32, wide: f32| smooth(wide, 0.0, (s.noise(size, 1.7) + 0.35 * &fold).abs());
    let (pale, dark) = (vein(s, 24.0, 0.05), vein(s, 15.0, 0.11));
    s.tint(0.30 * &cloud + 0.10 * s.noise(3.0, 1.2));
    s.hue(0.55 * dark, [0.035, 0.045, 0.028]);
    s.hue(0.50 * pale, [0.36, 0.38, 0.29]);
    s.rough = 0.24 + 0.05 * s.noise(5.0, 1.2);
    s.hue(0.35 * smooth(0.4, 2.2, &high), [0.27, 0.285, 0.20]);
    // Every crease of the carving has filled with dirt.
    let creases = (1.5 * s.hollows(0.7) + 1.3 * s.hollows(2.2) + 0.9 * s.hollows(5.0)).clip(0.0, 1.0);
    s.stain(0.94 * creases, [0.012, 0.015, 0.009], 0.75);
    s.hue(0.5 * s.ridges(1.6), [0.33, 0.345, 0.25]);
    s.weather(Wear { chips: 0.15, rust: 0.0, grime: 0.5, scratches: 50.0, ..WEAR });
    s.stain((&lips + &nostril).clip(0.0, 1.0) * 0.92, [0.012, 0.010, 0.008], 0.6);
    s.stain(smooth(0.05, 0.3, &teeth), [0.255, 0.235, 0.165], 0.35);
    s.hue(smooth(0.35, 0.1, &teeth) * teeth.gt(0.02), dim(STONE, 0.1));
    s.stain(0.9 * &socket, [0.015, 0.008, 0.006], 0.5);
    // Inlay and eyes smoulder.
    let red = [0.27, 0.010, 0.007];
    let breathing = (0.75 + 0.25 * s.noise(9.0, 1.3)).clip(0.3, 1.0);
    let inlay = groove * (1.0 - &lips) * (1.0 - &teeth.gt(0.02)) * (1.0 - &socket);
    s.mix(&inlay * (0.45 + 0.55 * &free), red, 0.3, 0.0);
    s.shine(0.10 * &inlay * &free * &breathing);
    s.mix(&pupil, [1.0, 0.10, 0.03], 0.3, 0.0);
    s.shine(0.45 * &pupil);
    s.stain(0.9 * smooth(0.45, 0.2, Field::min(&edge, 9.0)), [0.02, 0.022, 0.016], 0.9);
}
