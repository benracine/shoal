//! One vehicle's protocol state machine: observe, compose, receive.

use core::cmp::Reverse;
use core::ops::Bound;
use std::collections::BTreeMap;

use crate::codec::{Frame, FrameError, MAX_OBS};
use crate::picture::{Obs, ObsKey, Picture, Stamp, Status, VehicleId};
use crate::quant::{Grid, concentration};
use crate::strategy::Strategy;

/// Time for an observation's estimate weight to fall by a factor of `e`, s.
///
/// The plume drifts a few hundred meters in this time, so older detections
/// point to where it was, not where it is.
pub const MEMORY_S: f32 = 1_800.0;
/// Observations older than this are ignored by the estimate and by the
/// strategies that weigh them; their weight has fallen below 0.3%.
pub const HORIZON_S: u32 = 3 * 3_600;
/// Below this total weight a picture has no estimate.
const MIN_WEIGHT: f32 = 1e-6;
/// Cluster radius around the strongest detection, meters.
///
/// A replaced plume is placed beyond this, so the corpse does not pull
/// the estimate into the gap.
const CLUSTER_M: f32 = 1_500.0;

/// A vehicle's protocol state. Driven entirely by its caller: the
/// simulator today, a modem driver on a real vehicle.
#[derive(Clone, Debug)]
pub struct Node {
    /// This vehicle.
    id: VehicleId,
    /// Vehicles in the fleet, at most 32.
    fleet: u8,
    /// How this vehicle fills its frames.
    strategy: Strategy,
    /// This vehicle's copy of the shared state.
    picture: Picture,
    /// Round-robin position: the last key sent.
    cursor: Option<ObsKey>,
    /// How many times this vehicle has sent each key.
    sends: BTreeMap<ObsKey, u8>,
    /// Bitmask of vehicles known to hold each key: its origin, and anyone
    /// heard sending it.
    holders: BTreeMap<ObsKey, u32>,
    /// Peer slots so far: frames this vehicle could have heard.
    expected: u32,
    /// Valid frames this vehicle actually heard.
    heard: u32,
    /// Quantization of observation coordinates.
    grid: Grid,
}

impl Node {
    /// A node with an empty picture, in a domain quantized by `grid`.
    /// Fleets are capped at 32 vehicles.
    #[must_use]
    pub fn new(id: VehicleId, fleet: u8, strategy: Strategy, grid: Grid) -> Self {
        Self {
            id,
            fleet: fleet.min(32),
            strategy,
            picture: Picture::default(),
            cursor: None,
            sends: BTreeMap::new(),
            holders: BTreeMap::new(),
            expected: 0,
            heard: 0,
            grid,
        }
    }

    /// This vehicle's id.
    #[must_use]
    pub const fn id(&self) -> VehicleId {
        self.id
    }

    /// This vehicle's copy of the shared state.
    #[must_use]
    pub const fn picture(&self) -> &Picture {
        &self.picture
    }

    /// Records this vehicle's own detection.
    pub fn observe(&mut self, stamp: Stamp, obs: Obs) {
        let key = ObsKey {
            origin: self.id,
            stamp,
        };
        let _new = self.insert(key, obs);
        self.mark(key, self.id);
    }

    /// Records this vehicle's own position.
    pub fn locate(&mut self, status: Status) {
        let _accepted = self.picture.update_status(self.id, status);
    }

    /// A peer's slot started: one more frame this vehicle could hear.
    pub const fn expect_frame(&mut self) {
        self.expected = self.expected.saturating_add(1);
    }

    /// The fraction of peer frames this vehicle has heard, smoothed so it
    /// starts at one half. Out-of-range peers count as misses.
    #[must_use]
    pub fn delivery_rate(&self) -> f32 {
        ratio(
            self.heard.saturating_add(1),
            self.expected.saturating_add(2),
        )
    }

    /// Builds this vehicle's frame for the slot at `now`.
    pub fn compose(&mut self, now: Stamp) -> Frame {
        let keys = self.choose(now);
        let obs = self.picture.observations();
        let obs = keys
            .iter()
            .filter_map(|k| obs.get(k).map(|&o| (*k, o)))
            .collect();
        for key in keys {
            let n = self.sends.entry(key).or_default();
            *n = n.saturating_add(1);
        }
        Frame {
            sender: self.id,
            status: self.picture.status(self.id).unwrap_or_default(),
            obs,
        }
    }

    /// Integrity-checks and merges a received frame; returns how many
    /// observations were new to this vehicle.
    ///
    /// # Errors
    ///
    /// The [`FrameError`] if the bytes fail to decode; the frame is then
    /// discarded without touching any state. Also returns
    /// [`FrameError::FleetIdentity`] for an invalid sender or origin.
    pub fn receive(&mut self, bytes: &[u8]) -> Result<usize, FrameError> {
        let frame = Frame::decode(bytes)?;
        if frame.sender == self.id
            || frame.sender >= self.fleet
            || frame.obs.iter().any(|(key, _)| key.origin >= self.fleet)
        {
            return Err(FrameError::FleetIdentity);
        }
        self.heard = self.heard.saturating_add(1);
        let _accepted = self.picture.update_status(frame.sender, frame.status);
        let mut new = 0_usize;
        for (key, obs) in frame.obs {
            if self.insert(key, obs) {
                new = new.saturating_add(1);
            }
            self.mark(key, frame.sender);
            self.mark(key, self.id);
        }
        Ok(new)
    }

    /// This vehicle's estimate of the plume center, meters.
    ///
    /// Decision variables: the east and north coordinate, meters.
    /// Objective: minimize the concentration-and-recency-weighted squared
    /// distance to held detections that lie within 1500 m of the strongest
    /// such detection. A replaced source sits outside that radius, so its
    /// corpse does not pull the estimate into the gap. Hard constraint: a
    /// picture whose strongest weight is at most 1e-6 has no estimate.
    /// What is known is the quantized detection; the true center is not.
    /// Success: the estimate lies nearer a heavier distant detection than
    /// a lighter one.
    #[must_use]
    pub fn estimate(&self, now: Stamp) -> Option<(f32, f32)> {
        let peak = self.peak(now)?;
        self.cluster(now, peak)
    }

    /// Adds an observation to the picture. Returns whether it was new.
    fn insert(&mut self, key: ObsKey, obs: Obs) -> bool {
        self.picture.insert_obs(key, obs)
    }

    /// The strongest recent detection.
    fn peak(&self, now: Stamp) -> Option<Fix> {
        let mut best: Option<Fix> = None;
        for (key, obs) in self.picture.observations() {
            let sample = self.fix(*key, *obs, now);
            if sample.weight.total_cmp(&MIN_WEIGHT) != core::cmp::Ordering::Greater {
                continue;
            }
            best = match best {
                None => Some(sample),
                Some(held) if sample.outranks(held) => Some(sample),
                Some(held) => Some(held),
            };
        }
        best
    }

    /// Centroid of the detections clustered on `peak`.
    fn cluster(&self, now: Stamp, peak: Fix) -> Option<(f32, f32)> {
        let mut weight = 0.0_f64;
        let mut east = 0.0_f64;
        let mut north = 0.0_f64;
        for (key, obs) in self.picture.observations() {
            let sample = self.fix(*key, *obs, now);
            if sample.weight.total_cmp(&MIN_WEIGHT) != core::cmp::Ordering::Greater {
                continue;
            }
            let dx = sample.x - peak.x;
            let dy = sample.y - peak.y;
            if libm::hypotf(dx, dy) > CLUSTER_M {
                continue;
            }
            let w = f64::from(sample.weight);
            weight += w;
            east = w.mul_add(f64::from(sample.x), east);
            north = w.mul_add(f64::from(sample.y), north);
        }
        (weight > f64::from(MIN_WEIGHT)).then(|| meters(east / weight, north / weight))
    }

    /// A detection's weight and position at `now`.
    fn fix(&self, key: ObsKey, obs: Obs, now: Stamp) -> Fix {
        Fix {
            weight: weight(key, obs, now),
            x: self.grid.meters(obs.x),
            y: self.grid.meters(obs.y),
        }
    }

    /// Seconds since this vehicle last heard where `peer` was, or since the
    /// start of the run if it never has.
    #[must_use]
    pub fn status_age(&self, peer: VehicleId, now: Stamp) -> u32 {
        self.picture
            .status(peer)
            .map_or_else(|| now.secs(), |s| s.stamp.age_secs(now))
    }

    /// Notes that vehicle `who` holds `key`.
    fn mark(&mut self, key: ObsKey, who: VehicleId) {
        let bit = 1_u32.checked_shl(u32::from(who)).unwrap_or_default();
        *self.holders.entry(key).or_default() |= bit;
    }

    /// The keys to send in the slot at `now`, at most [`MAX_OBS`].
    fn choose(&mut self, now: Stamp) -> Vec<ObsKey> {
        let obs = self.picture.observations();
        let keys: Vec<ObsKey> = match self.strategy {
            Strategy::RoundRobin => {
                let after = self.cursor.map_or(Bound::Unbounded, Bound::Excluded);
                obs.range((after, Bound::Unbounded))
                    .chain(obs.iter())
                    .map(|(k, _)| *k)
                    .take(MAX_OBS.min(obs.len()))
                    .collect()
            }
            Strategy::FreshestFirst => {
                let mut keys: Vec<ObsKey> = (0..self.fleet)
                    .flat_map(|origin| {
                        let first = ObsKey {
                            origin,
                            stamp: Stamp(0),
                        };
                        let last = ObsKey {
                            origin,
                            stamp: Stamp(u16::MAX),
                        };
                        obs.range(first..=last).rev().take(MAX_OBS).map(|(k, _)| *k)
                    })
                    .collect();
                keys.sort_unstable_by_key(|k| (Reverse(k.stamp), *k));
                keys.truncate(MAX_OBS);
                keys
            }
            Strategy::ValuePerByte => {
                let scored: Vec<(f32, ObsKey)> = self
                    .picture
                    .recent(self.fleet, horizon(now))
                    .map(|(&k, &o)| (self.value(k, o, now), k))
                    .filter(|&(v, _)| v > 0.0)
                    .collect();
                pick_diverse(scored)
            }
        };
        if let Some(&last) = keys.last() {
            self.cursor = Some(last);
        }
        keys
    }

    /// Expected improvement to the fleet's estimates from sending `key`
    /// once more: its estimate weight times the expected number of peers
    /// still missing it, boosted when the origin is sensing the plume now.
    /// Every observation costs the same six bytes, so ranking by value is
    /// ranking by value per byte.
    fn value(&self, key: ObsKey, obs: Obs, now: Stamp) -> f32 {
        let holders = self.holders.get(&key).copied().unwrap_or_default();
        let sends = self.sends.get(&key).copied().unwrap_or_default();
        let miss = 1.0 - self.delivery_rate();
        let mut p_missing = 1.0_f32;
        for _ in 0..sends {
            p_missing *= miss;
        }
        let missing: f32 = (0..self.fleet)
            .filter(|&peer| peer != self.id && (holders >> peer) & 1 == 0)
            .map(|_| p_missing)
            .sum();
        let base = weight(key, obs, now) * missing;
        informed_minority_boost(base, self.origin_sensing(key.origin, now))
    }

    /// Whether `origin` recorded a detection at `now` (still in the plume).
    fn origin_sensing(&self, origin: VehicleId, now: Stamp) -> bool {
        self.picture
            .observations()
            .contains_key(&ObsKey { origin, stamp: now })
    }
}

/// How much a second observation from the same origin in one frame is
/// worth, relative to the first: it mostly repeats where that vehicle is.
const SAME_ORIGIN_DISCOUNT: f32 = 0.25;

/// Extra value-per-byte weight when the observation's origin is in the plume.
///
/// Couzin-style informed-minority prior: a detection from a vehicle that is
/// sensing the plume now outranks equal-weight silence from a vehicle that
/// is not. Applied by the value-per-byte scorer when packing a frame.
pub const INFORMED_MINORITY_BOOST: f32 = 1.5;

/// Scales a packing score when the origin is presently detecting the plume.
#[must_use]
pub fn informed_minority_boost(base_value: f32, sender_in_plume: bool) -> f32 {
    if sender_in_plume {
        base_value * INFORMED_MINORITY_BOOST
    } else {
        base_value
    }
}

/// Greedily picks up to [`MAX_OBS`] of the highest-value keys, discounting
/// each remaining key from an origin already picked. Ties go to the lower
/// key, so the choice is deterministic.
fn pick_diverse(mut scored: Vec<(f32, ObsKey)>) -> Vec<ObsKey> {
    let mut picked = Vec::with_capacity(MAX_OBS);
    while picked.len() < MAX_OBS {
        let best = scored
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|(i, &(_, k))| (i, k));
        let Some((i, key)) = best else { break };
        let _taken = scored.swap_remove(i);
        for (v, k) in &mut scored {
            if k.origin == key.origin {
                *v *= SAME_ORIGIN_DISCOUNT;
            }
        }
        picked.push(key);
    }
    picked
}

/// One detection's weight and its position, meters.
#[derive(Clone, Copy)]
struct Fix {
    /// Recency-weighted concentration.
    weight: f32,
    /// East, meters.
    x: f32,
    /// North, meters.
    y: f32,
}

impl Fix {
    /// `self` is a better mode than `other`: heavier, then the lower position
    /// so a tie is deterministic.
    fn outranks(self, other: Self) -> bool {
        match self.weight.total_cmp(&other.weight) {
            core::cmp::Ordering::Greater => true,
            core::cmp::Ordering::Less => false,
            core::cmp::Ordering::Equal => match self.x.total_cmp(&other.x) {
                core::cmp::Ordering::Less => true,
                core::cmp::Ordering::Greater => false,
                core::cmp::Ordering::Equal => {
                    self.y.total_cmp(&other.y) == core::cmp::Ordering::Less
                }
            },
        }
    }
}

/// Meters from the centroid sums. Both coordinates are inside the domain.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "meters within the domain fit f32 comfortably"
)]
const fn meters(east: f64, north: f64) -> (f32, f32) {
    (east as f32, north as f32)
}

/// The oldest stamp still inside [`HORIZON_S`] at `now`.
fn horizon(now: Stamp) -> Stamp {
    Stamp::from_secs(now.secs().saturating_sub(HORIZON_S))
}

/// An observation's weight in the plume estimate at `now`.
fn weight(key: ObsKey, obs: Obs, now: Stamp) -> f32 {
    let age = key.stamp.age_secs(now);
    concentration(obs.level) * libm::expf(-ratio(age, 1) / MEMORY_S)
}

/// `num / den` as a float.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "counts and sim seconds stay far below 2^24, where f32 is exact"
)]
fn ratio(num: u32, den: u32) -> f32 {
    num as f32 / den as f32
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{INFORMED_MINORITY_BOOST, Node, informed_minority_boost};
    use crate::codec::{Frame, FrameError, MAX_OBS};
    use crate::picture::{Obs, ObsKey, Stamp, Status};
    use crate::quant::Grid;
    use crate::strategy::Strategy;

    const GRID: Grid = Grid { size: 10_000.0 };

    /// A node holding `n` of its own detections, one per minute.
    fn node(strategy: Strategy, n: u16) -> Node {
        let mut node = Node::new(0, 4, strategy, GRID);
        for i in 0..n {
            node.observe(
                Stamp(i.saturating_mul(6)),
                Obs {
                    x: 10,
                    y: 20,
                    level: 10,
                },
            );
        }
        node
    }

    /// @relation(R1.5, scope=function)
    #[test]
    fn invalid_frame_identity_leaves_picture_and_counters_unchanged() {
        let mut receiver = node(Strategy::RoundRobin, 1);
        let prior = receiver.picture().clone();
        let heard = receiver.heard;
        let observation = Obs {
            x: 3,
            y: 7,
            level: 9,
        };
        for (sender, origin) in [(0, 1), (4, 1), (1, 4)] {
            let frame = Frame {
                sender,
                status: Status {
                    stamp: Stamp(8),
                    x: 5,
                    y: 6,
                },
                obs: vec![
                    (
                        ObsKey {
                            origin: 2,
                            stamp: Stamp(6),
                        },
                        observation,
                    ),
                    (
                        ObsKey {
                            origin,
                            stamp: Stamp(7),
                        },
                        observation,
                    ),
                ],
            };
            let bytes = frame.encode().expect("valid frame encoding");
            assert_eq!(
                receiver.receive(&bytes),
                Err(FrameError::FleetIdentity),
                "reject sender {sender}, origin {origin}"
            );
            assert_eq!(receiver.picture(), &prior, "no partial merge on rejection");
            assert_eq!(receiver.heard, heard, "a rejected frame is not heard");
        }
    }

    fn sent(node: &mut Node, now: Stamp) -> Vec<u16> {
        node.compose(now)
            .obs
            .iter()
            .map(|(k, _)| k.stamp.0)
            .collect()
    }

    #[test]
    fn round_robin_cycles_through_everything() {
        let mut n = node(Strategy::RoundRobin, 6);
        assert_eq!(sent(&mut n, Stamp(40)), [0, 6, 12, 18], "first four");
        assert_eq!(sent(&mut n, Stamp(40)), [24, 30, 0, 6], "wraps around");
    }

    #[test]
    fn freshest_first_repeats_the_newest() {
        let mut n = node(Strategy::FreshestFirst, 6);
        assert_eq!(sent(&mut n, Stamp(40)), [30, 24, 18, 12], "newest first");
        assert_eq!(sent(&mut n, Stamp(40)), [30, 24, 18, 12], "and again");
    }

    #[test]
    fn value_per_byte_moves_on_after_sending() {
        let mut n = node(Strategy::ValuePerByte, 8);
        let first = sent(&mut n, Stamp(48));
        assert_eq!(first, [42, 36, 30, 24], "recent detections are worth most");
        let second = sent(&mut n, Stamp(48));
        assert_eq!(second, [18, 12, 6, 0], "sent ones are probably delivered");
    }

    #[test]
    fn value_per_byte_skips_what_every_peer_holds() {
        let mut a = node(Strategy::ValuePerByte, 1);
        let mut peers: Vec<Node> = (1..4)
            .map(|id| Node::new(id, 4, Strategy::ValuePerByte, GRID))
            .collect();
        let bytes = a.compose(Stamp(6)).encode().expect("fits");
        for p in &mut peers {
            assert_eq!(p.receive(&bytes), Ok(1), "one new observation");
            let echo = p.compose(Stamp(6)).encode().expect("fits");
            assert!(a.receive(&echo).is_ok(), "echo decodes");
        }
        assert!(
            a.compose(Stamp(6)).obs.is_empty(),
            "nothing left worth sending"
        );
    }

    #[test]
    fn frames_never_exceed_the_limit() {
        for s in Strategy::ALL {
            let mut n = node(s, 50);
            assert!(n.compose(Stamp(400)).obs.len() <= MAX_OBS, "{s:?}");
        }
    }

    /// @relation(R4.4, scope=function)
    #[test]
    fn estimate_follows_the_heavier_distant_detection() {
        let mut n = Node::new(0, 1, Strategy::RoundRobin, GRID);
        let old = Obs {
            x: GRID.cell(1_000.0),
            y: GRID.cell(5_000.0),
            level: 0,
        };
        let newer = Obs {
            x: GRID.cell(8_000.0),
            y: GRID.cell(5_000.0),
            level: 0,
        };
        n.observe(Stamp::from_secs(0), old);
        n.observe(Stamp::from_secs(2_000), newer);
        let (x, y) = n.estimate(Stamp::from_secs(2_000)).expect("two detections");
        let newer_m = (GRID.meters(newer.x), GRID.meters(newer.y));
        let old_m = (GRID.meters(old.x), GRID.meters(old.y));
        let to_newer = libm::hypotf(x - newer_m.0, y - newer_m.1);
        let to_old = libm::hypotf(x - old_m.0, y - old_m.1);
        assert!(
            to_newer < to_old,
            "closer to the newer detection ({to_newer} m) than the old ({to_old} m)"
        );
    }

    #[test]
    fn estimate_needs_a_detection_and_finds_it() {
        let empty = Node::new(0, 4, Strategy::RoundRobin, GRID);
        assert_eq!(empty.estimate(Stamp(0)), None, "no data, no estimate");
        let n = node(Strategy::RoundRobin, 3);
        let (x, y) = n.estimate(Stamp(20)).expect("has detections");
        assert!((x - GRID.meters(10)).abs() < 1.0, "x at the detections");
        assert!((y - GRID.meters(20)).abs() < 1.0, "y at the detections");
    }

    #[test]
    fn receive_rejects_corruption_without_side_effects() {
        let mut a = node(Strategy::RoundRobin, 2);
        let mut b = Node::new(1, 4, Strategy::RoundRobin, GRID);
        let mut bytes = a.compose(Stamp(12)).encode().expect("fits");
        if let Some(byte) = bytes.get_mut(3) {
            *byte ^= 0x10;
        }
        assert!(b.receive(&bytes).is_err(), "corrupt frame rejected");
        assert!(b.picture().observations().is_empty(), "nothing merged");
        assert_eq!(b.status_age(0, Stamp(12)), 120, "status still unknown");
    }

    #[test]
    fn status_age_tracks_the_newest_position() {
        let mut a = Node::new(0, 2, Strategy::RoundRobin, GRID);
        a.locate(Status {
            stamp: Stamp(30),
            x: 1,
            y: 1,
        });
        let mut b = Node::new(1, 2, Strategy::RoundRobin, GRID);
        let bytes = a.compose(Stamp(30)).encode().expect("fits");
        assert_eq!(b.receive(&bytes), Ok(0), "status only");
        assert_eq!(b.status_age(0, Stamp(36)), 60, "heard a minute ago");
        let key = ObsKey {
            origin: 0,
            stamp: Stamp(0),
        };
        assert!(
            b.picture().observations().get(&key).is_none(),
            "no observations"
        );
    }

    #[test]
    fn informed_minority_boost_raises_only_in_plume_senders() {
        let base = 2.0_f32;
        assert!(
            (informed_minority_boost(base, false) - base).abs() < f32::EPSILON,
            "no boost outside the plume"
        );
        let boosted = informed_minority_boost(base, true);
        assert!(
            base.mul_add(-INFORMED_MINORITY_BOOST, boosted).abs() < f32::EPSILON,
            "boost inside the plume"
        );
        assert!(
            informed_minority_boost(base, true) > informed_minority_boost(base, false),
            "in-plume outranks silence"
        );
    }

    /// Inserts `obs` and marks it heard by `origin` (self-knowledge).
    fn remember(n: &mut Node, origin: u8, stamp: Stamp, obs: Obs, label: &str) {
        let key = ObsKey { origin, stamp };
        assert!(n.insert(key, obs), "{label}");
        n.mark(key, origin);
    }

    #[test]
    fn value_per_byte_prefers_origins_still_sensing() {
        let mut n = Node::new(0, 3, Strategy::ValuePerByte, GRID);
        let cold = Obs {
            x: 10,
            y: 20,
            level: 10,
        };
        let hot = Obs {
            x: 30,
            y: 40,
            level: 10,
        };
        // Peer 1 left the plume; peer 2 is still sensing at compose time.
        remember(&mut n, 1, Stamp(0), cold, "peer 1 cold sample");
        remember(&mut n, 2, Stamp(0), hot, "peer 2 older sample");
        remember(&mut n, 2, Stamp(6), hot, "peer 2 still sensing");
        let origins: Vec<u8> = n
            .compose(Stamp(6))
            .obs
            .iter()
            .map(|(k, _)| k.origin)
            .collect();
        assert_eq!(
            origins.first().copied(),
            Some(2),
            "in-plume origin outranks equal-age silence"
        );
    }
}
