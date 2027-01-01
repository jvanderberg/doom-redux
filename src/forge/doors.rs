//! Doors and lifts: machined parts laid out where the originals drew them, in map units.

use std::f32::consts::{PI, TAU};

use super::base::{WHITE, from_column, grown, steps};
use super::episode::{AMBER, Hose, LIME, Lie, hose, pipe, steel_wall, strip, tube};
use super::field::{Field, Paint, Rgb, dim, shaded, smooth};
use super::lettering::Art;
use super::slab::{Rect, Slab, WEAR, Wear};

pub const RED: Rgb = [0.86, 0.045, 0.03];
const COPPER: Rgb = [0.50, 0.295, 0.165];
pub const BLACK: Rgb = [0.03, 0.03, 0.032];

// ---- parts ----
pub fn inside(d: impl std::borrow::Borrow<Field>) -> Field {
    smooth(0.06, -0.06, d)
}

/// Distance to a convex outline given clockwise, negative inside.
pub fn facet(s: &Slab, points: &[[f32; 2]]) -> Field {
    let sides: Vec<[f32; 4]> = (0..points.len())
        .map(|i| {
            let ([x0, y0], [x1, y1]) = (points[i], points[(i + 1) % points.len()]);
            let long = (x1 - x0).hypot(y1 - y0);
            [x0, y0, (y1 - y0) / long, (x1 - x0) / long]
        })
        .collect();
    s.x.zip(&s.y, |x, y| sides.iter().map(|[x0, y0, a, b]| (x - x0) * a - (y - y0) * b).fold(f32::MIN, f32::max))
}

/// Flat-faced step with a straight chamfer, as a milling cutter leaves it.
pub fn bevel(s: &mut Slab, d: &Field, top: f32, edge: f32) {
    for (z, &d) in s.z.v.iter_mut().zip(&d.v) {
        if d < 0.0 {
            *z += (top - *z) * (-d / edge).min(1.0);
        }
    }
}

/// The same, but only ever cutting down.
fn mill(s: &mut Slab, d: &Field, top: f32, edge: f32) {
    let before = s.z.clone();
    bevel(s, d, top, edge);
    s.z = s.z.min(before);
}

/// Squared block with a narrow chamfer.
fn block(s: &mut Slab, at: Rect, top: f32, edge: f32) -> Field {
    let d = s.rect(at, 0.15);
    bevel(s, &d, top, edge);
    inside(d)
}

/// Block of the wall's own colour.
pub fn bare(s: &mut Slab, at: Rect, top: f32, edge: f32) {
    s.window(grown(at, 1.0), |s| block(s, at, top, edge));
}

/// Painted block that shines as the wall does.
pub fn part(s: &mut Slab, at: Rect, top: f32, tone: Rgb, edge: f32) {
    s.window(grown(at, 1.0), |s| {
        let m = block(s, at, top, edge);
        s.hue(m, tone);
    });
}

pub fn metal_part(s: &mut Slab, at: Rect, top: f32, tone: Rgb, edge: f32, metal: f32) {
    s.window(grown(at, 1.0), |s| {
        let m = block(s, at, top, edge);
        s.hue(&m, tone);
        s.alloy(m, metal);
    });
}

pub fn slot(s: &mut Slab, at: Rect, depth: f32, dark: f32) {
    s.window(grown(at, 1.0), |s| {
        let d = s.rect(at, 0.2);
        s.sink(&d, depth, 0.25);
        s.mix(dark * smooth(0.0, -0.2, d), BLACK, 0.9, 0.0);
    });
}

fn slit(s: &mut Slab, at: Rect, depth: f32) {
    slot(s, at, depth, 0.9);
}

/// Panel joint: a narrow groove round a rectangle, with a screw in each corner.
pub fn frame(s: &mut Slab, at: Rect, cut: f32) {
    let [x0, y0, x1, y1] = at;
    s.window(grown(at, 1.0), |s| {
        let d = s.rect(at, 0.3).abs() - cut / 2.0;
        s.z -= 0.9 * smooth(0.08, -0.08, &d);
        s.mix(0.8 * inside(d), BLACK, 0.9, 0.0);
        if (x1 - x0).min(y1 - y0) > 7.0 {
            for x in [x0 + 1.5, x1 - 1.5] {
                for y in [y0 + 1.5, y1 - 1.5] {
                    s.bolt(x, y, 0.45, 0.25);
                }
            }
        }
    });
}

pub fn rivets(s: &mut Slab, xs: impl IntoIterator<Item = f32>, ys: impl IntoIterator<Item = f32> + Clone, r: f32, up: f32) {
    for x in xs {
        for y in ys.clone() {
            s.window(grown([x, y, x, y], 2.0 * r), |s| s.bolt(x, y, r, up));
        }
    }
}

/// Lens in a squared steel bezel. Ribs are moulded into the glass.
pub fn light(s: &mut Slab, at: Rect, rgb: Rgb, power: f32, rim: f32) {
    let [x0, y0, x1, y1] = at;
    s.window(grown(at, 2.0), |s| {
        let here = s.level(f32::midpoint(x0, x1), f32::midpoint(y0, y1));
        let outer = s.rect(grown(at, rim), 0.3);
        let top = (here + 0.45).min(0.0);
        bevel(s, &outer, top, 0.25);
        s.mix(inside(&outer), [0.20, 0.20, 0.205], 0.35, 0.9);
        let glass = s.rect(at, 0.3);
        s.sink(&glass, top - 0.35, 0.18);
        s.raise(&glass + 0.15, (here + 0.4).min(0.0), 0.6);
        let along = if x1 - x0 > y1 - y0 { &s.x } else { &s.y };
        let rib = 0.75 + 0.25 * (along * (TAU / 0.8)).cos();
        s.mix(inside(&glass), shaded(rgb, 0.55 + 0.45 * &rib), 0.15, 0.0);
        s.glow *= outer.gt(0.0);
        s.shine(smooth(0.0, -0.5, glass) * power * rib);
    });
}

fn lights(s: &mut Slab, all: impl IntoIterator<Item = Rect>, power: f32, rim: f32) {
    for at in all {
        light(s, at, RED, power, rim);
    }
}

/// Black and yellow warning paint inside an outline, worn off where the grit is coarse.
fn stripes(s: &mut Slab, d: &Field, pitch: f32, grit: &Field) {
    let on = smooth(-0.06, 0.06, ((&s.x + &s.y) % pitch - pitch / 2.0).abs() - pitch / 4.0);
    let wear = 1.0 - 0.85 * smooth(0.9, 1.3, s.view(grit));
    let tone = Paint([0.72, 0.47, 0.05].map(|c| &on * c + (1.0 - &on) * 0.045));
    s.mix(inside(d) * wear, tone, 0.5, 0.0);
}

/// Pressed vents: each opening has its own hood.
pub fn louvres(s: &mut Slab, [x0, y0, x1, y1]: Rect, pitch: f32) {
    for y in steps(y0, y1 - pitch * 0.6, pitch) {
        s.window([x0 - 1.0, y - 1.0, x1 + 1.0, y + pitch + 1.0], |s| {
            let here = s.level(x0 - 0.6, y);
            let d = s.rect([x0, y, x1, y + pitch * 0.72], 0.2);
            let hood = ((&s.y - y) / (pitch * 0.72)).clip(0.0, 1.0);
            s.z = (here - 1.5 * (1.0 - &hood) + 0.25 * &hood).or(d.lt(0.0), &s.z);
            s.mix(inside(d) * smooth(0.45, 0.05, hood), BLACK, 0.9, 0.0);
        });
    }
}

/// Jaw gripping the leaf: an upper block, a dark gap and a lower lip.
fn clamp(s: &mut Slab, x0: f32, x1: f32, y: f32, tone: Rgb) {
    s.window([x0 - 2.0, y - 2.0, x1 + 2.0, y + 16.0], |s| {
        let jaw =
            [[x0, y + 1.0], [x0 + 1.0, y], [x1 - 1.0, y], [x1, y + 1.0], [x1, y + 6.0], [x1 - 2.0, y + 8.0], [x0 + 2.0, y + 8.0], [x0, y + 6.0]];
        bevel(s, &facet(s, &jaw), -0.15, 0.9);
        let d = facet(s, &[[x0 + 0.5, y + 6.0], [x1 - 0.5, y + 6.0], [x1 - 3.0, y + 9.5], [x0 + 3.0, y + 9.5]]);
        s.sink(&d, -3.3, 0.3);
        s.mix(smooth(0.0, -0.2, d), BLACK, 0.9, 0.0);
        let d = s.rect([x0 - 1.0, y + 11.0, x1 + 1.0, y + 14.2], 0.3);
        bevel(s, &d, -0.3, 0.8);
        s.hue(inside(d), dim(tone, 1.15));
    });
    rivets(s, [x0 + 1.9, x1 - 1.9], [y + 3.0], 0.7, 0.12);
}

/// Low dark opening at the foot, its roof studded with bolts.
fn arch(s: &mut Slab, x0: f32, x1: f32, top: f32) {
    s.window([x0 - 2.0, top - 2.0, x1 + 2.0, s.h], |s| {
        let d = facet(s, &[[x0, 130.0], [x0, top + 2.5], [x0 + 3.0, top], [x1 - 3.0, top], [x1, top + 2.5], [x1, 130.0]]);
        bevel(s, &(&d - 0.8), -0.1, 0.5);
        s.sink(&d, -2.6, 0.5);
        s.mix(smooth(-0.1, -0.4, d), [0.09, 0.09, 0.09], 0.7, 0.3);
    });
    rivets(s, steps(x0 + 4.0, x1 - 3.0, 4.0), [top + 3.4], 0.7, 0.5);
}

/// Dark mouth narrowing downwards.
fn hopper(s: &mut Slab, x0: f32, y0: f32, x1: f32, lean: f32, tall: f32) {
    s.window([x0 - 2.0, y0 - 2.0, x1 + 2.0, y0 + 6.0], |s| {
        let d = facet(s, &[[x0, y0], [x1, y0], [x1 - lean, y0 + tall], [x0 + lean, y0 + tall]]);
        bevel(s, &(&d - 0.7), -0.7, 0.5);
        s.sink(&d, -3.4, 0.3);
        s.mix(smooth(0.0, -0.2, d), BLACK, 0.9, 0.0);
    });
}

/// Rust run down the metal: x, top, bottom, width and strength of each.
fn streaks(s: &mut Slab, runs: &[[f32; 5]]) {
    let (thread, grit) = (s.grain(1.3, 1.0, 1.0, 0.05), s.noise(1.6, 0.9));
    let wander = 0.5 * s.grain(18.0, 1.6, 1.0, 0.5);
    let mut mask = s.even(0.0);
    for &[x, y0, y1, wide, power] in runs {
        let side = (&s.x - x + &wander).abs() - wide / 2.0 - 0.25 * &thread;
        let fade = smooth(y0 - 0.6, y0 + 0.8, &s.y) * smooth(y1 + 3.0, y1 - 0.45 * (y1 - y0), &s.y + 2.0 * &grit);
        mask = mask.max(smooth(0.45, -0.35, side) * fade * power);
    }
    let mask = (mask * (0.85 + 0.25 * &grit)).clip(0.0, 1.0);
    s.mix(&mask, s.rusty(1.05), 0.9, 0.0);
    s.z += 0.05 * mask * grit;
}

/// Even satin paint over steel, with fine brushing.
fn steel(s: &mut Slab, tone: Rgb) {
    s.fill(tone);
    (s.rough, s.metal) = (s.even(0.44), s.even(0.35));
    s.tint(0.03 * s.noise(20.0, 1.8) + 0.035 * s.grain(0.6, 0.5, 1.0, 0.02) + 0.02 * s.noise(0.4, 0.4));
}

// ---- big doors ----
/// Leaf with a milled eight-sided field full of fittings.
fn belly(s: &mut Slab, tone: Rgb) {
    let dark = dim(tone, 0.72);
    let field = facet(s, &[[33.0, 18.5], [92.0, 18.5], [113.0, 39.0], [113.0, 93.0], [93.0, 110.5], [43.0, 110.5], [16.0, 93.0], [16.0, 39.0]]);
    mill(s, &field, -2.0, 1.7);
    s.hue(smooth(-1.5, -1.7, field), dim(tone, 0.9));
    for at in [
        [20.0, 41.0, 29.0, 53.0],
        [31.0, 24.0, 47.0, 34.5],
        [68.5, 21.0, 74.5, 58.0],
        [76.0, 21.0, 81.5, 58.0],
        [83.5, 24.0, 92.0, 59.0],
        [55.0, 46.0, 66.0, 60.0],
        [53.0, 96.0, 67.0, 107.0],
        [70.0, 97.0, 80.0, 107.0],
        [82.0, 77.0, 91.0, 87.0],
    ] {
        part(s, at, -1.15, dim(tone, 1.04), 0.6);
    }
    for x in [71.5, 78.7, 87.7] {
        slit(s, [x - 0.5, 25.0, x + 0.5, 55.0], -2.3);
    }
    part(s, [30.0, 35.5, 46.0, 42.5], -0.8, dark, 0.35);
    louvres(s, [31.0, 36.6, 45.0, 42.0], 1.9);
    part(s, [57.0, 28.5, 63.5, 39.5], -0.9, dark, 0.35);
    for y in [31.0, 33.5, 36.0] {
        slit(s, [58.5, y, 62.0, y + 0.9], -1.8);
    }
    part(s, [47.0, 42.0, 67.0, 45.0], -0.7, dark, 0.35);
    rivets(s, steps(49.0, 66.5, 2.0), [43.5], 0.42, 0.35);
}

/// Vertical-lift blast door: instrument lintel, riveted guides, milled leaf and a striped foot.
pub fn blast(s: &mut Slab, tone: Rgb) {
    let dark = dim(tone, 0.62);
    steel(s, tone);
    let grit = s.noise(2.5, 1.0);
    s.z -= 3.2;
    // Leaf and the guides it runs in.
    bare(s, [8.3, 15.0, 119.7, 112.0], -0.7, 0.5);
    belly(s, tone);
    for (x0, x1) in [(0.4, 7.4), (120.6, 127.6)] {
        part(s, [x0, 15.0, x1, 111.5], -1.1, dark, 0.5);
        for y in steps(17.5, 110.0, 6.0) {
            slit(s, [x0 + 2.0, y, x1 - 2.0, y + 2.7], -2.5);
        }
    }
    rivets(s, [11.0, 117.2], steps(19.5, 78.0, 6.0), 0.7, 0.45);
    rivets(s, [16.5, 22.5, 28.5], [19.8], 0.55, 0.4);
    rivets(s, [16.5], [25.8, 31.8], 0.55, 0.4);
    lintel(s, tone, dark);
    // Fittings in the field.
    clamp(s, 56.0, 67.5, 61.0, tone);
    clamp(s, 83.0, 92.0, 61.0, tone);
    clamp(s, 99.0, 112.5, 61.0, tone);
    part(s, [71.0, 61.0, 79.5, 73.0], -0.5, dim(tone, 1.05), 0.35);
    for x in [72.6, 76.9] {
        metal_part(s, [x, 67.0, x + 1.1, 71.8], -0.1, COPPER, 0.3, 0.9);
    }
    // Both are laid before either is painted.
    let risers = [tube(s, [50.3, 1.1, -0.7], [20.0, 57.0], 0.0), tube(s, [56.3, 0.9, -0.8], [19.0, 42.0], 0.0)];
    for m in risers {
        s.mix(m, dim(tone, 1.1), 0.35, 0.8);
    }
    for x in [41.2, 49.8] {
        let m = tube(s, [x, 0.9, -0.9], [59.0, 109.0], 0.0);
        s.mix(m, dim(tone, 0.95), 0.35, 0.8);
    }
    hopper(s, 54.0, 88.0, 68.0, 2.0, 3.4);
    hopper(s, 83.0, 88.0, 92.0, 3.0, 3.4);
    hopper(s, 67.0, 91.0, 84.0, 3.0, 3.4);
    rivets(s, [84.0, 88.0, 92.0], [85.5], 0.6, 0.4);
    bare(s, [9.8, 80.5, 38.5, 99.5], -0.25, 0.5);
    louvres(s, [12.0, 84.0, 28.5, 95.0], 2.4);
    for x in [31.5, 34.0, 36.5] {
        slit(s, [x - 0.5, 84.0, x + 0.5, 87.5], -1.6);
    }
    frame(s, [30.5, 90.0, 37.0, 97.5], 0.4);
    for x in [17.0, 21.0, 33.5] {
        slit(s, [x - 0.6, 103.0, x + 0.6, 109.0], -2.2);
    }
    part(s, [96.5, 87.5, 116.0, 111.0], -0.35, dim(tone, 1.02), 0.5);
    frame(s, [97.8, 88.8, 114.7, 109.8], 0.4);
    // Display: an L of bars behind a dark window.
    let ell = [[31.0, 55.5, 37.5, 78.0], [25.0, 68.5, 37.5, 78.0]];
    for at in ell {
        part(s, grown(at, 0.8), -0.2, dark, 0.4);
    }
    for at in ell {
        slot(s, at, -1.5, 1.0);
    }
    // Foot.
    bare(s, [0.4, 112.6, 127.6, 127.6], -0.35, 0.8);
    for (x0, x1) in [(15.0, 48.5), (81.0, 114.5)] {
        s.window([x0 - 2.0, 115.0, x1 + 2.0, 126.0], |s| {
            let d = facet(s, &[[x0, 116.8], [x1, 116.8], [x1 - 5.5, 123.2], [x0 + 5.5, 123.2]]);
            bevel(s, &(&d - 0.9), 0.0, 0.5);
            s.sink(&d, -0.7, 0.3);
            stripes(s, &(d + 0.15), 7.0, &grit);
        });
    }
    warning(s, [101.0, 90.0, 114.0, 96.5], 6.5, &grit);
    rivets(s, steps(54.5, 76.0, 4.0), [117.6], 0.7, 0.45);
    arch(s, 50.0, 78.0, 121.5);
    frame(s, [2.3, 114.6, 12.7, 125.6], 0.4);
    frame(s, [115.3, 114.6, 125.7, 125.6], 0.4);
    s.weather(Wear { chips: 0.75, rust: 0.45, grime: 0.7, scratches: 110.0, runs: 10.0 });
    streaks(
        s,
        &[
            [50.3, 17.0, 57.0, 1.1, 0.8],
            [56.4, 17.0, 34.0, 1.0, 0.7],
            [64.8, 43.0, 82.0, 1.6, 0.9],
            [97.4, 16.0, 76.0, 1.0, 0.7],
            [111.3, 16.0, 40.0, 0.9, 0.6],
            [118.4, 16.0, 32.0, 0.8, 0.6],
            [103.8, 24.0, 88.0, 2.4, 1.0],
            [106.5, 36.0, 84.0, 1.2, 0.9],
            [67.3, 98.0, 116.0, 1.0, 0.8],
            [25.3, 103.0, 120.0, 0.9, 0.7],
            [99.5, 110.0, 118.0, 0.9, 0.7],
            [104.0, 110.0, 119.0, 1.6, 0.7],
            [24.6, 25.0, 36.0, 1.4, 0.6],
            [1.0, 16.0, 50.0, 1.0, 0.5],
            [127.0, 16.0, 50.0, 1.0, 0.5],
        ],
    );
    blast_lamps(s);
}

/// Striped plate.
fn warning(s: &mut Slab, at: Rect, pitch: f32, grit: &Field) {
    s.window(grown(at, 2.0), |s| {
        let sign = s.rect(at, 0.3);
        bevel(s, &(&sign - 0.6), 0.0, 0.3);
        stripes(s, &sign, pitch, grit);
    });
}

fn lintel(s: &mut Slab, tone: Rgb, dark: Rgb) {
    bare(s, [0.4, 0.4, 127.6, 13.6], -0.45, 0.5);
    frame(s, [1.5, 1.5, 8.0, 12.5], 0.5);
    for x in [14.0, 18.0, 27.5] {
        slit(s, [x, 2.6, x + 2.2, 12.2], -2.4);
    }
    part(s, [21.3, 2.4, 26.3, 12.4], -0.1, dark, 0.35);
    frame(s, [32.5, 3.6, 53.0, 9.0], 0.4);
    rivets(s, steps(34.5, 52.0, 2.0), [6.3], 0.4, 0.35);
    part(s, [55.5, 0.8, 63.5, 7.8], 0.0, dim(tone, 1.15), 0.35);
    part(s, [65.0, 1.0, 82.0, 4.3], -0.05, dim(tone, 1.05), 0.35);
    for x in steps(65.5, 82.0, 2.0) {
        metal_part(s, [x, 5.0, x + 1.0, 7.8], -0.1, COPPER, 0.2, 0.9);
    }
    for x in steps(65.5, 89.0, 2.2) {
        slit(s, [x, 9.4, x + 1.1, 13.9], -2.6);
    }
    frame(s, [92.5, 1.6, 98.6, 12.6], 0.5);
    part(s, [89.8, 2.9, 95.0, 5.6], -0.05, dark, 0.35);
    frame(s, [101.5, 1.2, 115.5, 13.0], 0.4);
    frame(s, [121.0, 1.5, 126.5, 12.5], 0.5);
}

fn blast_lamps(s: &mut Slab) {
    const RIM: f32 = 0.55;
    lights(s, [2.6, 6.5, 10.4].map(|y| [104.0, y, 113.0, y + 1.7]), 0.4, RIM);
    lights(s, [[55.0, 9.2, 64.0, 11.0]], 0.4, RIM);
    lights(s, [15.1, 19.1, 23.8, 28.6].map(|x| [x - 0.5, 1.3, x + 0.5, 2.1]), 0.35, 0.3);
    lights(s, [44.1, 46.5].map(|x| [x - 0.45, 53.0, x + 0.45, 57.8]), 0.4, 0.35);
    lights(s, [85.0, 89.0, 93.0, 100.0].map(|y| [43.0, y, 48.0, y + 1.6]), 0.4, RIM);
    for x in [7.0, 115.0] {
        lights(s, [100.0, 103.0].map(|y| [x + 0.2, y, x + 5.0, y + 1.5]), 0.4, RIM);
    }
    for x in [4.0, 8.0, 117.0, 121.0] {
        lights(s, [[x, 116.4, x + 2.9, 117.3]], 0.35, 0.35);
        lights(s, [[x, 119.8, x + 2.9, 123.4]], 0.4, RIM);
    }
    for at in [
        [32.0, 58.0, 34.8, 60.0],
        [32.0, 61.0, 34.8, 63.0],
        [32.0, 64.0, 34.8, 66.0],
        [33.9, 58.0, 34.8, 77.0],
        [26.0, 71.0, 34.8, 72.8],
        [26.0, 74.2, 34.8, 76.2],
    ] {
        s.window(grown(at, 1.0), |s| {
            let d = inside(s.rect(at, 0.1)) * (&s.x % 0.5 - 0.25).abs().lt(0.2);
            s.mix(&d, RED, 0.15, 0.0);
            s.shine(0.3 * d);
        });
    }
    lights(s, [58.0, 61.0, 64.0].map(|y| [29.0, y, 29.9, y + 0.9]), 0.4, 0.3);
}

/// Lift front: two bright rams in copper glands either side of the service plate.
pub fn lift(s: &mut Slab) {
    let tone = [0.32, 0.325, 0.33];
    let dark = dim(tone, 0.62);
    steel(s, tone);
    let grit = s.noise(2.5, 1.0);
    s.z -= 3.3;
    bare(s, [0.4, 0.4, 127.6, 6.6], -0.5, 0.5);
    for x in steps(3.0, 126.0, 8.0) {
        slit(s, [x, 1.6, x + 1.0, 5.6], -1.8);
    }
    bare(s, [0.4, 8.0, 127.6, 22.5], -0.7, 0.5);
    bare(s, [27.0, 24.0, 100.5, 111.0], -0.7, 0.5);
    s.window([28.0, 24.0, 100.0, 111.0], |s| {
        let field = facet(s, &[[46.0, 27.0], [78.0, 27.0], [93.0, 42.0], [93.0, 90.0], [77.0, 108.5], [50.0, 108.5], [38.0, 96.0], [38.0, 35.0]]);
        mill(s, &field, -2.0, 1.5);
    });
    for (x0, x1) in [(0.4, 6.8), (121.2, 127.6)] {
        bare(s, [x0, 24.0, x1, 111.0], -0.8, 0.5);
    }
    rivets(s, [3.5, 124.5], steps(28.0, 104.0, 7.0), 0.9, 0.5);
    service_plate(s, tone, dark);
    warning(s, [40.0, 61.0, 53.0, 66.0], 7.5, &grit);
    // Instrument band.
    frame(s, [31.0, 9.0, 50.0, 13.0], 0.4);
    for x in steps(33.5, 56.0, 4.0) {
        slit(s, [x - 1.5, 18.0, x - 0.4, 22.4], -2.4);
        metal_part(s, [x, 18.2, x + 1.2, 21.6], -0.1, [0.5, 0.5, 0.5], 0.2, 1.0);
    }
    for (x0, x1) in [(57.0, 64.5), (65.5, 73.0)] {
        frame(s, [x0, 9.0, x1, 21.3], 0.4);
    }
    part(s, [77.8, 9.0, 91.3, 21.5], -0.35, dark, 0.35);
    for y in [11.2, 15.2, 19.2] {
        s.window([77.0, y - 3.0, 92.0, y + 3.0], |s| {
            let m = pipe(s, Lie::Across, [y, 1.45, 0.0], [79.0, 90.0], 0.0);
            s.mix(m, [0.47, 0.34, 0.25], 0.4, 0.2);
            for x in [79.0, 88.0] {
                let m = pipe(s, Lie::Across, [y, 1.2, -0.1], [x, x + 2.0], 0.0);
                s.mix(m, COPPER, 0.35, 0.9);
            }
        });
    }
    // Foot.
    bare(s, [0.4, 112.0, 127.6, 127.6], -0.45, 0.8);
    rivets(s, steps(8.0, 30.0, 5.0).chain(steps(54.0, 76.0, 5.0)).chain(steps(98.0, 120.0, 5.0)), [116.6], 0.75, 0.45);
    rivets(s, [38.5, 43.5, 83.5, 88.5], [121.0], 0.75, 0.45);
    for (x0, x1) in [(4.0, 32.5), (49.0, 78.0), (94.0, 123.0)] {
        arch(s, x0, x1, 121.5);
    }
    s.weather(Wear { chips: 0.6, rust: 0.4, grime: 0.8, scratches: 110.0, runs: 10.0 });
    for x in [15.5, 111.5] {
        ram(s, x);
    }
    for x in [7.3, 20.9, 103.3, 116.9] {
        lights(s, [100.2, 103.4].map(|y| [x + 0.2, y, x + 2.8, y + 1.4]), 0.4, 0.55);
    }
    lights(s, [100.2, 103.4].map(|y| [31.2, y, 35.8, y + 1.4]), 0.4, 0.55);
    lights(s, steps(32.5, 49.0, 2.0).map(|x| [x - 0.45, 14.3, x + 0.45, 16.3]), 0.4, 0.3);
    light(s, [57.8, 11.3, 62.6, 13.4], LIME, 0.4, 0.55);
    light(s, [66.5, 17.3, 71.5, 18.7], AMBER, 0.45, 0.55);
    lights(s, [70.3, 73.3].map(|y| [54.2, y, 56.6, y + 1.4]), 0.4, 0.55);
    for (x, tone) in [(47.5, [0.45, 0.03, 0.025]), (49.5, [0.03, 0.05, 0.5])] {
        hose(s, &[[x, 52.5], [x, 58.0]], Hose { r: 0.55, top: -0.1, tone, ripple: 0.0, metal: 0.0 });
        metal_part(s, [x - 0.7, 51.8, x + 0.7, 53.0], 0.0, [0.4, 0.4, 0.4], 0.2, 1.0);
    }
}

fn service_plate(s: &mut Slab, tone: Rgb, dark: Rgb) {
    part(s, [47.0, 27.0, 71.5, 31.0], -0.9, dark, 0.35);
    for at in [
        [40.0, 33.0, 46.0, 56.0],
        [53.5, 33.0, 58.5, 42.0],
        [60.0, 33.0, 66.0, 42.0],
        [74.0, 45.0, 79.0, 60.0],
        [81.0, 45.0, 88.5, 60.0],
        [57.5, 47.0, 64.0, 60.0],
        [52.0, 92.0, 62.0, 105.0],
        [64.5, 96.0, 75.0, 106.0],
    ] {
        part(s, at, -1.1, dim(tone, 1.06), 0.6);
    }
    for x in [43.0, 76.5, 84.7] {
        slit(s, [x - 0.5, 47.0, x + 0.5, 55.0], -2.2);
    }
    part(s, [50.0, 42.5, 69.0, 45.5], -0.7, dark, 0.35);
    rivets(s, steps(52.0, 69.0, 2.5), [44.0], 0.45, 0.35);
    let path = [[78.0, 26.0], [78.0, 30.0], [89.5, 42.0], [89.5, 59.0]];
    hose(s, &path, Hose { r: 1.5, top: -0.4, tone: dim(tone, 0.8), ripple: 0.0, metal: 0.8 });
    for y in [30.5, 41.5, 49.5] {
        // Cable brackets.
        s.window([28.0, y - 2.0, 39.0, y + 8.0], |s| bevel(s, &facet(s, &[[29.0, y], [37.0, y], [36.0, y + 4.5], [30.0, y + 4.5]]), -0.1, 0.7));
        rivets(s, [30.7, 35.2], [y + 2.0], 0.55, 0.1);
    }
    clamp(s, 63.0, 71.5, 62.0, tone);
    clamp(s, 75.0, 92.5, 62.0, tone);
    rivets(s, [75.5, 80.5, 85.5, 90.5], [78.6], 0.75, 0.4);
    rivets(s, [31.5, 36.5, 41.5, 46.5], [84.5, 109.0], 0.8, 0.45);
    part(s, [37.0, 58.0, 56.0, 82.0], -0.35, dim(tone, 1.05), 0.5);
    frame(s, [38.2, 59.2, 54.8, 80.8], 0.4);
    louvres(s, [30.5, 88.0, 37.0, 95.0], 2.0);
    hopper(s, 52.0, 88.0, 62.0, 2.5, 3.2);
    hopper(s, 63.0, 91.0, 80.0, 2.5, 3.2);
    hopper(s, 81.0, 87.5, 88.0, 2.5, 3.2);
}

/// Rams go on last: they are kept greased and clean.
fn ram(s: &mut Slab, x: f32) {
    s.window([x - 12.0, 7.0, x + 12.0, 112.0], |s| {
        let off = &s.x - x;
        let bay = s.y.gt(23.0) * s.y.lt(111.0);
        s.mix(smooth(8.6, 8.4, off.abs()) * &bay, [0.05, 0.05, 0.052], 0.7, 0.3);
        s.z = s.even(-3.6).or(off.abs().lt(8.5) * bay, &s.z);
        let m = tube(s, [x, 5.6, -0.25], [22.0, 99.0], 0.0);
        s.mix(m, shaded([0.56, 0.565, 0.57], 0.35 + 0.65 * (&off / 5.7).round()), 0.2, 1.0);
        for (y0, y1, r) in [(8.2, 16.4, 9.8), (17.2, 21.2, 8.3), (98.0, 107.0, 5.9), (107.4, 110.8, 9.3)] {
            let m = gland(s, [x, r, 0.0], [y0, y1], 0.35, 0.5);
            let ring = 1.0 - 0.3 * smooth(0.25, 0.1, ((&s.y - y0) % 3.2 - 1.6).abs());
            s.mix(m, shaded(COPPER, ring * (0.45 + 0.75 * (&off / (r + 0.1)).round())), 0.3, 0.95);
        }
    });
}

/// Collar with rounded ends; gives back its mask.
fn gland(s: &mut Slab, shape: [f32; 3], [y0, y1]: [f32; 2], deep: f32, edge: f32) -> Field {
    let m = tube(s, shape, [y0, y1], 0.0);
    s.z -= deep * &m * smooth(edge, 0.0, (&s.y - y0).min(y1 - &s.y));
    m
}

// ---- steel doors ----
/// Latch: a stepped housing with two copper pins running into a keeper.
fn shutter_pins(s: &mut Slab, x0: f32, x1: f32, y: f32, drop: f32) {
    let mid = f32::midpoint(x0, x1);
    s.window([x0 - 2.0, y - 2.0, x1 + 2.0, y + 20.0], |s| {
        let housing = facet(s, &[[x0, y], [x1, y], [x1, y + 3.0], [x1 - 1.3, y + 4.5], [x0 + 1.3, y + 4.5], [x0, y + 3.0]]);
        bevel(s, &housing, 0.0, 0.5);
        for x in [mid - 2.0, mid + 2.0] {
            s.sink(s.rect([x - 1.0, y + 4.2, x + 1.0, y + 4.5 + drop], 0.2), -2.8, 0.25);
            let m = tube(s, [x, 0.65, -0.5], [y + 4.0, y + 4.5 + drop], 0.0);
            s.mix(m, COPPER, 0.28, 0.95);
        }
        let keeper = s.rect([x0 + 0.8, y + 4.5 + drop, x1 - 0.8, y + 7.5 + drop], 0.2);
        bevel(s, &keeper, -0.1, 0.5);
        s.hue(inside(keeper), [0.5, 0.5, 0.51]);
    });
    rivets(s, [mid - 2.0, mid + 2.0], [y + 2.0], 0.5, 0.05);
}

/// Narrow milled groove ending in a round pin.
fn keyway(s: &mut Slab, x: f32, y0: f32, y1: f32) {
    s.window([x - 2.0, y0 - 2.0, x + 2.0, y1 + 1.0], |s| {
        let d = s.rect([x - 0.45, y0, x + 0.45, y1], 0.4);
        s.sink(&d, -2.4, 0.25);
        s.mix(smooth(0.0, -0.2, d), [0.07, 0.07, 0.07], 0.8, 0.3);
        s.bolt(x, y0, 0.75, 0.4);
    });
}

/// Brushed stainless, flat rather than dished, in two tempers.
fn sheet(s: &mut Slab) {
    steel_wall(s, 999.0, false);
    s.z = s.even(-0.75);
    s.tint(0.05 * s.grain(3.0, 1.0, 1.0, 0.01));
}

/// Raised border round a field, with a groove between.
fn border(s: &mut Slab, at: Rect, top: f32) {
    let field = s.rect(at, 0.3);
    bevel(s, &-&field, top, 0.9);
    s.z = s.even(-2.0).or(field.abs().lt(0.25), &s.z);
}

/// Steel cargo door carrying the company plate.
pub fn cargo(s: &mut Slab) {
    sheet(s);
    border(s, [25.5, 8.5, 105.0, 89.0], -0.25);
    for x in [33.5, 49.5, 65.5, 81.5, 97.5] {
        keyway(s, x, 12.5, 22.5);
        keyway(s, x, 85.0, 93.0);
    }
    for (y0, y1) in [(68.6, 70.6), (71.6, 74.0)] {
        part(s, [26.0, y0, 104.5, y1], -0.1, [0.52, 0.525, 0.53], 0.4);
    }
    for x in [40.5, 57.5, 72.5, 88.5] {
        shutter_pins(s, x - 4.3, x + 4.3, 74.3, 5.0);
    }
    for x in [30.0, 48.8, 64.8, 80.5, 97.0] {
        slit(s, [x - 1.6, 77.5, x + 1.6, 78.4], -1.8);
    }
    s.window([94.0, 23.0, 128.0, 66.0], |s| {
        // Hinge: three knuckles on a copper-lined pin.
        s.z = s.even(-2.6).or(s.rect([94.5, 24.0, 113.0, 65.0], 0.2).lt(0.0), &s.z);
        for x in steps(96.0, 113.0, 2.1) {
            let m = tube(s, [x, 1.0, -1.5], [24.0, 64.0], 0.0);
            s.mix(m, dim(COPPER, if x as i32 % 2 == 1 { 0.85 } else { 1.1 }), 0.35, 0.9);
        }
        for y in [24.0, 40.0, 55.0] {
            let d = s.rect([94.5, y, 113.0, y + 8.6], 0.3);
            bevel(s, &d, 0.0, 0.7);
            s.mix(inside(d), [0.5, 0.505, 0.51], 0.3, 1.0);
        }
    });
    for y in [24.0, 40.0, 55.0] {
        keyway(s, 99.2, y + 3.0, y + 7.0);
        keyway(s, 110.3, y + 3.0, y + 7.0);
    }
    s.weather(Wear { chips: 0.25, rust: 0.35, grime: 0.6, scratches: 190.0, runs: 9.0 });
    company_plate(s);
}

fn company_plate(s: &mut Slab) {
    const ENAMEL: Rgb = [0.31, 0.235, 0.135];
    let plate = s.rect([17.0, 24.0, 94.6, 64.0], 0.3);
    bevel(s, &plate, 0.0, 0.35);
    let enamel = shaded(ENAMEL, 1.0 + 0.05 * s.noise(3.0, 1.1) + 0.04 * s.noise(14.0, 1.7));
    let face = inside(&plate);
    s.mix(&face, enamel, 0.42, 0.0);

    let mut art = Art::on(s);
    let mark = |art: &mut Art| {
        for (x0, x1) in [(38.0, 69.0), (63.0, 92.0)] {
            art.ellipse([x0, 33.0, x1, 48.0], true);
        }
    };
    mark(&mut art);
    art.block([39.0, 42.0, 53.0, 60.0], 4.5, true); // U
    art.block([43.0, 30.0, 49.0, 56.3], 2.4, false);
    art.block([78.0, 50.0, 96.0, 60.0], 4.5, true); // C
    art.block([82.0, 53.0, 98.0, 57.0], 1.8, false);
    art.block([90.0, 49.0, 97.0, 61.0], 0.0, false);
    art.block([38.0, 41.0, 54.0, 50.0], 0.0, false);
    art.polygon(&[[59.0, 60.0], [66.0, 50.0], [72.0, 50.0], [72.0, 60.0], [68.0, 60.0], [68.0, 57.4], [65.2, 57.4], [63.4, 60.0]], true); // A
    art.polygon(&[[66.3, 54.9], [68.0, 52.4], [68.0, 54.9]], false);
    mark(&mut art); // over the tops of the letters
    art.polygon(&[[58.5, 37.0], [58.5, 44.0], [77.0, 40.5]], false);

    let rub = smooth(1.3, 1.7, s.noise(5.0, 1.1) + 0.4 * s.noise(0.9, 0.7));
    let mark = art.mask(s) * &face * (1.0 - 0.9 * &rub);
    s.mix(&mark, [0.60, 0.49, 0.345], 0.5, 0.0);
    s.z -= 0.1 * mark;
    let scar = s.lines(70, (2.0, 9.0), (-30.0, 30.0)) * &face;
    s.mix(0.6 * scar + 0.8 * rub * smooth(1.5, 0.4, -&plate) * face, [0.5, 0.5, 0.5], 0.35, 0.9);
    rivets(s, [19.5, 92.0], [26.5, 61.5], 0.8, 0.0);
    for x in [19.5, 92.0] {
        for y in [26.5, 61.5] {
            s.mix(inside(s.disc(x, y, 0.8)), [0.45, 0.45, 0.45], 0.3, 1.0);
        }
    }
}

/// Small brushed door with a latch.
pub fn shutter(s: &mut Slab) {
    sheet(s);
    border(s, [8.5, 8.5, 56.5, 64.0], -0.2);
    part(s, [9.0, 57.0, 56.0, 59.2], -0.15, [0.5, 0.505, 0.51], 0.4);
    for x in [16.5, 24.5, 32.5, 40.5, 48.5] {
        keyway(s, x, 11.6, 21.0);
        keyway(s, x, 61.0, 68.0);
    }
    s.window([44.0, 30.0, 64.0, 46.0], |s| {
        let d = s.rect([46.0, 32.5, 63.0, 41.0], 0.3);
        bevel(s, &d, 0.0, 0.7);
        s.hue(inside(d), [0.5, 0.505, 0.51]);
    });
    keyway(s, 50.5, 35.5, 39.0);
    keyway(s, 60.5, 35.5, 39.0);
    shutter_pins(s, 46.0, 55.0, 41.5, 6.0);
    s.weather(Wear { chips: 0.2, rust: 0.3, grime: 0.6, scratches: 190.0, runs: 8.0 });
}

/// Galvanised sheet behind a heavy painted casting with six windows.
pub fn crate_door(s: &mut Slab) {
    sheet(s);
    s.z = s.even(-2.6);
    const WINDOWS: [[[f32; 2]; 4]; 6] = [
        [[6.0, 6.0], [22.5, 13.0], [22.5, 14.3], [6.0, 14.3]],
        [[58.0, 6.0], [58.0, 14.3], [41.5, 14.3], [41.5, 13.0]],
        [[22.0, 6.0], [42.0, 6.0], [36.5, 10.5], [27.5, 10.5]],
        [[6.0, 25.0], [21.0, 25.0], [21.0, 32.5], [6.0, 46.5]],
        [[43.0, 25.0], [58.0, 25.0], [58.0, 46.5], [43.0, 32.5]],
        [[27.5, 37.5], [36.5, 37.5], [55.5, 58.0], [8.5, 58.0]],
    ];
    let open = WINDOWS.iter().fold(s.even(f32::MAX), |d, w| d.min(facet(s, w)));
    let casting = (-open).max(s.rect([0.2, 0.2, 63.8, 64.0], 0.5));
    bevel(s, &casting, 0.0, 0.9);
    let pits = smooth(1.6, 2.3, s.noise(1.0, 0.7));
    let face = inside(casting);
    s.z -= &face * (0.16 * &pits - 0.03 * s.noise(1.2, 0.8));
    let shade = 1.0 + 0.05 * s.noise(10.0, 1.5) + 0.05 * s.noise(0.7, 0.5);
    const TONE: Rgb = [0.40, 0.31, 0.235];
    s.mix(&face, shaded(TONE, &shade), 0.55, 0.0);
    s.stain(0.5 * face * pits, shaded(dim(TONE, 0.5), shade), 0.9);
    rivets(s, [3.0, 61.0], [3.0, 19.5, 35.0, 50.0, 61.0], 0.9, 0.0);
    for (x, y) in [(31.9, 20.0), (24.0, 20.0), (40.0, 20.0), (18.0, 43.0), (46.0, 43.0)] {
        rivets(s, [x], [y], 1.1, 0.0);
    }
    metal_part(s, [0.2, 64.8, 63.8, 71.8], -0.2, [0.47, 0.475, 0.48], 0.6, 0.95);
    slit(s, [2.0, 68.0, 62.0, 69.0], -1.4);
    s.weather(Wear { chips: 0.8, rust: 0.5, scratches: 130.0, runs: 9.0, ..WEAR });
}

const OLIVE: Rgb = [0.33, 0.35, 0.25];
const PALE: Rgb = [0.50, 0.49, 0.38];

/// Exit door: turbine above a warning window, hoses slung either side, rams, lamps and a light tube.
pub fn exit_lock(s: &mut Slab) {
    s.z -= 3.8;
    s.fill([0.035, 0.035, 0.032]);
    s.rough = s.even(0.6);
    part(s, [0.4, 0.4, 62.0, 71.6], -3.1, [0.075, 0.075, 0.068], 0.5);
    for (x0, x1) in [(6.5, 11.5), (52.5, 57.5)] {
        // Cylinder heads.
        metal_part(s, [x0, 2.0, x1, 16.0], -1.2, OLIVE, 1.2, 0.5);
        for y in steps(4.0, 15.0, 2.2) {
            slit(s, [x0 + 0.8, y, x1 - 0.8, y + 0.9], -2.2);
        }
    }
    for x in [4.0, 59.5] {
        let m = tube(s, [x, 1.3, -0.9], [1.0, 19.0], 0.0);
        s.mix(m, PALE, 0.32, 0.9);
    }
    metal_part(s, [14.0, 0.5, 49.5, 23.5], -1.6, dim(OLIVE, 0.8), 1.0, 0.5);
    for (x0, x1) in [(14.2, 17.8), (45.4, 49.0)] {
        metal_part(s, [x0, 7.0, x1, 21.5], -0.4, PALE, 0.7, 0.8);
    }
    metal_part(s, [13.0, 0.4, 50.0, 5.5], -0.5, dim(PALE, 0.9), 0.8, 0.5);
    turbine(s);
    s.window([23.0, 24.0, 41.0, 34.0], |s| {
        // Fluted neck.
        let m = tube(s, [31.5, 7.8, -1.0], [24.5, 34.0], 0.0);
        s.mix(m, OLIVE, 0.35, 0.8);
        s.z -= 0.5 * smooth(0.3, 0.1, (&s.x % 2.2 - 1.1).abs()) * (&s.x - 31.5).abs().lt(7.0);
    });
    for flip in [false, true] {
        let at = |x: f32| if flip { 63.0 - x } else { x };
        let outer =
            [(12.0, 15.0), (8.5, 21.0), (5.2, 27.0), (4.4, 33.0), (5.5, 39.0), (9.0, 45.0), (14.0, 50.0), (19.0, 53.0)].map(|(x, y)| [at(x), y]);
        hose(s, &outer, Hose { r: 2.5, top: -0.1, tone: PALE, ripple: 1.7, metal: 0.6 });
        let inner = [(14.2, 31.0), (13.3, 36.0), (14.8, 41.0), (17.0, 45.0)].map(|(x, y)| [at(x), y]);
        hose(s, &inner, Hose { r: 1.5, top: -0.9, tone: OLIVE, ripple: 0.0, metal: 0.8 });
        hose(s, &[[at(20.3), 32.0], [at(20.3), 37.0]], Hose { r: 0.8, top: -0.5, tone: PALE, ripple: 0.0, metal: 0.9 });
        let span = |a: f32, b: f32| (at(a).min(at(b)), at(a).max(at(b)));
        let (x0, x1) = span(0.5, 14.0);
        metal_part(s, [x0, 53.5, x1, 60.0], -0.7, dim(OLIVE, 1.1), 1.3, 0.6);
        let (x0, x1) = span(1.5, 12.0);
        slit(s, [x0, 61.0, x1, 62.5], -3.4);
    }
    warning_window(s);
    metal_part(s, [16.5, 54.5, 46.5, 64.0], -0.5, OLIVE, 0.8, 0.6);
    for x in steps(18.2, 46.0, 3.9) {
        metal_part(s, [x, 51.5, x + 1.7, 56.0], -0.1, PALE, 0.4, 0.9);
    }
    for y in [58.0, 60.2, 62.4] {
        slit(s, [18.5, y, 44.5, y + 0.8], -2.0);
    }
    s.window([0.0, 63.0, 64.0, 72.0], |s| {
        let d = facet(s, &[[3.0, 73.0], [3.0, 69.0], [6.5, 65.3], [56.5, 65.3], [60.0, 69.0], [60.0, 73.0]]);
        bevel(s, &d, -0.2, 1.0);
        s.mix(inside(d), dim(PALE, 0.95), 0.35, 0.8);
        let well = s.rect([7.0, 68.0, 56.0, 80.0], 0.3);
        s.sink(&well, -0.9, 0.4);
        s.z -= 0.35 * smooth(0.45, 0.2, (&s.x % 2.0 - 1.0).abs()) * well.lt(-0.4);
    });
    rams_and_tanks(s);
    s.tint(0.05 * s.noise(10.0, 1.5) + 0.04 * s.noise(0.7, 0.5));
    s.weather(Wear { chips: 0.3, rust: 0.4, grime: 0.8, scratches: 90.0, runs: 7.0 });
    for x in [76.2, 88.3] {
        lights(s, [31.8, 39.6].map(|y| [x + 1.9, y + 2.2, x + 8.7, y + 4.3]), 0.4, 0.3);
    }
    strip(s, &[[114.0, 3.0, 125.5, 69.0]], WHITE, [112.0, 128.0]);
    rivets(s, [112.9, 126.9], [2.0, 20.0, 36.0, 52.0, 70.0], 0.55, 0.3);
}

fn turbine(s: &mut Slab) {
    s.window([17.0, 0.0, 46.0, 25.0], |s| {
        let (u, v) = ((&s.x - 31.5) / 11.6, (&s.y - 11.2) / 9.6);
        let (r, turn) = (u.hypot(&v), v.atan2(&u));
        let rim = ((&r - 0.92).abs() - 0.13) * 10.0;
        let bowl = (&r - 0.82) * 10.0;
        s.sink(&bowl, -3.5, 0.4);
        s.mix(smooth(0.0, -0.3, bowl), [0.05, 0.05, 0.048], 0.5, 0.5);
        let blade = smooth(0.1, 0.42, (turn * 11.0 + 3.0 * &r).sin()) * r.gt(0.3) * r.lt(0.78);
        s.z += 1.5 * &blade;
        s.mix(blade, dim(OLIVE, 1.1), 0.35, 0.9);
        s.raise((&r - 0.3) * 10.0, -0.7, 1.5);
        s.mix(smooth(0.31, 0.29, r), PALE, 0.3, 0.9);
        s.raise(&rim, 0.0, 1.2);
        s.mix(inside(rim), PALE, 0.3, 0.95);
    });
    for k in 0..10 {
        let a = k as f32 * PI / 5.0;
        rivets(s, [31.5 + 10.7 * a.cos()], [11.2 + 8.9 * a.sin()], 0.55, 0.0);
    }
}

fn warning_window(s: &mut Slab) {
    s.window([18.0, 31.0, 45.0, 51.0], |s| {
        let d = s.rect([20.5, 32.8, 42.5, 49.2], 3.5);
        bevel(s, &d, 0.0, 0.9);
        s.mix(inside(d), PALE, 0.32, 0.9);
        let glass = s.rect([22.8, 35.2, 40.2, 47.0], 2.0);
        s.sink(&glass, -0.9, 0.35);
        let band = ((&s.x - 31.5) + 0.95 * (&s.y - 41.1)).abs() * 0.72 - 3.4;
        let m = smooth(-0.05, -0.3, glass);
        s.mix(&m, [0.27, 0.17, 0.085], 0.2, 0.0);
        let band = m * inside(band);
        s.mix(&band, [0.95, 0.66, 0.06], 0.2, 0.0);
        s.shine(0.05 * band);
    });
}

fn rams_and_tanks(s: &mut Slab) {
    let lay = |s: &mut Slab, shape: [f32; 3], span: [f32; 2], tone: &dyn Fn(&Slab) -> Paint, rough: f32, metal: f32| {
        let m = tube(s, shape, span, 0.0);
        let tone = tone(s);
        s.mix(m, &tone, rough, metal);
    };
    let flat = |rgb: Rgb| move |s: &Slab| Paint(rgb.map(|c| s.even(c)));
    for x in [69.3, 105.5] {
        lay(s, [x, 1.9, -0.6], [0.0, 72.0], &flat(PALE), 0.22, 1.0);
        for (y0, y1, r) in [(0.0, 4.5, 3.0), (28.5, 33.0, 3.0), (34.5, 36.5, 2.6), (52.0, 59.5, 3.1), (66.0, 72.0, 2.7)] {
            let m = gland(s, [x, r, 0.0], [y0, y1], 0.4, 0.4);
            s.mix(m, OLIVE, 0.35, 0.8);
        }
    }
    for x in [83.8, 92.0] {
        let bright = move |s: &Slab| shaded([0.62, 0.61, 0.55], 0.35 + 0.65 * (from_column(s, x) / 4.0).round());
        lay(s, [x, 3.9, -0.2], [0.0, 24.5], &bright, 0.16, 1.0);
        lay(s, [x, 4.05, -0.1], [24.5, 31.0], &flat(OLIVE), 0.4, 0.6);
        for y in [6.0, 24.3] {
            lay(s, [x, 4.1, 0.0], [y, y + 1.3], &flat(dim(OLIVE, 0.7)), 0.35, 0.9);
        }
    }
    for x in [79.4, 83.4, 91.4, 95.4] {
        lay(s, [x, 0.95, -0.8], [46.0, 72.0], &flat(PALE), 0.22, 1.0);
        for y in [55.0, 63.0] {
            lay(s, [x, 1.45, -0.5], [y, y + 3.0], &flat(COPPER), 0.3, 0.9);
        }
    }
    for x in [76.2, 88.3] {
        for y in [31.8, 39.6] {
            metal_part(s, [x, y, x + 10.6, y + 6.6], -0.3, PALE, 0.6, 0.9);
            slit(s, [x + 1.4, y + 1.3, x + 9.2, y + 5.3], -1.0);
        }
    }
}
