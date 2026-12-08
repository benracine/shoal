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

use crate::rng::Rng;

/// Slot length, milliseconds.
pub const SLOT_MS: u64 = 10_000;
/// Airtime per payload byte at 80 bps, milliseconds.
///
/// 32 bytes is 3.2 s. A WHOI micromodem rate-0 packet is 3.9 s for the
/// same 32 bytes, because of coding; the 10 s slot still clears that
/// longer packet plus 5 km of propagation.
pub const MS_PER_BYTE: u64 = 100;
/// Speed of sound in seawater, meters per millisecond.
const SOUND_M_PER_MS: f32 = 1.5;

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
    /// fully arrived `distance_m` away.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "distances are non-negative and far below u64::MAX ms"
    )]
    pub fn arrival_ms(bytes: usize, distance_m: f32) -> u64 {
        let airtime = u64::try_from(bytes)
            .unwrap_or(u64::MAX)
            .saturating_mul(MS_PER_BYTE);
        let propagation = (distance_m.max(0.0) / SOUND_M_PER_MS).round() as u64;
        airtime.saturating_add(propagation)
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Channel, Fate, SLOT_MS};
    use crate::rng::Rng;

    const CHANNEL: Channel = Channel {
        loss: 0.3,
        corrupt: 0.0,
        range_m: 5_000.0,
    };

    #[test]
    fn a_full_frame_at_full_range_fits_in_its_slot() {
        let prop = Channel::arrival_ms(0, CHANNEL.range_m);
        let ms = Channel::arrival_ms(32, CHANNEL.range_m);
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
