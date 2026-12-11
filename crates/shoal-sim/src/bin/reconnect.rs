//! Controlled two-group plume handoff and reconnect experiment.

#[expect(
    clippy::redundant_pub_crate,
    reason = "recording helper is visible only to the binary"
)]
#[path = "reconnect/viewer.rs"]
mod viewer;

#[expect(
    clippy::redundant_pub_crate,
    reason = "sensitivity helper is visible only to the binary"
)]
#[path = "reconnect/sensitivity.rs"]
mod sensitivity;

#[expect(
    clippy::redundant_pub_crate,
    reason = "experiment helpers are visible only to the binary"
)]
mod model {
    //! Prescribed sampling tracks and paired channel conditions.

    use shoal_environment::Vec2;

    /// Number of gliders in both groups.
    pub(super) const FLEET: u8 = 6;
    /// Number of gliders in each group.
    const GROUP_SIZE: u8 = 3;
    /// Seconds between broadcasts.
    pub(super) const SLOT_S: u16 = 10;
    /// Final slot, in simulation seconds.
    pub(super) const END_S: u16 = 3_600;
    /// Time when the plume is replaced.
    pub(super) const MOVE_S: u16 = 1_200;
    /// Time when the cross-group partition ends.
    pub(super) const RETURN_S: u16 = 2_400;
    /// Start of the cross-group partition.
    const CUT_S: u16 = 300;
    /// Range without the depth penalty, meters.
    pub(super) const RANGE_M: f32 = 5_500.0;

    #[derive(Clone, Copy, Debug)]
    /// Cross-group loss condition.
    pub(super) enum Loss {
        /// Remove all cross-group contacts during an outage.
        Partition,
        /// Spread the same expected losses across eligible contacts.
        Independent,
    }

    #[derive(Clone, Copy, Debug)]
    /// Sensitivity of the channel to depth.
    pub(super) enum Depth {
        /// Use only horizontal separation.
        Flat,
        /// Original fast depth cycle, retained for reproducing published results.
        Cycle,
        /// Slower 400 m dive at 0.125 m/s.
        Glide,
    }

    impl Loss {
        /// Stable label for the CSV.
        pub(super) const fn name(self) -> &'static str {
            match self {
                Self::Partition => "partition",
                Self::Independent => "independent",
            }
        }

        /// Whether an eligible cross-group contact is lost.
        pub(super) const fn drops(self, seconds: u16, draw: f32, rate: f32) -> bool {
            match self {
                Self::Partition => cut(seconds),
                Self::Independent => draw < rate,
            }
        }
    }

    /// Names for the depth conditions.
    impl Depth {
        /// Stable label for the CSV.
        pub(super) const fn name(self) -> &'static str {
            match self {
                Self::Flat => "flat",
                Self::Cycle => "cycle",
                Self::Glide => "glide",
            }
        }
    }

    /// Whether the glider belongs to the east group.
    pub(super) const fn group(id: u8) -> bool {
        id >= GROUP_SIZE
    }

    /// Prescribed horizontal position in meters.
    pub(super) fn position(id: u8, seconds: u16) -> Vec2 {
        let x = if group(id) { 7_000.0 } else { 3_000.0 };
        let phase = f32::from(seconds).mul_add(0.002, f32::from(id));
        Vec2::new(
            180.0_f32.mul_add(libm::sinf(phase), x),
            240.0_f32.mul_add(libm::cosf(phase), 5_000.0),
        )
    }

    /// Triangular depth cycle with a different phase for each glider.
    pub(super) fn depth_m(depth: Depth, id: u8, seconds: u16) -> f32 {
        let (half_cycle, stagger, vertical_mps): (u16, u16, f32) = match depth {
            Depth::Flat => return 0.0,
            Depth::Cycle => (400, 100, 1.0),
            Depth::Glide => (3_200, 800, 0.125),
        };
        let phase = seconds
            .saturating_add(u16::from(id).saturating_mul(stagger))
            .checked_rem(half_cycle.saturating_mul(2))
            .unwrap_or_default();
        f32::from(half_cycle.saturating_sub(phase.abs_diff(half_cycle))) * vertical_mps
    }

    /// Separation plus the depth penalty used by the link model.
    pub(super) fn link_distance(depth: Depth, seconds: u16, from: u8, to: u8) -> f32 {
        let separation = position(from, seconds).distance(position(to, seconds));
        let penalty = match depth {
            Depth::Flat => 0.0,
            Depth::Cycle | Depth::Glide => {
                6.0 * (depth_m(depth, from, seconds) - depth_m(depth, to, seconds)).abs()
            }
        };
        separation + penalty
    }

    /// Times and senders in fixed slot order.
    pub(super) fn slots(first: u8) -> impl Iterator<Item = (u16, u8)> {
        (0..=END_S)
            .step_by(usize::from(SLOT_S))
            .zip((0..FLEET).cycle().skip(usize::from(first)))
    }

    /// Whether the cross-group partition is active.
    pub(super) const fn cut(seconds: u16) -> bool {
        seconds >= CUT_S && seconds < RETURN_S
    }

    #[cfg(test)]
    #[expect(
        clippy::missing_panics_doc,
        reason = "tests panic on failure by design"
    )]
    mod tests {
        use super::{Depth, Loss, MOVE_S, RANGE_M, RETURN_S, link_distance, slots};
        use crate::{Setup, matched_loss};

        #[test]
        fn outage_covers_the_source_move_and_then_ends() {
            assert!(
                Loss::Partition.drops(MOVE_S, 0.0, 0.0),
                "cross-group outage covers move"
            );
            assert!(
                !Loss::Partition.drops(RETURN_S, 0.0, 1.0),
                "partition ends exactly at reconnect"
            );
            assert!(
                (0.4..0.8).contains(&matched_loss(Depth::Cycle, Setup::default())),
                "control has a nontrivial matched loss"
            );
        }

        /// @relation(R3.5, scope=function)
        #[test]
        fn glide_profile_descends_400_m_at_one_eighth_meter_per_second() {
            use super::depth_m;
            for (seconds, expected_m) in [(0, 0.0), (800, 100.0), (3_200, 400.0), (4_000, 300.0)] {
                assert!((depth_m(Depth::Glide, 0, seconds) - expected_m).abs() < f32::EPSILON);
            }
            assert!((depth_m(Depth::Glide, 1, 0) - 100.0).abs() < f32::EPSILON);
            assert!((0.0..1.0).contains(&matched_loss(Depth::Glide, Setup::default())));
        }

        #[test]
        fn depth_changes_cross_group_contact_opportunities() {
            let mut range_changes = slots(0).filter(|&(seconds, _)| {
                link_distance(Depth::Flat, seconds, 0, 3) <= RANGE_M
                    && link_distance(Depth::Cycle, seconds, 0, 3) > RANGE_M
            });
            assert!(
                range_changes.next().is_some(),
                "dives affect contact opportunities"
            );
        }
    }
}
#[expect(
    clippy::redundant_pub_crate,
    reason = "experiment helpers are visible only to the binary"
)]
mod wire {
    //! Experimental frame envelope and summary, independent of the baseline protocol.

    use shoal_protocol::{Frame, FrameError, Node, ObsKey, Stamp, crc16};
    use std::vec::Vec;

    /// Six bytes displace one ordinary observation in a 32-byte frame.
    pub(super) const SUMMARY_BYTES: usize = 6;
    /// Bits in the observation fingerprint.
    const BITS: u32 = 48;
    /// Maximum number of recent keys included in a fingerprint.
    const RECENT: usize = 12;

    /// A compact, lossy membership hint for recent observation keys.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    /// The low 48 bits are sent on the wire.
    pub(super) struct Summary(u64);

    impl Summary {
        /// Two bit positions for one key.
        fn bits(key: ObsKey) -> u64 {
            let raw = u32::from(key.stamp.0) | u32::from(key.origin).wrapping_shl(16);
            let a = raw.wrapping_mul(0x9E37_79B1);
            let b = (raw ^ a.rotate_left(13)).wrapping_mul(0x85EB_CA6B);
            let bit =
                |word: u32| 1_u64 << (word.rotate_right(11).checked_rem(BITS).unwrap_or_default());
            bit(a) | bit(b)
        }

        /// Fingerprint for the newest recent keys this glider has.
        pub(super) fn of(node: &Node, now: Stamp) -> Self {
            let mut keys: Vec<ObsKey> = node
                .picture()
                .observations()
                .keys()
                .filter(|key| key.stamp.age_secs(now) <= 600)
                .copied()
                .collect();
            keys.sort_unstable_by_key(|key| (core::cmp::Reverse(key.stamp), key.origin));
            Self(
                keys.into_iter()
                    .take(RECENT)
                    .fold(0, |mask, key| mask | Self::bits(key)),
            )
        }

        /// Whether the fingerprint suggests a peer has this key.
        pub(super) fn suggests(self, key: ObsKey) -> bool {
            let bits = Self::bits(key);
            self.0 & bits == bits
        }
    }

    /// Include the optional summary in the CRC-protected envelope.
    ///
    /// # Errors
    /// Returns a frame error if the observations and summary exceed the wire budget.
    pub(super) fn pack(frame: &Frame, summary: Option<Summary>) -> Result<Vec<u8>, FrameError> {
        let mut bytes = frame.encode()?;
        if let Some(Summary(mask)) = summary {
            bytes.truncate(bytes.len().saturating_sub(2));
            bytes.extend(mask.to_le_bytes().into_iter().take(SUMMARY_BYTES));
            let crc = crc16(&bytes);
            bytes.extend(crc.to_le_bytes());
        }
        if bytes.len() > shoal_protocol::MAX_FRAME_BYTES {
            return Err(FrameError::TooManyObs);
        }
        Ok(bytes)
    }

    /// Decoded legacy frame bytes plus the optional recent-key fingerprint.
    pub(super) type Decoded = (Vec<u8>, Option<Summary>);

    /// Checks the envelope before separating the baseline frame and summary.
    ///
    /// # Errors
    /// Returns a frame error if the envelope is truncated or its checksum does not match.
    pub(super) fn unpack(bytes: &[u8], summary: bool) -> Result<Decoded, FrameError> {
        if !summary {
            return Ok((bytes.to_vec(), None));
        }
        let (body, tail) = bytes.split_last_chunk::<2>().ok_or(FrameError::Length)?;
        if crc16(body) != u16::from_le_bytes(*tail) {
            return Err(FrameError::Checksum);
        }
        let (frame, [b0, b1, b2, b3, b4, b5]) = body
            .split_last_chunk::<SUMMARY_BYTES>()
            .ok_or(FrameError::Length)?;
        let mask = u64::from_le_bytes([*b0, *b1, *b2, *b3, *b4, *b5, 0, 0]);
        let mut plain = frame.to_vec();
        plain.extend(crc16(frame).to_le_bytes());
        Ok((plain, Some(Summary(mask))))
    }

    #[cfg(test)]
    #[expect(
        clippy::missing_panics_doc,
        reason = "tests panic on failure by design"
    )]
    mod tests {
        use super::{Summary, pack, unpack};
        use shoal_protocol::{Frame, FrameError, Obs, ObsKey, Stamp, Status};

        /// @relation(R3.4, scope=function)
        #[test]
        fn summary_consumes_one_observation_slot_and_is_checked() {
            let item = (
                ObsKey {
                    origin: 0,
                    stamp: Stamp(1),
                },
                Obs::default(),
            );
            let frame = Frame {
                sender: 0,
                status: Status::default(),
                obs: vec![item; 3],
            };
            let mut bytes = pack(&frame, Some(Summary(15))).expect("valid frame");
            assert_eq!(
                bytes.len(),
                32,
                "three readings and six summary bytes fill one frame"
            );
            let (plain, hint) = unpack(&bytes, true).expect("valid envelope");
            assert_eq!(
                Frame::decode(&plain),
                Ok(frame.clone()),
                "legacy body is reconstructed"
            );
            assert_eq!(hint, Some(Summary(15)), "summary survives round trip");
            let p = bytes.len().saturating_sub(3);
            if let Some(byte) = bytes.get_mut(p) {
                *byte ^= 1;
            }
            assert_eq!(
                unpack(&bytes, true),
                Err(FrameError::Checksum),
                "summary is protected by CRC"
            );
            let oversized = Frame {
                obs: vec![item; 4],
                ..frame
            };
            assert_eq!(
                pack(&oversized, Some(Summary(15))),
                Err(FrameError::TooManyObs),
                "do not exceed frame cap"
            );
        }
    }
}

use core::error::Error;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use shoal_environment::{Environment, Vec2};
use shoal_protocol::{
    Frame, FrameError, Grid, MAX_OBS, Node, Obs, ObsKey, Stamp, Status, Strategy, concentration,
    level,
};
use shoal_sim::{
    Belief, Config, Outcome, Run, Tick, Transmission, VehicleSample, channel::Channel, record,
    rng::Rng,
};
use shoal_vehicle::{DETECTION_THRESHOLD, Mode, Role};
use uom::si::{f64::Length, length::meter};

use model::{
    Depth, FLEET, Loss, MOVE_S, RANGE_M, RETURN_S, SLOT_S, cut, group, link_distance, position,
    slots,
};
use wire::Summary;

/// Quantization used for the local sample grid.
const GRID: Grid = Grid { size: 10_000.0 };
/// Experiment length in seconds.
const DURATION: u32 = 3_600;

#[derive(Clone, Copy, Debug)]
/// Strategies compared in the reconnect experiment.
enum Policy {
    /// Favor recent detections.
    Freshest,
    /// Favor the highest concentrations within the recent window.
    Strongest,
    /// Favor detections that recent peer summaries do not appear to cover.
    PeerSummary,
}

impl Policy {
    /// Stable strategy label for the CSV.
    const fn name(self) -> &'static str {
        match self {
            Self::Freshest => "freshest",
            Self::Strongest => "strongest",
            Self::PeerSummary => "peer_summary",
        }
    }

    /// Whether this mode sends a recent-key summary.
    const fn summary(self) -> bool {
        matches!(self, Self::PeerSummary)
    }
}

#[derive(Debug)]
/// One glider on a prescribed sampling track.
struct Sampler {
    /// The glider’s observations, status, and estimator.
    node: Node,
    /// Most recent summary received from each peer.
    hints: BTreeMap<u8, (Stamp, Summary)>,
    /// Times this glider already sent each observation.
    sends: BTreeMap<ObsKey, u16>,
    /// Last concentration measured on the track.
    reading: f32,
    /// Physical track used for movement and sensing.
    track_id: u8,
}

impl Sampler {
    /// Start with no observations or peer hints.
    fn new(id: u8, track_id: u8) -> Self {
        Self {
            node: Node::new(id, FLEET, Strategy::FreshestFirst, GRID),
            hints: BTreeMap::new(),
            sends: BTreeMap::new(),
            reading: 0.0,
            track_id,
        }
    }

    /// Record the current position and any detection.
    fn sense(&mut self, env: &Environment, seconds: u16, now: Stamp, setup: Setup) {
        let point = position(self.track_id, seconds);
        let (x, y) = (GRID.cell(point.x), GRID.cell(point.y));
        self.reading = env.concentration(point);
        self.node.locate(Status { stamp: now, x, y });
        if self.reading >= DETECTION_THRESHOLD {
            self.node.observe(
                now,
                Obs {
                    x: setup.coarsen(x),
                    y: setup.coarsen(y),
                    level: level(self.reading),
                },
            );
        }
    }

    /// Rank one observation; decode the inverse log-scale level before comparing intensity.
    fn score(&self, policy: Policy, sample: (ObsKey, Obs), now: Stamp, setup: Setup) -> f32 {
        let (key, value) = sample;
        match policy {
            Policy::Freshest => f32::from(key.stamp.0),
            Policy::Strongest => setup.ranking.score(value.level),
            Policy::PeerSummary => {
                let missing = (0..FLEET)
                    .filter(|id| group(*id) != group(self.node.id()))
                    .filter(|id| self.needs(*id, key, now))
                    .count();
                let sent = f32::from(self.sends.get(&key).copied().unwrap_or_default());
                let age = f32::from(now.0.saturating_sub(key.stamp.0));
                let unknown = f32::from(u8::try_from(missing).unwrap_or_default());
                (1.0 + setup.ranking.score(value.level)) * (0.25 + unknown)
                    / (1.0 + age / setup.decay_ticks())
                    / (1.0 + sent)
            }
        }
    }

    /// Stale or missing summaries do not suppress an observation.
    fn needs(&self, peer: u8, key: ObsKey, now: Stamp) -> bool {
        !self
            .hints
            .get(&peer)
            .is_some_and(|(stamp, hint)| stamp.age_secs(now) <= 180 && hint.suggests(key))
    }

    /// Choose observations and encode one frame.
    ///
    /// # Errors
    /// Returns a frame error if the encoded frame exceeds its budget.
    fn transmit(
        &mut self,
        policy: Policy,
        now: Stamp,
        setup: Setup,
    ) -> Result<(Vec<u8>, u8), FrameError> {
        let mut chosen: Vec<(ObsKey, Obs)> = self
            .node
            .picture()
            .observations()
            .iter()
            .filter(|(key, _)| key.stamp.age_secs(now) <= setup.cutoff_s())
            .map(|(&key, &value)| (key, value))
            .collect();
        chosen.sort_unstable_by(|&(a, x), &(b, y)| {
            self.score(policy, (b, y), now, setup)
                .total_cmp(&self.score(policy, (a, x), now, setup))
                .then(b.stamp.cmp(&a.stamp))
                .then(a.cmp(&b))
        });
        chosen.truncate(if policy.summary() {
            MAX_OBS.saturating_sub(1)
        } else {
            MAX_OBS
        });
        for (key, _) in &chosen {
            let n = self.sends.entry(*key).or_default();
            *n = n.saturating_add(1);
        }
        let count = u8::try_from(chosen.len()).unwrap_or_default();
        let sender = self.node.id();
        let frame = Frame {
            sender,
            status: self.node.picture().status(sender).unwrap_or_default(),
            obs: chosen,
        };
        let summary = policy.summary().then(|| Summary::of(&self.node, now));
        wire::pack(&frame, summary).map(|bytes| (bytes, count))
    }

    /// Update the picture and remember any checked summary.
    ///
    /// # Errors
    /// Returns a frame error if the received bytes are invalid.
    fn receive(
        &mut self,
        policy: Policy,
        from: u8,
        bytes: &[u8],
        now: Stamp,
    ) -> Result<u8, FrameError> {
        let (plain, hint) = wire::unpack(bytes, policy.summary())?;
        let count = self.node.receive(&plain)?;
        if let Some(summary) = hint {
            let _previous = self.hints.insert(from, (now, summary));
        }
        Ok(u8::try_from(count).unwrap_or_default())
    }

    /// Take a replay snapshot from the current picture.
    fn sample(&self, env: &Environment, seconds: u16, now: Stamp) -> VehicleSample {
        let estimate = self.node.estimate(now).map(|(x, y)| Vec2::new(x, y));
        let beliefs = (0..FLEET)
            .filter(|&peer| peer != self.node.id())
            .map(|peer| Belief {
                peer,
                position: self
                    .node
                    .picture()
                    .status(peer)
                    .map(|status| Vec2::new(GRID.meters(status.x), GRID.meters(status.y))),
                age_s: self.node.status_age(peer, now),
            })
            .collect();
        VehicleSample {
            position: position(self.track_id, seconds),
            role: Role::Surveyor,
            mode: Mode::Surveying,
            reading: self.reading,
            estimate,
            error_m: estimate
                .unwrap_or(Vec2::new(5_000.0, 5_000.0))
                .distance(env.plume_center),
            obs_held: u32::try_from(self.node.picture().observations().len()).unwrap_or(u32::MAX),
            beliefs,
        }
    }
}

#[derive(Clone, Copy, Debug)]
/// One cell and seed from the experimental design.
struct Trial {
    /// Seed for the paired independent link draws.
    seed: u64,
    /// Cross-group loss pattern.
    loss: Loss,
    /// Whether dive depth affects link eligibility.
    depth: Depth,
    /// How the transmitter spends its frame budget.
    policy: Policy,
    /// Loss probability used by the independent control.
    rate: f32,
    /// Experimental controls; the hosted replay always uses the default.
    setup: Setup,
}

#[derive(Clone, Copy, Debug)]
/// Timing controls held fixed within each paired comparison.
struct Setup {
    /// Glider who owns the first slot in the round-robin schedule.
    first_sender: u8,
    /// Seconds at which the original plume is replaced.
    move_s: u16,
    /// Other variations change one control at a time.
    control: Control,
    /// How the packing policies interpret a quantized concentration.
    ranking: Ranking,
    /// When successful frames change the receiver’s picture.
    reception: ReceptionTiming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Concentration ranking; the legacy variant only reproduces an existing recording.
enum Ranking {
    /// Decode the wire level so strong concentrations rank higher.
    Concentration,
    /// Before the fix, the archive ranked the encoded level itself.
    ArchivedWireLevel,
}

impl Ranking {
    /// Intensity term for the policy score.
    fn score(self, wire_level: u8) -> f32 {
        match self {
            Self::Concentration => concentration(wire_level),
            Self::ArchivedWireLevel => f32::from(wire_level),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Receive timing differs only for the historical recording.
enum ReceptionTiming {
    /// Apply the frame at its nominal arrival.
    Arrival,
    /// Reproduce the historic send-slot update.
    ArchivedSendSlot,
}

#[derive(Clone, Copy, Debug)]
/// One extra experimental variation, never combined with another.
enum Control {
    /// Original settings.
    Baseline,
    /// Block all receptions while retaining local samples.
    LocalOnly,
    /// Swap the tracks and source locations of the two groups.
    SwapGroups,
    /// Linearly taper delivery over the last kilometre of effective range.
    SoftRange,
    /// Use one correlated loss draw per simulated minute.
    MinuteBursts,
    /// Give senders fixed offsets of zero, one, or two seconds.
    OffsetSlots,
    /// Coarsen observations while leaving the 32-byte format intact.
    CoarseGrid,
    /// Halve the sender's age window.
    ShortWindow,
    /// Double the sender's age window.
    LongWindow,
    /// Halve the sender's half-weight age.
    FastDecay,
    /// Double the sender's half-weight age.
    SlowDecay,
}

impl Setup {
    /// Map node identity to physical track.
    const fn track(self, id: u8) -> u8 {
        if matches!(self.control, Control::SwapGroups) {
            if id < 3 {
                id.saturating_add(3)
            } else {
                id.saturating_sub(3)
            }
        } else {
            id
        }
    }

    /// Pick the start and replacement locations for the chosen groups.
    const fn source(self, replacement: bool) -> Vec2 {
        let east = replacement != matches!(self.control, Control::SwapGroups);
        Vec2::new(if east { 7_000.0 } else { 3_000.0 }, 5_000.0)
    }

    /// Shift a transmission but not its sampling slot.
    fn send_s(self, seconds: u16, from: u8) -> u16 {
        if matches!(self.control, Control::OffsetSlots) {
            seconds.saturating_add(u16::from(from).checked_rem(3).unwrap_or_default())
        } else {
            seconds
        }
    }

    /// Conditional probability of delivery before the experimental loss rule.
    fn link_probability(self, depth: Depth, seconds: u16, from: u8, to: u8) -> f32 {
        let score = link_distance(depth, seconds, self.track(from), self.track(to));
        if score > RANGE_M {
            0.0
        } else if matches!(self.control, Control::SoftRange) {
            ((RANGE_M - score) / 1_000.0).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Round measurements down to a four-cell grid without changing wire width.
    const fn coarsen(self, cell: u8) -> u8 {
        if matches!(self.control, Control::CoarseGrid) {
            cell & 0b1111_1100
        } else {
            cell
        }
    }

    /// Age limit for transmitting a reading, in seconds.
    const fn cutoff_s(self) -> u32 {
        if matches!(self.control, Control::ShortWindow) {
            300
        } else if matches!(self.control, Control::LongWindow) {
            1_200
        } else {
            600
        }
    }

    /// Peer-summary age term reaches half weight after this many ten-second ticks.
    const fn decay_ticks(self) -> f32 {
        if matches!(self.control, Control::FastDecay) {
            15.0
        } else if matches!(self.control, Control::SlowDecay) {
            60.0
        } else {
            30.0
        }
    }
}

/// Match the expected blackout drops after physical eligibility and the range taper.
fn matched_loss(depth: Depth, setup: Setup) -> f32 {
    let mut eligible = 0.0;
    let mut dropped = 0.0;
    for (seconds, from) in slots(setup.first_sender) {
        let at = setup.send_s(seconds, from);
        for to in (0..FLEET).filter(|to| group(from) != group(*to)) {
            let chance = setup.link_probability(depth, at, from, to);
            eligible += chance;
            if cut(at) {
                dropped += chance;
            }
        }
    }
    dropped / eligible.max(1.0)
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            first_sender: 0,
            move_s: MOVE_S,
            control: Control::Baseline,
            ranking: Ranking::Concentration,
            reception: ReceptionTiming::Arrival,
        }
    }
}

impl Trial {
    /// Record paired loss conditions for one seed and packing rule.
    const fn is_recording(self) -> bool {
        self.seed == 1
            && matches!(
                (self.depth, self.policy),
                (Depth::Cycle | Depth::Glide, Policy::PeerSummary)
            )
    }
}

/// A successfully scheduled frame and the index of its replay record.
struct PendingReception {
    /// Index into the output in send order.
    record: usize,
    /// Milliseconds when reception completes.
    arrival_ms: u64,
    /// Frame to decode at arrival.
    bytes: Vec<u8>,
}

#[derive(Default)]
/// Keep records in send order, even when frames finish arriving out of order.
struct Receptions {
    /// One replay record per sender and receiver attempt.
    records: Vec<Transmission>,
    /// Frames not yet applied to their receiver.
    pending: Vec<PendingReception>,
}

impl Receptions {
    /// Deliver by arrival time. Ties are resolved in transmission-record order.
    ///
    /// # Errors
    /// Returns a frame error if a queued record or receiver index is invalid.
    fn deliver_through(
        &mut self,
        at_ms: u64,
        fleet: &mut [Sampler],
        policy: Policy,
    ) -> Result<(), FrameError> {
        self.pending
            .sort_unstable_by_key(|item| (item.arrival_ms, item.record));
        let ready = self
            .pending
            .partition_point(|item| item.arrival_ms <= at_ms);
        for item in self.pending.drain(..ready) {
            let tx = self
                .records
                .get_mut(item.record)
                .ok_or(FrameError::Length)?;
            let receiver = fleet
                .get_mut(usize::from(tx.to))
                .ok_or(FrameError::Length)?;
            let seconds = item.arrival_ms.checked_div(1_000).unwrap_or_default();
            let now = Stamp::from_secs(u32::try_from(seconds).unwrap_or(u32::MAX));
            (tx.outcome, tx.new_obs) = apply_reception(receiver, policy, tx.from, &item.bytes, now);
        }
        Ok(())
    }
}

/// Apply a frame and report whether it decoded and contributed new readings.
fn apply_reception(
    receiver: &mut Sampler,
    policy: Policy,
    from: u8,
    bytes: &[u8],
    now: Stamp,
) -> (Outcome, u8) {
    receiver
        .receive(policy, from, bytes, now)
        .map_or((Outcome::Corrupt, 0), |n| (Outcome::Delivered, n))
}

/// Transmit once and schedule eligible receptions.
///
/// # Errors
/// Returns a frame error if the sender cannot encode its frame.
fn one_slot(
    trial: Trial,
    fleet: &mut [Sampler],
    rng: &mut Rng,
    slot: (u16, u8),
    receptions: &mut Receptions,
) -> Result<(), FrameError> {
    let (seconds, from) = slot;
    let now = Stamp::from_secs(u32::from(seconds));
    let sender = fleet.get_mut(usize::from(from)).ok_or(FrameError::Length)?;
    let (bytes, obs) = sender.transmit(trial.policy, now, trial.setup)?;
    let size = u8::try_from(bytes.len()).unwrap_or_default();
    let at = trial.setup.send_s(seconds, from);
    let sent_ms = u64::from(at).saturating_mul(1_000);
    for receiver in fleet {
        let to = receiver.node.id();
        if from == to {
            continue;
        }
        let distance =
            position(trial.setup.track(from), at).distance(position(trial.setup.track(to), at));
        let draw = rng.unit();
        let correlated = if matches!(trial.setup.control, Control::MinuteBursts) {
            let minute = u64::from(at).checked_div(60).unwrap_or_default();
            Rng::new(trial.seed ^ minute.wrapping_mul(0x854D_DA13_C59B_470D)).unit()
        } else {
            draw
        };
        let chance = trial.setup.link_probability(trial.depth, at, from, to);
        let link_rng = trial.seed
            ^ 0x76AC_294B_3814_D19F
            ^ (u64::from(at) << 16_u32)
            ^ (u64::from(from) << 8_u32)
            ^ u64::from(to);
        let arrival_ms = sent_ms.saturating_add(Channel::arrival_ms(
            bytes.len(),
            Length::new::<meter>(f64::from(distance)),
        ));
        let (outcome, new_obs) = if chance <= 0.0 {
            (Outcome::OutOfRange, 0)
        } else if matches!(trial.setup.control, Control::LocalOnly)
            || Rng::new(link_rng).unit() >= chance
            || (group(from) != group(to) && trial.loss.drops(at, correlated, trial.rate))
        {
            (Outcome::Lost, 0)
        } else if trial.setup.reception == ReceptionTiming::ArchivedSendSlot {
            apply_reception(receiver, trial.policy, from, &bytes, now)
        } else {
            receptions.pending.push(PendingReception {
                record: receptions.records.len(),
                arrival_ms,
                bytes: bytes.clone(),
            });
            (Outcome::Delivered, 0) // Final decoding outcome is set at arrival.
        };
        receptions.records.push(Transmission {
            sent_ms,
            arrival_ms,
            from,
            to,
            bytes: size,
            obs,
            new_obs,
            outcome,
        });
    }
    Ok(())
}

/// Run the controlled scenario and keep the replay events.
///
/// # Errors
/// Returns a frame error if a sender cannot encode its frame.
fn simulate(trial: Trial) -> Result<Run, FrameError> {
    let mut rng = Rng::new(trial.seed);
    let mut env = Environment::new(GRID.size);
    env.relocate(trial.setup.source(false));
    let mut fleet: Vec<Sampler> = (0..FLEET)
        .map(|id| Sampler::new(id, trial.setup.track(id)))
        .collect();
    let mut config = Config::new(trial.seed, Strategy::FreshestFirst, trial.rate);
    config.vehicles = FLEET;
    config.trackers = 0;
    config.duration_s = DURATION;
    let mut result = Run {
        config,
        ticks: Vec::new(),
        transmissions: Vec::new(),
    };
    let mut receptions = Receptions::default();
    for (seconds, from) in slots(trial.setup.first_sender) {
        let sample_ms = u64::from(seconds).saturating_mul(1_000);
        // Earlier transmissions arriving on the tick count in that sample.
        receptions.deliver_through(sample_ms, &mut fleet, trial.policy)?;
        let now = Stamp::from_secs(u32::from(seconds));
        if seconds > 0 {
            env.step(f32::from(SLOT_S));
        }
        if seconds == trial.setup.move_s {
            env.relocate(trial.setup.source(true));
        }
        for glider in &mut fleet {
            glider.sense(&env, seconds, now, trial.setup);
        }
        result.ticks.push(Tick {
            time_ms: sample_ms,
            plume_center: env.plume_center,
            plume_sigma: env.plume_sigma,
            vehicles: fleet.iter().map(|g| g.sample(&env, seconds, now)).collect(),
        });
        let sent_ms = u64::from(trial.setup.send_s(seconds, from)).saturating_mul(1_000);
        // An offset sender can use frames that arrived since the sampling tick.
        receptions.deliver_through(sent_ms, &mut fleet, trial.policy)?;
        one_slot(
            trial,
            &mut fleet,
            &mut rng,
            (seconds, from),
            &mut receptions,
        )?;
    }
    // Keep the final send's eventual outcome without adding a new score tick.
    receptions.deliver_through(u64::MAX, &mut fleet, trial.policy)?;
    result.transmissions = receptions.records;
    Ok(result)
}

#[derive(Debug, Default)]
/// One run’s recovery, availability, and traffic metrics.
struct Metrics {
    /// Seconds from the start of scoring to sustained first-group recovery.
    recovery_s: Option<u64>,
    /// West sample ticks without an estimate after reconnect.
    missing: u32,
    /// All west sample ticks after reconnect.
    samples: u32,
    /// Cross-group receptions that succeeded.
    delivered: u32,
    /// Cross-group receptions in physical range.
    eligible: u32,
    /// Total bytes broadcast, counted once per sender slot.
    bytes: u64,
}

/// Distance threshold for one west estimate to count toward recovery.
const RECOVERY_M: f32 = 1_500.0;

impl Metrics {
    /// Extract recovery and traffic from the replay record.
    fn from_run(run: &Run) -> Self {
        Self::at_time(run, RETURN_S)
    }

    /// Use a later scoring start when the plume moves after contact returns.
    fn at_time(run: &Run, score_from_s: u16) -> Self {
        let mut m = Self::default();
        let returned_ms = u64::from(score_from_s).saturating_mul(1_000);
        let mut streak = 0_u8;
        for tick in run.ticks.iter().filter(|t| t.time_ms >= returned_ms) {
            let mut close = 0_u8;
            for vehicle in tick.vehicles.iter().take(3) {
                m.samples = m.samples.saturating_add(1);
                m.missing = m
                    .missing
                    .saturating_add(u32::from(vehicle.estimate.is_none()));
                let meets = vehicle
                    .estimate
                    .is_some_and(|p| p.distance(tick.plume_center) <= RECOVERY_M);
                close = close.saturating_add(u8::from(meets));
            }
            streak = if close >= 2 {
                streak.saturating_add(1)
            } else {
                0
            };
            if streak == 3 && m.recovery_s.is_none() {
                let first_ms = tick
                    .time_ms
                    .saturating_sub(2_000_u64.saturating_mul(u64::from(SLOT_S)));
                m.recovery_s = Some(
                    first_ms
                        .saturating_sub(returned_ms)
                        .checked_div(1_000)
                        .unwrap_or_default(),
                );
            }
        }
        for t in &run.transmissions {
            if group(t.from) != group(t.to) {
                m.eligible = m
                    .eligible
                    .saturating_add(u32::from(t.outcome != Outcome::OutOfRange));
                m.delivered = m
                    .delivered
                    .saturating_add(u32::from(t.outcome == Outcome::Delivered));
            }
            let first_peer = u8::from(t.from == 0);
            if t.to == first_peer {
                m.bytes = m.bytes.saturating_add(u64::from(t.bytes));
            }
        }
        m
    }

    /// Write the metrics for one run.
    ///
    /// # Errors
    /// Returns an I/O error if CSV output fails.
    fn write(&self, trial: Trial, writer: &mut impl Write) -> std::io::Result<()> {
        let recovered = self.recovery_s.map_or_else(String::new, |s| s.to_string());
        let missing = f64::from(self.missing) / f64::from(self.samples.max(1));
        writeln!(
            writer,
            "{},{},{},{},{:.5},{},{},{},{:.5},{}",
            trial.seed,
            trial.loss.name(),
            trial.depth.name(),
            trial.policy.name(),
            trial.rate,
            self.eligible,
            self.delivered,
            self.bytes,
            missing,
            recovered
        )
    }
}

/// Export all contact attempts for the sample replay.
///
/// # Errors
/// Returns an I/O error if the file cannot be written.
fn write_contacts(run: &Run, folder: &Path) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(folder.join("contacts.csv"))?);
    writeln!(
        file,
        "sent_ms,arrival_ms,from,to,bytes,new_observations,outcome"
    )?;
    for t in &run.transmissions {
        writeln!(
            file,
            "{},{},{},{},{},{},{}",
            t.sent_ms,
            t.arrival_ms,
            t.from,
            t.to,
            t.bytes,
            t.new_obs,
            t.outcome.name()
        )?;
    }
    file.flush()
}

/// Export every glider estimate and group label in the sample replay.
///
/// # Errors
/// Returns an I/O error if the file cannot be written.
fn write_estimates(run: &Run, profile: Depth, folder: &Path) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(folder.join("estimates.csv"))?);
    writeln!(
        file,
        "time_ms,vehicle,group,position_x,position_y,depth_m,estimate_x,estimate_y,true_x,true_y"
    )?;
    for tick in &run.ticks {
        for (id, v) in tick.vehicles.iter().enumerate() {
            let bank = if id < 3 { "west" } else { "east" };
            let seconds = u16::try_from(tick.time_ms.checked_div(1_000).unwrap_or_default())
                .unwrap_or_default();
            let depth = model::depth_m(profile, u8::try_from(id).unwrap_or_default(), seconds);
            let (x, y) = v.estimate.map_or_else(
                || (String::new(), String::new()),
                |p| (format!("{:.1}", p.x), format!("{:.1}", p.y)),
            );
            writeln!(
                file,
                "{},{id},{bank},{:.1},{:.1},{depth:.1},{x},{y},{:.1},{:.1}",
                tick.time_ms, v.position.x, v.position.y, tick.plume_center.x, tick.plume_center.y
            )?;
        }
    }
    file.flush()
}

/// Balanced combinations; channel draws use the same seed across policies.
fn trials(profile: Depth) -> impl Iterator<Item = Trial> {
    let mut setup = Setup::default();
    if matches!(profile, Depth::Cycle) {
        setup.ranking = Ranking::ArchivedWireLevel;
        setup.reception = ReceptionTiming::ArchivedSendSlot;
    }
    [Depth::Flat, profile].into_iter().flat_map(move |depth| {
        let rate = matched_loss(depth, setup);
        (1..=12).flat_map(move |seed| {
            [Loss::Partition, Loss::Independent]
                .into_iter()
                .flat_map(move |loss| {
                    [Policy::Freshest, Policy::Strongest, Policy::PeerSummary]
                        .into_iter()
                        .map(move |policy| Trial {
                            seed,
                            loss,
                            depth,
                            policy,
                            rate,
                            setup,
                        })
                })
        })
    })
}

/// Write only the paired recording used on the site, without running the sweep.
///
/// # Errors
/// Returns any simulation or recording error.
fn record_showcase(profile: Depth, path: &Path) -> Result<(), Box<dyn Error>> {
    let runs = trials(profile)
        .filter(|trial| trial.is_recording())
        .map(|trial| simulate(trial).map(|run| (trial.loss, run)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| std::io::Error::other(format!("frame: {err:?}")))?;
    viewer::record(&runs, path)
}

/// Write the sweep and a pair of comparison recordings, or only the hosted artifact.
///
/// # Errors
/// Returns an error if the experiment cannot run or its outputs cannot be written.
fn main() -> Result<(), Box<dyn Error>> {
    let flag = std::env::args().nth(1);
    if flag.as_deref() == Some("--sensitivity") {
        return sensitivity::write(Path::new("output/reconnect-sensitivity"));
    }
    let legacy = flag.as_deref() == Some("--legacy");
    let (profile, folder) = if legacy {
        (Depth::Cycle, Path::new("output/reconnect-legacy"))
    } else {
        (Depth::Glide, Path::new("output/reconnect"))
    };
    fs::create_dir_all(folder)?;
    let paired = folder.join("reconnect-paired.rrd");
    if flag.as_deref() == Some("--paired-only") {
        record_showcase(Depth::Cycle, &folder.join("reconnect-paired-legacy.rrd"))?;
        return record_showcase(profile, &paired);
    }
    let mut csv = BufWriter::new(File::create(folder.join("comparison.csv"))?);
    writeln!(
        csv,
        "seed,loss,depth,policy,matched_loss,eligible_cross,delivered_cross,bytes_sent,west_missing_fraction,recovery_s"
    )?;
    let mut showcase = Vec::new();
    for trial in trials(profile) {
        let run = simulate(trial).map_err(|e| std::io::Error::other(format!("frame: {e:?}")))?;
        Metrics::from_run(&run).write(trial, &mut csv)?;
        if trial.is_recording() {
            let example = folder.join(trial.loss.name());
            fs::create_dir_all(&example)?;
            record(&run, example.join("reconnect.rrd"))?;
            write_contacts(&run, &example)?;
            write_estimates(&run, trial.depth, &example)?;
            showcase.push((trial.loss, run));
        }
    }
    csv.flush()?;
    viewer::record(&showcase, &paired)?;
    Ok(())
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{
        Depth, Loss, Metrics, Policy, RETURN_S, Ranking, Sampler, Setup, Trial, matched_loss,
        simulate,
    };
    use shoal_protocol::{Frame, Obs, ObsKey, Stamp, level};
    use shoal_sim::Outcome;

    /// Build two receptions in send order: one late, then one tied with the sample.
    fn sample_boundary_fixture(policy: Policy) -> ([Sampler; 3], super::Receptions) {
        use super::{PendingReception, Receptions, Transmission};

        let mut sender = Sampler::new(0, 0);
        sender.node.observe(
            Stamp::from_secs(0),
            Obs {
                x: 10,
                y: 10,
                level: level(0.9),
            },
        );
        let (bytes, obs) = sender
            .transmit(policy, Stamp::from_secs(0), Setup::default())
            .expect("valid frame");
        let fleet = [sender, Sampler::new(1, 1), Sampler::new(2, 2)];
        let receptions = Receptions {
            records: vec![
                Transmission {
                    sent_ms: 0,
                    arrival_ms: 10_001,
                    from: 0,
                    to: 1,
                    bytes: u8::try_from(bytes.len()).expect("frame length fits"),
                    obs,
                    new_obs: 0,
                    outcome: Outcome::Delivered,
                },
                Transmission {
                    sent_ms: 0,
                    arrival_ms: 10_000,
                    from: 0,
                    to: 2,
                    bytes: u8::try_from(bytes.len()).expect("frame length fits"),
                    obs,
                    new_obs: 0,
                    outcome: Outcome::Delivered,
                },
            ],
            pending: vec![
                PendingReception {
                    record: 0,
                    arrival_ms: 10_001,
                    bytes: bytes.clone(),
                },
                PendingReception {
                    record: 1,
                    arrival_ms: 10_000,
                    bytes,
                },
            ],
        };
        (fleet, receptions)
    }

    /// @relation(R3.6, scope=function)
    #[test]
    fn late_reception_cannot_change_a_sample_but_a_tie_can() {
        use super::{Environment, GRID};

        let policy = Policy::PeerSummary;
        let (mut fleet, mut receptions) = sample_boundary_fixture(policy);
        let env = Environment::new(GRID.size);
        let now = Stamp::from_secs(10);
        receptions
            .deliver_through(10_000, &mut fleet, policy)
            .expect("valid pending records");

        let before = fleet.get(1).expect("first receiver").sample(&env, 10, now);
        let tied = fleet.get(2).expect("second receiver").sample(&env, 10, now);
        assert_eq!(before.obs_held, 0);
        assert!(before.estimate.is_none());
        assert_eq!(tied.obs_held, 1);
        assert!(tied.estimate.is_some());

        receptions
            .deliver_through(10_001, &mut fleet, policy)
            .expect("valid pending records");
        let next = fleet
            .get(1)
            .expect("first receiver")
            .sample(&env, 20, Stamp::from_secs(20));
        assert_eq!(next.obs_held, 1);
        assert_eq!(next.estimate, tied.estimate);
        assert_eq!(receptions.records.first().expect("first record").new_obs, 1);
        assert_eq!(receptions.records.get(1).expect("second record").new_obs, 1);
    }

    #[test]
    fn equal_age_and_peer_state_favor_stronger_concentration() {
        let sampler = Sampler::new(0, 0);
        let stamp = Stamp::from_secs(20);
        let key = ObsKey { origin: 0, stamp };
        let stronger = Obs {
            x: 1,
            y: 1,
            level: level(0.8),
        };
        let weaker = Obs {
            level: level(0.02),
            ..stronger
        };
        assert!(
            stronger.level < weaker.level,
            "wire levels run in inverse order"
        );
        for policy in [Policy::Strongest, Policy::PeerSummary] {
            assert!(
                sampler.score(policy, (key, stronger), stamp, Setup::default())
                    > sampler.score(policy, (key, weaker), stamp, Setup::default()),
                "{policy:?} should favor the stronger reading when other factors are equal"
            );
        }
    }

    #[test]
    fn strongest_frame_keeps_the_peak_even_when_it_is_older() {
        let mut sampler = Sampler::new(0, 0);
        let peak = Obs {
            x: 1,
            y: 1,
            level: level(0.9),
        };
        sampler.node.observe(Stamp::from_secs(0), peak);
        for seconds in [10, 20, 30, 40, 50] {
            sampler.node.observe(
                Stamp::from_secs(seconds),
                Obs {
                    level: level(0.01),
                    ..peak
                },
            );
        }
        let (bytes, _) = sampler
            .transmit(Policy::Strongest, Stamp::from_secs(60), Setup::default())
            .expect("valid frame");
        let decoded = Frame::decode(&bytes).expect("valid checksum");
        assert_eq!(
            decoded.obs.first().map(|(_, observation)| *observation),
            Some(peak),
            "the older peak survives the frame limit and ranks first"
        );
    }

    #[test]
    fn only_the_archived_profile_uses_the_old_ranking_and_send_timing() {
        assert!(
            super::trials(Depth::Cycle)
                .all(|trial| trial.setup.ranking == Ranking::ArchivedWireLevel
                    && trial.setup.reception == super::ReceptionTiming::ArchivedSendSlot),
            "the archived profile must reproduce its original ordering and timing"
        );
        assert!(
            super::trials(Depth::Glide).all(|trial| trial.setup.ranking == Ranking::Concentration
                && trial.setup.reception == super::ReceptionTiming::Arrival),
            "the current profile uses corrected ordering and scheduled arrival"
        );
    }

    /// @relation(R3.5, scope=function)
    #[test]
    fn corrected_and_archived_pairs_share_the_recovery_scores() {
        for depth in [Depth::Glide, Depth::Cycle] {
            let showcase = super::trials(depth).filter(|trial| trial.is_recording());
            let runs: Vec<_> = showcase
                .map(|trial| {
                    let run = simulate(trial).expect("valid showcased trial");
                    (
                        trial.loss.name(),
                        Metrics::from_run(&run).recovery_s,
                        run.ticks.len(),
                    )
                })
                .collect();
            assert_eq!(
                runs,
                [("partition", Some(40), 361), ("independent", Some(0), 361)],
                "both depth profiles produce the claimed recovery times"
            );
        }
    }

    /// @relation(R3.3, scope=function)
    #[test]
    fn partition_blocks_cross_group_deliveries_during_handoff() {
        for depth in [Depth::Cycle, Depth::Glide] {
            check_partition(depth);
        }
    }

    #[test]
    fn changing_slot_owner_keeps_outage_and_sampling_times_fixed() {
        for first_sender in 0..super::FLEET {
            let trial = Trial {
                seed: 1,
                loss: Loss::Partition,
                depth: Depth::Glide,
                policy: Policy::PeerSummary,
                rate: matched_loss(
                    Depth::Glide,
                    Setup {
                        first_sender,
                        ..Setup::default()
                    },
                ),
                setup: Setup {
                    first_sender,
                    ..Setup::default()
                },
            };
            let run = simulate(trial).expect("controlled phase run");
            assert_eq!(run.ticks.len(), 361, "same sampling duration");
            assert_eq!(
                run.transmissions.first().map(|tx| tx.from),
                Some(first_sender),
                "the first slot rotates"
            );
            assert!(
                run.transmissions
                    .iter()
                    .all(|tx| !(300_000..2_400_000).contains(&tx.sent_ms)
                        || super::group(tx.from) == super::group(tx.to)
                        || tx.outcome != Outcome::Delivered),
                "scheduled blackout is fixed"
            );
        }
    }

    #[test]
    fn staggered_transmissions_still_finish_before_the_next_sample() {
        let setup = Setup {
            control: super::Control::OffsetSlots,
            ..Setup::default()
        };
        let trial = Trial {
            seed: 1,
            loss: Loss::Partition,
            depth: Depth::Glide,
            policy: Policy::PeerSummary,
            rate: matched_loss(Depth::Glide, setup),
            setup,
        };
        let run = simulate(trial).expect("controlled timing run");
        let slot_ms = u64::from(super::SLOT_S) * 1_000;
        for tx in run
            .transmissions
            .iter()
            .filter(|tx| tx.outcome == Outcome::Delivered)
        {
            let slot_end = tx
                .sent_ms
                .div_euclid(slot_ms)
                .saturating_add(1)
                .saturating_mul(slot_ms);
            assert!(
                tx.arrival_ms < slot_end,
                "the receiver updates before the next sample"
            );
        }
    }

    /// Check the same outage in the archived and corrected simulations.
    fn check_partition(depth: Depth) {
        let trial = Trial {
            seed: 1,
            loss: Loss::Partition,
            depth,
            policy: Policy::PeerSummary,
            rate: matched_loss(depth, Setup::default()),
            setup: Setup::default(),
        };
        let run = simulate(trial).expect("controlled run");
        let cross = |t: &&shoal_sim::Transmission| super::group(t.from) != super::group(t.to);
        assert!(
            run.transmissions
                .iter()
                .filter(cross)
                .filter(|t| (300_000..2_400_000).contains(&t.sent_ms))
                .all(|t| t.outcome != Outcome::Delivered),
            "no cross-group arrival during the outage"
        );
        assert!(
            run.transmissions
                .iter()
                .filter(cross)
                .filter(|t| t.sent_ms >= u64::from(RETURN_S) * 1_000)
                .any(|t| t.outcome == Outcome::Delivered),
            "cross-group contact returns"
        );
        let metrics = Metrics::from_run(&run);
        assert!(
            metrics.delivered <= metrics.eligible,
            "only eligible links can deliver"
        );
        assert!(
            run.transmissions.iter().all(|t| t.bytes <= 32),
            "every envelope fits"
        );
    }
}
