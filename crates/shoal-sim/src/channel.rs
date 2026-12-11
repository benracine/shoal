//! The acoustic channel: one shared half-duplex medium, taken in turns.
//!
//! Each vehicle owns every twelfth 10-second slot and broadcasts one frame
//! in it. Each receiver independently gets the frame, loses it, or gets it
//! with a flipped bit; receivers beyond range hear nothing.
//!
//! Airtime here is 100 ms per payload byte: 3.2 s for a full frame, which
//! is 256 bits at 80 bps. A WHOI micromodem rate-0 packet, the fielded
//! 80 bps 32-byte mode, is 3.9 s on the wire because of coding, and 5 s
//! with its cycle-init probe. This schedule is the decentralized kind:
//! each vehicle opens its own slot, so there is no cycle-init. Sound takes
//! 3.3 s to cross the 5 km range. The 10 s slot clears the transmission
//! and that propagation, and the remainder is guard time, so the next
//! vehicle does not transmit into a signal still in the water. A satellite
//! TDMA schedule leaves the same kind of guard for light-time.

use uom::si::f64::{Length, Time, Velocity};
use uom::si::time::millisecond;
use uom::si::velocity::meter_per_second;

use crate::rng::Rng;

/// Slot length, milliseconds.
pub const SLOT_MS: u64 = 10_000;
/// Airtime per payload byte at 80 bps, milliseconds.
///
/// 32 bytes is 3.2 s. A WHOI micromodem rate-0 packet is 3.9 s for the
/// same 32 bytes, because of coding; the 10 s slot still clears that
/// longer packet plus 5 km of propagation.
pub const MS_PER_BYTE: u64 = 100;

/// The channel's parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel {
    /// Probability that a receiver in range misses a frame.
    pub loss: f32,
    /// Probability that a frame arrives with one flipped bit.
    pub corrupt: f32,
    /// Range beyond which nothing is heard, meters.
    pub range_m: f32,
}

/// What a transmission does at one receiver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Too far away to hear.
    OutOfRange,
    /// In range, but lost to noise, multipath, or a collision.
    Lost,
    /// Arrives with these bytes, possibly corrupted.
    Arrives(Vec<u8>),
}

impl Channel {
    /// Decides the fate of `frame` at a receiver `distance_m` away.
    pub fn transmit(&self, rng: &mut Rng, distance_m: f32, frame: &[u8]) -> Fate {
        if distance_m > self.range_m {
            return Fate::OutOfRange;
        }
        if rng.chance(self.loss) {
            return Fate::Lost;
        }
        let mut bytes = frame.to_vec();
        if rng.chance(self.corrupt) {
            let bits = u64::try_from(bytes.len().saturating_mul(8)).unwrap_or_default();
            let bit = rng.below(bits);
            let byte = usize::try_from(bit.div_euclid(8)).unwrap_or_default();
            let mask = 1_u8.rotate_left(u32::try_from(bit.rem_euclid(8)).unwrap_or_default());
            if let Some(b) = bytes.get_mut(byte) {
                *b ^= mask;
            }
        }
        Fate::Arrives(bytes)
    }

    /// Milliseconds from the start of a slot until a frame of `bytes` has
    /// fully arrived at a receiver the given distance away.
    ///
    /// Time and distance are different quantities, so passing the former as
    /// the latter is a type error.
    ///
    /// ```compile_fail
    /// use shoal_sim::channel::Channel;
    /// use uom::si::{f64::Time, time::second};
    ///
    /// let _ = Channel::arrival_ms(32, Time::new::<second>(3.0));
    /// ```
    #[must_use]
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "retain the original f32 millisecond quantization and saturating cast"
    )]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "the typed division uses a fixed finite nonzero sound speed"
    )]
    pub fn arrival_ms(bytes: usize, distance: Length) -> u64 {
        let airtime = u64::try_from(bytes)
            .unwrap_or(u64::MAX)
            .saturating_mul(MS_PER_BYTE);
        let sound_speed = Velocity::new::<meter_per_second>(1_500.0_f64);
        let travel_time: Time = distance / sound_speed;
        let propagation = (travel_time.get::<millisecond>().max(0.0) as f32).round() as u64;
        airtime.saturating_add(propagation)
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use uom::si::{
        f64::Length,
        length::{kilometer, meter},
    };

    use super::{Channel, Fate, SLOT_MS};
    use crate::rng::Rng;

    const CHANNEL: Channel = Channel {
        loss: 0.3,
        corrupt: 0.0,
        range_m: 5_000.0,
    };

    #[test]
    fn a_full_frame_at_full_range_fits_in_its_slot() {
        let prop = Channel::arrival_ms(0, Length::new::<meter>(f64::from(CHANNEL.range_m)));
        let ms = Channel::arrival_ms(32, Length::new::<meter>(f64::from(CHANNEL.range_m)));
        assert_eq!(ms, 3_200 + prop, "payload airtime plus propagation");
        assert!(ms < SLOT_MS, "arrives before the next slot starts");
        assert!(
            3_900_u64.saturating_add(prop) < SLOT_MS,
            "a WHOI rate-0 packet plus propagation still fits"
        );
        assert!(
            5_000_u64.saturating_add(prop) < SLOT_MS,
            "a rate-0 signal with its cycle-init probe still fits"
        );
    }

    #[test]
    fn arrival_preserves_every_relevant_millisecond_rounding_boundary() {
        for integer_ms in 0..=4_000_u16 {
            // The exact half-millisecond tie, and the neighboring f32 metre values.
            let tie_m = (f32::from(integer_ms) + 0.5) * 1.5;
            for distance_m in [tie_m.next_down(), tie_m, tie_m.next_up()] {
                assert_eq!(
                    propagation_ms(distance_m),
                    legacy_propagation_ms(distance_m),
                    "distance {distance_m:?} m"
                );
            }
        }
    }

    #[test]
    fn arrival_keeps_zero_negative_and_saturating_edges() {
        for distance_m in [
            0.0,
            -0.0,
            -1.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
            5_000.0,
            5_500.0,
        ] {
            assert_eq!(
                propagation_ms(distance_m),
                legacy_propagation_ms(distance_m)
            );
        }
        assert_eq!(
            Channel::arrival_ms(32, Length::new::<kilometer>(1.5_f64)),
            4_200
        );
    }

    /// Calls the new typed boundary from an original metre-valued test input.
    fn propagation_ms(distance_m: f32) -> u64 {
        Channel::arrival_ms(0, Length::new::<meter>(f64::from(distance_m)))
    }

    /// Evaluates the old float calculation independently of the typed path.
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the original propagation formula is the compatibility oracle"
    )]
    fn legacy_propagation_ms(distance_m: f32) -> u64 {
        (distance_m.max(0.0) / 1.5).round() as u64
    }

    #[test]
    fn nothing_is_heard_beyond_range() {
        let mut rng = Rng::new(1);
        assert_eq!(
            CHANNEL.transmit(&mut rng, 5_001.0, &[1, 2, 3]),
            Fate::OutOfRange,
            "beyond range"
        );
    }

    #[test]
    fn loss_rate_matches_the_setting() {
        let mut rng = Rng::new(2);
        let lost = (0_u32..10_000)
            .filter(|_| CHANNEL.transmit(&mut rng, 100.0, &[0]) == Fate::Lost)
            .count();
        assert!((2_800..3_200).contains(&lost), "{lost} lost of 10 000");
    }

    #[test]
    fn corruption_flips_exactly_one_bit() {
        let noisy = Channel {
            corrupt: 1.0,
            loss: 0.0,
            ..CHANNEL
        };
        let mut rng = Rng::new(3);
        let frame = [0_u8; 32];
        let Fate::Arrives(bytes) = noisy.transmit(&mut rng, 100.0, &frame) else {
            panic!("lossless channel delivers");
        };
        let flipped: u32 = bytes.iter().map(|b| b.count_ones()).sum();
        assert_eq!(flipped, 1, "one bit error");
    }
}
