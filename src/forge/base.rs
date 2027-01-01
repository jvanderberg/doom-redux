//! Recipes for the surfaces that cover most of the first level, and the parts other recipes borrow.

use super::field::{Field, Rgb, dim, shaded, smooth};
use super::slab::{Rect, Slab, WEAR, Wear};

pub const GREY: Rgb = [0.45, 0.45, 0.44];
pub const TAN: Rgb = [0.45, 0.315, 0.21];
pub const BROWN: Rgb = [0.40, 0.315, 0.245];
pub const GREEN: Rgb = [0.35, 0.385, 0.285];
pub const PALE_GREY: Rgb = [0.45, 0.46, 0.44];

pub const WHITE: Rgb = [1.0, 0.93, 0.82];
pub const WARM: Rgb = [1.0, 0.68, 0.42];
pub const RED: Rgb = [1.0, 0.10, 0.06];
pub const FOUR: [[f32; 2]; 4] = [[16.0, 16.0], [48.0, 16.0], [16.0, 48.0], [48.0, 48.0]];
pub const LUGS: [f32; 8] = [10.0, 24.0, 42.0, 56.0, 75.0, 88.0, 106.0, 120.0];

/// Numbers from `a` up to but not including `b`.
pub fn steps(a: f32, b: f32, step: f32) -> impl Iterator<Item = f32> + Clone {
    let n = ((f64::from(b) - f64::from(a)) / f64::from(step)).ceil().max(0.0) as usize;
    (0..n).map(move |i| a + i as f32 * step)
}

/// A rectangle grown by `by` on every side.
pub fn grown([x0, y0, x1, y1]: Rect, by: f32) -> Rect {
    [x0 - by, y0 - by, x1 + by, y1 + by]
}

/// Distance from an upright line, the short way round the tile.
pub fn from_column(s: &Slab, x: f32) -> Field {
    ((&s.x - x + s.w / 2.0) % s.w - s.w / 2.0).abs()
}
pub fn from_row(s: &Slab, y: f32) -> Field {
    ((&s.y - y + s.h / 2.0) % s.h - s.h / 2.0).abs()
}

/// Pressed steel panels, 32 wide, in two uneven courses with plain bands between.
pub fn cladding(s: &mut Slab, paint: Rgb, accent: Option<Rgb>) {
    s.z -= 2.3;
    for x in steps(0.0, s.w, 32.0) {
        for (y0, y1, r) in [(0.9, 11.2, 1.8), (13.2, 42.8, 2.2), (56.7, 66.6, 1.8), (68.6, 109.8, 2.2)] {
            s.pillow(s.rect([x + 0.9, y0, x + 31.1, y1], r), -0.3, 1.9, 0.4);
            if y1 - y0 > 12.0 {
                // A shallow pressed field keeps the sheet from looking like a pillow.
                s.sink(s.rect([x + 5.2, y0 + 3.6, x + 26.8, y1 - 3.6], 1.6), -0.95, 0.9);
            }
        }
    }
    for (y0, y1) in [(44.6, 54.8), (111.6, 126.9)] {
        s.raise((y0 - &s.y).max(&s.y - y1), -0.9, 0.7);
        for x in steps(0.0, s.w, 32.0) {
            s.z = s.z.min(-0.9 - 1.3 * smooth(0.55, 0.3, from_column(s, x)));
        }
    }
    s.z += 0.05 * s.noise(16.0, 2.4);
    for x in steps(0.0, s.w, 32.0) {
        for y in [49.5, 119.3] {
            for dx in [4.5, 27.5] {
                s.bolt(x + dx, y, 1.0, 0.6);
            }
        }
        for y in [17.8, 38.4, 72.8, 105.2] {
            for dx in [3.6, 28.4] {
                s.bolt(x + dx, y, 0.62, 0.3);
            }
        }
    }
    s.fill(paint);
    if let Some(accent) = accent {
        // The outer columns are stained.
        let side = smooth(14.0, 56.0, (&s.x - s.w / 2.0).abs() + 7.0 * s.grain(18.0, 1.8, 1.0, 0.25));
        s.hue(side * 0.85, accent);
    }
    s.tint(0.035 * s.noise(22.0, 1.8) + 0.05 * s.grain(2.5, 1.2, 1.0, 0.06) + 0.02 * s.noise(0.5, 0.4));
    s.rough = s.even(0.5);
    // The frame behind the panels is unpainted.
    s.mix(smooth(-1.7, -2.2, &s.z), [0.25, 0.25, 0.25], 0.5, 0.6);
    s.weather(Wear { chips: 0.9, rust: 0.6, grime: 0.75, ..WEAR });
}

/// Ribbed iron sheets hung from hooks and lapped at two flanges.
pub fn corrugated(s: &mut Slab) {
    let fold = ((&s.x + 0.12 * s.grain(40.0, 2.0, 1.0, 0.2)) % 8.0 - 4.0).abs(); // folded flat, not rolled
    s.z += -2.1 + 1.0 * ((fold - 1.3) / 0.9).clip(0.0, 1.0) + 0.05 * s.noise(10.0, 2.0);
    for (y, lip) in [(16.5, 1.3), (73.5, 1.3)] {
        let d = (&s.y - y).abs();
        s.z = s.z.max(-0.55 - 0.3 * smooth(1.2, 2.6, &d)).or(d.lt(2.6), &s.z);
        let under = (&s.y - y).gt(2.6) * (&s.y - y).lt(2.6 + lip);
        s.z = s.z.min(-3.0).or(under, &s.z);
        for x in steps(4.0, s.w, 8.0) {
            s.bolt(x, y, 0.95, 0.55);
        }
    }
    for x in [8.5, 20.5, 33.5, 46.0, 58.0, 82.0, 97.0, 109.0, 121.5] {
        s.raise(s.rect([x - 1.9, 2.0, x + 1.9, 13.4], 0.3), 0.0, 0.5);
    }
    s.fill([0.43, 0.345, 0.255]);
    let right = smooth(56.0, 72.0, &s.x + 6.0 * s.grain(16.0, 1.8, 1.0, 0.2)) * smooth(127.5, 122.0, &s.x);
    s.hue(&right * 0.85, [0.47, 0.285, 0.15]);
    let green = smooth(0.75, 1.4, s.grain(7.0, 1.4, 1.0, 0.07)) * right;
    s.stain(green * 0.8, [0.30, 0.37, 0.27], 0.7);
    let pits = smooth(2.0, 2.7, s.noise(1.3, 0.9));
    s.z -= 0.16 * &pits;
    s.stain(0.4 * pits, [0.16, 0.105, 0.07], 0.9);
    s.tint(0.05 * s.grain(3.0, 1.2, 1.0, 0.05) + 0.04 * s.noise(20.0, 1.8));
    s.rough = s.even(0.62);
    s.weather(Wear { chips: 0.35, rust: 0.8, grime: 0.6, runs: 22.0, ..WEAR });
}

/// Colour of moss, uneven from tuft to tuft.
pub fn mossy(s: &Slab, rgb: Rgb) -> super::field::Paint {
    shaded(rgb, (1.0 + 0.28 * s.noise(1.1, 0.9)).clip(0.4, 1.9))
}

/// Heavy plate eaten by rust, with a row of bracket lugs over a flange.
pub fn corroded(s: &mut Slab, lugs: &[f32], top: f32, moss: f32, rust: f32) {
    let eaten = s.grain(26.0, 1.7, 1.0, 0.45);
    s.z += -1.7 + 0.14 * &eaten + 0.03 * s.noise(3.0, 1.5);
    if !lugs.is_empty() {
        s.z = (&s.z - 0.7).or(s.y.lt(33.0), &s.z);
        let d = (&s.y - 33.6).abs();
        s.z = s.z.max(-0.5 - 0.5 * smooth(0.9, 1.7, &d)).or(d.lt(1.7), &s.z);
        for &x in lugs {
            let slope = ((&s.y - 9.0) / 14.0).clip(0.0, 1.0);
            let shape = s.rect([x - 3.4, 8.6, x + 3.4, 23.2], 0.7);
            let lifted = &s.z + (-1.9 + 1.9 * slope - &s.z) * smooth(0.0, -0.6, &shape);
            s.z = s.z.max(lifted).or(shape.lt(0.0), &s.z);
            s.bolt(x, 28.2, 0.9, 0.5);
        }
    }
    for x in steps(0.0, s.w, 32.0) {
        // Welded upright joints.
        let d = from_column(s, x);
        let bead = -1.25 + 0.14 * (&s.y * 5.2).sin() + 0.1 * s.noise(2.0, 1.0);
        let on = s.y.gt(top) * d.lt(1.0);
        s.z = s.z.max(bead - 0.9 * d.squared()).or(on, &s.z);
    }
    for y in steps(top + 9.0, s.h, 15.0) {
        for x in steps(0.0, s.w, 32.0) {
            s.bolt(x + 4.2, y, 0.75, 0.45);
            s.bolt(x + 27.8, y, 0.75, 0.45);
        }
    }
    s.fill([0.20, 0.20, 0.205]);
    (s.rough, s.metal) = (s.even(0.5), s.even(0.75));
    s.tint(0.07 * s.grain(2.2, 1.2, 1.0, 0.07) + 0.06 * s.noise(24.0, 1.8));
    let flow = 0.55 * s.grain(6.0, 1.3, 1.0, 0.1) + 0.45 * eaten + 0.25 * s.noise(1.1, 0.8);
    let crust = smooth(0.35 - rust, 0.95 - rust, flow);
    s.z += 0.07 * &crust * (1.0 + 0.35 * s.noise(0.8, 1.1));
    s.mix(crust * 0.95, s.rusty(0.78), 0.92, 0.0);
    if moss > 0.0 {
        let grow = smooth(0.9 - moss, 1.5 - moss, 0.8 * s.grain(9.0, 1.4, 1.0, 0.12) + 0.3 * s.noise(1.0, 0.8));
        s.z += 0.1 * &grow * (1.0 + 0.4 * s.noise(0.5, 0.7));
        s.mix(grow * 0.9, mossy(s, [0.115, 0.15, 0.07]), 0.8, 0.0);
    }
    s.weather(Wear { chips: 0.2, rust: 0.6, runs: 24.0, scratches: 60.0, ..WEAR });
}

pub struct Hexes {
    pub base: Rgb,
    pub centre: Rgb,
    pub stain: f32,
    pub metal: f32,
    pub zoom: f32,
}

/// Six-sided slabs with deep joints, polished where boots pass.
pub fn hexes(s: &mut Slab, Hexes { base, centre, stain, metal, zoom }: Hexes) {
    (s.x, s.y) = (&s.x * zoom, &s.y * zoom);
    let near = [(8.0, 0.0), (8.0, 32.0), (40.0, 16.0), (40.0, 48.0)].map(|(a, b)| ((&s.x - a + 32.0) % 64.0 - 32.0, (&s.y - b + 32.0) % 64.0 - 32.0));
    let mut own = vec![0; s.x.v.len()];
    let (mut ox, mut oy, mut edge) = (s.even(0.0), s.even(0.0), s.even(99.0));
    for (i, own) in own.iter_mut().enumerate() {
        let reach = |k: usize| near[k].0.v[i].hypot(near[k].1.v[i]);
        *own = (1..4).fold(0, |best, k| if reach(k) < reach(best) { k } else { best });
        let (x, y) = (near[*own].0.v[i], near[*own].1.v[i]);
        for (dx, dy) in [(0.0f32, 32.0f32), (0.0, -32.0), (32.0, 16.0), (32.0, -16.0), (-32.0, 16.0), (-32.0, -16.0)] {
            let reach = dx.hypot(dy);
            edge.v[i] = edge.v[i].min(reach / 2.0 - (x * dx + y * dy) / reach);
        }
        (ox.v[i], oy.v[i]) = (x, y);
    }
    let edge = edge + 0.10 * s.noise(3.0, 1.4);
    let tilt = [0; 4].map(|_| [0; 2].map(|_| s.uniform(-0.012, 0.012)));
    s.z -= 3.4;
    s.raise(0.75 - &edge, -0.35, 1.5);
    for (i, &own) in own.iter().enumerate() {
        if edge.v[i] > 0.75 {
            s.z.v[i] += tilt[own][0] * ox.v[i] + tilt[own][1] * oy.v[i];
        }
    }
    s.z += 0.035 * s.noise(7.0, 1.7);
    let pits = smooth(1.9, 2.6, s.noise(1.6, 0.9)) * edge.gt(1.0);
    s.z -= 0.28 * &pits;
    let knocks = smooth(1.2, 2.2, s.noise(4.0, 1.2)) * smooth(3.2, 1.0, &edge);
    s.z -= 0.7 * &knocks * edge.gt(0.6);
    s.fill(base);
    let tone = [0; 4].map(|_| s.uniform(-0.13, 0.13));
    let tone = Field { v: own.iter().map(|&k| tone[k]).collect(), ..edge };
    s.tint(tone + 0.10 * s.noise(9.0, 1.5) + 0.05 * s.noise(0.8, 0.7));
    let worn = smooth(16.0, 1.0, ox.hypot(&oy) + 1.5 * s.noise(13.0, 2.0));
    (s.rough, s.metal) = (s.even(0.66), s.even(metal));
    s.stain(worn * 0.8, centre, 0.28);
    let scuffs = s.lines(150, (1.0, 7.0), (0.0, 360.0));
    s.stain(&scuffs * 0.28, dim(centre, 1.25), 0.5);
    s.z -= 0.03 * scuffs;
    if stain > 0.0 {
        let spill = smooth(0.9 - stain, 1.25 - stain, s.noise(20.0, 1.9) + 0.25 * s.noise(1.5, 0.9));
        s.z += 0.06 * &spill * s.noise(0.8, 0.8);
        s.mix(spill * 0.9, s.rusty(0.95), 0.9, 0.0);
    }
    s.mix(smooth(1.5, 0.5, &edge), [0.05, 0.043, 0.036], 0.95, 0.0);
    s.stain(0.5 * knocks + 0.5 * pits, dim(base, 0.55), 0.9);
    s.mix(0.35 * smooth(0.6, 1.9, s.noise(16.0, 1.6)), [0.09, 0.08, 0.068], 0.85, 0.0);
}

/// Cast ceiling slabs with shutter joints, tie holes, pores and hairline cracks.
pub fn concrete(s: &mut Slab) {
    let joint = (&s.x - 17.3).abs().min((&s.x - 49.3).abs());
    let middle = s.x.gt(17.3) * s.x.lt(49.3);
    let joint = joint.min(from_row(s, 58.0).or(middle, from_row(s, 11.0)));
    s.z += -0.5 + 0.04 * s.noise(18.0, 2.1) + 0.025 * s.noise(1.2, 0.9);
    s.z -= 2.2 * smooth(0.85, 0.45, &joint + 0.1 * s.noise(3.0, 1.2));
    let pores = smooth(2.3, 2.9, s.noise(1.1, 0.8));
    s.z -= 0.35 * &pores;
    let crack = smooth(0.030, 0.0, s.noise(34.0, 1.75).abs()) * smooth(0.2, 1.0, s.noise(40.0, 2.0));
    s.z -= 0.5 * &crack;
    s.fill([0.245, 0.243, 0.235]);
    s.tint(0.12 * s.noise(24.0, 1.7) + 0.05 * s.noise(1.0, 0.6));
    s.rough = s.even(0.88);
    for (x, y) in [(23.0, 6.0), (43.5, 6.0), (23.0, 50.0), (43.5, 50.0), (8.0, 20.0), (57.0, 20.0), (8.0, 62.0), (57.0, 62.0)] {
        s.sink(s.disc(x, y, 1.15), -1.5, 0.25);
    }
    let stain = s.drip(&(smooth(0.9, 0.4, joint) * smooth(0.4, 1.4, s.noise(6.0, 1.2))), 7.0);
    s.stain(0.45 * stain + 0.35 * smooth(0.6, 2.0, s.noise(28.0, 1.9)), [0.12, 0.105, 0.085], 0.8);
    s.stain(0.9 * crack + 0.6 * pores, [0.07, 0.065, 0.06], 0.95);
}

/// Rusty deck plate, optionally with raised lozenges for grip.
pub fn plate(s: &mut Slab, rust: f32, tread: bool) {
    const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
    s.z += -0.9 + 0.05 * s.noise(18.0, 2.0);
    if tread {
        for (flip, off) in [(1.0, 0.0), (-1.0, 4.0)] {
            let (u, v) = ((&s.x + off + 4.0) % 8.0 - 4.0, (&s.y + off * flip + 4.0) % 8.0 - 4.0);
            let along = (&u + flip * &v) * HALF;
            let aside = (v - flip * u) * HALF;
            s.z += 0.5 * smooth(1.0, 0.35, (along / 2.6).hypot(aside / 0.95));
        }
    }
    let seam = ((&s.x + 32.0) % 64.0 - 32.0).abs().min(((&s.y + 32.0) % 64.0 - 32.0).abs());
    s.z -= 1.9 * smooth(0.5, 0.25, seam);
    for x in [4.0, 20.0, 44.0, 60.0] {
        for y in [4.0, 60.0] {
            s.bolt(x, y, 0.95, 0.4);
            s.bolt(y, x, 0.95, 0.4);
        }
    }
    s.fill([0.215, 0.20, 0.185]);
    (s.metal, s.rough) = (s.even(0.7), s.even(0.5));
    s.tint(0.10 * s.noise(20.0, 1.7) + 0.05 * s.noise(1.0, 0.7));
    let crust = smooth(0.4 - rust, 1.0 - rust, 0.8 * s.noise(18.0, 1.6) + 0.35 * s.noise(1.6, 0.9));
    s.z += 0.07 * &crust * s.noise(0.7, 0.8);
    s.mix(crust * 0.94, s.rusty(0.8), 0.92, 0.0);
    s.weather(Wear { chips: 0.3, rust: 0.6, scratches: 200.0, ..WEAR });
}

pub fn dark_plate(s: &mut Slab) {
    plate(s, -0.5, false);
}

/// Small ceramic tiles.
pub fn tiles(s: &mut Slab) {
    let across = (s.w / 8.0) as usize;
    let n = across * (s.h / 8.0) as usize;
    let cell: Vec<usize> = s.x.v.iter().zip(&s.y.v).map(|(x, y)| ((y / 8.0) as usize * across + (x / 8.0) as usize) % n).collect();
    let (u, v) = (&s.x % 8.0 - 4.0, &s.y % 8.0 - 4.0);
    let edge = (4.0 - u.abs()).min(4.0 - v.abs()) + 0.06 * s.noise(2.0, 1.0);
    let pick = |s: &Slab, spread: f32| {
        let all: Vec<f32> = (0..n).map(|_| s.uniform(-spread, spread)).collect();
        Field { w: u.w, h: u.h, v: cell.iter().map(|&k| all[k]).collect() }
    };
    s.z -= 1.5;
    s.raise(0.28 - &edge, -0.25, 0.7);
    s.z += (pick(s, 0.02) * &u + pick(s, 0.02) * &v + pick(s, 0.06)).or(edge.gt(0.3), 0.0);
    let chip = smooth(1.5, 2.1, s.noise(3.0, 1.1)) * smooth(1.6, 0.4, &edge);
    s.z -= 0.45 * &chip;
    s.fill([0.47, 0.475, 0.47]);
    s.tint(pick(s, 0.10) + 0.05 * s.noise(12.0, 1.5));
    s.rough = 0.26 + 0.08 * s.noise(8.0, 1.5).clip(-1.0, 2.0);
    s.stain(chip * 0.9, [0.38, 0.36, 0.33], 0.9);
    s.stain(smooth(0.42, 0.2, &edge), [0.11, 0.10, 0.09], 0.95);
    s.stain(0.45 * smooth(0.5, 1.9, s.noise(20.0, 1.7)) + 0.3 * smooth(1.4, 0.4, &edge), [0.16, 0.14, 0.115], 0.75);
}

/// Moulded rubber floor: rows of short ribs, every other square turned.
pub fn matting(s: &mut Slab, rgb: Rgb) {
    let along = s.x.zip(&s.y, |x, y| if ((x / 8.0) as i32 + (y / 8.0) as i32) % 2 == 0 { x } else { y });
    let ribs = (along % 1.6 - 0.8).abs() / 0.8;
    let rim = (4.0 - (&s.x % 8.0 - 4.0).abs()).min(4.0 - (&s.y % 8.0 - 4.0).abs());
    s.z += -0.9 + 0.5 * smooth(0.72, 0.4, ribs) * smooth(0.35, 0.7, rim) + 0.02 * s.noise(6.0, 1.5);
    s.fill(rgb);
    s.tint(0.10 * s.noise(18.0, 1.7) + 0.05 * s.noise(0.8, 0.6));
    s.rough = s.even(0.46);
    let dust = (0.35 + 0.35 * s.noise(22.0, 1.8)).clip(0.0, 1.0) * smooth(-0.5, -0.9, &s.z);
    s.stain(0.5 * dust, [0.13, 0.125, 0.13], 0.9);
    s.stain(0.16 * smooth(0.4, 1.8, s.noise(10.0, 1.4)) * smooth(-0.8, -0.45, &s.z), [0.42, 0.42, 0.55], 0.7);
}

/// Dark satin equipment panels.
pub fn casing(s: &mut Slab, seams: &[Rect]) {
    s.z -= 1.9;
    for &seam in seams {
        s.raise(s.rect(grown(seam, -0.35), 0.7), -0.7, 0.35);
    }
    s.z += 0.015 * s.noise(18.0, 2.0);
    s.fill([0.150, 0.155, 0.165]);
    (s.rough, s.metal) = (s.even(0.44), s.even(0.35));
    s.tint(0.06 * s.noise(24.0, 1.8) + 0.03 * s.noise(0.5, 0.3));
}

pub fn blue_deck(s: &mut Slab) {
    casing(s, &[[0.0, 0.0, 32.0, 64.0], [0.0, 64.0, 32.0, 128.0], [96.0, 0.0, 128.0, 64.0], [96.0, 64.0, 128.0, 128.0]]);
    let mut inside = s.rect([32.0, -4.0, 96.0, 132.0], 0.3);
    for y in [12.0, 28.0, 44.0, 76.0, 92.0, 108.0] {
        inside = inside.min(s.rect([22.0, y, 106.0, y + 8.5], 0.4));
    }
    s.sink(&inside, -2.3, 0.4);
    let mesh = (&s.x % 2.0 - 1.0).abs().max((&s.y % 2.0 - 1.0).abs());
    s.z = (-2.3 + 0.7 * smooth(0.55, 0.85, &mesh)).or(inside.lt(-0.5), &s.z);
    s.mix(smooth(-0.3, -0.7, inside), shaded([0.02, 0.025, 0.36], 0.55 + 0.45 * smooth(0.5, 0.9, mesh)), 0.35, 0.3);
    s.weather(Wear { chips: 0.12, rust: 0.15, scratches: 60.0, ..WEAR });
}

/// Round fittings let into a ceiling: bezel, reflector and a hot lens.
pub fn lamps(s: &mut Slab, rgb: Rgb, spots: &[[f32; 2]], r: f32, ground: fn(&mut Slab)) {
    ground(s);
    for &[x, y] in spots {
        let (d, rim) = (s.disc(x, y, r), s.disc(x, y, r + 1.9));
        s.raise(&rim, 0.0, 0.6);
        s.mix(smooth(0.1, -0.1, rim), [0.33, 0.33, 0.34], 0.35, 0.9);
        s.sink(&d, -0.6, 0.5);
        let (lens, core) = (smooth(0.0, -1.0, &d), smooth(0.0, -r, &d));
        s.mix(smooth(0.1, -0.2, d), shaded(rgb, 0.7 + 0.3 * &core).plus(&(0.12 * core.pow(3.0))), 0.2, 0.0);
        let fins = 0.72 + 0.28 * smooth(0.25, 0.6, ((&s.x - x) % 1.6 - 0.8).abs());
        s.shine(lens * (0.55 + 0.45 * core) * fins);
    }
}

/// Machined steel support: three flutes with slotted vents.
pub fn ribs(s: &mut Slab) {
    const FLUTE: f32 = 21.333;
    s.z += -2.2 + 1.5 * ((&s.x % FLUTE - FLUTE / 2.0) / 10.9).round();
    for y in [0.0, 72.0] {
        let d = from_row(s, y);
        s.z = s.z.max(-0.35 - 0.4 * smooth(2.2, 3.0, &d)).or(d.lt(3.0), &s.z);
        for x in steps(5.3, 64.0, FLUTE / 2.0) {
            s.bolt(x, y.max(0.01), 1.1, 0.35);
        }
    }
    for y in [12.0, 28.0, 44.0, 60.0, 84.5, 100.5, 116.5] {
        // Milled pockets, each with a raised pad.
        for x in [10.667, 32.0, 53.333] {
            let spot = [x, y, x, y];
            s.sink(s.rect(grown(spot, 4.6), 0.25), -2.5, 0.35);
            s.raise(s.rect(grown(spot, 3.6), 0.25), -1.7, 0.35);
            s.bolt(x, y, 0.8, 0.35);
        }
    }
    s.fill([0.44, 0.445, 0.455]);
    s.metal = s.even(1.0);
    let brushed = s.grain(0.35, 0.5, 1.0, 0.01);
    s.tint(0.05 * &brushed + 0.05 * s.noise(16.0, 1.6));
    s.rough = 0.33 + 0.04 * brushed;
    s.mix(smooth(-2.2, -2.5, &s.z), [0.05, 0.05, 0.052], 0.8, 0.2);
    s.weather(Wear { chips: 0.2, rust: 0.3, scratches: 90.0, ..WEAR });
}

/// Exposed board behind a cut-out: traces, chips, capacitors and a few live lamps.
pub fn circuit(s: &mut Slab, at: Rect) {
    s.window(grown(at, 3.0), |s| {
        let [x0, y0, x1, y1] = at;
        let hole = s.rect(at, 0.8);
        s.raise(s.rect(grown(at, 1.3), 1.2), -0.2, 0.4);
        s.sink(&hole, -3.6, 0.35);
        s.mix(smooth(-0.2, -0.45, hole), [0.035, 0.085, 0.045], 0.4, 0.0);
        let area = (x1 - x0) * (y1 - y0);
        for _ in 0..(area / 14.0) as i32 {
            // Traces with one bend.
            let (x, y) = (s.uniform(x0 + 1.0, x1 - 1.0), s.uniform(y0 + 1.0, y1 - 1.0));
            let (a, b) = (s.uniform(2.0, 11.0), s.uniform(2.0, 11.0));
            let (a, b) = ((x + a).min(x1 - 1.0), (y + b).min(y1 - 1.0));
            let d = s.rect([x - 0.13, y, x + 0.13, b], 0.05).min(s.rect([x, b - 0.13, a, b + 0.13], 0.05));
            s.mix(smooth(0.06, -0.06, d), [0.52, 0.42, 0.2], 0.3, 1.0);
        }
        for _ in 0..(area / 34.0) as i32 {
            let (w, h) = (s.pick([1.6, 2.4, 4.4]), s.pick([1.2, 2.2, 3.4]));
            let (x, y) = (s.uniform(x0 + 1.0, x1 - w - 1.0), s.uniform(y0 + 1.0, y1 - h - 1.0));
            s.window(grown([x, y, x + w, y + h], 1.0), |s| {
                let pins = s.rect([x - 0.45, y + 0.1, x + w + 0.45, y + h - 0.1], 0.05);
                s.mix(smooth(0.03, -0.05, pins) * (&s.y % 0.6 - 0.3).abs().lt(0.16), [0.72, 0.72, 0.7], 0.28, 1.0);
                let d = s.rect([x, y, x + w, y + h], 0.12);
                s.raise(&d, s.uniform(-3.1, -2.3), 0.12);
                let tone = s.pick([[0.045, 0.045, 0.05], [0.045, 0.045, 0.05], [0.5, 0.49, 0.45], [0.42, 0.17, 0.06], [0.06, 0.1, 0.22]]);
                s.mix(smooth(0.02, -0.04, d), tone, 0.45, 0.0);
            });
        }
        for _ in 0..(area / 60.0) as i32 {
            let (x, y) = (s.uniform(x0 + 1.5, x1 - 1.5), s.uniform(y0 + 1.5, y1 - 1.5));
            let tone = s.pick([[0.2, 1.0, 0.3], [1.0, 0.55, 0.1], [1.0, 0.12, 0.08]]);
            lamp(s, x, y, 0.42, tone, 0.55);
        }
    });
}

pub fn lamp(s: &mut Slab, x: f32, y: f32, r: f32, rgb: Rgb, power: f32) {
    s.window(grown([x, y, x, y], 2.0), |s| {
        let d = s.disc(x, y, r);
        s.raise(&d, s.level(x, y) + 0.25, r);
        let lit = smooth(0.02, -0.12, d);
        s.mix(&lit, rgb, 0.2, 0.0);
        s.shine(lit * power);
    });
}

pub fn vent(s: &mut Slab, at: Rect) {
    s.window(grown(at, 3.0), |s| {
        let [x0, y0, x1, y1] = at;
        for y in steps(y0, y1 - 0.8, 1.7) {
            let d = s.rect([x0, y, x1, y + 0.95], 0.4);
            s.sink(&d, -2.6, 0.3);
            s.mix(smooth(-0.1, -0.3, d), [0.015, 0.015, 0.016], 0.95, 0.0);
        }
    });
}

/// Terminal with rows of glowing text and a status grid.
pub fn screen(s: &mut Slab, at: Rect) {
    const TEXT: Rgb = [0.25, 1.0, 0.4];
    s.window(grown(at, 3.0), |s| {
        let [x0, y0, x1, y1] = at;
        s.raise(s.rect(grown(at, 1.6), 1.4), -0.15, 0.6);
        let glass = s.rect(at, 1.0);
        s.sink(&glass, -1.1, 0.4);
        s.mix(smooth(-0.1, -0.4, glass), [0.012, 0.022, 0.016], 0.08, 0.0);
        let lines = (&s.y % 0.5 - 0.25).abs().lt(0.17);
        for y in steps(y0 + 2.0, y1 - 3.0, 1.9) {
            let mut x = x0 + 2.0;
            while x < x0 + 2.0 + s.uniform(0.25, 0.5) * (x1 - x0) {
                let w = s.uniform(0.5, 2.1);
                let m = smooth(0.05, -0.05, s.rect([x, y, x + w, y + 1.0], 0.1)) * &lines;
                s.mix(&m, TEXT, 0.1, 0.0);
                s.shine(0.34 * m);
                x += w + 0.45;
            }
        }
        let gx = x0 + 0.62 * (x1 - x0);
        for i in 0..3 {
            for j in 0..4 {
                let (a, b) = (gx + i as f32 * 2.9, y0 + 2.2 + j as f32 * 3.4);
                let cell = s.rect([a, b, a + 2.3, b + 2.6], 0.2);
                let mut m = smooth(0.05, -0.05, cell.abs() - 0.12);
                if s.chance() < 0.45 {
                    m = m.max(smooth(0.05, -0.05, cell + 0.5) * &lines);
                }
                s.mix(&m, if (i + j) % 4 > 0 { TEXT } else { [1.0, 0.5, 0.12] }, 0.1, 0.0);
                s.shine(0.3 * m);
            }
        }
    });
}

/// A shelf of instruments: keypads, lamps, meters and sockets.
pub fn rack(s: &mut Slab, at: Rect) {
    s.window(grown(at, 3.0), |s| {
        let [x0, y0, x1, y1] = at;
        s.sink(s.rect(at, 0.5), -1.5, 0.3);
        let mut x = x0 + 1.2;
        let mid = f32::midpoint(y0, y1);
        while x < x1 - 5.0 {
            let kind = s.below(5);
            let w = s.pick([6.0f32, 9.0, 12.0]).min(x1 - 1.0 - x);
            let unit = s.rect([x, y0 + 0.9, x + w, y1 - 0.9], 0.4);
            s.raise(&unit, -0.75, 0.3);
            s.mix(smooth(0.0, -0.1, unit), [0.105, 0.108, 0.115], 0.42, 0.4);
            match kind {
                // Lamps in rows.
                0 | 1 => {
                    for a in steps(x + 1.3, x + w - 0.8, 1.5) {
                        for b in steps(y0 + 2.1, y1 - 1.5, 1.6) {
                            if s.chance() < 0.62 {
                                let tone = s.pick([[1.0, 0.5, 0.1], [1.0, 0.5, 0.1], [0.25, 1.0, 0.35], [1.0, 0.14, 0.08]]);
                                let power = s.pick([0.12, 0.5, 0.7]);
                                lamp(s, a, b, 0.42, tone, power);
                            }
                        }
                    }
                }
                // Blue readout.
                2 => {
                    let d = s.rect([x + 1.0, mid - 1.5, x + w - 1.0, mid + 1.5], 0.3);
                    s.sink(&d, -1.2, 0.2);
                    let tall = 0.3 + 0.9 * ((&s.x / 0.9).floor() * 2.3).sin().abs();
                    let bars = (&s.x % 0.9).lt(0.55) * (&s.y - mid).abs().lt(tall);
                    s.mix(smooth(0.0, -0.2, &d), [0.015, 0.03, 0.12], 0.1, 0.0);
                    let m = smooth(-0.1, -0.3, d) * bars;
                    s.mix(&m, [0.25, 0.45, 1.0], 0.1, 0.0);
                    s.shine(0.5 * m);
                }
                // Switches.
                3 => {
                    for a in steps(x + 1.4, x + w - 1.0, 2.1) {
                        let d = s.rect([a - 0.6, mid - 1.3, a + 0.6, mid + 1.3], 0.3);
                        s.raise(&d, -0.1, 0.3);
                        s.mix(smooth(0.0, -0.1, d), [0.46, 0.45, 0.42], 0.4, 0.0);
                    }
                }
                _ => vent(s, [x + 1.0, y0 + 2.0, x + w - 1.0, y1 - 1.5]),
            }
            x += w + 0.8;
        }
    });
}

pub fn hazard(s: &mut Slab, at: Rect) {
    s.window(grown(at, 3.0), |s| {
        let d = smooth(0.05, -0.05, s.rect(at, 0.3));
        let stripe = ((&s.x + &s.y) % 11.0).lt(5.5);
        s.mix(&d * &stripe, [0.58, 0.40, 0.06], 0.5, 0.0);
        s.mix(d * (1.0 - stripe), [0.05, 0.05, 0.05], 0.5, 0.0);
    });
}

/// Raised block with rounded corners; gives back its outline.
pub fn lug(s: &mut Slab, at: Rect, top: f32, r: f32, edge: f32) -> Field {
    let d = s.rect(at, r);
    s.raise(&d, top, edge);
    d
}

/// Wall plate with a lever and two lamps, set into whatever wall it belongs to.
pub fn switch(s: &mut Slab, on: bool, cx: f32, cy: f32) {
    s.repaint();
    let brush = 1.0 + 0.05 * s.grain(0.5, 0.5, 1.0, 0.02);
    let at = grown([cx, cy, cx, cy], 16.0);
    s.window(grown(at, 2.0), |s| {
        switch_plate(s, at, &brush, -1.2, -0.15, 0.12);
        let well = s.rect([cx + 4.0, cy - 10.0, cx + 11.0, cy + 10.0], 1.5);
        s.sink(&well, -2.2, 0.4);
        s.mix(smooth(-0.2, -0.6, well), [0.03, 0.03, 0.03], 0.9, 0.0);
        let end = if on { 7.0f32 } else { -7.0 };
        let bar = s.rect([cx + 6.4, cy + end.min(0.0), cx + 8.6, cy + end.max(0.0)], 1.0);
        let grip = s.rect([cx + 4.6, cy + end - 2.0, cx + 10.4, cy + end + 2.0], 1.4);
        s.raise(&bar, -0.8, 0.8);
        s.raise(&grip, 0.0, 1.0);
        s.mix(smooth(0.05, -0.05, bar.min(&grip)), [0.5, 0.5, 0.5], 0.3, 1.0);
        s.mix(smooth(0.05, -0.05, grip), [0.35, 0.05, 0.03], 0.4, 0.0);
        for (dy, rgb, lit) in [(-6.0, [1.0, 0.09, 0.05], !on), (6.0, [0.15, 1.0, 0.3], on)] {
            let lens = s.rect([cx - 11.5, cy + dy - 4.0, cx - 1.0, cy + dy + 4.0], 1.2);
            s.sink(&lens, -1.0, 0.5);
            s.mix(smooth(-0.1, -0.5, &lens), dim(rgb, if lit { 1.0 } else { 0.13 }), 0.15, 0.0);
            if lit {
                s.shine(smooth(-0.3, -1.2, lens) * 0.75);
            }
        }
    });
}

/// The brushed steel plate switches are mounted on, screwed down at its corners.
pub fn switch_plate(s: &mut Slab, at: Rect, brush: &Field, back: f32, top: f32, screws: f32) {
    let frame = s.rect(at, 1.5);
    s.z = s.even(back).or(frame.lt(0.0), &s.z);
    s.raise(&frame, top, 0.7);
    s.mix(smooth(0.1, -0.1, frame), shaded([0.42, 0.425, 0.43], s.view(brush)), 0.34, 0.9);
    for x in [at[0] + 2.6, at[2] - 2.6] {
        for y in [at[1] + 2.6, at[3] - 2.6] {
            s.bolt(x, y, 0.9, screws);
        }
    }
}

/// Face of a step: a kicked and scraped steel nosing over a plain plate.
pub fn riser(s: &mut Slab, paint: Rgb) {
    s.z -= 1.6;
    lug(s, [-8.0, 0.3, s.w + 8.0, (s.h * 0.35).min(3.4)], -0.1, 0.5, 0.6);
    for x in steps(0.0, s.w, 32.0) {
        lug(s, [x + 0.3, (s.h * 0.42).min(4.1), x + 31.7, s.h - 0.3], -0.6, 0.5, 0.5);
        for dx in [3.0, 29.0] {
            s.bolt(x + dx, s.h * 0.72, 0.8, 0.35);
        }
    }
    s.fill(paint);
    s.tint(0.05 * s.noise(14.0, 1.7));
    s.rough = s.even(0.5);
    s.weather(Wear { rust: 0.8, ..WEAR });
}

/// Column of stacked light tubes.
pub fn tubes(s: &mut Slab) {
    s.z -= 2.2;
    s.fill([0.3, 0.3, 0.3]);
    (s.metal, s.rough) = (s.even(0.9), s.even(0.35));
    for y in steps(0.0, s.h, 8.0) {
        s.sink(s.rect([1.6, y + 1.1, s.w - 1.6, y + 6.9], 1.2), -3.0, 0.4);
        let bulb = s.rect([2.4, y + 2.2, s.w - 2.4, y + 5.8], 1.8);
        s.raise(&bulb, -1.0, 1.8);
        s.mix(smooth(0.1, -0.3, &bulb), [1.0, 0.96, 0.88], 0.2, 0.0);
        s.shine(smooth(0.1, -0.8, bulb) * 0.8);
    }
}

/// Plain machined steel with a row of bolts.
pub fn doorstop(s: &mut Slab) {
    s.z -= 0.9;
    for y in steps(4.0, s.h, 16.0) {
        s.bolt(s.w / 2.0, y, (s.w / 6.0).min(1.3), 0.5);
    }
    let grain = s.grain(0.35, 0.5, 1.0, 0.01);
    s.fill([0.43, 0.435, 0.445]);
    s.metal = s.even(1.0);
    s.tint(0.05 * &grain + 0.05 * s.noise(16.0, 1.6));
    s.rough = 0.33 + 0.04 * grain;
    s.weather(Wear { chips: 0.2, rust: 0.3, scratches: 200.0, ..WEAR });
}
