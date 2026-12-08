//! A tiny seeded generator, so every run is reproducible from its seed.

/// `SplitMix64`: one `u64` of state, statistically solid for simulation, and
/// identical on every platform.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    /// A generator seeded with `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 random bits.
    pub const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30_u32)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27_u32)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31_u32)
    }

    /// Uniform in `[0, 1)`, from the top 24 bits.
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "24-bit integers are exactly representable in f32"
    )]
    pub const fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40_u32) as f32 / (1_u32 << 24_u32) as f32
    }

    /// True with probability `p`.
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// Uniform in `[0, n)`, or zero if `n` is zero. The modulo bias is
    /// below 2^-32 for the small `n` used here.
    pub const fn below(&mut self, n: u64) -> u64 {
        match self.next_u64().checked_rem(n) {
            Some(r) => r,
            None => 0,
        }
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::Rng;

    #[test]
    fn unit_interval_and_deterministic() {
        let (mut a, mut b) = (Rng::new(1), Rng::new(1));
        for _ in 0_u32..1_000 {
            let x = a.unit();
            assert!((0.0..1.0).contains(&x), "sample {x} outside [0, 1)");
            assert_eq!(x.to_bits(), b.unit().to_bits(), "same seed, same sequence");
        }
    }

    #[test]
    fn chance_matches_its_probability() {
        let mut r = Rng::new(7);
        let hits = (0_u32..10_000).filter(|_| r.chance(0.3)).count();
        assert!(
            (2_800..3_200).contains(&hits),
            "{hits} hits of 10 000 at p = 0.3"
        );
    }
}
