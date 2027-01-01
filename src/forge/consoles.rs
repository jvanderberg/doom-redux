//! Computer walls: every keypad, readout and vent stands where the original has one.

use std::f32::consts::PI;

use super::base::{casing, grown, hazard, lamp, screen, steps};
use super::doors::{BLACK, RED, bare, bevel, frame, inside, light, louvres, metal_part, part, rivets, slot};
use super::episode::{AMBER, BLUE, cast};
use super::field::{Rgb, dim, shaded, smooth};
use super::lettering::Art;
use super::slab::{Rect, Slab, WEAR, Wear};

const GREEN_TILE: Rgb = [0.16, 0.80, 0.14];
const ORANGE: Rgb = [0.66, 0.37, 0.19];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Keys,
    Dots,
    Blue,
    Green,
    Amber,
    Module,
    Socket,
    Cards,
    Labels,
    Rain,
    Badge,
    Text,
    Vent,
}
use Kind::{Amber, Badge, Blue, Cards, Dots, Green, Keys, Labels, Module, Rain, Socket, Text, Vent};
type Item = (Kind, Rect);

// ---- instruments ----
/// Steel bezel round a dark recess; gives back the level of its floor.
fn tray(s: &mut Slab, at: Rect, deep: f32, rim: f32) -> f32 {
    let here = s.level(at[0] - 1.0, at[1] - 1.0);
    s.window(grown(at, 2.0), |s| {
        let edge = s.rect(grown(at, rim), 0.3);
        bevel(s, &edge, (here + 0.3).min(0.0), 0.3);
        s.mix(inside(edge), [0.20, 0.205, 0.21], 0.38, 0.8);
        let hole = s.rect(at, 0.2);
        s.sink(&hole, here - deep, 0.2);
        s.mix(smooth(0.0, -0.2, hole), BLACK, 0.5, 0.0);
    });
    here - deep
}

fn keys(s: &mut Slab, at: Rect, tone: Rgb, lit: f32) {
    let floor = tray(s, at, 0.9, 0.7);
    let [x0, y0, x1, y1] = at;
    let count = |long: f32| (long / 1.9).round_ties_even().max(2.0);
    let (nx, ny) = (count(x1 - x0), count(y1 - y0));
    let (w, h) = ((x1 - x0) / nx, (y1 - y0) / ny);
    for i in 0..nx as i32 {
        for j in 0..ny as i32 {
            let (x, y) = (x0 + i as f32 * w, y0 + j as f32 * h);
            let cell = [x, y, x + w, y + h];
            s.window(cell, |s| {
                let cap = s.rect(grown(cell, -0.22), 0.25);
                bevel(s, &cap, floor + 1.05, 0.3);
                let shade = s.uniform(0.72, 1.12);
                s.mix(inside(&cap), dim(tone, shade), 0.42, 0.0);
                if lit > 0.0 {
                    s.shine(smooth(-0.1, -0.4, cap) * lit * shade);
                }
            });
        }
    }
}

/// Read-out of back-lit cells, each at its own brightness.
fn cells(s: &mut Slab, at: Rect, tone: Rgb) {
    tray(s, at, 0.7, 0.7);
    let [x0, y0, x1, y1] = at;
    let (nx, ny) = (((x1 - x0) / 2.0).round_ties_even(), ((y1 - y0) / 2.0).round_ties_even().max(2.0));
    let (w, h) = ((x1 - x0 - 0.6) / nx, (y1 - y0 - 0.6) / ny);
    for i in 0..nx as i32 {
        for j in 0..ny as i32 {
            let (x, y) = (x0 + 0.3 + i as f32 * w, y0 + 0.3 + j as f32 * h);
            let level = s.pick([0.16, 0.3, 0.45, 0.7, 1.0]);
            let cell = [x, y, x + w, y + h];
            s.window(cell, |s| {
                let m = inside(s.rect(grown(cell, -0.12), 0.1));
                s.mix(&m, dim(tone, 0.35 + 0.65 * level), 0.12, 0.0);
                s.shine(m * (0.05 + 0.33 * level));
            });
        }
    }
}

/// Two warm filament lamps behind smoked glass.
fn amber(s: &mut Slab, at: Rect) {
    tray(s, at, 0.9, 0.7);
    let [x0, y0, x1, y1] = at;
    let mid = f32::midpoint(y0, y1);
    s.window(at, |s| {
        let m = smooth(0.2, -0.2, s.rect([x0 + 1.4, mid - 1.1, x1 - 1.4, mid + 1.1], 0.5));
        s.mix(&m, [0.16, 0.085, 0.02], 0.15, 0.0);
        s.shine(0.05 * m);
    });
    for along in [0.34, 0.66] {
        lamp(s, x0 + along * (x1 - x0), mid, ((y1 - y0) * 0.24).min(0.95), AMBER, 0.6);
    }
}

/// Pulled-apart drawer: a dial, lamps over switches and a bar that glows red-hot.
fn module(s: &mut Slab, at: Rect) {
    let floor = tray(s, at, 1.6, 0.7);
    let [x0, y0, x1, y1] = at;
    let (h, cy) = (y1 - y0, f32::midpoint(y0, y1));
    let r = h * 0.36;
    let cx = x0 + r + 1.2;
    s.window(grown([cx, cy, cx, cy], r + 1.0), |s| {
        let d = s.away(cx, cy) - r;
        s.raise(&d, floor + 1.5, 0.8);
        s.mix(inside(&d), [0.42, 0.40, 0.36], 0.28, 1.0);
        let face = &d + 0.28 * r;
        s.sink(&face, floor + 0.9, 0.3);
        s.mix(inside(face), [0.30, 0.185, 0.08], 0.35, 0.2);
        let turn = (&s.y - cy).atan2(&s.x - cx);
        let ticks = inside((d + 0.42 * r).abs() - 0.18) * ((turn * 12.0 / PI) % 2.0 - 1.0).abs().lt(0.35);
        s.mix(ticks, [0.75, 0.66, 0.5], 0.5, 0.0);
        s.mix(inside(s.rect([cx - 0.12, cy - 0.55 * r, cx + 0.12, cy], 0.05)), [0.85, 0.1, 0.05], 0.4, 0.0);
    });
    let left = cx + r + 1.2;
    let step = (x1 - left - 0.6) / 3.0;
    for k in 0..3 {
        let a = left + k as f32 * step;
        metal_part(s, [a + 0.2, y0 + 0.7, a + step - 0.5, y1 - 0.7], floor + 0.6, [0.13, 0.115, 0.10], 0.3, 0.4);
        for x in steps(a + 1.2, a + step - 1.0, 1.9) {
            let power = s.pick([0.08, 0.35, 0.65]);
            lamp(s, x, y0 + 0.33 * h, 0.5, AMBER, power);
        }
        if k == 0 {
            s.window([a, y1 - 3.0, a + step, y1], |s| {
                let m = inside(s.rect([a + 0.8, y1 - 2.3, a + step - 1.1, y1 - 1.3], 0.2));
                s.mix(&m, [1.0, 0.28, 0.03], 0.2, 0.0);
                s.shine(0.5 * m);
            });
        } else {
            for x in steps(a + 1.2, a + step - 1.0, 1.9) {
                metal_part(s, [x - 0.4, y1 - 3.6, x + 0.4, y1 - 1.4], floor + 1.4, [0.44, 0.43, 0.40], 0.25, 0.9);
            }
        }
    }
}

/// Long connector: contacts in the middle, blanks at the ends.
fn socket(s: &mut Slab, at: Rect) {
    let floor = tray(s, at, 1.8, 0.7);
    let [x0, y0, x1, y1] = at;
    for x in steps(x0 + 0.6, x1 - 0.8, 1.5) {
        let u = (x - x0) / (x1 - x0);
        if 0.28 < u && u < 0.74 {
            let tone = dim([0.46, 0.46, 0.45], s.uniform(0.6, 1.15));
            metal_part(s, [x, y0 + 0.7, x + 0.95, y1 - 0.7], floor + 1.3, tone, 0.2, 1.0);
        } else if s.chance() < 0.55 {
            metal_part(s, [x, y0 + 1.0, x + 0.95, y1 - 1.0], floor + 0.5, [0.09, 0.09, 0.095], 0.2, 0.4);
        }
    }
}

/// Open slot full of circuit cards on edge.
fn cards(s: &mut Slab, at: Rect) {
    let floor = tray(s, at, 2.2, 0.7);
    let [x0, y0, x1, y1] = at;
    let mut x = x0 + 0.6;
    while x < x1 - 1.0 {
        let w = s.pick([0.5f32, 0.5, 0.9, 1.6]).min(x1 - 0.5 - x);
        let tone = s.pick([[0.055, 0.12, 0.06], [0.055, 0.12, 0.06], [0.22, 0.14, 0.07], [0.30, 0.30, 0.29], [0.08, 0.08, 0.085]]);
        let top = y0 + s.uniform(0.3, 0.25 * (y1 - y0));
        let up = floor + s.uniform(0.8, 1.9);
        metal_part(s, [x, top, x + w, y1 - 0.3], up, tone, 0.15, 0.2);
        if w > 0.8 {
            for y in steps(top + 0.8, y1 - 1.2, 1.3) {
                let tone = if s.chance() < 0.4 { [0.5, 0.5, 0.48] } else { BLACK };
                metal_part(s, [x + 0.15, y, x + w - 0.15, y + 0.7], floor + 2.1, tone, 0.1, 0.5);
            }
        }
        if s.chance() < 0.16 {
            let tone = s.pick([AMBER, GREEN_TILE, [1.0, 0.1, 0.05]]);
            lamp(s, x + w / 2.0, top + 0.9, 0.35, tone, 0.5);
        }
        x += w + s.uniform(0.25, 0.7);
    }
}

/// Engraved strips beside a row of toggles.
fn labels(s: &mut Slab, [x0, y0, x1, y1]: Rect) {
    let here = s.level(x0 - 0.5, y0 - 0.5);
    for y in steps(y0, y1 - 1.5, 3.6) {
        metal_part(s, [x0, y, x1, y + 1.5], here + 0.25, [0.30, 0.31, 0.20], 0.2, 0.0);
        for x in steps(x0 + 0.7, x1 - 0.8, 1.3) {
            if s.chance() < 0.7 {
                slot(s, [x, y + 0.5, x + 0.8, y + 0.95], here + 0.1, 0.8);
            }
        }
    }
}

/// Green tube display drawing columns.
fn rain(s: &mut Slab, at: Rect) {
    tray(s, at, 0.8, 0.7);
    let [x0, y0, _, y1] = at;
    s.window(at, |s| {
        let tall: Vec<f32> = (0..64).map(|_| s.uniform(0.1, 0.7) * (y1 - y0)).collect();
        let reach = s.x.map(|x| tall[((x - x0) / 1.5).floor().clamp(0.0, 63.0) as usize]);
        let fall = smooth(-1.0, 3.0, &s.y - y0 - reach);
        let on = smooth(0.1, 0.3, (&s.x - x0) % 1.5) * fall * (&s.y % 0.75 - 0.37).abs().lt(0.28);
        let m = on * inside(s.rect(grown(at, -0.8), 1.0));
        s.mix(&m, [0.22, 1.0, 0.16], 0.1, 0.0);
        s.shine(0.45 * m);
    });
}

/// Company screen: the mark and its name in blue.
fn badge(s: &mut Slab, at: Rect) {
    tray(s, at, 1.1, 1.6);
    let [x0, y0, x1, y1] = at;
    let (w, h) = (x1 - x0, y1 - y0);
    let mut art = Art::on(s);
    let (a, b) = (x0 + 0.23 * w, y0 + 0.08 * h);
    for dx in [0.0, 0.23 * w] {
        art.ellipse([a + dx, b, a + dx + 0.33 * w, b + 0.50 * h], true);
    }
    art.polygon(&[[a + 0.11 * w, b + 0.13 * h], [a + 0.11 * w, b + 0.39 * h], [a + 0.43 * w, b + 0.27 * h]], false);
    art.word("UAC  BASE", [x0 + w / 2.0, y0 + 0.72 * h], 0.17 * h, 0.25);
    s.window(at, |s| {
        let scan = 0.45 + 0.55 * (&s.y % 0.5 - 0.25).abs().lt(0.16);
        let foot = smooth(y1 - 0.14 * h, y1 - 0.03 * h, &s.y);
        let mark = art.mask(s).max(0.35 * foot) * scan * inside(s.rect(grown(at, -0.6), 0.8));
        s.mix(&mark, [0.06, 0.10, 1.0], 0.1, 0.0);
        s.shine(0.42 * mark);
        s.rough = s.even(0.08).or(s.rect(at, 0.3).lt(-0.2), &s.rough);
    });
}

/// Weathers the bare housing with the original's moss and rust, then sets the instruments into it clean.
fn fit(s: &mut Slab, items: &[Item]) {
    if let Some(pixels) = &mut s.original {
        let all: Vec<usize> = (0..pixels.v.len()).collect();
        let plain = pixels.median(&all);
        for (_, [x0, y0, x1, y1]) in items {
            pixels.blank([*x0 as i32 - 1, *y0 as i32 - 1, *x1 as i32 + 2, *y1 as i32 + 2], plain);
        }
        s.depth_of_shade = 0.3;
    }
    s.weather(Wear { chips: 0.3, rust: 0.12, grime: 0.7, scratches: 60.0, ..WEAR });
    for &(kind, at) in items {
        match kind {
            Keys => keys(s, at, [0.40, 0.40, 0.395], 0.0),
            Dots => keys(s, at, ORANGE, 0.1),
            Blue => cells(s, at, BLUE),
            Green => cells(s, at, GREEN_TILE),
            Amber => amber(s, at),
            Module => module(s, at),
            Socket => socket(s, at),
            Cards => cards(s, at),
            Labels => labels(s, at),
            Rain => rain(s, at),
            Badge => badge(s, at),
            Text => screen(s, at),
            Vent => louvres(s, at, 1.7),
        }
    }
}

// ---- walls ----
const THIRD: f32 = 64.0 / 3.0;

fn grates(s: &mut Slab, top: f32) {
    for k in 0..12 {
        let x = k as f32 * THIRD;
        bare(s, [x + 0.4, top + 0.4, x + 21.0, top + 12.6], -0.75, 0.4);
        rivets(s, [x + 2.2, x + 19.1], [top + 2.3, top + 10.7], 0.6, 0.35);
    }
}

fn vents(top: f32) -> impl Iterator<Item = Item> {
    (0..12).map(move |k| (Vent, [k as f32 * THIRD + 7.0, top + 4.2, k as f32 * THIRD + 14.5, top + 11.0]))
}

/// Wall of equipment: boards, a hatch, a terminal and instrument shelves.
#[rustfmt::skip]
pub fn console(s: &mut Slab) {
    casing(s, &[
        [0., 0., 32., 32.], [0., 32., 32., 64.], [32., 0., 96., 64.], [96., 0., 160., 64.], [160., 0., 192., 32.], [160., 32., 192., 64.], [192., 0., 256., 42.], [192., 42., 256., 64.],
        [0., 64., 64., 128.], [64., 64., 128., 128.], [128., 64., 256., 74.], [128., 75., 256., 91.], [128., 92., 256., 106.], [128., 107., 192., 128.], [192., 107., 256., 128.],
    ]);
    for at in [[104., 6., 153., 57.], [72., 70., 121., 121.]] {
        frame(s, at, 0.5);
    }
    for [x0, y0, x1, y1] in [[32., 0., 96., 64.], [96., 0., 160., 64.], [0., 64., 64., 128.], [64., 64., 128., 128.], [192., 42., 256., 64.]] {
        rivets(s, [x0 + 2.6, x1 - 2.6], [y0 + 2.6, y1 - 2.6], 0.7, 0.35);
    }
    bare(s, [137., 31., 147.5, 43.], -0.3, 0.5);
    let vent = |x: f32, y: f32| (Vent, [x, y, x + 17.5, y + 15.]);
    fit(s, &[
        vent(7.3, 9.), vent(7.3, 40.), vent(167.3, 9.), vent(167.3, 40.), vent(87.3, 78.5), vent(87.3, 99.5),
        (Cards, [41., 7., 64., 18.]), (Cards, [66., 7., 88., 27.]), (Keys, [41., 20., 63., 28.]), (Module, [48., 32., 86., 44.]), (Cards, [41., 47., 88., 55.]),
        (Cards, [9., 73., 32., 86.]), (Cards, [34., 73., 56., 84.]), (Socket, [9., 89., 56., 94.]), (Cards, [9., 97., 30., 119.]), (Keys, [33., 87., 55., 94.]), (Cards, [33., 97., 56., 108.]), (Socket, [33., 111., 56., 118.]),
        (Text, [205., 8., 246., 33.]), (Blue, [211., 66., 229., 71.]), (Amber, [230.5, 66., 240., 71.]),
        (Keys, [133., 77.5, 144., 88.]), (Module, [148., 78., 187.5, 87.]), (Labels, [194., 78.5, 207., 87.]), (Cards, [210., 78., 241., 87.]), (Vent, [245., 78., 252.5, 88.]),
        (Keys, [133., 93.5, 144., 104.]), (Dots, [149., 95., 158.5, 102.5]), (Blue, [160., 94.5, 178., 98.7]), (Blue, [160., 99.8, 178., 104.]), (Amber, [179.3, 94.5, 188., 98.7]), (Amber, [179.3, 99.8, 188., 104.]), (Socket, [198., 97., 252., 101.5]),
    ]);
    let sign = [112., 11., 146., 21.5];
    s.window([108., 8., 149., 25.], |s| bevel(s, &(s.rect(sign, 0.3) - 0.9), -0.35, 0.4));
    hazard(s, sign);
    s.window([140., 34., 146., 41.], |s| s.sink(s.rect([140.5, 35., 145., 39.5], 0.3), -1.6, 0.3));
}

#[rustfmt::skip]
const SHELF: [Item; 12] = [
    (Cards, [17.5, 2., 48., 7.5]), (Blue, [83., 3., 100.5, 7.]), (Amber, [102., 3., 111.5, 7.]),
    (Keys, [4., 13., 14.5, 24.]), (Module, [19., 14., 58., 22.]), (Labels, [66., 14.5, 78.5, 25.]), (Cards, [82., 14., 113., 22.5]), (Vent, [116.5, 14.5, 124., 24.5]),
    (Keys, [4., 30., 14.5, 40.5]), (Dots, [19., 32.5, 24.5, 39.5]), (Module, [33., 32.5, 55.5, 39.5]), (Socket, [70., 33.5, 123., 37.5]),
];

fn green(x: f32, y: f32) -> Item {
    (Green, [x, y, x + 18.0, y + 4.0])
}

/// Long low bank of instruments over a row of grates.
#[rustfmt::skip]
pub fn shelves(s: &mut Slab) {
    casing(s, &[[0., 0., 256., 10.], [0., 11., 256., 27.], [0., 28., 256., 42.]]);
    grates(s, 43.);
    let rest = [
        (Cards, [145., 2., 177., 7.5]), (Amber, [197., 3., 205., 7.]), (Cards, [209., 2., 241., 7.5]),
        (Amber, [133., 14., 138., 22.]), (Dots, [143., 15., 152., 22.]), green(154., 14.), green(154., 19.), (Amber, [173.5, 14., 182., 18.]), (Amber, [173.5, 19., 182., 23.]),
        green(197., 14.), green(197., 19.), green(216., 14.), green(216., 19.), green(235., 14.), green(235., 19.),
        (Labels, [131., 31.5, 140., 39.]), (Cards, [145., 33., 177., 39.]), (Labels, [181., 33., 190., 37.]), (Keys, [196., 30., 206.5, 40.5]), (Dots, [211., 32.5, 216.5, 39.5]), (Module, [225., 32.5, 247.5, 39.5]),
    ];
    let all: Vec<Item> = SHELF.into_iter().chain(vents(43.)).chain(rest).collect();
    fit(s, &all);
}

/// Long dark bank: instrument shelves with two big screens, leather bumpers along the edges.
#[rustfmt::skip]
pub fn control_room(s: &mut Slab) {
    let rows: Vec<Rect> = [0., 64.].into_iter().flat_map(|y| [(0., 10.), (11., 27.), (28., 42.), (56., 64.)].map(|(a, b)| [0., y + a, 256., y + b])).collect();
    casing(s, &rows);
    grates(s, 43.);
    grates(s, 107.);
    for top in [58., 122.] {
        for x in steps(0., 256., 8.) {
            s.window([x, top - 1., x + 8., top + 6.], |s| {
                let d = s.rect([x + 0.35, top, x + 7.65, top + 5.3], 0.8);
                s.raise(&d, -0.05, 1.6);
                s.mix(inside(d), [0.33, 0.205, 0.10], 0.5, 0.);
            });
        }
    }
    let rest = [
        (Text, [140., 8., 181., 32.]),
        (Cards, [209., 2., 241., 7.5]), (Amber, [197., 14., 202., 22.]), (Dots, [207., 15., 216., 22.]), green(218., 14.), green(218., 19.), (Amber, [237.5, 14., 246., 18.]), (Amber, [237.5, 19., 246., 23.]),
        (Labels, [195., 31.5, 203., 39.]), (Cards, [209., 33., 241., 39.]), (Labels, [245., 33., 253., 37.]),
        (Badge, [12., 71.5, 53., 96.5]), (Amber, [133., 67., 140.5, 71.]), (Cards, [145.5, 66., 177.5, 71.5]),
        (Keys, [68., 77., 78.5, 87.5]), (Module, [83., 78., 122., 86.]), green(133., 78.), green(133., 83.), green(152., 78.), green(152., 83.), green(171., 78.), green(171., 83.),
        (Cards, [202., 77.5, 216.5, 86.5]), (Keys, [237., 77.5, 252.5, 88.]),
        (Keys, [68., 94., 78.5, 104.5]), (Dots, [84., 96., 93., 103.]), (Blue, [95., 95., 113., 98.7]), (Blue, [95., 100., 113., 103.7]), (Amber, [114.5, 95., 122.5, 98.7]), (Amber, [114.5, 100., 122.5, 103.7]),
        (Keys, [132., 94., 142.5, 104.5]), (Dots, [147., 96., 152.5, 103.]), (Module, [161., 96., 183.5, 103.]), (Rain, [202., 93., 229., 106.]), (Cards, [242., 93., 251.5, 106.]),
    ];
    let all: Vec<Item> = SHELF.into_iter().chain(vents(43.)).chain(vents(107.)).chain(rest).collect();
    fit(s, &all);
}

/// Pale equipment cabinet with a screen, racks and drawers.
#[rustfmt::skip]
pub fn cabinet(s: &mut Slab) {
    casing(s, &[
        [0., 0., 55., 48.], [55.6, 0., 73., 48.], [73.6, 0., 128., 48.], [0., 56.5, 128., 64.],
        [0., 64.6, 55., 112.], [55.6, 64.6, 73., 112.], [73.6, 64.6, 128., 112.], [0., 120.5, 128., 128.],
    ]);
    for y in [49., 113.] {
        bare(s, [-1., y, 129., y + 6.6], -0.1, 1.0);
        slot(s, [-1., y + 3., 129., y + 3.8], -0.9, 0.6);
    }
    let paint = shaded([0.46, 0.465, 0.46], 1.0 + 0.03 * s.noise(20., 1.7));
    s.rgb = paint.0;
    s.metal = s.even(0.);
    for (x0, x1) in [(0., 55.), (73.6, 128.)] {
        for (y0, y1) in [(0., 48.), (64.6, 112.)] {
            rivets(s, [x0 + 2.5, x1 - 2.5], [y0 + 2.5, y1 - 2.5], 0.7, 0.35);
        }
    }
    for (x0, x1) in [(77., 98.5), (99.5, 121.)] {
        bare(s, [x0, 93., x1, 110.], -0.3, 0.5);
        metal_part(s, [x0 + 6., 95.5, x1 - 6., 97.5], 0., [0.45, 0.45, 0.45], 0.5, 0.9);
    }
    bare(s, [99., 5., 112., 21.], -0.3, 0.6);
    fit(s, &[
        (Badge, [7., 5., 49., 30.]), (Dots, [8.5, 36., 28.5, 43.]), (Module, [31., 35.5, 47.5, 43.5]), (Cards, [87., 6., 97.5, 20.5]), (Module, [87., 27., 103., 39.5]), (Cards, [105., 27., 111.5, 39.5]), (Vent, [87., 42., 111.5, 47.]),
        (Module, [8.5, 70., 48., 78.5]), (Dots, [8.5, 85.5, 18., 93.]), green(20., 85.), green(20., 90.), (Amber, [39.5, 85., 47.5, 89.]), (Amber, [39.5, 90., 47.5, 94.]),
        (Dots, [8.5, 99.5, 18., 107.]), (Blue, [20., 99., 38., 103.]), (Blue, [20., 104., 38., 108.]), (Amber, [39.5, 99., 47.5, 103.]), (Amber, [39.5, 104., 47.5, 108.]),
        (Module, [80., 70., 120., 78.5]), (Socket, [78., 85.5, 123., 89.5]),
    ]);
}

/// Instrument racks over a bench with tan upholstery.
#[rustfmt::skip]
pub fn bench(s: &mut Slab) {
    casing(s, &[[0., 0., 128., 10.], [0., 11., 128., 27.], [0., 28., 97.5, 43.5], [98.5, 28., 128., 43.5]]);
    for k in 0..6 {
        let x = k as f32 * THIRD;
        bare(s, [x + 0.4, 44.6, x + 21.0, 56.8], -0.5, 0.5);
        rivets(s, [x + 2.2, x + 19.1], [46.6, 54.8], 0.5, 0.3);
    }
    let hide = [0.50, 0.265, 0.125];
    let foam = shaded(hide, 1.0 + 0.10 * s.noise(9., 1.5) + 0.05 * s.noise(0.8, 0.7));
    let wrinkles = s.noise(5., 1.2);
    for k in 0..16 {
        part(s, [k as f32 * 8. + 0.4, 58.4, k as f32 * 8. + 7.6, 63.2], -0.6, [0.34, 0.18, 0.085], 0.7);
    }
    for k in 0..4 {
        let x = k as f32 * 32.;
        for (y0, y1) in [(64.6, 72.), (73.4, 118.6)] {
            let pad = s.rect([x + 0.8, y0, x + 31.2, y1], 2.4);
            s.pillow(&pad, -0.1, 1.6, 0.7);
            let on = inside(&pad);
            s.z += 0.05 * &wrinkles * &on;
            s.mix(&on, foam.clone(), 0.52, 0.);
            // Stitching just inside the edge.
            let seam = smooth(0.16, 0.06, (&pad + 1.5).abs()) * ((&s.x + &s.y) % 1.1 - 0.55).abs().lt(0.34);
            s.z -= 0.15 * &seam;
            s.hue(0.7 * seam, [0.62, 0.42, 0.24]);
        }
    }
    bare(s, [-1., 120., 129., 129.], -0.3, 0.8);
    s.hue(s.y.gt(119.5), [0.26, 0.145, 0.07]);
    let text = s.rect([0., 58., 128., 128.], 0.1);
    s.stain(0.6 * s.hollows(1.0) * inside(text), [0.05, 0.028, 0.014], 0.9);
    let mut items = vec![
        (Socket, [17., 2.5, 50., 7.5]), (Blue, [82., 2.5, 101., 7.5]), (Amber, [102.5, 2.5, 113., 7.5]),
        (Keys, [4., 13., 15., 24.5]), (Dots, [20., 14., 27., 21.5]), (Module, [33., 13.5, 59., 24.]), (Labels, [66., 15., 78., 24.5]), (Rain, [81., 13.5, 114., 23.5]), (Vent, [116.5, 14., 124., 23.5]),
        (Keys, [4., 30., 15., 41.5]), (Dots, [19., 31.5, 26., 40.]), (Module, [32., 31.5, 57., 41.]), (Cards, [66., 31.5, 93., 40.]), (Text, [101., 31., 125., 41.]),
    ];
    items.extend((0..6).map(|k| (Vent, [k as f32 * THIRD + 6., 47.4, k as f32 * THIRD + 15.5, 54.2])));
    fit(s, &items);
}

/// Concrete pier with a plate: a wide sign lamp over a red button.
pub fn exit_switch(s: &mut Slab, on: bool) {
    cast(s, [0.42, 0.42, 0.41], &[], 0.25);
    button_plate(s, on, [0.5, 16.0, 31.5, 47.5], [5.0, 20.0, 27.0, 25.5], [12.0, 32.0, 21.0, 40.0]);
}

pub fn gray_switch(s: &mut Slab, on: bool) {
    cast(s, [0.42, 0.42, 0.41], &[[64.0, 71.5]], 0.25);
    button_plate(s, on, [16.0, 70.0, 48.0, 102.0], [21.0, 74.0, 43.0, 80.0], [28.0, 86.0, 37.0, 94.0]);
}

fn button_plate(s: &mut Slab, on: bool, plate: Rect, sign: Rect, button: Rect) {
    s.repaint();
    let grain = s.grain(0.5, 0.5, 1.0, 0.02);
    s.window(grown(plate, 1.0), |s| {
        let d = s.rect(plate, 0.6);
        s.z = s.even(-1.2).or(d.lt(0.0), &s.z);
        bevel(s, &d, -0.15, 0.6);
        s.mix(inside(d), shaded([0.44, 0.445, 0.45], 1.0 + 0.06 * s.view(&grain)), 0.32, 0.9);
    });
    rivets(s, [plate[0] + 2.0, plate[2] - 2.0], [plate[1] + 2.0, plate[3] - 2.0], 0.75, 0.12);
    light(s, sign, if on { RED } else { [0.20, 0.012, 0.01] }, if on { 0.65 } else { 0.03 }, 0.55);
    light(s, button, if on { [0.25, 0.015, 0.012] } else { RED }, if on { 0.05 } else { 0.55 }, 0.8);
}
