//! The surface every material is carved from: a height field with paint, roughness, metal and glow.
//!
//! Lengths are map units, x to the right and y downwards. Height 0 is the front, `DEPTH` the back.

use std::borrow::Borrow;
use std::cell::RefCell;
use std::f32::consts::PI;
use std::sync::Arc;

use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

use super::dice::Dice;
use super::field::{Amount, Field, Hue, Rgb, ease, smooth};

pub const DEPTH: f32 = 4.0;
/// Texels per map unit.
pub const RES: f32 = 8.0;
const STEPS: usize = RES as usize;
pub type Rect = [f32; 4];

/// The game's own pixels, one per map unit.
#[derive(Clone)]
pub struct Pixels {
    pub w: usize,
    pub h: usize,
    pub v: Vec<Rgb>,
}

impl Pixels {
    /// Colours of a rectangle, cut off at the edges.
    pub fn inside(&self, [x0, y0, x1, y1]: [i32; 4]) -> Vec<usize> {
        let range = |a: i32, b: i32, n: usize| a.clamp(0, n as i32) as usize..b.clamp(0, n as i32) as usize;
        range(y0, y1, self.h).flat_map(|y| range(x0, x1, self.w).map(move |x| y * self.w + x)).collect()
    }

    /// The middle value of each channel over some of the pixels.
    pub fn median(&self, of: &[usize]) -> Rgb {
        [0, 1, 2].map(|c| {
            let mut all: Vec<f32> = of.iter().map(|&i| self.v[i][c]).collect();
            all.sort_by(f32::total_cmp);
            let half = all.len() / 2;
            if all.len() % 2 == 1 { all[half] } else { f32::midpoint(all[half - 1], all[half]) }
        })
    }

    /// Paints a rectangle one colour, so that nothing of it is carried over.
    pub fn blank(&mut self, rect: [i32; 4], rgb: Rgb) {
        for i in self.inside(rect) {
            self.v[i] = rgb;
        }
    }
}

/// How a painted metal surface ages.
#[derive(Clone, Copy)]
pub struct Wear {
    pub chips: f32,
    pub rust: f32,
    pub grime: f32,
    pub scratches: f32,
    /// How far rust bleeds down.
    pub runs: f32,
}
pub const WEAR: Wear = Wear { chips: 1.0, rust: 1.0, grime: 1.0, scratches: 120.0, runs: 14.0 };

/// Transforms between a field and its frequencies.
struct Waves {
    there: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    down: Arc<dyn Fft<f32>>,
    up: Arc<dyn Fft<f32>>,
    /// Waves per map unit, along and across.
    along: Vec<f32>,
    across: Vec<f32>,
}

impl Waves {
    fn new(nx: usize, ny: usize) -> Self {
        let (mut rows, mut columns) = (RealFftPlanner::new(), FftPlanner::new());
        let per_unit = |i: usize, n: usize| i as f32 / n as f32 * RES;
        Self {
            there: rows.plan_fft_forward(nx),
            back: rows.plan_fft_inverse(nx),
            down: columns.plan_fft_forward(ny),
            up: columns.plan_fft_inverse(ny),
            along: (0..=nx / 2).map(|i| per_unit(i, nx)).collect(),
            across: (0..ny).map(|j| if j < ny.div_ceil(2) { per_unit(j, ny) } else { -per_unit(ny - j, ny) }).collect(),
        }
    }

    /// Scales each frequency of a field by `gain(along, across)`.
    fn filtered(&self, field: &Field, gain: impl Fn(f32, f32) -> f32) -> Field {
        let (nx, ny, nf) = (field.w, field.h, self.along.len());
        let mut waves = vec![Complex32::default(); nf * ny];
        let mut row = vec![0.0; nx];
        for (from, to) in field.v.chunks_exact(nx).zip(waves.chunks_exact_mut(nf)) {
            row.copy_from_slice(from);
            self.there.process(&mut row, to).expect("the buffers fit the plan");
        }
        let mut columns = turn(&waves, nf);
        self.down.process(&mut columns);
        let even = 1.0 / (nx * ny) as f32;
        for (column, &along) in columns.chunks_exact_mut(ny).zip(&self.along) {
            for (wave, &across) in column.iter_mut().zip(&self.across) {
                *wave *= gain(along, across) * even;
            }
        }
        self.up.process(&mut columns);
        waves = turn(&columns, ny);
        let mut out = Field::new(nx, ny, 0.0);
        for (from, to) in waves.chunks_exact_mut(nf).zip(out.v.chunks_exact_mut(nx)) {
            // Rounding leaves a trace of an imaginary part where there can be none.
            from[0].im = 0.0;
            from[nf - 1].im = 0.0;
            self.back.process(from, to).expect("the buffers fit the plan");
        }
        out
    }
}

/// Swaps rows and columns, in blocks to stay in the cache.
fn turn(a: &[Complex32], w: usize) -> Vec<Complex32> {
    const BLOCK: usize = 16;
    let h = a.len() / w;
    let mut out = vec![Complex32::default(); a.len()];
    for j0 in (0..h).step_by(BLOCK) {
        for i0 in (0..w).step_by(BLOCK) {
            for j in j0..(j0 + BLOCK).min(h) {
                for i in i0..(i0 + BLOCK).min(w) {
                    out[i * h + j] = a[j * w + i];
                }
            }
        }
    }
    out
}

/// What `Slab::stones` finds for every texel.
pub struct Stones {
    /// Distance to the edge of the cell.
    pub edge: Field,
    /// Offset from its centre.
    pub dx: Field,
    pub dy: Field,
    /// A random number from 0 to 1 for each cell.
    pub own: Field,
}

/// One tiling surface being worked on.
pub struct Slab {
    pub w: f32,
    pub h: f32,
    nx: usize,
    ny: usize,
    corner: (usize, usize),
    pub x: Field,
    pub y: Field,
    pub z: Field,
    pub rough: Field,
    pub metal: Field,
    pub glow: Field,
    /// Above 0.5 where the surface is cut right through.
    pub gone: Field,
    pub rgb: [Field; 3],
    /// The original picture, whose stains and colours to keep.
    pub original: Option<Pixels>,
    pub depth_of_shade: f32,
    dice: RefCell<Dice>,
    waves: Arc<Waves>,
}

impl Slab {
    pub fn new(w: usize, h: usize, seed: u32) -> Self {
        let (nx, ny) = (w * STEPS, h * STEPS);
        let flat = Field::new(nx, ny, 0.0);
        let place = |i: usize| (i as f32 + 0.5) / RES;
        Self {
            w: w as f32,
            h: h as f32,
            nx,
            ny,
            corner: (0, 0),
            x: Field { w: nx, h: ny, v: (0..nx * ny).map(|i| place(i % nx)).collect() },
            y: Field { w: nx, h: ny, v: (0..nx * ny).map(|i| place(i / nx)).collect() },
            z: flat.clone(),
            rough: flat.like(0.6),
            metal: flat.clone(),
            glow: flat.clone(),
            gone: flat.clone(),
            rgb: [0; 3].map(|_| flat.like(0.5)),
            original: None,
            depth_of_shade: 0.6,
            dice: RefCell::new(Dice::new(seed)),
            waves: Arc::new(Waves::new(nx, ny)),
        }
    }

    // ---- chance ----
    pub fn uniform(&self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.chance()
    }
    pub fn chance(&self) -> f32 {
        self.dice.borrow_mut().unit() as f32
    }
    pub fn below(&self, n: u32) -> usize {
        self.dice.borrow_mut().below(n)
    }
    pub fn pick<T: Copy, const N: usize>(&self, from: [T; N]) -> T {
        from[self.below(N as u32)]
    }

    // ---- fields ----
    pub fn even(&self, value: f32) -> Field {
        self.z.like(value)
    }

    /// Tiling fractal noise, mean 0, deviation 1. `size` is the largest feature; a larger `beta` is softer.
    pub fn noise(&self, size: f32, beta: f32) -> Field {
        self.grain(size, beta, 1.0, 1.0)
    }

    /// Noise drawn out along x or y where `sx` or `sy` is below 1.
    pub fn grain(&self, size: f32, beta: f32, sx: f32, sy: f32) -> Field {
        self.cloud(size, beta, |along, across| (along / sx).hypot(across / sy))
    }

    /// Noise drawn out along the diagonal.
    pub fn slanting(&self, size: f32, beta: f32, sx: f32, sy: f32) -> Field {
        const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
        self.cloud(size, beta, |along, across| ((along + across) * HALF / sx).hypot((across - along) * HALF / sy))
    }

    fn cloud(&self, size: f32, beta: f32, reach: impl Fn(f32, f32) -> f32) -> Field {
        let mut dice = self.dice.borrow_mut();
        let white = Field { w: self.nx, h: self.ny, v: (0..self.nx * self.ny).map(|_| dice.normal() as f32).collect() };
        let out = self.waves.filtered(&white, |along, across| {
            let f = reach(along, across) * size;
            if f > 0.35 { f.max(1.0).powf(-beta) } else { 0.0 }
        });
        let even = 1.0 / (out.deviation() + 1e-9);
        out * even
    }

    pub fn blur(&self, a: &Field, r: f32) -> Field {
        self.waves.filtered(a, |along, across| (-2.0 * (PI * r).powi(2) * (along * along + across * across)).exp())
    }

    /// Distance to a rounded rectangle, negative inside, wrapping round the tile.
    pub fn rect(&self, [x0, y0, x1, y1]: Rect, r: f32) -> Field {
        let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
        let (hx, hy) = ((x1 - x0) / 2.0 - r, (y1 - y0) / 2.0 - r);
        self.x.zip(&self.y, |x, y| {
            let (dx, dy) = (wrapped(x - cx, self.w).abs() - hx, wrapped(y - cy, self.h).abs() - hy);
            dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
        })
    }

    pub fn disc(&self, cx: f32, cy: f32, r: f32) -> Field {
        self.rect([cx - r, cy - r, cx + r, cy + r], r)
    }

    /// Distance to a point.
    pub fn away(&self, cx: f32, cy: f32) -> Field {
        self.x.zip(&self.y, |x, y| (x - cx).hypot(y - cy))
    }

    /// Random scratches, 0 to 1: how many, how long, and at which angles.
    pub fn lines(&self, count: usize, length: (f32, f32), angle: (f32, f32)) -> Field {
        let mut out = Field::new(self.nx, self.ny, 0.0);
        let (nx, ny) = (self.nx as f32, self.ny as f32);
        for _ in 0..count {
            let (x, y) = (self.uniform(0.0, nx), self.uniform(0.0, ny));
            let a = self.uniform(angle.0, angle.1).to_radians();
            let reach = self.uniform(length.0, length.1) * RES;
            let tone = self.uniform(60.0, 255.0).floor() / 255.0;
            for ox in [-nx, 0.0, nx] {
                for oy in [-ny, 0.0, ny] {
                    scratch(&mut out, [x + ox, y + oy], [x + ox + a.cos() * reach, y + oy + a.sin() * reach], tone);
                }
            }
        }
        self.blur(&out, 0.07)
    }

    /// Irregular cells, `across` by `down` of them; `loose` is how far they stray from a grid.
    pub fn stones(&self, across: usize, down: usize, loose: f32) -> Stones {
        let roll = |lo: f32, hi: f32| -> Vec<f32> { (0..across * down).map(|_| self.uniform(lo, hi)).collect() };
        let (lo, hi) = (0.5 - loose / 2.0, 0.5 + loose / 2.0);
        let (jx, jy, tone) = (roll(lo, hi), roll(lo, hi), roll(0.0, 1.0));
        let (sx, sy) = (self.w / across as f32, self.h / down as f32);
        let flat = self.even(0.0);
        let mut out = Stones { edge: flat.clone(), dx: flat.clone(), dy: flat.clone(), own: flat };
        for i in 0..self.x.v.len() {
            let (u, v) = (self.x.v[i] / sx, self.y.v[i] / sy);
            let (iu, iv) = (u.floor(), v.floor());
            let mut near = [(0.0, 0.0, 0.0); 9];
            let mut first = (f32::MAX, 0);
            for (k, slot) in near.iter_mut().enumerate() {
                let (a, b) = ((k % 3) as i32 - 1, (k / 3) as i32 - 1);
                let cell = (iv as i32 + b).rem_euclid(down as i32) as usize * across + (iu as i32 + a).rem_euclid(across as i32) as usize;
                *slot = ((u - iu - a as f32 - jx[cell]) * sx, (v - iv - b as f32 - jy[cell]) * sy, tone[cell]);
                let d = slot.0 * slot.0 + slot.1 * slot.1;
                if d < first.0 {
                    first = (d, k);
                }
            }
            let (ox, oy, own) = near[first.1];
            // Distance to the line halfway between the two nearest centres.
            let mut edge = f32::MAX;
            for (dx, dy, _) in near {
                let (gx, gy) = (ox - dx, oy - dy);
                let gap = gx.hypot(gy);
                if gap > 1e-3 {
                    edge = edge.min(gap / 2.0 - (ox * gx + oy * gy) / gap);
                }
            }
            (out.edge.v[i], out.dx.v[i], out.dy.v[i], out.own.v[i]) = (edge, ox, oy, own);
        }
        out
    }

    /// Carries a stain downwards, fading over `reach` units.
    pub fn drip(&self, source: &Field, reach: f32) -> Field {
        let keep = (-1.0 / (reach * RES)).exp();
        let mut out = source.clone();
        let mut row = vec![0.0f32; source.w];
        for _ in 0..2 {
            for (from, to) in source.v.chunks_exact(source.w).zip(out.v.chunks_exact_mut(source.w)) {
                for ((wet, &fresh), out) in row.iter_mut().zip(from).zip(to) {
                    *wet = (*wet * keep).max(fresh);
                    *out = *wet;
                }
            }
        }
        out
    }

    /// Works on a small part only. Nothing that needs noise or blur may run inside.
    pub fn window<R>(&mut self, [x0, y0, x1, y1]: Rect, work: impl FnOnce(&mut Self) -> R) -> R {
        let (w, h, corner) = (self.z.w, self.z.h, self.corner);
        let from = |at: f32, corner: usize, n: usize| (((at * RES) as i32 - corner as i32).max(0) as usize).min(n - 1);
        let to = |at: f32, corner: usize, from: usize, n: usize| (((at * RES) as i32 + 1 - corner as i32).max(from as i32 + 1) as usize).min(n);
        let (i0, j0) = (from(x0, corner.0, w), from(y0, corner.1, h));
        let (i1, j1) = (to(x1, corner.0, i0, w), to(y1, corner.1, j0, h));
        let swap = |s: &mut Self, others: [Field; 10]| -> [Field; 10] {
            let [x, y, z, rough, metal, glow, gone, r, g, b] = others;
            let [or, og, ob] = std::mem::replace(&mut s.rgb, [r, g, b]);
            [
                std::mem::replace(&mut s.x, x),
                std::mem::replace(&mut s.y, y),
                std::mem::replace(&mut s.z, z),
                std::mem::replace(&mut s.rough, rough),
                std::mem::replace(&mut s.metal, metal),
                std::mem::replace(&mut s.glow, glow),
                std::mem::replace(&mut s.gone, gone),
                or,
                og,
                ob,
            ]
        };
        let small = [&self.x, &self.y, &self.z, &self.rough, &self.metal, &self.glow, &self.gone, &self.rgb[0], &self.rgb[1], &self.rgb[2]]
            .map(|f| f.cut(i0, j0, i1 - i0, j1 - j0));
        let mut whole = swap(self, small);
        self.corner = (corner.0 + i0, corner.1 + j0);
        let result = work(self);
        let small = swap(self, std::array::from_fn(|_| Field::default()));
        whole.iter_mut().zip(&small).for_each(|(whole, small)| whole.paste(i0, j0, small));
        swap(self, whole);
        self.corner = corner;
        result
    }

    /// The part of a full-size field that the current window covers.
    pub fn view(&self, whole: &Field) -> Field {
        whole.cut(self.corner.0, self.corner.1, self.z.w, self.z.h)
    }

    /// Height of the surface at a point.
    pub fn level(&self, x: f32, y: f32) -> f32 {
        let index = |at: f32, corner: usize, n: usize| ((at * RES) as i32 - corner as i32).clamp(0, n as i32 - 1) as usize;
        self.z.v[index(y, self.corner.1, self.z.h) * self.z.w + index(x, self.corner.0, self.z.w)]
    }

    // ---- shaping ----
    /// Lifts the inside of a shape to `top` with a rounded edge.
    pub fn raise(&mut self, d: impl Borrow<Field>, top: f32, edge: f32) {
        self.pillow(d, top, edge, 0.0);
    }

    /// The same, with a face that swells by `bulge` towards the middle.
    pub fn pillow(&mut self, d: impl Borrow<Field>, top: f32, edge: f32, bulge: f32) {
        for (z, &d) in self.z.v.iter_mut().zip(&d.borrow().v) {
            if d < 0.0 {
                let t = (-d / edge).min(1.0);
                let t = (1.0 - (1.0 - t).powi(2)).sqrt();
                let swell = bulge * (1.0 - (d / (edge * 3.0)).exp());
                *z += (top + swell - bulge - *z) * t;
            }
        }
    }

    /// Cuts a recess with crisp sides.
    pub fn sink(&mut self, d: impl Borrow<Field>, depth: f32, edge: f32) {
        for (z, &d) in self.z.v.iter_mut().zip(&d.borrow().v) {
            *z += (z.min(depth) - *z) * ease(-d / edge);
        }
    }

    /// Round-headed bolt on a washer.
    pub fn bolt(&mut self, cx: f32, cy: f32, r: f32, up: f32) {
        let here = self.level(cx.rem_euclid(self.w), cy.rem_euclid(self.h));
        for ((z, &x), &y) in self.z.v.iter_mut().zip(&self.x.v).zip(&self.y.v) {
            let d = wrapped(x - cx, self.w).hypot(wrapped(y - cy, self.h));
            if d < r {
                *z = here + up * (0.35 + 0.65 * (1.0 - (d / r).powi(2)).max(0.0).sqrt());
            } else if d < r * 1.5 {
                *z = z.max(here + up * 0.25 * ease((d - r * 1.5) / (r * -0.15)));
            }
        }
    }

    // ---- colouring ----
    pub fn fill(&mut self, rgb: Rgb) {
        for (field, c) in self.rgb.iter_mut().zip(rgb) {
            field.v.fill(c);
        }
    }

    /// Colour alone.
    pub fn hue(&mut self, mask: impl Borrow<Field>, rgb: impl Hue) {
        for (i, &m) in mask.borrow().v.iter().enumerate() {
            let m = m.clamp(0.0, 1.0);
            if m > 0.0 {
                let rgb = rgb.at(i);
                for (field, c) in self.rgb.iter_mut().zip(rgb) {
                    field.v[i] += (c - field.v[i]) * m;
                }
            }
        }
    }

    /// Colour and roughness.
    pub fn stain(&mut self, mask: impl Borrow<Field>, rgb: impl Hue, rough: impl Amount) {
        let mask = mask.borrow();
        self.hue(mask, rgb);
        blend(&mut self.rough, mask, rough);
    }

    /// Colour, roughness and metal.
    pub fn mix(&mut self, mask: impl Borrow<Field>, rgb: impl Hue, rough: impl Amount, metal: impl Amount) {
        let mask = mask.borrow();
        self.stain(mask, rgb, rough);
        blend(&mut self.metal, mask, metal);
    }

    /// Metal alone.
    pub fn alloy(&mut self, mask: impl Borrow<Field>, metal: impl Amount) {
        blend(&mut self.metal, mask.borrow(), metal);
    }

    pub fn tint(&mut self, amount: impl Borrow<Field>) {
        for field in &mut self.rgb {
            field.v.iter_mut().zip(&amount.borrow().v).for_each(|(c, a)| *c *= 1.0 + a);
        }
    }

    /// Makes the surface shine at least this brightly.
    pub fn shine(&mut self, glow: impl Borrow<Field>) {
        self.glow = self.glow.max(glow.borrow());
    }

    /// How far below its surroundings the surface lies, 0 to 1.
    pub fn hollows(&self, r: f32) -> Field {
        self.blur(&self.z, r).zip(&self.z, |soft, z| ((soft - z) / r).clamp(0.0, 1.0))
    }

    pub fn ridges(&self, r: f32) -> Field {
        self.blur(&self.z, r).zip(&self.z, |soft, z| ((z - soft) / r).clamp(0.0, 1.0))
    }

    /// Colour of rust: dark scale to powdery orange.
    pub fn rusty(&self, k: f32) -> super::field::Paint {
        let n = (0.45 + 0.22 * self.noise(7.0, 1.3) + 0.1 * self.noise(0.9, 0.6)).clip(0.0, 1.0);
        let (dark, powder) = ([0.17, 0.09, 0.055], [0.47, 0.25, 0.115]);
        super::field::Paint([0, 1, 2].map(|c| n.map(|n| ((1.0 - n) * dark[c] + n * powder[c]) * k)))
    }

    /// Lays the original's colours over what has been built, as paint and stain with broken edges.
    ///
    /// Only colour crosses over, never shape: the pixels are far too coarse to say anything about that. Their borders
    /// are frayed by noise finer than a pixel, and every detail smaller than a stain stays the surface's own.
    pub fn repaint(&mut self) {
        let Some(pixels) = self.original.take() else { return };
        let fray = [0; 2].map(|_| 0.42 * self.noise(0.9, 0.6) + 0.5 * self.noise(4.0, 1.2));
        let mut stain = [0; 3].map(|_| self.even(0.0));
        for i in 0..self.x.v.len() {
            let (u, v) = (self.x.v[i] - 0.5 + fray[0].v[i], self.y.v[i] - 0.5 + fray[1].v[i]);
            let (a, b) = (ease((u - u.floor() - 0.15) / 0.7), ease((v - v.floor() - 0.15) / 0.7));
            let wrap = |at: f32, n: usize| (at as i32).rem_euclid(n as i32) as usize;
            let (i0, i1) = (wrap(u.floor(), pixels.w), wrap(u.floor() + 1.0, pixels.w));
            let (j0, j1) = (wrap(v.floor(), pixels.h), wrap(v.floor() + 1.0, pixels.h));
            for (c, field) in stain.iter_mut().enumerate() {
                let at = |i: usize, j: usize| pixels.v[j * pixels.w + i][c];
                field.v[i] = (at(i0, j0) * (1.0 - a) + at(i1, j0) * a) * (1.0 - b) + (at(i0, j1) * (1.0 - a) + at(i1, j1) * a) * b;
            }
        }
        let own = [0, 1, 2].map(|c| self.blur(&self.rgb[c], 1.3).max(0.01));
        let soft = [0, 1, 2].map(|c| self.blur(&stain[c], 0.25).max(0.01));
        let (light, mine, bright) = (luma(&soft), luma(&own), luma(&self.rgb));
        // Single columns of pixels were drawn to suggest grain; patches of light and dark are real.
        let (patch, base) = (self.blur(&light, 1.1), self.blur(&mine, 2.0));
        let (patch_mean, mine_mean) = (patch.mean(), mine.mean());
        for i in 0..self.x.v.len() {
            let shade = (patch.v[i] / patch_mean / (base.v[i] / mine_mean)).clamp(0.25, 2.2).powf(self.depth_of_shade);
            for c in 0..3 {
                // The surface gives up most of its own hue: laid over each other the two would clash.
                let plain = bright.v[i] * (self.rgb[c].v[i] / bright.v[i].max(0.01)).powf(0.25);
                let hue = (soft[c].v[i] + 0.015) / (light.v[i] + 0.015) / (own[c].v[i] / mine.v[i]).powf(0.25);
                self.rgb[c].v[i] = (plain * hue.clamp(0.3, 3.0) * shade).clamp(0.004, 1.0);
            }
            let [r, g, b] = [0, 1, 2].map(|c| soft[c].v[i]);
            let vivid = ease((r.max(g).max(b) - r.min(g).min(b) - 0.18) / 0.32);
            self.metal.v[i] *= 1.0 - 0.8 * vivid;
        }
    }

    /// Ages a painted metal surface: what stands out is rubbed bare, what lies deep rusts and bleeds.
    pub fn weather(&mut self, wear: Wear) {
        const STEEL: Rgb = [0.50, 0.51, 0.52];
        let Wear { chips, rust, grime, scratches, runs } = wear;
        self.repaint();
        let ragged = 0.5 * self.noise(3.0, 1.1) + 0.25 * self.noise(0.7, 0.7);
        let proud = self.ridges(0.55) * 3.2 + self.ridges(2.2) * 1.2;
        let rubbed = smooth(0.78, 0.92, proud * 0.5 + 0.34 * &ragged + 0.2 * self.noise(16.0, 1.8)) * chips.min(1.0);
        let patches = smooth(2.15, 2.3, self.noise(9.0, 1.2) + 0.35 * &ragged) * chips;
        let bare = (&rubbed + patches).clip(0.0, 1.0);
        let ring = (smooth(0.02, 0.5, self.blur(&bare, 0.35)) - &bare).clip(0.0, 1.0);
        let cut = self.lines((scratches * self.w * self.h / 16384.0) as usize, (1.0, 9.0), (-35.0, 215.0));
        self.z -= 0.07 * &bare * (1.0 - &rubbed) + 0.05 * &cut;
        // Rust gathers in the joints and round the chips, then runs.
        let joints = self.hollows(0.9) * 1.7 + self.hollows(2.5);
        let seat = smooth(0.50, 0.95, &joints * 0.9 + 0.22 * &ragged + 0.16 * self.noise(24.0, 2.0) - 0.15) * rust;
        let seat = (seat + 0.75 * ring * rust).clip(0.0, 1.0);
        let thread = (0.42 + 0.34 * self.grain(1.6, 1.0, 1.0, 0.03) + 0.28 * self.grain(14.0, 1.6, 1.0, 0.2)).clip(0.0, 1.0);
        let bled = self.drip(&(&seat * smooth(0.45, 0.95, &thread)), runs) * smooth(0.25, 0.9, &thread);
        let colour = self.rusty(1.0);
        let dirt = (joints * 0.8 + 0.25 * self.hollows(6.0) + 0.1 * self.noise(18.0, 1.8)).clip(0.0, 1.0) * grime;
        self.mix(0.62 * bled * rust, [0.40, 0.215, 0.10], 0.75, 0.0);
        self.mix(0.66 * dirt, [0.075, 0.068, 0.06], 0.85, 0.0);
        self.mix(&seat * 0.92, colour, 0.92, 0.0);
        let brushed = super::field::shaded(STEEL, 1.0 + 0.10 * self.grain(0.5, 0.5, 0.3, 2.0));
        self.mix(bare, brushed, 0.34 + 0.05 * ragged, 1.0);
        self.mix(cut * 0.7, STEEL, 0.38, 0.9);
        self.z += 0.05 * seat * self.noise(0.6, 0.8);
        self.rough = (&self.rough + 0.05 * self.noise(5.0, 1.2)).clip(0.12, 1.0);
    }

    /// Colour with coverage and depth, then bump direction, roughness, and metal or glow.
    pub fn finish(mut self) -> (Vec<u8>, Vec<u8>) {
        self.repaint();
        let z = self.z.clip(-DEPTH, 0.0);
        let hollows = self.hollows(0.5) * 0.8 + self.hollows(1.6) + 0.6 * self.hollows(4.0);
        let byte = |a: f32| (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let (nx, ny) = (self.nx, self.ny);
        let (mut colour, mut surface) = (Vec::with_capacity(nx * ny * 4), Vec::with_capacity(nx * ny * 4));
        for j in 0..ny {
            for i in 0..nx {
                let at = j * nx + i;
                let gx = (z.v[j * nx + (i + 1) % nx] - z.v[j * nx + (i + nx - 1) % nx]) * RES / 2.0;
                let gy = (z.v[(j + 1) % ny * nx + i] - z.v[(j + ny - 1) % ny * nx + i]) * RES / 2.0;
                let length = (1.0 + gx * gx + gy * gy).sqrt();
                let (bx, by) = (-gx / length, gy / length);
                let limit = (0.94 / bx.hypot(by).max(1e-4)).min(1.0);
                let glow = self.glow.v[at];
                let shade = if glow > 0.05 { 1.0 } else { 1.0 - 0.6 * hollows.v[at].clamp(0.0, 1.0) };
                let last = if glow > 0.02 { 0.55 + 0.45 * glow.clamp(0.0, 1.0) } else { 0.5 * self.metal.v[at].clamp(0.0, 1.0) };
                let depth = if self.gone.v[at] > 0.5 { 0.0 } else { 0.502 + 0.498 * (1.0 + z.v[at] / DEPTH) };
                colour.extend([byte(self.rgb[0].v[at] * shade), byte(self.rgb[1].v[at] * shade), byte(self.rgb[2].v[at] * shade), byte(depth)]);
                surface.extend([byte(bx * limit * 0.5 + 0.5), byte(by * limit * 0.5 + 0.5), byte(self.rough.v[at]), byte(last)]);
            }
        }
        (colour, surface)
    }
}

/// The nearest way round a circle of this length.
fn wrapped(d: f32, length: f32) -> f32 {
    let at = d + length / 2.0;
    at - (at / length).floor() * length - length / 2.0
}

fn blend(field: &mut Field, mask: &Field, to: impl Amount) {
    for (i, (a, &m)) in field.v.iter_mut().zip(&mask.v).enumerate() {
        *a += (to.at(i) - *a) * m.clamp(0.0, 1.0);
    }
}

fn luma(rgb: &[Field; 3]) -> Field {
    0.21 * &rgb[0] + 0.72 * &rgb[1] + 0.07 * &rgb[2]
}

/// A line one texel wide.
fn scratch(out: &mut Field, from: [f32; 2], to: [f32; 2], tone: f32) {
    let [x0, y0] = from.map(|a| a.trunc() as i32);
    let [x1, y1] = to.map(|a| a.trunc() as i32);
    let (w, h) = (out.w as i32, out.h as i32);
    if x0.max(x1) < 0 || y0.max(y1) < 0 || x0.min(x1) >= w || y0.min(y1) >= h {
        return;
    }
    let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
    let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
    let (long, short) = (dx.max(dy), dx.min(dy));
    let (mut x, mut y, mut e) = (x0, y0, 2 * short - long);
    for _ in 0..=long {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            out.v[(y * w + x) as usize] = tone;
        }
        let aside = e >= 0 && long > 0 && short > 0;
        if aside {
            e -= 2 * long;
        }
        e += 2 * short;
        if dx > dy {
            x += sx;
            y += if aside { sy } else { 0 };
        } else {
            y += sy;
            x += if aside { sx } else { 0 };
        }
    }
}
