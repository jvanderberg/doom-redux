//! Repeatable random numbers: the same stream as numpy's `default_rng`, in which the recipes were tuned.

use std::sync::LazyLock;

pub struct Dice {
    state: u128,
    step: u128,
    half: Option<u32>,
}

const SCRAMBLE: u128 = 0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645;

/// Four words of well-mixed state from one small seed (numpy's `SeedSequence`).
fn spread(seed: u32) -> [u64; 4] {
    const POOL: usize = 4;
    let mut multiplier = 0x43b0_d7e5_u32;
    let mut hash = |value: u32| {
        let value = value ^ multiplier;
        multiplier = multiplier.wrapping_mul(0x931e_8875);
        let value = value.wrapping_mul(multiplier);
        value ^ (value >> 16)
    };
    let mut pool = [0u32; POOL];
    for (i, slot) in pool.iter_mut().enumerate() {
        *slot = hash(if i == 0 { seed } else { 0 });
    }
    for from in 0..POOL {
        for to in 0..POOL {
            if from != to {
                let fresh = hash(pool[from]);
                let value = 0xca01_f9dd_u32.wrapping_mul(pool[to]).wrapping_sub(0x4973_f715_u32.wrapping_mul(fresh));
                pool[to] = value ^ (value >> 16);
            }
        }
    }
    let mut multiplier = 0x8b51_f9dd_u32;
    let words: Vec<u32> = (0..8)
        .map(|i| {
            let value = pool[i % POOL] ^ multiplier;
            multiplier = multiplier.wrapping_mul(0x58f3_8ded);
            let value = value.wrapping_mul(multiplier);
            value ^ (value >> 16)
        })
        .collect();
    [0, 1, 2, 3].map(|i| u64::from(words[2 * i]) | u64::from(words[2 * i + 1]) << 32)
}

/// Layers of the bell curve that normally distributed numbers are picked from.
struct Ziggurat {
    bound: [u64; 256],
    width: [f64; 256],
    height: [f64; 256],
}
const TAIL: f64 = 3.654_152_885_361_009;
static LAYERS: LazyLock<Ziggurat> = LazyLock::new(|| {
    const AREA: f64 = 0.004_928_673_233_992_336;
    const SCALE: f64 = (1u64 << 52) as f64;
    let bell = |x: f64| (-0.5 * x * x).exp();
    let (mut bound, mut width, mut height) = ([0u64; 256], [0.0; 256], [0.0; 256]);
    let mut x = TAIL;
    let base = AREA / bell(x);
    bound[0] = (x / base * SCALE) as u64;
    width[0] = base / SCALE;
    width[255] = x / SCALE;
    height[0] = 1.0;
    height[255] = bell(x);
    for i in (1..255).rev() {
        let next = (-2.0 * (AREA / x + bell(x)).ln()).sqrt();
        bound[i + 1] = (next / x * SCALE) as u64;
        width[i] = next / SCALE;
        height[i] = bell(next);
        x = next;
    }
    Ziggurat { bound, width, height }
});

impl Dice {
    pub fn new(seed: u32) -> Self {
        let words = spread(seed);
        let join = |a: u64, b: u64| u128::from(a) << 64 | u128::from(b);
        let mut dice = Self { state: 0, step: join(words[2], words[3]) << 1 | 1, half: None };
        dice.advance();
        dice.state = dice.state.wrapping_add(join(words[0], words[1]));
        dice.advance();
        dice
    }

    fn advance(&mut self) {
        self.state = self.state.wrapping_mul(SCRAMBLE).wrapping_add(self.step);
    }

    fn word(&mut self) -> u64 {
        self.advance();
        ((self.state >> 64) as u64 ^ self.state as u64).rotate_right((self.state >> 122) as u32)
    }

    fn half_word(&mut self) -> u32 {
        self.half.take().unwrap_or_else(|| {
            let word = self.word();
            self.half = Some((word >> 32) as u32);
            word as u32
        })
    }

    /// Evenly between 0 and 1.
    pub fn unit(&mut self) -> f64 {
        (self.word() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A whole number below `n`.
    pub fn below(&mut self, n: u32) -> usize {
        if n < 2 {
            return 0;
        }
        let mut product = u64::from(self.half_word()) * u64::from(n);
        let reject = (u32::MAX - (n - 1)) % n;
        while (product as u32) < reject {
            product = u64::from(self.half_word()) * u64::from(n);
        }
        (product >> 32) as usize
    }

    /// Around 0 with deviation 1.
    pub fn normal(&mut self) -> f64 {
        let layers = &*LAYERS;
        loop {
            let word = self.word();
            let layer = (word & 0xff) as usize;
            let word = word >> 8;
            let size = (word >> 1) & 0x000f_ffff_ffff_ffff;
            let x = size as f64 * layers.width[layer];
            let x = if word & 1 == 1 { -x } else { x };
            if size < layers.bound[layer] {
                return x;
            }
            if layer == 0 {
                loop {
                    let past = -(-self.unit()).ln_1p() / TAIL;
                    let y = -(-self.unit()).ln_1p();
                    if y + y > past * past {
                        return if (size >> 8) & 1 == 1 { -(TAIL + past) } else { TAIL + past };
                    }
                }
            }
            let (top, bottom) = (layers.height[layer - 1], layers.height[layer]);
            if (top - bottom) * self.unit() + bottom < (-0.5 * x * x).exp() {
                return x;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dice;

    /// Reference values from `numpy.random.default_rng(12345)`.
    #[test]
    fn same_numbers_as_numpy() {
        let mut dice = Dice::new(12345);
        assert_eq!([dice.unit(), dice.unit(), dice.unit()], [0.227_336_022_467_169_66, 0.316_758_339_709_752_87, 0.797_365_457_332_734_1]);
        assert_eq!([0; 5].map(|_| dice.below(7)), [4, 4, 6, 2, 5]);
        let normals: Vec<f64> = (0..2_000_000).map(|_| dice.normal()).collect();
        assert!((normals[0] + 1.367_792_7).abs() < 1e-7);
        assert!((normals.iter().sum::<f64>() - 2_142.573_007_106_140_3).abs() < 1e-6);
        assert!((dice.unit() - 0.280_604_049_158_813_3).abs() < 1e-15);
    }
}
