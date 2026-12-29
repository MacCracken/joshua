//! The simulation's random number generator.

use serde::{Deserialize, Serialize};

/// Deterministic random number generator (PCG32) of a
/// [`Simulation`](crate::simulation::Simulation).
///
/// Gives the same numbers as `hisab::Pcg32` for the same seed and stream, except for
/// [`next_f32`](Self::next_f32), which can return 1 there. Unlike it, the state can be
/// saved: a simulation that is loaded in the middle of a run continues with
/// the numbers the original would have drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimRng {
    state: u64,
    inc: u64,
}

impl SimRng {
    /// Create a generator. Different streams give unrelated numbers for the same seed.
    #[must_use]
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: (stream << 1) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        rng.next_u32();
        rng
    }

    /// Generate the next `u32`.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.inc);
        let xor_shifted = (((old >> 18) ^ old) >> 27) as u32;
        xor_shifted.rotate_right((old >> 59) as u32)
    }

    /// Generate a random `f64` in `[0, 1)`.
    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) / (f64::from(u32::MAX) + 1.0)
    }

    /// Generate a random `f32` in `[0, 1)`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        // An f32 holds 24 bits. More of them could round up to 1.
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }

    /// Generate a random `f64` in `[lo, hi)`.
    #[inline]
    pub fn next_f64_range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }

    /// Generate a random `f64` from the standard normal distribution N(0, 1).
    #[inline]
    pub fn next_normal(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-300); // avoid log(0)
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_numbers_as_hisab() {
        for (seed, stream) in [(0, 0), (42, 0), (u64::MAX, 7), (1, u64::MAX)] {
            let mut ours = SimRng::new(seed, stream);
            let mut hisab = hisab::Pcg32::new(seed, stream);
            for _ in 0..1000 {
                assert_eq!(ours.next_u32(), hisab.next_u32());
            }
            assert_eq!(ours.next_f64(), hisab.next_f64());
            assert_eq!(
                ours.next_f64_range(-3.0, 9.0),
                hisab.next_f64_range(-3.0, 9.0)
            );
            assert_eq!(ours.next_normal(), hisab.next_normal());
        }
    }

    #[test]
    fn next_f32_stays_below_one() {
        // The largest value: all bits set.
        let largest = (u32::MAX >> 8) as f32 / 16_777_216.0;
        assert!(largest < 1.0);

        let mut rng = SimRng::new(3, 0);
        assert!((0..10_000).all(|_| (0.0..1.0).contains(&rng.next_f32())));
    }

    #[test]
    fn serde_roundtrip_keeps_the_position() {
        let mut rng = SimRng::new(u64::MAX, 3);
        for _ in 0..17 {
            rng.next_u32();
        }
        let json = serde_json::to_string(&rng).unwrap();
        let mut back: SimRng = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rng);
        assert_eq!(back.next_u32(), rng.next_u32());
    }
}
