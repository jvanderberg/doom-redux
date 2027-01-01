//! Recipes for the rest of the shareware episode: stone, slime works, machinery, displays and switches.

use std::f32::consts::{PI, TAU};

use super::base::{
    BROWN, GREEN, RED, WHITE, casing, circuit, cladding, corroded, corrugated, dark_plate, from_column, from_row, grown, lamp, lug, mossy, rack,
    steps, switch_plate, vent,
};
use super::doors::facet;
use super::field::{Field, Hue, Paint, Rgb, dim, shaded, smooth};
use super::lettering::Art;
use super::slab::{Rect, Slab, WEAR, Wear};

pub const BLUE: Rgb = [0.10, 0.20, 1.0];
pub const LIME: Rgb = [0.25, 1.0, 0.35];
pub const AMBER: Rgb = [1.0, 0.5, 0.1];
const SLIME: Rgb = [0.10, 0.46, 0.05];
pub const STONE: Rgb = [0.34, 0.34, 0.335];
pub const SLATE: Rgb = [0.185, 0.19, 0.195];
pub const LEDGES: [[f32; 2]; 2] = [[64.0, 71.5], [120.0, 127.6]];

// ---- rust and slime ----
/// Glowing waste that has crept up from the bottom edge.
pub fn slime_foot(s: &mut Slab, tall: f32) {
    let up = s.h - &s.y;
    let edge = tall * (0.55 + 0.2 * s.grain(9.0, 1.3, 1.0, 0.6) + 0.1 * s.noise(1.5, 1.0)).clip(0.1, 1.2);
    let wet = smooth(1.5, -1.0, &up - &edge);
    s.z += 0.3 * &wet * (1.0 + 0.3 * s.noise(2.0, 1.2));
    s.mix(&wet * 0.95, shaded(SLIME, (1.0 + 0.35 * s.noise(4.0, 1.3)).clip(0.3, 2.0)), 0.12, 0.0);
    s.shine(wet * (0.03 + 0.11 * smooth(0.0, 1.0, (&edge - up) / &edge)));
}

/// Thick plate that has rusted all over, flaking in sheets.
pub fn rusted(s: &mut Slab) {
    let flake = s.noise(13.0, 1.5);
    s.z += -0.9 + 0.10 * s.noise(22.0, 1.8) + 0.16 * smooth(0.1, 0.35, &flake) + 0.12 * smooth(0.9, 1.1, &flake);
    s.z -= 0.3 * smooth(1.5, 2.4, s.noise(1.7, 0.9));
    s.fill([0.235, 0.155, 0.085]);
    s.tint(0.13 * s.noise(28.0, 1.8) + 0.10 * s.grain(3.0, 1.2, 1.0, 0.07) + 0.07 * s.noise(0.7, 0.6));
    s.rough = s.even(0.88);
    s.hue(0.55 * smooth(0.2, 0.9, flake), s.rusty(0.72));
    s.mix(0.6 * smooth(0.5, 1.5, s.grain(20.0, 1.7, 1.0, 0.3)), [0.115, 0.105, 0.095], 0.55, 0.6);
    s.stain(0.8 * s.hollows(0.5), [0.05, 0.035, 0.025], 0.95);
}

/// Armour of mossy cast pads, four to a row, each sitting on a heavy foot.
pub fn scales(s: &mut Slab) {
    s.z -= 3.3;
    for y in steps(0.0, s.h, 32.0) {
        for x in steps(0.0, s.w, 16.0) {
            s.window([x, y, x + 16.0, y + 32.0], |s| {
                lug(s, [x + 1.7, y + 1.0, x + 14.3, y + 23.0], -1.0, 1.6, 1.1);
                s.sink(s.rect([x + 4.3, y + 3.6, x + 11.7, y + 20.5], 1.2), -1.65, 0.7);
                lug(s, [x + 2.6, y + 24.2, x + 13.4, y + 31.0], -0.15, 1.2, 1.5);
            });
        }
    }
    s.z += 0.07 * s.noise(9.0, 1.7) + 0.04 * s.noise(1.2, 0.9);
    s.fill([0.20, 0.205, 0.165]);
    s.metal = s.even(0.35);
    s.tint(0.08 * s.noise(18.0, 1.7) + 0.06 * s.grain(2.0, 1.1, 1.0, 0.08));
    let grow = smooth(-0.5, 0.7, 0.8 * s.grain(9.0, 1.4, 1.0, 0.3) + 0.25 * s.noise(0.9, 0.8) + 0.5 * s.z.lt(-1.2));
    s.mix(0.85 * &grow, mossy(s, [0.115, 0.165, 0.06]), 0.8, 0.0);
    s.z += 0.07 * grow * s.noise(0.6, 0.8);
    s.mix(smooth(-2.6, -3.1, &s.z), [0.05, 0.05, 0.042], 0.9, 0.0);
    s.weather(Wear { chips: 0.5, rust: 0.55, runs: 10.0, scratches: 40.0, ..WEAR });
}

/// A barred drain pouring glowing waste down the pads.
pub fn outflow(s: &mut Slab, step: usize) {
    scales(s);
    let fall = s.grain(5.0, 1.2, 1.0, 0.16);
    let fall = fall.rolled(step * fall.h / 3);
    let wave = 2.2 * s.grain(12.0, 1.6, 1.0, 0.3);
    let (rim, mouth) = (s.rect([12.0, 62.0, 52.0, 100.0], 2.0), s.rect([14.0, 64.0, 50.0, 98.0], 1.5));
    s.raise(&rim, -0.3, 0.8);
    s.mix(smooth(0.1, -0.1, rim), [0.2, 0.19, 0.175], 0.5, 0.7);
    s.sink(&mouth, -3.8, 0.4);
    s.mix(smooth(0.0, -0.4, mouth), [0.02, 0.022, 0.016], 0.9, 0.0);
    let side = (&s.x - 32.0).abs() - 17.0 + wave * 0.6 * smooth(90.0, 120.0, &s.y);
    let wet = smooth(0.6, -0.6, side) * smooth(84.0, 90.0, &s.y + 2.0 * &fall);
    s.z = (&s.z + (-1.0 + 0.35 * &fall * 0.5 - &s.z) * &wet).or(wet.gt(0.02), &s.z);
    s.mix(&wet, shaded(SLIME, (1.1 + 0.4 * &fall).clip(0.35, 2.2)), 0.08, 0.0);
    s.shine(wet * (0.2 + 0.11 * fall).clip(0.04, 0.6));
    for x in [20.0, 28.0, 36.0, 44.0] {
        let d = (&s.x - x).abs();
        let bar = d.lt(1.5) * s.y.gt(62.0) * s.y.lt(99.0);
        s.z = s.z.max(-0.9 + 0.5 * (&d / 1.5).round()).or(&bar, &s.z);
        s.mix(smooth(1.55, 1.4, d) * &bar, [0.17, 0.15, 0.13], 0.5, 0.8);
        s.glow *= 1.0 - bar;
    }
}

/// Rust-streaked wall with a row of bracket lugs along the top.
pub fn lugged(s: &mut Slab) {
    rusted(s);
    s.z = (&s.z - 0.6).or(s.y.lt(33.0), &s.z);
    for x in steps(8.0, s.w, 16.0) {
        let slope = ((&s.y - 8.0) / 14.0).clip(0.0, 1.0);
        let d = s.rect([x - 4.0, 7.0, x + 4.0, 23.0], 0.8);
        let lifted = &s.z + (-1.6 + 1.5 * slope - &s.z) * smooth(0.0, -0.6, &d);
        s.z = s.z.max(lifted).or(d.lt(0.0), &s.z);
        s.bolt(x, 28.0, 0.9, 0.5);
    }
    let flange = (&s.y - 34.0).abs();
    s.z = s.z.max(-0.35 - 0.5 * smooth(1.0, 1.8, &flange)).or(flange.lt(1.8), &s.z);
    s.weather(Wear { chips: 0.5, rust: 0.7, runs: 26.0, scratches: 40.0, ..WEAR });
}

/// Rusted screen with openings cut right through; `slots` gives the distance to them.
pub fn grille(s: &mut Slab, header: f32, slots: impl Fn(&Slab) -> Field) {
    if header > 20.0 {
        lugged(s);
    } else {
        rusted(s);
        s.z = s.z.max(-0.4).or((&s.y - header).abs().lt(1.0), &s.z);
        s.weather(Wear { chips: 0.5, rust: 0.7, scratches: 40.0, ..WEAR });
    }
    let d = slots(s);
    let lip = smooth(2.2, 1.7, &d);
    s.z = &s.z + (-0.25 * (1.0 - 0.3 * smooth(0.8, 0.0, &d)) - &s.z) * &lip;
    s.mix(0.75 * lip, [0.30, 0.27, 0.235], 0.42, 0.8);
    s.z -= 1.5 * smooth(0.45, 0.0, &d);
    s.mix(smooth(0.35, 0.05, &d), [0.06, 0.05, 0.04], 0.9, 0.0);
    s.gone = s.gone.max(d.lt(0.0));
}

/// Parallel slots at 45 degrees with softened ends, within a rectangle.
pub fn slant(s: &Slab, [left, top, right, bottom]: Rect) -> Field {
    const R: f32 = 1.6;
    s.x.zip(&s.y, |x, y| {
        let u = ((x + y).rem_euclid(32.0) - 16.0).abs() * std::f32::consts::FRAC_1_SQRT_2 - 5.6 + R;
        let v = (top - y).max(y - bottom).max(left - x).max(x - right) + R;
        u.max(0.0).hypot(v.max(0.0)) + u.max(v).min(0.0) - R
    })
}

/// Square window crossed by diagonal bars.
pub fn brace(s: &Slab, flip: f32) -> Field {
    let bars = 4.2 - ((&s.x - 32.0 + flip * (&s.y - 32.0) + 16.0) % 32.0 - 16.0).abs() * std::f32::consts::FRAC_1_SQRT_2;
    s.rect([10.0, 11.0, 54.0, 53.0], 1.5).max(bars)
}

// ---- stone ----
/// Board-marked concrete, with ledges, blowholes, cracks and water stains.
pub fn cast(s: &mut Slab, rgb: Rgb, ledges: &[[f32; 2]], damp: f32) {
    const BOARDS: f32 = 16.0;
    let grain = s.grain(2.2, 1.1, 1.0, 0.03);
    let lifts: Vec<f32> = (0..(s.w / BOARDS) as usize).map(|_| s.uniform(-0.12, 0.12)).collect();
    let lift = s.x.map(|x| lifts[(x / BOARDS) as usize % lifts.len()]);
    let across = &s.x % BOARDS;
    let line = across.min(BOARDS - &across) + 0.07 * s.noise(4.0, 1.2);
    s.z += -1.0 + &lift + 0.06 * s.noise(24.0, 2.0) + 0.035 * &grain + 0.02 * s.noise(1.0, 0.8);
    s.z -= 0.22 * smooth(0.35, 0.05, line);
    let worn = s.noise(5.0, 1.3);
    for &[y0, y1] in ledges {
        s.raise((y0 - &s.y).max(&s.y - y1) + 0.22 * worn.max(0.0), -0.12, 0.7);
    }
    let pores = 0.6 * smooth(2.6, 3.1, s.noise(1.1, 0.8)) + smooth(2.6, 2.9, s.noise(2.6, 1.0));
    let spall = smooth(2.3, 2.45, s.noise(11.0, 1.45));
    let crack = smooth(0.028, 0.0, s.noise(44.0, 1.7).abs()) * smooth(0.3, 1.0, s.noise(40.0, 2.0));
    s.z -= 0.3 * &pores + 0.5 * &crack + &spall * (0.35 + 0.08 * s.noise(1.0, 0.9));
    s.fill(rgb);
    s.tint(0.8 * lift + 0.10 * s.noise(28.0, 1.8) + 0.05 * grain + 0.035 * s.noise(0.7, 0.5));
    s.rough = s.even(0.86);
    let source = smooth(0.5, 1.6, s.grain(7.0, 1.2, 1.0, 0.6));
    let source = source
        * if ledges.is_empty() {
            0.6 * smooth(0.8, 2.0, s.noise(9.0, 1.2))
        } else {
            smooth(2.0, 0.0, ledges.iter().fold(s.even(f32::MAX), |d, l| d.min((&s.y - l[1]).abs())))
        };
    let wet = s.drip(&source, 15.0);
    let streak = (0.5 + 0.4 * s.grain(1.8, 1.0, 1.0, 0.04)).clip(0.0, 1.0);
    let damp = damp * (wet * streak * 1.3 + 0.55 * smooth(0.3, 1.8, s.grain(26.0, 1.8, 1.0, 0.6)));
    s.stain(damp, [rgb[0] * 0.34, rgb[1] * 0.32, rgb[2] * 0.27], 0.68);
    s.stain(spall * 0.7, [rgb[0] * 1.16 + 0.02, rgb[1] * 1.16 + 0.01, rgb[2] * 1.16], 0.95);
    s.stain(0.9 * crack + 0.6 * pores.clip(0.0, 1.0), dim(rgb, 0.25), 0.95);
}

pub fn courses(w: f32, h: f32, [first, tall, wide]: [f32; 3], offsets: &[f32]) -> Vec<Rect> {
    let rows = (h / tall).round_ties_even() as usize;
    (0..rows)
        .flat_map(|i| {
            let (x0, y) = (offsets[i % offsets.len()], first + i as f32 * tall);
            steps(0.0, w, wide).map(move |x| [x + x0, y, x + x0 + wide, y + tall])
        })
        .collect()
}

/// Basket pattern: pairs of bricks, every other pair turned.
pub fn weave(brick: f32) -> Vec<Rect> {
    let n = (64.0 / (2.0 * brick)) as i32;
    (0..n * n)
        .flat_map(|k| {
            let (i, j) = (k % n, k / n);
            let (x, y) = (i as f32 * 2.0 * brick, j as f32 * 2.0 * brick);
            let (dx, dy) = if (i + j) % 2 == 1 { (brick, 0.0) } else { (0.0, brick) };
            let size = [2.0 * brick - dx, 2.0 * brick - dy];
            [[x, y, x + size[0], y + size[1]], [x + dx, y + dy, x + dx + size[0], y + dy + size[1]]]
        })
        .collect()
}

pub struct Masonry {
    pub rects: Vec<Rect>,
    pub rgb: Rgb,
    pub moss: f32,
    /// Radius of the corners, and half the width of the joints.
    pub r: f32,
    pub gap: f32,
    pub polish: f32,
}

impl Masonry {
    pub fn new(rects: Vec<Rect>, rgb: Rgb, polish: f32) -> Self {
        Self { rects, rgb, polish, moss: 0.0, r: 0.9, gap: 0.55 }
    }
}

/// Dressed blocks with worn arrises, chipped corners and dark joints.
pub fn masonry(s: &mut Slab, Masonry { rects, rgb, moss, r, gap, polish }: &Masonry) {
    let mut edge = s.even(-99.0);
    let (mut tone, mut slope) = (s.even(0.0), s.even(0.0));
    for &rect in rects {
        let d = s.rect(grown(rect, -gap), *r);
        let inside = d.lt(0.2);
        let [x0, y0, x1, y1] = rect;
        let dx = (&s.x - f32::midpoint(x0, x1) + s.w / 2.0) % s.w - s.w / 2.0;
        let dy = (&s.y - f32::midpoint(y0, y1) + s.h / 2.0) % s.h - s.h / 2.0;
        tone = s.even(s.uniform(-1.0, 1.0)).or(&inside, &tone);
        slope = (s.uniform(-0.008, 0.008) * dx + s.uniform(-0.008, 0.008) * dy).or(&inside, &slope);
        edge = edge.max(-d);
    }
    edge += 0.14 * s.noise(3.0, 1.2);
    s.z -= 2.7;
    s.raise(-&edge, -0.4, 1.1);
    let hewn = s.grain(3.5, 1.2, 1.0, 0.25);
    let solid = edge.gt(0.0);
    let (face, bed) = (slope + 0.07 * &tone + 0.07 * &hewn + 0.05 * s.noise(9.0, 1.6), 0.1 * s.noise(1.0, 0.8));
    s.z += face.or(&solid, bed);
    let chip = smooth(1.1, 1.9, s.noise(5.0, 1.2)) * smooth(3.5, 0.5, &edge) * &solid;
    let pits = smooth(1.7, 2.4, s.noise(1.5, 0.9)) * edge.gt(0.6);
    s.z -= 0.8 * &chip + 0.25 * &pits;
    s.fill(*rgb);
    s.tint(0.15 * tone + 0.10 * s.noise(18.0, 1.7) + 0.05 * hewn + 0.04 * s.noise(0.7, 0.6));
    s.rough = s.even(0.84);
    s.hue(0.7 * smooth(1.2, 0.2, &edge) * solid, dim(*rgb, 1.25));
    if *polish > 0.0 {
        s.stain(*polish * smooth(0.1, 1.4, s.noise(20.0, 1.8)) * smooth(0.5, 2.5, &edge), dim(*rgb, 1.25), 0.38);
    }
    s.stain(0.6 * pits + 0.35 * chip, dim(*rgb, 0.5), 0.95);
    s.stain(smooth(0.25, -0.15, edge), dim(*rgb, 0.3), 0.95);
    if *moss > 0.0 {
        let growth = 0.75 * s.grain(13.0, 1.4, 1.0, 0.3) + 0.25 * s.noise(1.0, 0.8) + 0.6 * s.hollows(1.2);
        let grow = smooth(0.9 - moss, 1.5 - moss, growth);
        s.z += 0.1 * &grow * (1.0 + 0.4 * s.noise(0.5, 0.7));
        s.stain(grow * 0.88, mossy(s, [0.14, 0.175, 0.07]), 0.85);
    }
}

pub struct Gravel {
    pub across: usize,
    pub rgb: Rgb,
    pub soil: Rgb,
    pub buried: f32,
    pub spread: f32,
}

/// Bends a surface a little, so that what is laid out on it is less regular.
fn wobble(s: &mut Slab, by: f32, size: f32, beta: f32) {
    (s.x, s.y) = (&s.x + by * s.noise(size, beta), &s.y + by * s.noise(size, beta));
}

/// Loose stones of two sizes, half sunk in dirt.
pub fn gravel(s: &mut Slab, Gravel { across, rgb, soil, buried, spread }: Gravel) {
    wobble(s, 0.4, 5.0, 2.4);
    s.z = -2.6 + 0.3 * s.noise(9.0, 1.6) + 0.12 * s.noise(0.9, 0.7);
    let dirt = s.z.clone();
    s.fill(soil);
    s.tint(0.15 * s.noise(10.0, 1.5) + 0.12 * s.noise(0.7, 0.5));
    s.rough = s.even(0.95);
    for n in [across * 2, across] {
        let stones = s.stones(n, n, 0.9);
        let (edge, own) = (stones.edge, stones.own);
        let size = s.w / n as f32;
        let up = (&edge / (size * 0.42)).clip(0.0, 1.0);
        let dome = (1.0 - up).round();
        let top = &dirt + (0.35 + 0.9 * &own) * size * 0.32 * dome + 0.05 * s.noise(1.1, 1.0);
        let on = (&own * 7.13 % 1.0).gt(buried) * top.gt(&s.z) * edge.gt(0.12);
        s.z = top.or(&on, &s.z);
        let tone = (1.0 + spread * (own * 2.0 - 1.0) + 0.10 * s.noise(1.3, 0.9)).clip(0.3, 2.0);
        s.stain(on * smooth(0.1, 0.5, edge), shaded(rgb, tone), 0.72);
    }
    s.stain(0.75 * s.hollows(1.0), dim(soil, 0.35), 0.95);
    s.z = s.z.min(-0.05);
}

/// Worn green-stained cobbles.
pub fn cobbles(s: &mut Slab) {
    wobble(s, 0.8, 9.0, 2.2);
    let stones = s.stones(6, 6, 0.75);
    let (edge, own) = (stones.edge, stones.own);
    s.z = s.even(-2.3);
    s.raise(0.5 - &edge, -0.35, 2.8);
    s.z += 0.09 * s.noise(3.0, 1.2) + 0.25 * (&own - 0.5) * edge.gt(0.5) + 0.01 * (&own * 9.0 % 1.0 - 0.5) * (stones.dx + stones.dy);
    s.z = s.z.min(-0.02);
    s.fill([0.27, 0.275, 0.20]);
    s.tint(0.5 * (own - 0.5) + 0.10 * s.noise(8.0, 1.5) + 0.07 * s.noise(0.8, 0.6));
    s.rough = s.even(0.78);
    s.hue(0.5 * smooth(0.6, 1.5, s.noise(7.0, 1.3)), [0.34, 0.24, 0.15]);
    let grow = smooth(-0.2, 0.8, 0.5 * s.noise(10.0, 1.5) + 0.2 * s.noise(0.9, 0.8) + 1.1 * smooth(2.2, 0.4, &edge) - 0.3);
    s.z += 0.12 * &grow * (1.0 + 0.5 * s.noise(0.5, 0.7));
    s.stain(0.9 * grow, shaded([0.13, 0.18, 0.06], (1.0 + 0.3 * s.noise(0.9, 0.8)).clip(0.3, 2.0)), 0.9);
    s.stain(0.7 * smooth(0.5, 0.0, edge), [0.05, 0.05, 0.03], 0.95);
}

/// Ground concrete: stone chips show in the worn face, saw cuts divide it, hairlines run between them.
pub fn screed(s: &mut Slab, rgb: Rgb, joints: &[f32]) {
    let broom = s.grain(0.9, 0.7, 1.0, 0.03);
    let stones = s.stones(44, 44, 0.95);
    s.z += -0.5 + 0.04 * s.noise(20.0, 2.0) + 0.02 * &broom + 0.02 * s.noise(0.5, 0.5);
    let cut = joints.iter().fold(from_column(s, 0.0), |d, &y| d.min(from_row(s, y)));
    let nicks = 0.5 * s.noise(2.5, 1.0).max(0.0) * smooth(1.6, 0.3, &cut);
    s.z -= 1.5 * smooth(0.42, 0.24, cut - 0.3 * nicks);
    let pores = smooth(2.5, 3.0, s.noise(0.9, 0.7));
    let crack = smooth(0.016, 0.0, s.noise(40.0, 1.7).abs()) * smooth(0.5, 1.2, s.noise(36.0, 2.0));
    s.z -= 0.3 * &pores + 0.45 * &crack;
    s.fill(rgb);
    let shown = smooth(0.12, 0.3, stones.edge) * stones.own.gt(0.45) * smooth(-0.8, 0.6, s.noise(12.0, 1.3) + 0.5 * s.noise(1.5, 0.9));
    s.hue(0.75 * &shown, shaded(rgb, 0.5 + stones.own));
    s.tint(0.05 * s.noise(28.0, 1.7) + 0.035 * broom + 0.05 * s.noise(0.4, 0.3));
    s.rough = 0.82 - 0.14 * shown;
    let scuffs = s.lines(90, (1.0, 9.0), (0.0, 360.0));
    s.stain(0.3 * scuffs, dim(rgb, 1.35), 0.6);
    let spill = s.noise(15.0, 1.35) + 0.25 * s.noise(1.0, 0.7);
    let rim = smooth(0.12, 0.0, (&spill - 1.4).abs()) * smooth(1.2, 1.4, &spill);
    s.stain(0.28 * smooth(1.35, 1.55, &spill) + 0.3 * rim, dim(rgb, 0.35), 0.5);
    s.stain(crack + 0.6 * pores + smooth(-1.0, -1.7, &s.z), dim(rgb, 0.18), 0.95);
}

/// Pinkish floor paint trowelled on thin and scraped through to a green undercoat.
pub fn render_coat(s: &mut Slab) {
    let (drag, patch) = (s.slanting(2.2, 0.9, 1.0, 0.07), s.slanting(9.0, 1.2, 1.0, 0.35));
    let flake = 0.55 * patch + 0.5 * &drag + 0.35 * s.noise(0.8, 0.6);
    let gone = smooth(0.42, 0.52, &flake);
    s.z += -0.35 - 0.16 * &gone + 0.03 * &drag + 0.025 * s.noise(0.5, 0.5);
    s.fill([0.42, 0.335, 0.27]);
    s.hue(&gone, [0.315, 0.325, 0.235]);
    s.hue(0.6 * smooth(0.95, 1.1, flake), [0.27, 0.262, 0.24]);
    s.tint(0.05 * drag + 0.05 * s.noise(18.0, 1.6) + 0.05 * s.noise(0.45, 0.4));
    s.rough = 0.78 + 0.1 * gone;
    s.stain(0.5 * s.hollows(0.3), [0.10, 0.09, 0.07], 0.95);
    s.stain(0.35 * s.lines(120, (1.0, 10.0), (30.0, 60.0)), [0.5, 0.46, 0.40], 0.6);
}

/// Coarse woven matting.
pub fn sacking(s: &mut Slab) {
    let (u, v) = ((&s.x * PI).sin(), (&s.y * PI).sin());
    let over = (&u * &v).gt(0.0);
    let fibre = s.grain(0.5, 0.6, 1.0, 0.1).or(&over, s.grain(0.5, 0.6, 0.1, 1.0));
    s.z += -0.9 + 0.35 * u.abs().sqrt().or(&over, v.abs().sqrt()) + 0.04 * &fibre + 0.04 * s.noise(9.0, 1.6);
    s.fill([0.39, 0.30, 0.215]);
    s.tint(0.10 * &fibre + 0.04 * s.noise(14.0, 1.6) + 0.08 * (2.0 * over - 1.0));
    s.rough = s.even(0.95);
    s.hue(0.8 * s.hollows(0.3), [0.12, 0.085, 0.055]);
    let worn = smooth(1.5, 1.8, s.noise(7.0, 1.1) + 0.5 * fibre);
    s.z -= 0.2 * &worn;
    s.hue(0.6 * worn, [0.17, 0.135, 0.10]);
}

/// Cast floor panel with two columns of raised treads.
pub fn slotted(s: &mut Slab, rgb: Rgb, moss: f32) {
    s.z -= 1.5;
    for (x0, x1) in [(2.0, 30.0), (34.0, 62.0)] {
        for y in steps(0.0, 64.0, 8.0) {
            lug(s, [x0, y + 1.5, x1, y + 6.3], -0.5, 2.3, 1.2);
        }
    }
    s.z += 0.05 * s.noise(8.0, 1.6);
    s.fill(rgb);
    s.tint(0.08 * s.noise(18.0, 1.7) + 0.05 * s.noise(1.0, 0.7));
    s.rough = s.even(0.6);
    if moss > 0.0 {
        s.stain(0.7 * smooth(0.6 - moss, 1.3 - moss, s.noise(12.0, 1.5) + 0.3 * s.noise(1.0, 0.8)), [0.29, 0.34, 0.22], 0.8);
    }
    s.weather(Wear { chips: 0.5, rust: 0.7, ..WEAR });
}

/// Four pressed panels with big round corners.
pub fn trays(s: &mut Slab, rgb: Rgb) {
    s.z -= 2.4;
    for x in [0.0, 32.0] {
        for y in [0.0, 32.0] {
            lug(s, [x + 1.5, y + 1.5, x + 30.5, y + 30.5], -0.5, 6.0, 2.2);
            s.sink(s.rect([x + 6.0, y + 6.0, x + 26.0, y + 26.0], 4.0), -1.1, 1.2);
        }
    }
    s.fill(rgb);
    s.tint(0.08 * s.noise(18.0, 1.7) + 0.04 * s.noise(1.0, 0.7));
    s.rough = s.even(0.5);
    s.weather(Wear { chips: 0.5, rust: 0.8, ..WEAR });
}

/// Two ribbed mats held in steel frames.
pub fn treads(s: &mut Slab, turned: bool) {
    if turned {
        std::mem::swap(&mut s.x, &mut s.y);
    }
    s.z -= 0.35;
    s.fill([0.40, 0.40, 0.405]);
    (s.metal, s.rough) = (s.even(1.0), s.even(0.36));
    s.tint(0.06 * s.noise(12.0, 1.6) + 0.05 * s.grain(0.5, 0.4, 0.1, 1.0));
    for y in [2.0, 34.0] {
        let d = s.rect([3.0, y + 1.0, 61.0, y + 27.0], 1.0);
        s.sink(&d, -1.6, 0.4);
        let rib = 0.8 * smooth(0.75, 0.35, (&s.y % 2.0 - 1.0).abs());
        s.z = (-1.6 + &rib).or(d.lt(-0.6), &s.z);
        s.mix(smooth(-0.1, -0.5, d), shaded([0.155, 0.11, 0.06], 0.6 + 0.6 * rib), 0.75, 0.0);
        for x in [1.6, 62.4] {
            s.bolt(x, y + 14.0, 0.8, 0.3);
        }
    }
    s.weather(Wear { chips: 0.15, rust: 0.5, ..WEAR });
}

// ---- pipes and machines ----
/// Which way a pipe lies.
#[derive(Clone, Copy, PartialEq)]
pub enum Lie {
    Upright,
    Across,
}

/// Round pipe lying on the surface: middle, radius, height, from where to where along it, and the length of its
/// ripples if it has any. Gives back its mask.
pub fn pipe(s: &mut Slab, lie: Lie, [middle, r, top]: [f32; 3], [from, to]: [f32; 2], ripple: f32) -> Field {
    let (d, along) = if lie == Lie::Across { (from_row(s, middle), &s.x) } else { (from_column(s, middle), &s.y) };
    let mut mask = s.even(0.0);
    for (i, (z, mask)) in s.z.v.iter_mut().zip(&mut mask.v).enumerate() {
        let (d, along) = (d.v[i], along.v[i]);
        let wide = if ripple > 0.0 { r * (1.0 - 0.14 * (0.5 - 0.5 * (along * TAU / ripple).cos())) } else { r };
        if d < wide && along >= from && along <= to {
            let lift = top - r.min(2.6) * (1.0 - (1.0 - (d / wide).powi(2)).sqrt());
            *z = z.max(lift);
            *mask = f32::from(u8::from(*z <= lift + 1e-3));
        }
    }
    mask
}

pub fn tube(s: &mut Slab, shape: [f32; 3], span: [f32; 2], ripple: f32) -> Field {
    pipe(s, Lie::Upright, shape, span, ripple)
}

/// Service wall: hoses, risers, thin conduits and a few panels.
pub fn pipework(s: &mut Slab, bottom: f32, rgb: Rgb) {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Hose,
        Thin,
        Panel,
        Fat,
    }
    use Kind::{Fat, Hose, Panel, Thin};
    const KINDS: [Kind; 9] = [Hose, Thin, Panel, Fat, Thin, Hose, Fat, Panel, Thin];
    s.z -= 3.6;
    s.fill(dim(rgb, 0.55));
    s.rough = s.even(0.7);
    let mut x = 0.0;
    let mut i = s.below(3);
    let tones = [rgb, [rgb[0], rgb[1] * 0.86, rgb[2] * 0.74], [rgb[0] * 0.72, rgb[1] * 0.92, rgb[2] * 0.72], dim(rgb, 0.78)];
    while x < s.w - 0.1 {
        let mut kind = KINDS[i % KINDS.len()];
        i += 1;
        let mut w = match kind {
            Hose => 10.0,
            Thin => 9.0,
            Panel => 26.0,
            Fat => 12.0,
        };
        if s.w - x - w < 9.0 {
            w = s.w - x;
            kind = if kind == Panel && w < 20.0 { Thin } else { kind };
        }
        let tone = s.pick(tones);
        s.window([x, 0.0, x + w, bottom], |s| match kind {
            Hose | Fat => {
                let (r, hose) = ((w / 2.0 - 0.5).min(5.5), kind == Hose);
                let m = tube(s, [x + w / 2.0, r, -0.2], [0.0, bottom], if hose { 2.6 } else { 0.0 });
                s.mix(m, dim(tone, if hose { 0.85 } else { 1.0 }), if hose { 0.55 } else { 0.42 }, 0.15);
                if !hose {
                    for y in steps(s.uniform(3.0, 20.0), bottom, 24.0) {
                        let m = tube(s, [x + w / 2.0, r + 0.5, 0.0], [y, y + 4.5], 0.0);
                        s.mix(m, dim(tone, 0.8), 0.4, 0.5);
                    }
                }
            }
            Thin => {
                let n = (w / 2.9) as usize;
                for k in 0..n {
                    let m = tube(s, [x + (k as f32 + 0.5) * w / n as f32, 1.3, -1.2 - 0.5 * (k % 2) as f32], [0.0, bottom], 0.0);
                    s.mix(m, tones[(k + i) % 4], 0.45, 0.2);
                }
                for y in steps(s.uniform(4.0, 20.0), bottom - 4.0, 30.0) {
                    let d = lug(s, [x + 0.3, y, x + w - 0.3, y + 3.0], -0.6, 0.5, 0.4);
                    s.mix(smooth(0.0, -0.1, d), dim(rgb, 0.7), 0.5, 0.4);
                }
            }
            Panel => {
                for y in steps(0.0, bottom, 32.0) {
                    service_panel(s, [x, y, x + w, y + 32.0], tone);
                }
            }
        });
        x += w;
    }
    s.tint(0.07 * s.noise(18.0, 1.7) + 0.06 * s.grain(2.2, 1.1, 1.0, 0.08));
    s.stain(0.45 * smooth(0.7, 1.5, s.grain(8.0, 1.3, 1.0, 0.1)), [0.24, 0.33, 0.24], 0.75);
    s.weather(Wear { chips: 0.6, runs: 20.0, scratches: 50.0, ..WEAR });
}

/// Cover plate with a vent, a stack of bars or a valve wheel.
fn service_panel(s: &mut Slab, at: Rect, tone: Rgb) {
    let [x, y, x1, _] = at;
    let d = lug(s, grown(at, -0.8), -1.5, 1.2, 0.8);
    s.mix(smooth(0.0, -0.2, d), tone, 0.55, 0.0);
    match s.below(3) {
        0 => vent(s, [x + 5.0, y + 7.0, x1 - 5.0, y + 24.0]),
        1 => {
            for yy in [y + 9.0, y + 16.0, y + 23.0] {
                let m = pipe(s, Lie::Across, [yy, 1.5, -0.5], [x + 3.0, x1 - 3.0], 0.0);
                s.mix(m, dim(tone, 0.85), 0.42, 0.3);
            }
            for xx in [x + 5.0, x1 - 5.0] {
                lug(s, [xx - 1.5, y + 5.0, xx + 1.5, y + 27.0], -0.25, 0.7, 0.6);
            }
        }
        _ => {
            let mid = f32::midpoint(x, x1);
            s.sink(s.rect([x + 4.0, y + 5.0, x1 - 4.0, y + 27.0], 2.0), -2.3, 0.7);
            s.raise((s.away(mid, y + 16.0) - 5.0).abs() - 1.1, -0.5, 1.0);
            for spoke in [[mid - 5.0, y + 15.3, mid + 5.0, y + 16.7], [mid - 0.7, y + 11.0, mid + 0.7, y + 21.0]] {
                s.raise(s.rect(spoke, 0.5), -0.8, 0.6);
            }
        }
    }
    for xx in [x + 2.4, x1 - 2.4] {
        for yy in [y + 2.6, y + 29.4] {
            s.bolt(xx, yy, 0.7, 0.35);
        }
    }
}

/// Pipes above, lugged brown sheeting below.
pub fn pipe_base(s: &mut Slab) {
    let pixels = s.original.take();
    pipework(s, 66.0, [0.43, 0.32, 0.215]);
    s.original = pixels;
    s.window([0.0, 66.0, s.w, s.h], |s| {
        s.z = s.even(-2.4);
        for x in steps(0.0, s.w, 16.0) {
            lug(s, [x + 0.5, 96.0, x + 15.5, 127.5], -0.6, 1.0, 0.9);
            lug(s, [x + 4.5, 76.0, x + 11.5, 91.0], -0.3, 1.0, 1.4);
        }
        for y in [69.0, 93.5] {
            lug(s, [-8.0, y - 2.0, s.w + 8.0, y + 2.0], -0.2, 0.8, 0.8);
            for x in steps(8.0, s.w, 16.0) {
                s.bolt(x, y, 0.9, 0.4);
            }
        }
        s.fill([0.40, 0.30, 0.20]);
        s.rough = s.even(0.6);
    });
    s.weather(Wear { chips: 0.5, rust: 0.7, scratches: 40.0, ..WEAR });
}

pub struct Hose {
    pub r: f32,
    pub top: f32,
    pub tone: Rgb,
    pub ripple: f32,
    pub metal: f32,
}

/// Pipe following a path, rounded at the bends.
pub fn hose(s: &mut Slab, points: &[[f32; 2]], Hose { r, top, tone, ripple, metal }: Hose) {
    let mut mask = s.even(0.0);
    for i in 0..s.z.v.len() {
        let (x, y) = (s.x.v[i], s.y.v[i]);
        let (mut best, mut along, mut run) = (99.0f32, 0.0, 0.0);
        for pair in points.windows(2) {
            let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
            let (dx, dy) = (x1 - x0, y1 - y0);
            let length = dx.hypot(dy).max(1e-3);
            let t = (((x - x0) * dx + (y - y0) * dy) / (length * length)).clamp(0.0, 1.0);
            let d = (x - x0 - t * dx).hypot(y - y0 - t * dy);
            if d < best {
                (best, along) = (d, run + t * length);
            }
            run += length;
        }
        let wide = if ripple > 0.0 { r * (1.0 - 0.13 * (0.5 - 0.5 * (along * TAU / ripple).cos())) } else { r };
        if best < wide {
            let lift = top - r.min(2.0) * (1.0 - (1.0 - (best / wide).powi(2)).sqrt());
            if lift > s.z.v[i] {
                s.z.v[i] = lift;
                mask.v[i] = 1.0;
            }
        }
    }
    s.mix(mask, tone, 0.38, metal);
}

/// One machine part filling a rectangle.
fn unit(s: &mut Slab, at: Rect, tone: Rgb) {
    let [x0, y0, x1, y1] = at;
    let (w, h, cx, cy) = (x1 - x0, y1 - y0, f32::midpoint(x0, x1), f32::midpoint(y0, y1));
    let top = s.uniform(-1.9, -0.5);
    let kind = s.below(7);
    s.window(at, |s| {
        if kind == 0 && w.min(h) > 12.0 {
            circuit(s, grown(at, -2.0));
            return;
        }
        if kind == 1 {
            // Parallel pipes.
            let (lie, long, from, span) = if h >= w { (Lie::Upright, w, x0, [y0, y1]) } else { (Lie::Across, h, y0, [x0, x1]) };
            let n = ((long / 3.2) as usize).max(2);
            for k in 0..n {
                let odd = (k % 2) as f32;
                let m = pipe(s, lie, [from + (k as f32 + 0.5) * long / n as f32, 1.35, top - 0.6 * odd], span, if k % 3 == 1 { 1.3 } else { 0.0 });
                s.mix(m, dim(tone, 0.75 + 0.3 * odd), 0.34, 0.85);
            }
            return;
        }
        if kind == 2 && w.min(h) > 10.0 {
            // Round housing.
            let r = w.min(h) / 2.0 - 1.2;
            let d = s.away(cx, cy);
            s.raise(&d - r, top, 1.6);
            for (k, ring) in [0.78, 0.5].into_iter().enumerate() {
                s.sink((&d - r * ring).abs() - 0.55, top - 1.2 - 0.3 * k as f32, 0.4);
            }
            s.mix(smooth(r, r - 0.2, d), tone, 0.33, 0.9);
            for k in 0..6 {
                let a = k as f32 * PI / 3.0;
                s.bolt(cx + 0.64 * r * a.cos(), cy + 0.64 * r * a.sin(), 0.6, 0.3);
            }
            let colour = s.pick([[1.0, 0.12, 0.08], LIME, AMBER]);
            let power = if s.chance() < 0.5 { 0.35 } else { 0.0 };
            lamp(s, cx, cy, r * 0.2, colour, power);
            return;
        }
        let d = lug(s, grown(at, -0.5), top, s.pick([0.5, 1.5, 3.0]), 1.0);
        s.mix(smooth(0.0, -0.2, d), tone, 0.42, 0.8);
        match kind {
            // Cooling fins.
            3 if w > h => {
                for a in steps(x0 + 2.0, x1 - 2.2, 1.7) {
                    s.sink(s.rect([a, y0 + 2.0, a + 0.9, y1 - 2.0], 0.3), -3.0, 0.25);
                }
            }
            3 => {
                for a in steps(y0 + 2.0, y1 - 2.2, 1.7) {
                    s.sink(s.rect([x0 + 2.0, a, x1 - 2.0, a + 0.9], 0.3), -3.0, 0.25);
                }
            }
            // Bolted cover with a pressed field.
            4 => {
                s.sink(s.rect(grown(at, -2.6), 1.2), top - 0.7, 0.6);
                for a in [x0 + 1.7, x1 - 1.7] {
                    for b in [y0 + 1.7, y1 - 1.7] {
                        s.bolt(a, b, 0.55, 0.3);
                    }
                }
            }
            // Gauge block.
            5 if w > 7.0 && h > 5.0 => {
                for a in steps(x0 + 2.6, x1 - 2.0, 3.2) {
                    let colour = s.pick([[1.0, 0.12, 0.08], LIME, AMBER, WHITE]);
                    let power = s.pick([0.0, 0.0, 0.3, 0.55]);
                    lamp(s, a, cy, 0.75, colour, power);
                }
            }
            // Stacked cylinder.
            _ => {
                for a in steps(y0 + 1.5, y1 - 2.0, 3.4) {
                    let m = pipe(s, Lie::Across, [a + 1.3, 1.35, (top + 0.9).min(0.0)], [x0 + 1.8, x1 - 1.8], 0.0);
                    s.mix(m, dim(tone, 0.8), 0.3, 0.95);
                }
            }
        }
    });
}

/// Cuts a rectangle up at random into pieces no smaller than `least`.
fn split(s: &Slab, at: Rect, least: f32) -> Vec<Rect> {
    let [x0, y0, x1, y1] = at;
    let (w, h) = (x1 - x0, y1 - y0);
    if w.max(h) < least * 2.0 || (w.max(h) < least * 3.2 && s.chance() < 0.35) {
        return vec![at];
    }
    let k = s.uniform(0.35, 0.65);
    let (a, b) = if w * s.uniform(0.8, 1.25) > h {
        let m = x0 + (k * w).round_ties_even();
        ([x0, y0, m, y1], [m, y0, x1, y1])
    } else {
        let m = y0 + (k * h).round_ties_even();
        ([x0, y0, x1, m], [x0, m, x1, y1])
    };
    let mut all = split(s, a, least);
    all.extend(split(s, b, least));
    all
}

/// Dense works: housings, boards, fins and pipes packed together, hoses slung across.
pub fn machinery(s: &mut Slab, tone: Rgb, least: f32) {
    s.z -= 3.8;
    s.fill([0.05, 0.05, 0.05]);
    // Each part takes the colour the original has there.
    let pixels = s.original.take();
    for cell in split(s, [0.0, 0.0, s.w, s.h], least) {
        let mut paint = dim(tone, s.uniform(0.6, 1.25));
        if let Some(pixels) = &pixels {
            let mut spot = pixels.inside(cell.map(|c| c as i32));
            let sum = |i: usize| pixels.v[i].iter().sum::<f32>();
            spot.sort_by(|&a, &b| sum(a).total_cmp(&sum(b)));
            let bright = &spot[spot.len() / 2..];
            let mean = [0, 1, 2].map(|c| bright.iter().map(|&i| pixels.v[i][c]).sum::<f32>() / bright.len() as f32);
            let lift = (0.33 / (mean.iter().sum::<f32>() / 3.0).max(0.2)).powf(0.6);
            paint = [0, 1, 2].map(|c| 0.35 * paint[c] + 0.65 * mean[c] * lift);
        }
        unit(s, cell, paint);
    }
    for _ in 0..((s.w * s.h / 2600.0) as usize).max(2) {
        let (x, y) = (s.uniform(6.0, s.w - 6.0), s.uniform(5.0, s.h * 0.6));
        let (xx, yy) = ((x + s.uniform(-36.0, 36.0)).clamp(5.0, s.w - 5.0), (y + s.uniform(24.0, 70.0)).min(s.h - 4.0));
        let (mid, r) = (s.uniform(y + 4.0, yy - 4.0), s.uniform(1.1, 2.3));
        let bend = ((xx - x) / 2.0).clamp(-5.0, 5.0);
        let path = [[x, y], [x, mid - bend.abs()], [x + bend, mid], [xx - bend, mid], [xx, mid + bend.abs()], [xx, yy]];
        let black = s.chance() < 0.5;
        let (colour, ripple, metal) = if black { ([0.05, 0.05, 0.055], 1.5, 0.0) } else { (dim(tone, 1.1), 0.0, 0.9) };
        hose(s, &path, Hose { r, top: -0.1, tone: colour, ripple, metal });
        for [a, b] in [path[0], path[5]] {
            let d = lug(s, [a - r - 0.9, b - 1.8, a + r + 0.9, b + 1.8], 0.0, 0.8, 0.7);
            s.mix(smooth(0.0, -0.1, d), dim(tone, 0.9), 0.3, 1.0);
        }
    }
    s.tint(0.06 * s.noise(12.0, 1.6) + 0.05 * s.noise(1.0, 0.7));
    s.weather(Wear { chips: 0.25, rust: 0.3, scratches: 60.0, runs: 8.0, ..WEAR });
}

/// Lamps with a rounded lens, set in polished steel between two columns.
pub fn strip(s: &mut Slab, tubes: &[Rect], rgb: Rgb, [x0, x1]: [f32; 2]) {
    const POWER: f32 = 0.75;
    let side = s.x.gt(x0) * s.x.lt(x1);
    s.z = s.even(-0.4).or(&side, &s.z);
    s.mix(&side, [0.30, 0.30, 0.305], 0.33, 0.95);
    s.glow *= 1.0 - side;
    for &at in tubes {
        s.window(grown(at, 1.0), |s| {
            s.sink(s.rect(at, 1.0), -1.8, 0.4);
            let r = ((at[2] - at[0]).min(at[3] - at[1]) / 2.0 - 1.1).max(0.6);
            let bulb = s.rect(grown(at, -1.0), r);
            s.raise(&bulb, -0.7, r);
            let core = smooth(0.1, -r, &bulb);
            s.mix(smooth(0.1, -0.15, &bulb), shaded(rgb, 0.75 + 0.25 * &core).plus(&(0.15 * core.squared())), 0.18, 0.0);
            s.shine(smooth(0.05, -0.6, bulb) * POWER * (0.6 + 0.4 * core));
        });
    }
}

pub fn lightwall(s: &mut Slab, tubes: &[Rect], rgb: Rgb) {
    strip(s, tubes, rgb, [0.0, 999.0]);
    s.weather(Wear { chips: 0.1, rust: 0.25, scratches: 80.0, ..WEAR });
    s.metal *= 1.0 - s.glow.gt(0.02);
}

/// Translucent red panels lit from behind.
pub fn furnace(s: &mut Slab) {
    s.z -= 1.6;
    s.fill([0.16, 0.05, 0.045]);
    s.metal = s.even(0.5);
    for y in [0.0, 64.0] {
        for x in [0.0, 32.0, 64.0, 96.0] {
            let d = lug(s, [x + 1.0, y + 1.0, x + 31.0, y + 63.0], -0.5, 1.5, 1.0);
            let lit = smooth(-0.2, -1.5, d);
            let band = 0.55 + 0.45 * ((&s.y - y - 32.0) / 32.0 * PI * 0.9).cos().squared();
            s.mix(&lit, shaded([1.0, 0.07, 0.035], 0.8 + 0.2 * &band), 0.25, 0.0);
            s.shine(lit * band * 0.42);
        }
    }
}

// ---- steel and displays ----
/// Satin stainless sheet, slightly dished between its seams.
pub fn steel_wall(s: &mut Slab, bays: f32, turned: bool) {
    let along = if turned { s.x.clone() } else { s.y.clone() };
    s.z += -0.55 + 0.3 * (&along / bays * TAU).cos();
    let along = along % bays;
    s.z -= 1.0 * smooth(0.35, 0.15, along.min(bays - &along));
    let grain = if turned { s.grain(0.35, 0.5, 0.01, 1.0) } else { s.grain(0.35, 0.5, 1.0, 0.01) };
    s.fill([0.46, 0.465, 0.475]);
    s.metal = s.even(1.0);
    s.tint(0.05 * &grain + 0.05 * s.noise(18.0, 1.7));
    s.rough = 0.31 + 0.05 * grain;
    s.weather(Wear { chips: 0.08, rust: 0.15, scratches: 130.0, ..WEAR });
}

#[derive(Clone, Copy, PartialEq)]
pub enum Show {
    Logo,
    Giant,
    Moon,
    Earth,
    Nebula,
    Chart,
    Map,
    Grid,
    Bars,
    Trace,
}

/// Lit glass: where it is, and the lines its picture is drawn in.
struct Tube {
    lit: Field,
    scan: Field,
    broad: Field,
    fine: Field,
}

impl Tube {
    fn put(&self, s: &mut Slab, mask: Field, rgb: impl Hue, power: f32) {
        let m = mask.clip(0.0, 1.0) * &self.lit;
        s.mix(&m, rgb, 0.08, 0.0);
        s.glow = (&s.glow * (1.0 - &m)).max(power * &m * &self.scan).or(m.gt(0.02), &s.glow);
    }

    /// Rows of made-up writing.
    fn text(&self, s: &mut Slab, [x, y]: [f32; 2], rows: usize, wide: f32) {
        const TALL: f32 = 1.7;
        let mut out = s.even(0.0);
        for j in 0..rows {
            let (mut a, y) = (x, y + j as f32 * TALL);
            while a < x + wide * s.uniform(0.5, 1.0) {
                let n = s.uniform(0.7, 2.4);
                out = out.max(smooth(0.06, -0.06, s.rect([a, y, (a + n).min(x + wide), y + TALL * 0.55], 0.1)));
                a += n + 0.5;
            }
        }
        self.put(s, out, LIME, 0.3);
    }

    /// A planet lit from the upper left: place and radius, its two colours, and how much of the second shows.
    fn ball(&self, s: &mut Slab, [bx, by, r]: [f32; 3], land: Rgb, sea: Rgb, level: f32) {
        let (dx, dy) = ((&s.x - bx) / r, (&s.y - by) / r);
        let rr = dx.hypot(&dy);
        let sun = (-0.55 * dx - 0.45 * dy + 0.7 * rr.round()).clip(0.0, 1.0);
        let t = smooth(level - 0.2, level + 0.2, &self.broad + 0.4 * &self.fine);
        let shade = (1.0 + 0.15 * &self.fine).clip(0.3, 1.8) * (0.06 + 0.94 * sun);
        let tone = Paint([0, 1, 2].map(|c| (land[c] * &t + sea[c] * (1.0 - &t)) * &shade));
        self.put(s, smooth(1.01, 0.99, &rr), tone, 0.3);
        self.put(s, 0.5 * smooth(1.12, 1.0, &rr) * smooth(0.97, 1.0, &rr), [0.4, 0.6, 1.0], 0.2);
    }
}

/// Recessed monitor showing one of several pictures.
pub fn display(s: &mut Slab, at: Rect, show: Show) {
    let (broad, fine) = (s.noise(14.0, 1.5), s.noise(4.0, 1.1));
    s.window(grown(at, 3.0), |s| {
        let d = s.rect(grown(at, 1.4), 1.4);
        s.raise(&d, -0.1, 0.5);
        s.mix(smooth(0.0, -0.2, d), [0.09, 0.09, 0.095], 0.4, 0.3);
        let glass = s.rect(at, 1.0);
        s.sink(&glass, -1.0, 0.4);
        let lit = smooth(-0.2, -0.6, glass);
        s.mix(&lit, [0.008, 0.012, 0.016], 0.07, 0.0);
        let tube = Tube { lit, scan: 0.72 + 0.28 * (&s.y * PI * 4.0).cos(), broad: s.view(&broad), fine: s.view(&fine) };
        picture(s, &tube, at, show);
    });
}

fn picture(s: &mut Slab, tube: &Tube, [x0, y0, x1, y1]: Rect, show: Show) {
    let (w, h, cx, cy) = (x1 - x0, y1 - y0, f32::midpoint(x0, x1), f32::midpoint(y0, y1));
    let bar = |s: &Slab, x: f32, y: f32, wide: f32, tall: f32| smooth(0.05, -0.05, s.rect([x, y, x + wide, y + tall], 0.1));
    match show {
        Show::Logo => {
            let k = h / 1.9;
            let ring = |s: &Slab, x: f32| (s.away(x, y0 + k * 0.55) - k * 0.27).abs();
            let rings = ring(s, cx - k * 0.38).min(ring(s, cx + k * 0.38));
            tube.put(s, smooth(k * 0.10, k * 0.10 - 0.15, rings), BLUE, 0.5);
            tube.text(s, [x0 + w * 0.2, y0 + h * 0.62], 5, w * 0.25);
            tube.text(s, [x0 + w * 0.56, y0 + h * 0.62], 5, w * 0.25);
        }
        Show::Giant => {
            tube.ball(s, [cx + 2.0, cy - 2.0, h * 0.42], [0.85, 0.22, 0.10], [0.42, 0.05, 0.03], 0.0);
            for (k, tall) in [0.16, 0.32, 0.22, 0.12, 0.18, 0.1].into_iter().enumerate() {
                tube.put(s, bar(s, x0 + 3.0 + k as f32 * 2.6, y1 - 3.0 - tall * h, 1.8, tall * h), AMBER, 0.45);
            }
            tube.text(s, [x1 - 15.0, y1 - 10.0], 4, 12.0);
        }
        Show::Moon => {
            tube.ball(s, [cx, cy - 3.0, h * 0.38], [0.72, 0.50, 0.33], [0.45, 0.27, 0.17], 0.2);
            tube.text(s, [x0 + 3.0, y1 - 8.0], 3, 10.0);
            tube.text(s, [x1 - 14.0, y1 - 13.0], 5, 11.0);
        }
        Show::Earth => {
            tube.ball(s, [cx + 3.0, cy, h * 0.43], [0.30, 0.36, 0.16], [0.04, 0.13, 0.42], 0.35);
            let cloud = smooth(0.5, 1.3, &tube.fine + 0.5 * &tube.broad) * smooth(1.0, 0.85, s.away(cx + 3.0, cy) / (h * 0.43));
            tube.put(s, 0.8 * cloud, [0.85, 0.9, 0.95], 0.25);
            tube.text(s, [x0 + 2.0, y1 - 14.0], 6, 11.0);
            for k in 0..7 {
                tube.put(s, bar(s, x1 - 6.0, y1 - 5.0 - k as f32 * 2.7, 3.5, 2.0), RED, if k < 5 { 0.5 } else { 0.1 });
            }
        }
        Show::Nebula => {
            let gas = smooth(-0.2, 1.8, &tube.broad + 0.4 * &tube.fine);
            tube.put(s, gas.clone(), Paint([0.9 * &gas, 0.16 * gas.squared(), 0.20 * gas.squared()]), 0.28);
            tube.put(s, smooth(2.3, 2.8, &tube.fine), WHITE, 0.5);
            tube.text(s, [x1 - 16.0, y1 - 9.0], 4, 13.0);
        }
        Show::Chart => {
            let d = s.away(x1 - w * 0.27, y0 + h * 0.28);
            for k in 1..4 {
                tube.put(s, smooth(0.16, 0.04, (&d - k as f32 * h * 0.07).abs()), LIME, 0.35);
            }
            tube.put(s, smooth(1.4, 0.2, d), LIME, 0.5);
            tube.text(s, [x0 + 3.0, y0 + 4.0], 7, w * 0.35);
            for i in 0..4 {
                for j in 0..3 {
                    let (a, b) = (x0 + 4.0 + i as f32 * (w - 8.0) / 4.0, y0 + h * 0.56 + j as f32 * h * 0.13);
                    let cell = s.rect([a, b, a + (w - 8.0) / 4.0 - 1.2, b + h * 0.13 - 1.0], 0.2);
                    tube.put(s, smooth(0.1, 0.0, cell.abs()), BLUE, 0.4);
                    if s.chance() < 0.4 {
                        let colour = s.pick([LIME, AMBER, RED]);
                        tube.put(s, smooth(0.0, -0.1, cell + 0.5), colour, 0.28);
                    }
                }
            }
        }
        Show::Map => {
            let k = h * 0.11;
            for (a, b) in [(0.0, 0.0), (1.9, 0.0), (-1.9, 0.0), (0.0, 1.9), (0.0, -1.9), (2.9, -2.6), (-2.9, 2.6)] {
                let (dx, dy) = ((&s.x - cx - a * k).abs(), (&s.y - cy - b * k).abs());
                let r = dx.max(&dy) + 0.4 * dx.min(&dy);
                tube.put(s, smooth(k, k - 0.15, &r) * 0.45, LIME, 0.25);
                tube.put(s, smooth(0.25, 0.1, (r - k).abs()), LIME, 0.5);
            }
            tube.text(s, [x1 - 9.0, y0 + 3.0], 8, 7.0);
        }
        Show::Grid => {
            let step = h / 7.0;
            let line = |f: &Field, from: f32| ((f - from) % step - step / 2.0).abs();
            tube.put(s, smooth(0.18, 0.06, line(&s.x, x0).min(line(&s.y, y0))), LIME, 0.28);
            for _ in 0..5 {
                let across = ((w / step) as u32).max(2);
                let a = x0 + (s.below(across - 1) as f32 + 0.5) * step;
                let b = y0 + (s.below(5) as f32 + 1.5) * step;
                let cell = smooth(0.0, -0.1, s.rect([a, b, a + step, b + step], 0.1));
                let colour = s.pick([LIME, BLUE, AMBER]);
                tube.put(s, cell, colour, 0.3);
            }
        }
        Show::Bars => {
            for k in 0..((w - 6.0) / 2.6) as usize {
                let tall = (0.15 + 0.7 * (k as f32 * 1.7 + 0.6).sin().abs()) * (h - 7.0);
                tube.put(s, bar(s, x0 + 3.0 + k as f32 * 2.6, y1 - 3.0 - tall, 1.9, tall), if k % 3 > 0 { AMBER } else { RED }, 0.42);
            }
        }
        Show::Trace => {
            let wave = cy + h * 0.2 * ((&s.x - x0) * 0.9).sin() * (-((&s.x - cx) / (w * 0.3)).squared()).exp();
            tube.put(s, smooth(0.4, 0.15, (&s.y - wave).abs()), LIME, 0.5);
            tube.put(s, 0.5 * smooth(0.14, 0.04, ((&s.x - x0) % 4.0 - 2.0).abs()), [0.1, 0.4, 0.15], 0.1);
        }
    }
}

pub fn monitors(s: &mut Slab, views: &[(Rect, Show)]) {
    steel_wall(s, 64.0, false);
    for &(at, show) in views {
        display(s, at, show);
    }
}

/// Toothed rail a door runs in.
pub fn track(s: &mut Slab) {
    s.z -= 1.0;
    for y in steps(0.0, s.h, 4.0) {
        s.sink(s.rect([1.6, y + 0.8, 6.4, y + 3.2], 0.5), -3.2, 0.4);
    }
    s.fill([0.15, 0.15, 0.155]);
    (s.metal, s.rough) = (s.even(0.8), s.even(0.4));
    s.weather(Wear { chips: 0.5, rust: 0.6, ..WEAR });
}

/// Concrete with a painted guide stripe.
pub fn recessed(s: &mut Slab, rgb: Rgb) {
    cast(s, rgb, &[], 0.45);
    for top in [0.0, 64.0] {
        let panel = s.rect([9.0, top + 7.0, 55.0, top + 55.5], 0.4);
        s.sink(&panel, -2.1, 0.7);
        s.tint(-0.2 * smooth(0.0, -0.8, &panel));
        let lip = smooth(1.3, 0.9, (&panel - 0.9).abs());
        s.z += 0.16 * lip;
        let joint = smooth(0.55, 0.25, (&s.y - (top + 63.0)).abs());
        s.z -= 1.1 * &joint;
        s.stain(0.8 * joint, dim(rgb, 0.2), 0.95);
    }
    s.stain(0.5 * s.hollows(1.0), dim(rgb, 0.25), 0.9);
}

/// Concrete in two heavy courses; the upper edge of each dips once like a keystone.
pub fn banded(s: &mut Slab, rgb: Rgb) {
    cast(s, rgb, &[], 0.45);
    for (top, from, low, end) in [(0.0, 72.0, 24.0, 48.0), (56.0, 136.0, 80.0, 104.0)] {
        let band = (top + 0.7 - &s.y).max(&s.y - low);
        let key = facet(s, &[[from, low - 6.0], [from + 50.0, low - 6.0], [from + 41.0, low + 8.0], [from + 9.0, low + 8.0]]);
        s.raise(band.min(&key), -0.12, 0.7);
        let set = (low - &s.y).max(&s.y - end).max(-&key);
        s.tint(-0.22 * smooth(0.3, -0.6, &set));
        s.z -= 0.55 * smooth(0.3, -0.5, set);
        let groove = smooth(0.6, 0.25, (&s.y - (top + 0.3)).abs());
        s.stain(0.7 * groove, dim(rgb, 0.2), 0.95);
    }
    s.stain(0.55 * s.hollows(1.2), dim(rgb, 0.22), 0.9);
}

/// Two red straps with brass edging, let into grey stone.
pub fn runner(s: &mut Slab) {
    cast(s, [0.40, 0.40, 0.39], &[], 0.2);
    for x in [4.0, 16.0] {
        let strap = s.rect([x, -9.0, x + 7.6, 99.0], 0.1);
        let trim = s.rect([x - 0.7, -9.0, x + 8.3, 99.0], 0.1);
        s.raise(&trim, -0.3, 0.3);
        s.mix(smooth(0.06, -0.06, &trim), [0.45, 0.31, 0.11], 0.35, 0.95);
        s.sink(&strap, -0.9, 0.2);
        let rib = (&s.y * 4.4).sin();
        s.z += 0.1 * &rib * smooth(0.0, -0.3, &strap);
        s.mix(smooth(0.06, -0.06, &strap), shaded([0.42, 0.018, 0.012], 1.0 + 0.16 * rib), 0.55, 0.0);
    }
    s.stain(0.5 * s.hollows(0.8), [0.03, 0.025, 0.02], 0.9);
}

/// Worn black top dressing with two joints running across the corners.
pub fn tarmac(s: &mut Slab) {
    gravel(s, Gravel { across: 52, rgb: [0.17, 0.17, 0.168], soil: [0.07, 0.07, 0.07], buried: 0.5, spread: 0.35 });
    for at in [28.0, 92.0] {
        let d = (&s.x + &s.y - at).abs() * std::f32::consts::FRAC_1_SQRT_2;
        s.raise(&d - 2.4, -0.35, 0.5);
        s.mix(smooth(2.4, 2.1, &d), [0.20, 0.20, 0.21], 0.45, 0.8);
        s.z -= 0.6 * smooth(0.4, 0.2, d);
    }
}

pub fn red_line(s: &mut Slab) {
    cast(s, [0.40, 0.40, 0.39], &[], 0.35);
    let d = (&s.x - 87.5).abs() - 4.0 + 0.1 * s.noise(2.0, 1.0);
    let worn = (1.25 - 0.4 * s.noise(3.0, 1.0).max(0.0) - 0.3 * smooth(1.0, 2.0, s.noise(8.0, 1.2))).clip(0.0, 1.0);
    s.stain(smooth(0.1, -0.1, d) * worn, [0.34, 0.03, 0.025], 0.5);
}

/// Three-cornered warning plate screwed over whatever wall it hangs on.
pub fn poison(s: &mut Slab, top: f32) {
    let reach = facet(s, &[[1.5, top], [62.5, top], [32.0, top + 33.0]]);
    s.z = s.even(-0.7).or(reach.lt(0.5), &s.z);
    s.raise(&reach, 0.0, 0.5);
    s.mix(smooth(0.1, -0.1, &reach), [0.045, 0.045, 0.045], 0.45, 0.0);
    let y = top - 45.0;
    let mut art = Art::on(s);
    art.word("POISON", [32.0, y + 50.5], 8.0, 0.31);
    art.ellipse([27.0, y + 55.5, 37.0, y + 64.0], true);
    art.block([29.2, y + 62.0, 34.8, y + 66.5], 0.0, true);
    for x in [29.9, 34.1] {
        art.ellipse([x - 1.25, y + 58.5, x + 1.25, y + 61.4], false);
    }
    art.polygon(&[[32.0, y + 61.6], [31.2, y + 63.2], [32.8, y + 63.2]], false);
    for x in [30.6, 32.0, 33.4] {
        art.line([x, y + 64.3], [x, y + 66.5], 0.37, false);
    }
    for flip in [1.0, -1.0] {
        art.line([32.0 - 7.0 * flip, y + 66.0], [32.0 + 7.0 * flip, y + 71.0], 1.31, true);
    }
    let field = smooth(-1.7, -1.9, &reach);
    s.mix(&field, shaded([0.66, 0.43, 0.05], 1.0 + 0.06 * s.noise(9.0, 1.5)), 0.42, 0.0);
    s.mix(art.mask(s) * field, [0.045, 0.045, 0.045], 0.5, 0.0);
    let grit = smooth(1.1, 1.8, s.noise(6.0, 1.2)) * smooth(0.1, -0.2, reach);
    s.mix(0.85 * grit, s.rusty(0.8), 0.9, 0.0);
}

pub fn exit_sign(s: &mut Slab) {
    casing(s, &[[0.0, 0.0, 32.0, 16.0], [32.0, 0.0, 40.0, 16.0], [40.0, 0.0, 48.0, 16.0], [48.0, 0.0, 56.0, 16.0], [56.0, 0.0, 64.0, 16.0]]);
    let glass = s.rect([1.6, 1.8, 30.4, 14.2], 1.0);
    s.sink(&glass, -1.3, 0.3);
    let glass = smooth(-0.1, -0.3, glass);
    s.mix(&glass, [0.05, 0.004, 0.004], 0.15, 0.0);
    let mut art = Art::on(s);
    art.word("EXIT", [16.0, 8.2], 11.0, 0.44);
    let word = art.mask(s) * glass;
    s.mix(&word, RED, 0.2, 0.0);
    s.shine(0.75 * word);
    s.weather(Wear { chips: 0.3, rust: 0.2, scratches: 40.0, ..WEAR });
}

/// Push button in a small steel box; its colour before it is pressed is `dark`.
pub fn button(s: &mut Slab, on: bool, [cx, cy]: [f32; 2], half: f32, dark: Rgb) {
    s.repaint();
    let brush = 1.0 + 0.05 * s.grain(0.5, 0.5, 1.0, 0.02);
    let at = [cx - half, cy - 12.0, cx + half, cy + 12.0];
    s.window(grown(at, 2.0), |s| {
        let frame = s.rect(at, 1.5);
        let inside = frame.lt(0.0);
        s.z = s.even(-1.2).or(&inside, &s.z);
        s.raise(&frame, -0.1, 0.8);
        s.mix(smooth(0.1, -0.1, frame), shaded([0.42, 0.425, 0.43], s.view(&brush)), 0.34, 0.9);
        s.glow *= 1.0 - inside;
        for x in [at[0] + 2.0, at[2] - 2.0] {
            for y in [at[1] + 2.0, at[3] - 2.0] {
                s.bolt(x, y, 0.7, 0.1);
            }
        }
        let well = s.rect(grown(at, -3.6), 1.0);
        s.sink(&well, -1.8, 0.4);
        let cap = s.rect(grown(at, -4.4), 1.0);
        s.raise(&cap, if on { -1.3 } else { -0.25 }, 0.7);
        s.mix(smooth(-0.1, -0.3, well), [0.03, 0.03, 0.03], 0.8, 0.0);
        s.mix(smooth(0.0, -0.15, &cap), if on { [0.1, 1.0, 0.25] } else { dark }, 0.22, 0.0);
        s.shine(smooth(0.0, -1.0, cap) * if on { 0.6 } else { 0.05 });
    });
}

/// Steel plate with a heavy two-armed throw handle.
pub fn knife(s: &mut Slab, on: bool, cx: f32, cy: f32) {
    s.repaint();
    let brush = 1.0 + 0.05 * s.grain(0.5, 0.5, 1.0, 0.02);
    let at = grown([cx, cy, cx, cy], 16.0);
    s.window(grown(at, 2.0), |s| {
        switch_plate(s, at, &brush, -1.6, -0.8, 0.2);
        let d = s.rect([cx - 10.0, cy - 3.0, cx + 10.0, cy + 3.0], 1.0);
        s.sink(&d, -2.0, 0.5);
        s.mix(smooth(-0.1, -0.4, d), [0.03, 0.03, 0.03], 0.8, 0.0);
        let k = if on { -1.0 } else { 1.0 };
        let arm = [(-7.0, 0.0), (-7.0, 6.0), (-3.0, 9.0), (3.0, 9.0), (7.0, 6.0), (7.0, 0.0)].map(|(x, y)| [cx + x, cy + y * k]);
        hose(s, &arm, Hose { r: 1.4, top: -0.1, tone: [0.3, 0.3, 0.3], ripple: 0.0, metal: 1.0 });
        let grip = [[cx - 3.5, cy + 9.0 * k], [cx + 3.5, cy + 9.0 * k]];
        hose(s, &grip, Hose { r: 2.1, top: 0.0, tone: [0.32, 0.045, 0.03], ripple: 0.0, metal: 0.0 });
    });
}

/// Dark casing with an open board above.
pub fn panel(s: &mut Slab) {
    casing(s, &[[0.0, 0.0, 64.0, 64.0], [0.0, 64.0, 32.0, 128.0], [32.0, 64.0, 64.0, 128.0]]);
    circuit(s, [9.0, 8.0, 55.0, 55.0]);
    for x in [3.0, 61.0] {
        for y in [3.0, 61.0, 67.0, 125.0] {
            s.bolt(x, y, 0.75, 0.3);
        }
    }
    s.weather(Wear { chips: 0.35, rust: 0.12, scratches: 60.0, ..WEAR });
}

/// Brown cladding that has seen a fight, with a data slot, a vent and a service hatch.
pub fn shot_up(s: &mut Slab) {
    if let Some(pixels) = &mut s.original {
        for rect in [[0, 45, 128, 55], [66, 74, 94, 106]] {
            let plain = pixels.median(&pixels.inside(rect));
            pixels.blank(rect, plain);
        }
    }
    cladding(s, [0.46, 0.335, 0.235], None);
    let slot = [2.0, 46.8, 25.0, 52.6];
    let d = lug(s, grown(slot, 1.0), -0.3, 0.4, 0.4);
    s.mix(smooth(0.0, -0.1, d), [0.3, 0.3, 0.3], 0.4, 0.9);
    let hole = |s: &mut Slab, at: Rect, depth: f32, rgb: Rgb, rough: f32, metal: f32| {
        let d = s.rect(at, 0.3);
        s.sink(&d, depth, 0.25);
        s.mix(smooth(0.0, -0.2, d), rgb, rough, metal);
    };
    hole(s, slot, -1.8, [0.045, 0.05, 0.06], 0.3, 0.3);
    lamp(s, 19.0, 49.5, 0.8, WHITE, 0.5);
    for x in steps(33.5, 61.0, 2.4) {
        hole(s, [x, 47.5, x + 1.2, 53.5], -3.2, [0.04, 0.035, 0.03], 0.9, 0.0);
    }
    for y in [48.6, 52.2] {
        hole(s, [98.0, y - 0.5, 127.0, y + 0.5], -2.6, [0.05, 0.04, 0.03], 0.9, 0.0);
    }
    let hatch = s.rect([68.5, 78.0, 90.5, 102.5], 0.5);
    s.sink(&hatch, -2.6, 0.5);
    s.mix(smooth(0.0, -0.3, hatch), [0.10, 0.08, 0.06], 0.8, 0.0);
    let door = lug(s, [70.0, 80.0, 89.0, 100.5], -0.9, 0.4, 0.5);
    s.mix(smooth(0.0, -0.1, door), [0.36, 0.27, 0.19], 0.45, 0.2);
    for y in [81.0, 96.5] {
        let on = smooth(-0.06, 0.06, ((&s.x + &s.y) % 5.0 - 2.5).abs() - 1.25);
        let tone = Paint([(0.60, 0.55), (0.05, 0.55), (0.04, 0.53)].map(|(red, pale)| &on * red + (1.0 - &on) * pale));
        s.mix(smooth(0.05, -0.05, s.rect([70.6, y, 88.4, y + 3.0], 0.1)), tone, 0.5, 0.0);
    }
    for x in steps(74.0, 87.0, 3.0) {
        s.sink(s.rect([x - 0.4, 86.0, x + 0.4, 94.5], 0.3), -1.8, 0.25);
    }
    const HITS: [[f32; 2]; 18] = [
        [26.0, 38.0],
        [42.0, 58.0],
        [49.0, 63.0],
        [57.0, 76.0],
        [4.0, 88.0],
        [12.0, 91.0],
        [24.0, 87.0],
        [36.0, 85.0],
        [3.0, 96.0],
        [19.0, 97.0],
        [28.0, 96.0],
        [36.0, 95.0],
        [45.0, 97.0],
        [49.0, 90.0],
        [53.0, 99.0],
        [38.0, 105.0],
        [66.0, 89.0],
        [80.0, 75.0],
    ];
    for [x, y] in HITS {
        let r = s.uniform(0.6, 0.95);
        s.window(grown([x, y, x, y], 4.0), |s| {
            let d = s.away(x, y);
            s.z += 0.25 * smooth(2.4 * r, 1.3 * r, &d) - 2.2 * smooth(1.15 * r, 0.8 * r, &d);
            s.z = s.z.min(0.0);
            s.mix(smooth(2.3 * r, 1.5 * r, &d), [0.5, 0.5, 0.5], 0.35, 1.0);
            s.mix(smooth(1.1 * r, 0.9 * r, d), [0.02, 0.02, 0.02], 0.9, 0.0);
        });
    }
}

/// Brown cladding with two tall lamps in the upper half.
pub fn bay(s: &mut Slab) {
    cladding(s, BROWN, None);
    for x in [16.0, 48.0] {
        let d = lug(s, [x - 9.0, 1.0, x + 9.0, 71.0], -0.1, 2.0, 1.0);
        s.mix(smooth(0.0, -0.2, d), [0.33, 0.33, 0.335], 0.35, 0.9);
        s.window([x - 6.0, 2.0, x + 6.0, 70.0], |s| strip(s, &[[x - 5.0, 4.0, x + 5.0, 68.0]], WHITE, [0.0, 0.0]));
    }
    for x in [16.0, 48.0] {
        for y in [2.8, 69.2] {
            for dx in [-7.0, 7.0] {
                s.bolt(x + dx, y, 0.7, 0.2);
            }
        }
    }
}

// ---- floors with fittings ----
/// Desk top with a terminal and keypads, turned by some quarters.
pub fn console_top(s: &mut Slab, turns: usize) {
    casing(s, &[[0.0, 0.0, 64.0, 15.0], [0.0, 15.0, 64.0, 64.0]]);
    s.mix(s.y.gt(15.0), [0.42, 0.425, 0.43], 0.34, 0.9);
    for y in [4.0, 10.0] {
        for (x0, x1) in [(10.0, 17.0), (47.0, 54.0)] {
            s.window([x0 - 2.0, y - 3.0, x1 + 2.0, y + 3.0], |s| {
                let d = s.rect([x0, y - 1.0, x1, y + 1.0], 0.4);
                s.sink(&d, -1.5, 0.3);
                s.mix(smooth(0.0, -0.2, &d), BLUE, 0.15, 0.0);
                s.shine(0.4 * smooth(-0.1, -0.5, d));
            });
        }
    }
    display(s, [17.0, 20.0, 43.0, 39.0], Show::Grid);
    rack(s, [47.0, 19.0, 57.0, 41.0]);
    display(s, [7.0, 19.0, 13.0, 25.0], Show::Trace);
    display(s, [7.0, 28.0, 13.0, 34.0], Show::Chart);
    display(s, [7.0, 37.0, 13.0, 42.0], Show::Trace);
    s.weather(Wear { chips: 0.15, rust: 0.15, scratches: 160.0, ..WEAR });
    for _ in 0..turns {
        for field in [&mut s.z, &mut s.rough, &mut s.metal, &mut s.glow, &mut s.gone].into_iter().chain(&mut s.rgb) {
            *field = field.turned();
        }
    }
}

/// Blue pile with the company mark worked into it.
pub fn carpet(s: &mut Slab) {
    let pile = s.noise(0.5, 0.3);
    s.z += -0.6 + 0.06 * &pile + 0.05 * s.noise(7.0, 1.5);
    s.fill([0.025, 0.03, 0.20]);
    let discs = s.away(21.0, 26.5).min(s.away(41.0, 26.5)) - 11.5;
    let arrow = (21.5 - &s.x).max((&s.y - 26.5).abs() * 0.94 - (42.0 - &s.x) * 0.35);
    let mark = smooth(0.2, -0.2, discs.max(-arrow) + 0.1 * &pile);
    s.hue(&mark, [0.05, 0.08, 0.50]);
    s.z += 0.15 * mark;
    s.tint(0.14 * pile + 0.12 * s.noise(12.0, 1.5));
    s.rough = s.even(0.97);
}

/// Rectangular ceiling lamp with a stepped reflector.
pub fn trough(s: &mut Slab, rgb: Rgb, at: Rect) {
    let d = s.rect(at, 1.0);
    let rim = s.rect(grown(at, 2.0), 1.5);
    s.raise(&rim, 0.0, 0.6);
    s.mix(smooth(0.1, -0.1, rim), [0.3, 0.3, 0.31], 0.35, 0.9);
    s.sink(&d, -1.4, 0.5);
    let core = smooth(0.0, -(at[2] - at[0]).min(at[3] - at[1]) / 2.0, &d);
    s.mix(smooth(0.1, -0.2, &d), shaded(rgb, 0.7 + 0.3 * &core).plus(&(0.15 * core.squared())), 0.2, 0.0);
    let grid = 0.7 + 0.3 * smooth(0.25, 0.6, (&s.x % 4.0 - 2.0).abs().min((&s.y % 4.0 - 2.0).abs()));
    s.shine(smooth(0.0, -1.0, d) * (0.5 + 0.45 * core) * grid);
}

/// Deep blue ribbed ceiling, optionally with a round speaker.
pub fn acoustic(s: &mut Slab, disc: bool) {
    s.z += -1.2 + 0.7 * smooth(1.6, 0.7, (&s.x % 4.0 - 2.0).abs());
    s.fill([0.03, 0.035, 0.17]);
    s.rough = s.even(0.6);
    s.tint(0.10 * s.noise(16.0, 1.6) + 0.05 * s.noise(0.7, 0.5));
    if disc {
        let r = s.away(32.0, 32.0);
        s.raise(&r - 22.0, -0.4, 1.2);
        let holes = smooth(0.62, 0.5, (&s.x % 2.0 - 1.0).hypot(&s.y % 2.0 - 1.0)) * smooth(20.0, 19.5, &r);
        s.z -= 1.2 * &holes;
        s.mix(smooth(22.0, 21.7, r), [0.05, 0.06, 0.27], 0.42, 0.2);
        s.stain(holes, [0.008, 0.008, 0.03], 0.9);
    }
    s.stain(0.5 * s.hollows(1.0), [0.015, 0.015, 0.04], 0.9);
}

/// Glowing sludge: bright seams between dark skins. Frames differ only in how far the seams have shifted.
pub fn waste(s: &mut Slab, step: usize) {
    let (a, b) = (s.noise(18.0, 2.8), s.noise(18.0, 2.8));
    let (sin, cos) = (step as f32 * TAU / 3.0).sin_cos();
    s.x += 2.3 * (&a * cos + &b * sin);
    s.y += 2.3 * (b * cos - a * sin);
    let big = s.stones(5, 5, 0.9).edge;
    let small = s.stones(11, 11, 0.9).edge;
    let seam = (0.75 * smooth(4.2, 0.0, &big).pow(1.6) + 0.3 * smooth(2.0, 0.0, small) + 0.10 * s.noise(7.0, 1.8)).clip(0.0, 1.0);
    s.z += -1.5 + 0.6 * smooth(0.0, 4.0, big);
    s.fill([0.030, 0.095, 0.026]);
    s.hue(&seam, [0.085, 0.33, 0.06]);
    s.hue(seam.pow(4.0) * 0.5, [0.27, 0.60, 0.17]);
    s.tint(0.12 * s.noise(4.0, 1.3));
    s.rough = s.even(0.10);
    s.glow = (0.03 + 0.10 * seam.squared()).clip(0.0, 1.0);
}

// ---- walls that other things are mounted on ----
pub fn concrete_wall(s: &mut Slab) {
    cast(s, STONE, &LEDGES, 0.4);
}
pub fn narrow_blocks(s: &mut Slab) {
    masonry(s, &Masonry::new(courses(64.0, 128.0, [13.0, 32.0, 64.0], &[58.0, 12.0]), SLATE, 0.5));
}
pub fn steel_hexes(s: &mut Slab) {
    super::base::hexes(s, super::base::Hexes { base: [0.13, 0.135, 0.14], centre: [0.215, 0.22, 0.225], stain: 0.2, metal: 0.7, zoom: 1.0 });
}
pub fn service_wall(s: &mut Slab) {
    pipework(s, 128.0, [0.37, 0.25, 0.165]);
}
pub fn sheets(s: &mut Slab) {
    corrugated(s);
}
pub fn mossy_wall(s: &mut Slab) {
    corroded(s, &[8.0, 23.0, 41.0, 56.0], 35.5, 0.75, -0.05);
}
pub fn green_cladding(s: &mut Slab) {
    cladding(s, super::base::PALE_GREY, Some(GREEN));
}
pub fn screed_ceiling(s: &mut Slab) {
    screed(s, [0.30, 0.30, 0.295], &[0.0]);
}
pub fn dark_ceiling(s: &mut Slab) {
    dark_plate(s);
}
