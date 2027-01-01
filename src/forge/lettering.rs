//! Flat artwork painted on a surface: shapes and words, drawn finer than the texels and averaged down.

use super::field::Field;
use super::slab::{RES, Rect, Slab};

/// Samples per texel, each way.
const FINE: usize = 4;
/// Aileron Regular, a typeface its author placed in the public domain.
const TYPEFACE: &[u8] = include_bytes!("../../assets/aileron.ttf");
type Point = [f32; 2];

pub struct Art {
    w: usize,
    h: usize,
    /// Samples per unit.
    scale: f32,
    v: Vec<bool>,
}

impl Art {
    /// Artwork for a whole surface, in map units.
    pub fn on(s: &Slab) -> Self {
        Self::sized(s.w, s.h, RES)
    }

    /// Blank artwork of so many units, each of which will be `texels` texels wide.
    pub fn sized(w: f32, h: f32, texels: f32) -> Self {
        let scale = texels * FINE as f32;
        let (w, h) = ((w * texels) as usize * FINE, (h * texels) as usize * FINE);
        Self { w, h, scale, v: vec![false; w * h] }
    }

    fn fill(&mut self, [x0, y0, x1, y1]: Rect, on: bool, inside: impl Fn(f32, f32) -> bool) {
        let scale = self.scale;
        let range = |a: f32, b: f32, n: usize| (a * scale).max(0.0) as usize..((b * scale).max(0.0) as usize + 1).min(n);
        for j in range(y0, y1, self.h) {
            for i in range(x0, x1, self.w) {
                if inside((i as f32 + 0.5) / scale, (j as f32 + 0.5) / scale) {
                    self.v[j * self.w + i] = on;
                }
            }
        }
    }

    pub fn ellipse(&mut self, at: Rect, on: bool) {
        let [x0, y0, x1, y1] = at;
        let (cx, cy, rx, ry) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1), (x1 - x0) / 2.0, (y1 - y0) / 2.0);
        self.fill(at, on, |x, y| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) < 1.0);
    }

    /// Rectangle with corners of radius `r`.
    pub fn block(&mut self, at: Rect, r: f32, on: bool) {
        let [x0, y0, x1, y1] = at;
        self.fill(at, on, |x, y| {
            let (dx, dy) = ((x0 + r - x).max(x - x1 + r).max(0.0), (y0 + r - y).max(y - y1 + r).max(0.0));
            dx * dx + dy * dy <= r * r && x >= x0 && x <= x1 && y >= y0 && y <= y1
        });
    }

    pub fn polygon(&mut self, points: &[Point], on: bool) {
        self.fill(bounds(points, 0.0), on, |x, y| edges(points).filter(|&(a, b)| crosses(a, b, x, y)).count() % 2 == 1);
    }

    pub fn line(&mut self, a: Point, b: Point, width: f32, on: bool) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = dx.hypot(dy);
        let (nx, ny) = (-dy / long * width / 2.0, dx / long * width / 2.0);
        self.polygon(&[[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]], on);
    }

    /// A word centred on a point, its letters made bolder by `stroke` all round.
    pub fn word(&mut self, text: &str, [cx, cy]: Point, size: f32, stroke: f32) {
        let face = ttf_parser::Face::parse(TYPEFACE, 0).expect("the typeface is part of the program");
        let scale = size / f32::from(face.units_per_em());
        let glyphs: Vec<_> = text.chars().filter_map(|c| face.glyph_index(c)).collect();
        let advance = |g| f32::from(face.glyph_hor_advance(g).unwrap_or(0)) * scale;
        let mut x = cx - glyphs.iter().map(|&g| advance(g)).sum::<f32>() / 2.0;
        let y = cy + f32::from(face.ascender() + face.descender()) * scale / 2.0;
        for glyph in glyphs {
            let mut outline = Outline { x, y, scale, loops: Vec::new() };
            face.outline_glyph(glyph, &mut outline);
            let loops = outline.loops;
            let all: Vec<Point> = loops.iter().flatten().copied().collect();
            if !all.is_empty() {
                self.fill(bounds(&all, stroke), true, |x, y| {
                    let mut lines = loops.iter().flat_map(|l| edges(l));
                    let inside = lines.clone().filter(|&(a, b)| crosses(a, b, x, y)).count() % 2 == 1;
                    inside || lines.any(|(a, b)| distance(a, b, x, y) < stroke)
                });
            }
            x += advance(glyph);
        }
    }

    /// The part of the surface in view.
    pub fn mask(&self, s: &Slab) -> Field {
        s.view(&self.coverage())
    }

    /// How much of each texel is covered.
    pub fn coverage(&self) -> Field {
        let (w, h) = (self.w / FINE, self.h / FINE);
        let covered = |i: usize| {
            let (x, y) = (i % w * FINE, i / w * FINE);
            (0..FINE * FINE).filter(|k| self.v[(y + k / FINE) * self.w + x + k % FINE]).count() as f32 / (FINE * FINE) as f32
        };
        Field { w, h, v: (0..w * h).map(covered).collect() }
    }
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + Clone {
    points.iter().zip(points.iter().cycle().skip(1)).map(|(&a, &b)| (a, b))
}

/// Whether a line going left from (x, y) meets this edge.
fn crosses(a: Point, b: Point, x: f32, y: f32) -> bool {
    (a[1] > y) != (b[1] > y) && x > (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
}

fn distance(a: Point, b: Point, x: f32, y: f32) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (x - a[0] - t * dx).hypot(y - a[1] - t * dy)
}

fn bounds(points: &[Point], by: f32) -> Rect {
    let most = |k: usize, sign: f32| points.iter().map(|p| p[k] * sign).fold(f32::MIN, f32::max) * sign + sign * by;
    [most(0, -1.0), most(1, -1.0), most(0, 1.0), most(1, 1.0)]
}

/// Collects a letter's outline as closed loops of short lines.
struct Outline {
    x: f32,
    y: f32,
    scale: f32,
    loops: Vec<Vec<Point>>,
}

impl Outline {
    fn place(&self, x: f32, y: f32) -> Point {
        [self.x + x * self.scale, self.y - y * self.scale]
    }

    fn curve(&mut self, at: impl Fn(Point, f32) -> Point) {
        const PARTS: usize = 6;
        if let Some(path) = self.loops.last_mut() {
            let from = path.last().copied().unwrap_or_default();
            path.extend((1..=PARTS).map(|i| at(from, i as f32 / PARTS as f32)));
        }
    }
}

impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.loops.push(vec![self.place(x, y)]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let to = self.place(x, y);
        self.loops.last_mut().expect("a line follows a move").push(to);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (b, c) = (self.place(x1, y1), self.place(x, y));
        self.curve(|a, t| [0, 1].map(|k| (1.0 - t).powi(2) * a[k] + 2.0 * t * (1.0 - t) * b[k] + t * t * c[k]));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (b, c, d) = (self.place(x1, y1), self.place(x2, y2), self.place(x, y));
        let u = |t: f32| 1.0 - t;
        self.curve(|a, t| [0, 1].map(|k| u(t).powi(3) * a[k] + 3.0 * t * u(t).powi(2) * b[k] + 3.0 * t * t * u(t) * c[k] + t.powi(3) * d[k]));
    }
    fn close(&mut self) {}
}
