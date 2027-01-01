//! A rectangle of numbers with the arithmetic the recipes are written in.

use std::borrow::Borrow;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Rem, Sub, SubAssign};

pub type Rgb = [f32; 3];

#[derive(Clone, Default)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}

/// A number, or one number per texel.
pub trait Amount {
    fn at(&self, i: usize) -> f32;
}
impl Amount for f32 {
    fn at(&self, _: usize) -> f32 {
        *self
    }
}
impl Amount for Field {
    fn at(&self, i: usize) -> f32 {
        self.v[i]
    }
}
impl Amount for &Field {
    fn at(&self, i: usize) -> f32 {
        self.v[i]
    }
}

/// A colour, or one colour per texel.
pub trait Hue {
    fn at(&self, i: usize) -> Rgb;
}
impl Hue for Rgb {
    fn at(&self, _: usize) -> Rgb {
        *self
    }
}

/// One colour per texel.
#[derive(Clone)]
pub struct Paint(pub [Field; 3]);
impl Hue for Paint {
    fn at(&self, i: usize) -> Rgb {
        [0, 1, 2].map(|c| self.0[c].v[i])
    }
}
impl Hue for &Paint {
    fn at(&self, i: usize) -> Rgb {
        (*self).at(i)
    }
}
impl Paint {
    pub fn plus(self, extra: &Field) -> Self {
        Self(self.0.map(|c| c + extra))
    }
}

/// `rgb`, lighter or darker from texel to texel.
pub fn shaded(rgb: Rgb, by: impl Borrow<Field>) -> Paint {
    Paint(rgb.map(|c| by.borrow() * c))
}

pub fn dim(rgb: Rgb, by: f32) -> Rgb {
    rgb.map(|c| c * by)
}

impl Field {
    pub fn new(w: usize, h: usize, value: f32) -> Self {
        Self { w, h, v: vec![value; w * h] }
    }

    pub fn like(&self, value: f32) -> Self {
        Self::new(self.w, self.h, value)
    }

    pub fn map(&self, f: impl Fn(f32) -> f32) -> Self {
        Self { w: self.w, h: self.h, v: self.v.iter().map(|&a| f(a)).collect() }
    }

    pub fn zip(&self, b: impl Amount, f: impl Fn(f32, f32) -> f32) -> Self {
        Self { w: self.w, h: self.h, v: self.v.iter().enumerate().map(|(i, &a)| f(a, b.at(i))).collect() }
    }

    pub fn abs(&self) -> Self {
        self.map(f32::abs)
    }
    pub fn floor(&self) -> Self {
        self.map(f32::floor)
    }
    pub fn sin(&self) -> Self {
        self.map(f32::sin)
    }
    pub fn cos(&self) -> Self {
        self.map(f32::cos)
    }
    pub fn exp(&self) -> Self {
        self.map(f32::exp)
    }
    pub fn sqrt(&self) -> Self {
        self.map(f32::sqrt)
    }
    pub fn squared(&self) -> Self {
        self.map(|a| a * a)
    }
    pub fn pow(&self, e: f32) -> Self {
        self.map(|a| a.powf(e))
    }
    pub fn clip(&self, lo: f32, hi: f32) -> Self {
        self.map(|a| a.clamp(lo, hi))
    }
    /// Height of a circle's edge over its middle: 1 at 0, 0 from 1 on.
    pub fn round(&self) -> Self {
        self.map(|a| (1.0 - a * a).max(0.0).sqrt())
    }
    pub fn max(&self, b: impl Amount) -> Self {
        self.zip(b, f32::max)
    }
    pub fn min(&self, b: impl Amount) -> Self {
        self.zip(b, f32::min)
    }
    pub fn hypot(&self, b: impl Amount) -> Self {
        self.zip(b, |a, b| (a * a + b * b).sqrt())
    }
    /// Angle of the direction whose sideways part is `x`, with this as the other.
    pub fn atan2(&self, x: impl Amount) -> Self {
        self.zip(x, f32::atan2)
    }
    pub fn lt(&self, b: impl Amount) -> Self {
        self.zip(b, |a, b| f32::from(u8::from(a < b)))
    }
    pub fn gt(&self, b: impl Amount) -> Self {
        self.zip(b, |a, b| f32::from(u8::from(a > b)))
    }

    /// This where `on`, `other` elsewhere.
    pub fn or(&self, on: impl Borrow<Self>, other: impl Amount) -> Self {
        let on = on.borrow();
        Self { w: self.w, h: self.h, v: self.v.iter().enumerate().map(|(i, &a)| if on.v[i] > 0.0 { a } else { other.at(i) }).collect() }
    }

    pub fn mean(&self) -> f32 {
        (self.v.iter().map(|&a| f64::from(a)).sum::<f64>() / self.v.len() as f64) as f32
    }

    pub fn deviation(&self) -> f32 {
        let mean = f64::from(self.mean());
        (self.v.iter().map(|&a| (f64::from(a) - mean).powi(2)).sum::<f64>() / self.v.len() as f64).sqrt() as f32
    }

    /// Everything moved down by `rows`, wrapping round.
    pub fn rolled(&self, rows: usize) -> Self {
        let mut out = self.clone();
        out.v.rotate_right(rows % self.h * self.w);
        out
    }

    /// A quarter turn anticlockwise.
    pub fn turned(&self) -> Self {
        let (w, h) = (self.h, self.w);
        let v = (0..w * h).map(|i| self.v[(i % w) * self.w + (self.w - 1 - i / w)]).collect();
        Self { w, h, v }
    }

    pub fn cut(&self, i0: usize, j0: usize, w: usize, h: usize) -> Self {
        let v = (j0..j0 + h).flat_map(|j| &self.v[j * self.w + i0..j * self.w + i0 + w]).copied().collect();
        Self { w, h, v }
    }

    pub fn paste(&mut self, i0: usize, j0: usize, part: &Self) {
        for (j, row) in part.v.chunks_exact(part.w).enumerate() {
            let at = (j0 + j) * self.w + i0;
            self.v[at..at + part.w].copy_from_slice(row);
        }
    }
}

/// 0 at `lo`, 1 at `hi`, easing in and out; `lo` may be the larger.
pub fn smooth(lo: f32, hi: f32, x: impl Borrow<Field>) -> Field {
    x.borrow().map(|x| ease((x - lo) / (hi - lo)))
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

macro_rules! operator {
    ($op:ident, $f:ident, $calc:expr) => {
        impl $op<Field> for Field {
            type Output = Field;
            fn $f(mut self, b: Field) -> Field {
                self.v.iter_mut().zip(&b.v).for_each(|(a, &b)| *a = $calc(*a, b));
                self
            }
        }
        impl $op<&Field> for Field {
            type Output = Field;
            fn $f(mut self, b: &Field) -> Field {
                self.v.iter_mut().zip(&b.v).for_each(|(a, &b)| *a = $calc(*a, b));
                self
            }
        }
        impl $op<Field> for &Field {
            type Output = Field;
            fn $f(self, mut b: Field) -> Field {
                b.v.iter_mut().zip(&self.v).for_each(|(b, &a)| *b = $calc(a, *b));
                b
            }
        }
        impl $op<&Field> for &Field {
            type Output = Field;
            fn $f(self, b: &Field) -> Field {
                self.zip(b, $calc)
            }
        }
        impl $op<f32> for Field {
            type Output = Field;
            fn $f(mut self, b: f32) -> Field {
                self.v.iter_mut().for_each(|a| *a = $calc(*a, b));
                self
            }
        }
        impl $op<f32> for &Field {
            type Output = Field;
            fn $f(self, b: f32) -> Field {
                self.map(|a| $calc(a, b))
            }
        }
        impl $op<Field> for f32 {
            type Output = Field;
            fn $f(self, mut b: Field) -> Field {
                b.v.iter_mut().for_each(|b| *b = $calc(self, *b));
                b
            }
        }
        impl $op<&Field> for f32 {
            type Output = Field;
            fn $f(self, b: &Field) -> Field {
                b.map(|b| $calc(self, b))
            }
        }
    };
}
operator!(Add, add, |a: f32, b: f32| a + b);
operator!(Sub, sub, |a: f32, b: f32| a - b);
operator!(Mul, mul, |a: f32, b: f32| a * b);
operator!(Div, div, |a: f32, b: f32| a / b);
// Never negative, so that patterns repeat evenly across zero.
operator!(Rem, rem, |a: f32, b: f32| a - (a / b).floor() * b);

macro_rules! assign {
    ($op:ident, $f:ident, $calc:expr) => {
        impl<T: Amount> $op<T> for Field {
            fn $f(&mut self, b: T) {
                self.v.iter_mut().enumerate().for_each(|(i, a)| *a = $calc(*a, b.at(i)));
            }
        }
    };
}
assign!(AddAssign, add_assign, |a: f32, b: f32| a + b);
assign!(SubAssign, sub_assign, |a: f32, b: f32| a - b);
assign!(MulAssign, mul_assign, |a: f32, b: f32| a * b);

impl Neg for Field {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
impl Neg for &Field {
    type Output = Field;
    fn neg(self) -> Field {
        self * -1.0
    }
}
