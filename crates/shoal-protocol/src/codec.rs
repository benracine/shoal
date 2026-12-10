//! The acoustic frame: at most 32 bytes, checked by CRC-16.
//!
//! Layout, little-endian:
//!
//! | bytes | field                                      |
//! |-------|--------------------------------------------|
//! | 1     | sender                                     |
//! | 1     | observation count, 0 to 4                  |
//! | 4     | sender status: stamp (2), x, y             |
//! | 6 * n | observations: origin, stamp (2), x, y, level |
//! | 2     | CRC-16/CCITT-FALSE over everything before  |

use crate::picture::{Obs, ObsKey, Stamp, Status, VehicleId};

/// The largest frame the modem carries at 80 bps, bytes.
pub const MAX_FRAME_BYTES: usize = 32;
/// Observations that fit in one frame.
pub const MAX_OBS: usize = 4;
/// Bytes per observation on the wire.
const OBS_BYTES: usize = 6;

/// One transmission: the sender's own status and a few observations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Who sent it.
    pub sender: VehicleId,
    /// Where the sender was, and when.
    pub status: Status,
    /// At most [`MAX_OBS`] observations.
    pub obs: Vec<(ObsKey, Obs)>,
}

/// Why bytes are not a valid frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    /// More than [`MAX_OBS`] observations.
    TooManyObs,
    /// The length does not match the observation count.
    Length,
    /// The checksum does not match: the frame was corrupted in transit.
    Checksum,
    /// Sender or observation origin is not valid for the receiving fleet.
    FleetIdentity,
}

impl Frame {
    /// Encodes the frame, checksum last.
    ///
    /// # Errors
    ///
    /// [`FrameError::TooManyObs`] if the frame holds more than [`MAX_OBS`]
    /// observations.
    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        let count = u8::try_from(self.obs.len())
            .ok()
            .filter(|&n| usize::from(n) <= MAX_OBS)
            .ok_or(FrameError::TooManyObs)?;
        let mut out = Vec::with_capacity(MAX_FRAME_BYTES);
        out.extend([self.sender, count]);
        out.extend(self.status.stamp.0.to_le_bytes());
        out.extend([self.status.x, self.status.y]);
        for (key, obs) in &self.obs {
            out.push(key.origin);
            out.extend(key.stamp.0.to_le_bytes());
            out.extend([obs.x, obs.y, obs.level]);
        }
        out.extend(crc16(&out).to_le_bytes());
        Ok(out)
    }

    /// Decodes and integrity-checks a received frame.
    ///
    /// # Errors
    ///
    /// [`FrameError::Checksum`] if the bytes were corrupted, or
    /// [`FrameError::Length`] / [`FrameError::TooManyObs`] if they are not
    /// a well-formed frame.
    pub fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (body, crc) = bytes.split_last_chunk::<2>().ok_or(FrameError::Length)?;
        if crc16(body) != u16::from_le_bytes(*crc) {
            return Err(FrameError::Checksum);
        }
        let [sender, count, t0, t1, sx, sy, rest @ ..] = body else {
            return Err(FrameError::Length);
        };
        if usize::from(*count) > MAX_OBS {
            return Err(FrameError::TooManyObs);
        }
        let (chunks, remainder) = rest.as_chunks::<OBS_BYTES>();
        if !remainder.is_empty() || chunks.len() != usize::from(*count) {
            return Err(FrameError::Length);
        }
        let obs = chunks
            .iter()
            .map(|&[origin, s0, s1, x, y, level]| {
                let key = ObsKey {
                    origin,
                    stamp: Stamp(u16::from_le_bytes([s0, s1])),
                };
                (key, Obs { x, y, level })
            })
            .collect();
        Ok(Self {
            sender: *sender,
            status: Status {
                stamp: Stamp(u16::from_le_bytes([*t0, *t1])),
                x: *sx,
                y: *sy,
            },
            obs,
        })
    }
}

/// CRC-16/CCITT-FALSE: polynomial 0x1021, initial value 0xFFFF. Detects
/// every single-bit and every odd-count bit error.
#[must_use]
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= u16::from_be_bytes([byte, 0]);
        for _ in 0_u8..8 {
            let carry = crc & 0x8000 != 0;
            crc = crc.wrapping_shl(1);
            if carry {
                crc ^= 0x1021;
            }
        }
    }
    crc
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Frame, FrameError, MAX_FRAME_BYTES, MAX_OBS, crc16};
    use crate::picture::{Obs, ObsKey, Stamp, Status};
    use proptest::collection::vec;
    use proptest::prelude::{any, prop_assert, prop_assert_eq, proptest};

    fn frame(n: u8) -> Frame {
        Frame {
            sender: 7,
            status: Status {
                stamp: Stamp(4_320),
                x: 12,
                y: 250,
            },
            obs: (0..n)
                .map(|i| {
                    let key = ObsKey {
                        origin: i,
                        stamp: Stamp(u16::from(i).saturating_mul(6)),
                    };
                    (
                        key,
                        Obs {
                            x: i,
                            y: 255,
                            level: 200,
                        },
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn crc_matches_the_standard_check_value() {
        assert_eq!(crc16(b"123456789"), 0x29B1, "CRC-16/CCITT-FALSE check");
    }

    /// @relation(R1.3, scope=function)
    #[test]
    fn a_full_frame_fits_the_modem() {
        let bytes = frame(4).encode().expect("four observations fit");
        assert_eq!(
            bytes.len(),
            MAX_FRAME_BYTES,
            "a full frame is exactly 32 bytes"
        );
        assert_eq!(
            frame(5).encode(),
            Err(FrameError::TooManyObs),
            "a fifth observation does not fit"
        );
    }

    #[test]
    fn round_trips_every_size() {
        for n in 0..=4 {
            let f = frame(n);
            let bytes = f.encode().expect("fits");
            assert_eq!(Frame::decode(&bytes), Ok(f), "{n} observations");
        }
    }

    // @relation(R1.4, scope=range_start)
    proptest! {
        /// @relation(R1.4, scope=function)
        #[test]
        fn any_single_bit_error_is_detected(n in 0_u8..=4, bit in any::<usize>()) {
            let mut bytes = frame(n).encode().expect("fits");
            let bits = bytes.len().saturating_mul(8);
            let bit = bit.checked_rem(bits).unwrap_or_default();
            let shift = u32::try_from(bit.rem_euclid(8)).expect("below 8");
            let byte = bytes.get_mut(bit.div_euclid(8)).expect("in range");
            *byte ^= 1_u8.rotate_left(shift);
            prop_assert_eq!(Frame::decode(&bytes), Err(FrameError::Checksum));
        }

        #[test]
        fn decode_never_panics(bytes in vec(any::<u8>(), 0..64)) {
            if let Ok(f) = Frame::decode(&bytes) {
                prop_assert!(f.obs.len() <= MAX_OBS, "decoded frames respect the limit");
            }
        }
    }
    // @relation(R1.4, scope=range_end)
}
