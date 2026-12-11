//! The discrete-event core: one seeded run of the fleet and its channel.

use core::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use shoal_environment::{Environment, Vec2};
use shoal_protocol::{Grid, Node, Obs, Stamp, Status, Strategy, VehicleId, level};
use shoal_vehicle::{DETECTION_THRESHOLD, Mode, Role, Vehicle};
use uom::si::{f64::Length, length::meter};

use crate::channel::{Channel, Fate, SLOT_MS};
use crate::rng::Rng;

/// Physics and sensing step, milliseconds. Sampling every 20 s gives the
/// fleet more detections than its frames can carry: the problem.
pub const TICK_MS: u64 = 20_000;
/// Salt that separates the channel's random stream from the spawn stream.
const CHANNEL_SALT: u64 = 0xC4A7_7E1D_0CEA_0001;
/// Salt for where a replacement plume appears. Kept off the channel stream
/// so a new source does not reshuffle who hears whom.
const PLUME_SALT: u64 = 0x0A11_0000_0000_0001;
/// How long one source lives before it is replaced, seconds.
const SOURCE_LIFE_S: u64 = 4 * 3_600;
/// Minimum distance from the corpse to the new source, meters.
const SOURCE_SEPARATION_M: f32 = 4_000.0;

/// Everything that defines a run. Same config, same run, on any platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// Seeds vehicle placement and the channel.
    pub seed: u64,
    /// How every vehicle fills its frames.
    pub strategy: Strategy,
    /// The acoustic channel.
    pub channel: Channel,
    /// Fleet size, at most 32.
    pub vehicles: u8,
    /// How many of them chase the plume; the rest survey.
    pub trackers: u8,
    /// Run length, seconds.
    pub duration_s: u32,
    /// Side of the square domain, meters.
    pub domain_m: f32,
    /// Through-water glider speed, m/s.
    pub speed: f32,
}

impl Config {
    /// The reference scenario: 12 gliders (4 trackers, 8 surveyors), 12
    /// hours, a 10 km domain, 5 km acoustic range, and 2% of frames hit by
    /// a bit error.
    #[must_use]
    pub const fn new(seed: u64, strategy: Strategy, loss: f32) -> Self {
        Self {
            seed,
            strategy,
            channel: Channel {
                loss,
                corrupt: 0.02,
                range_m: 5_000.0,
            },
            vehicles: 12,
            trackers: 4,
            duration_s: 12 * 3_600,
            domain_m: 10_000.0,
            speed: 0.3,
        }
    }
}

/// What happened to one frame at one receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// Arrived intact and merged.
    Delivered,
    /// In range but never arrived.
    Lost,
    /// Arrived, failed validation, and was discarded.
    Corrupt,
    /// The receiver was beyond acoustic range.
    OutOfRange,
}

impl Outcome {
    /// Every outcome.
    pub const ALL: [Self; 4] = [Self::Delivered, Self::Lost, Self::Corrupt, Self::OutOfRange];

    /// Snake-case name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Delivered => "delivered",
            Self::Lost => "lost",
            Self::Corrupt => "corrupt",
            Self::OutOfRange => "out_of_range",
        }
    }
}

/// One frame's journey from one sender to one receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transmission {
    /// When the slot started, ms.
    pub sent_ms: u64,
    /// When the frame finished arriving (or would have), ms.
    pub arrival_ms: u64,
    /// Sender.
    pub from: VehicleId,
    /// Receiver.
    pub to: VehicleId,
    /// Frame size, bytes.
    pub bytes: u8,
    /// Observations in the frame.
    pub obs: u8,
    /// Observations that were new to the receiver.
    pub new_obs: u8,
    /// What happened.
    pub outcome: Outcome,
}

/// What one vehicle believes about one peer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belief {
    /// The peer.
    pub peer: VehicleId,
    /// Where the peer last said it was, if it ever got through.
    pub position: Option<Vec2>,
    /// Seconds since that status was taken, or since the start.
    pub age_s: u32,
}

/// One vehicle at one tick.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleSample {
    /// True position, meters.
    pub position: Vec2,
    /// Job.
    pub role: Role,
    /// Behavior.
    pub mode: Mode,
    /// Concentration sensed here.
    pub reading: f32,
    /// This vehicle's estimate of the plume center, if any.
    pub estimate: Option<Vec2>,
    /// Distance from the estimate (or, without one, the domain center) to
    /// the true plume center, meters.
    pub error_m: f32,
    /// Observations held.
    pub obs_held: u32,
    /// What it believes about each peer.
    pub beliefs: Vec<Belief>,
}

impl VehicleSample {
    /// Mean status age over this vehicle's peers, seconds.
    #[must_use]
    pub fn mean_status_age_s(&self) -> f32 {
        let total: u64 = self.beliefs.iter().map(|b| u64::from(b.age_s)).sum();
        ratio(total, self.beliefs.len())
    }
}

/// The whole fleet at one tick.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// Sim time, ms.
    pub time_ms: u64,
    /// True plume center, meters.
    pub plume_center: Vec2,
    /// True plume spread, meters.
    pub plume_sigma: f32,
    /// One sample per vehicle, by id.
    pub vehicles: Vec<VehicleSample>,
}

/// The complete record of one run: the event log the recording and the
/// results are both built from.
#[derive(Clone, Debug)]
pub struct Run {
    /// What was run.
    pub config: Config,
    /// One entry per tick.
    pub ticks: Vec<Tick>,
    /// One entry per frame per receiver, in send order.
    pub transmissions: Vec<Transmission>,
}

/// A vehicle and its protocol state.
#[derive(Debug)]
struct Member {
    /// Body: position, sensing, steering.
    vehicle: Vehicle,
    /// Mind: its picture and what it sends.
    node: Node,
    /// Its latest plume estimate, steered for at the next tick.
    goal: Option<Vec2>,
}

/// Things that happen at a scheduled time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    /// Move, sense, and sample everyone.
    Tick,
    /// Slot `n` starts; its owner transmits.
    Slot(u32),
    /// Transmission `n` finishes arriving.
    Arrival(usize),
}

/// One scheduled event: time, then the order it was scheduled, then the event.
type Scheduled = Reverse<(u64, u64, Event)>;

/// Pending events, earliest first, ties in scheduling order.
#[derive(Debug, Default)]
struct Queue {
    /// Min-heap on (time, sequence).
    heap: BinaryHeap<Scheduled>,
    /// Next sequence number.
    seq: u64,
}

impl Queue {
    /// Schedules `event` at `time_ms`.
    fn push(&mut self, time_ms: u64, event: Event) {
        self.heap.push(Reverse((time_ms, self.seq, event)));
        self.seq = self.seq.saturating_add(1);
    }

    /// The next event and its time.
    fn pop(&mut self) -> Option<(u64, Event)> {
        self.heap.pop().map(|Reverse((t, _, e))| (t, e))
    }
}

/// A run in progress.
#[derive(Debug)]
struct Sim {
    /// What is being run.
    config: Config,
    /// Wire quantization for this domain.
    grid: Grid,
    /// The ocean.
    env: Environment,
    /// The fleet, by id.
    members: Vec<Member>,
    /// Draws for the channel.
    rng: Rng,
    /// Draws for where a replacement source appears.
    plume_rng: Rng,
    /// Frames in flight, by transmission index.
    in_flight: BTreeMap<usize, Vec<u8>>,
    /// The record so far.
    run: Run,
}

/// Runs `config` to completion.
#[must_use]
pub fn run(config: &Config) -> Run {
    let mut sim = Sim::new(*config);
    let end_ms = u64::from(config.duration_s).saturating_mul(1_000);
    let mut queue = Queue::default();
    queue.push(0, Event::Tick);
    queue.push(0, Event::Slot(0));
    while let Some((now, event)) = queue.pop() {
        match event {
            // A frame sent before the end still arrives, a few seconds
            // later. Stopping on the first event past the end would leave
            // that frame marked delivered and never checked.
            Event::Arrival(index) => sim.arrive(index),
            Event::Tick | Event::Slot(_) if now > end_ms => {}
            Event::Tick => {
                sim.tick(now);
                queue.push(now.saturating_add(TICK_MS), Event::Tick);
            }
            Event::Slot(n) => {
                for (index, at) in sim.slot(now, n) {
                    queue.push(at, Event::Arrival(index));
                }
                queue.push(
                    now.saturating_add(SLOT_MS),
                    Event::Slot(n.saturating_add(1)),
                );
            }
        }
    }
    sim.run
}

impl Sim {
    /// Spawns the fleet at seeded random positions and headings.
    fn new(config: Config) -> Self {
        let mut rng = Rng::new(config.seed);
        let size = config.domain_m;
        let members = (0..config.vehicles.min(32))
            .map(|id| {
                let p = Vec2::new(rng.unit() * size, rng.unit() * size);
                let angle = rng.unit() * core::f32::consts::TAU;
                let heading = Vec2::new(libm::cosf(angle), libm::sinf(angle));
                let vehicle = Vehicle::new(u32::from(id), p, config.speed, heading);
                Member {
                    vehicle: if id < config.trackers {
                        vehicle
                    } else {
                        vehicle.surveyor()
                    },
                    node: Node::new(id, config.vehicles, config.strategy, Grid { size }),
                    goal: None,
                }
            })
            .collect();
        Self {
            config,
            grid: Grid { size },
            env: Environment::new(size),
            members,
            rng: Rng::new(config.seed ^ CHANNEL_SALT),
            plume_rng: Rng::new(config.seed ^ PLUME_SALT),
            in_flight: BTreeMap::new(),
            run: Run {
                config,
                ticks: Vec::new(),
                transmissions: Vec::new(),
            },
        }
    }

    /// Moves everyone, senses, and records a sample. At time zero the fleet
    /// senses where it was spawned and does not move.
    fn tick(&mut self, now_ms: u64) {
        let dt = ratio(TICK_MS, 1_000_u64);
        self.handoff(now_ms);
        if now_ms > 0 {
            self.env.step(dt);
        }
        let stamp = stamp(now_ms);
        let grid = self.grid;
        for m in &mut self.members {
            m.vehicle
                .step(&self.env, if now_ms == 0 { 0.0 } else { dt }, m.goal);
            let p = m.vehicle.position;
            let (x, y) = (grid.cell(p.x), grid.cell(p.y));
            m.node.locate(Status { stamp, x, y });
            if m.vehicle.reading >= DETECTION_THRESHOLD {
                let obs = Obs {
                    x,
                    y,
                    level: level(m.vehicle.reading),
                };
                m.node.observe(stamp, obs);
            }
            m.goal = m.node.estimate(stamp).map(|(ex, ey)| Vec2::new(ex, ey));
        }
        let sample = self.sample(now_ms);
        self.run.ticks.push(sample);
    }

    /// Replaces the plume when its life ends, far enough from the corpse
    /// that the two are different sources.
    fn handoff(&mut self, now_ms: u64) {
        let life_ms = SOURCE_LIFE_S.saturating_mul(1_000);
        let end_ms = u64::from(self.config.duration_s).saturating_mul(1_000);
        if now_ms == 0 || now_ms >= end_ms || !now_ms.is_multiple_of(life_ms) {
            return;
        }
        let old = self.env.plume_center;
        let center = self.next_source(old);
        self.env.relocate(center);
    }

    /// A point in the domain at least [`SOURCE_SEPARATION_M`] from `old`.
    fn next_source(&mut self, old: Vec2) -> Vec2 {
        let size = self.config.domain_m;
        let margin = 1_000.0_f32;
        let span = margin.mul_add(-2.0, size).max(0.0);
        for _ in 0_u8..32 {
            let east = self.plume_rng.unit().mul_add(span, margin);
            let north = self.plume_rng.unit().mul_add(span, margin);
            let p = Vec2::new(east, north);
            if p.distance(old) >= SOURCE_SEPARATION_M {
                return p;
            }
        }
        let flipped = Vec2::new(size - old.x, size - old.y);
        if flipped.distance(old) >= SOURCE_SEPARATION_M {
            return flipped;
        }
        Vec2::new(margin, size - margin)
    }

    /// Records where everyone is and what everyone believes.
    fn sample(&self, now_ms: u64) -> Tick {
        let stamp = stamp(now_ms);
        let truth = self.env.plume_center;
        let prior = Vec2::new(self.grid.size * 0.5, self.grid.size * 0.5);
        let vehicles =
            self.members
                .iter()
                .map(|m| {
                    let beliefs =
                        self.members
                            .iter()
                            .map(|peer| peer.node.id())
                            .filter(|&peer| peer != m.node.id())
                            .map(|peer| Belief {
                                peer,
                                position: m.node.picture().status(peer).map(|s| {
                                    Vec2::new(self.grid.meters(s.x), self.grid.meters(s.y))
                                }),
                                age_s: m.node.status_age(peer, stamp),
                            })
                            .collect();
                    VehicleSample {
                        position: m.vehicle.position,
                        role: m.vehicle.role,
                        mode: m.vehicle.mode,
                        reading: m.vehicle.reading,
                        estimate: m.goal,
                        error_m: m.goal.unwrap_or(prior).distance(truth),
                        obs_held: u32::try_from(m.node.picture().observations().len())
                            .unwrap_or(u32::MAX),
                        beliefs,
                    }
                })
                .collect();
        Tick {
            time_ms: now_ms,
            plume_center: truth,
            plume_sigma: self.env.plume_sigma,
            vehicles,
        }
    }

    /// Slot `n`: its owner broadcasts. Returns the arrivals to schedule.
    fn slot(&mut self, now_ms: u64, n: u32) -> Vec<(usize, u64)> {
        let fleet = u32::try_from(self.members.len()).unwrap_or_default();
        let owner = usize::try_from(n.checked_rem(fleet).unwrap_or_default()).unwrap_or_default();
        for (i, m) in self.members.iter_mut().enumerate() {
            if i != owner {
                m.node.expect_frame();
            }
        }
        let Some(sender) = self.members.get_mut(owner) else {
            return Vec::new();
        };
        let frame = sender.node.compose(stamp(now_ms));
        let from = sender.node.id();
        let origin = sender.vehicle.position;
        let Ok(bytes) = frame.encode() else {
            return Vec::new();
        };
        let obs = u8::try_from(frame.obs.len()).unwrap_or(u8::MAX);
        let mut arrivals = Vec::new();
        for (i, m) in self.members.iter().enumerate() {
            if i == owner {
                continue;
            }
            let distance = origin.distance(m.vehicle.position);
            let arrival_ms = now_ms.saturating_add(Channel::arrival_ms(
                bytes.len(),
                Length::new::<meter>(f64::from(distance)),
            ));
            let index = self.run.transmissions.len();
            let outcome = match self
                .config
                .channel
                .transmit(&mut self.rng, distance, &bytes)
            {
                Fate::OutOfRange => Outcome::OutOfRange,
                Fate::Lost => Outcome::Lost,
                Fate::Arrives(received) => {
                    let _previous = self.in_flight.insert(index, received);
                    arrivals.push((index, arrival_ms));
                    Outcome::Delivered
                }
            };
            self.run.transmissions.push(Transmission {
                sent_ms: now_ms,
                arrival_ms,
                from,
                to: m.node.id(),
                bytes: u8::try_from(bytes.len()).unwrap_or(u8::MAX),
                obs,
                new_obs: 0,
                outcome,
            });
        }
        arrivals
    }

    /// Transmission `index` finishes arriving: the receiver checks and
    /// merges it, or discards it as corrupt.
    fn arrive(&mut self, index: usize) {
        let Some(bytes) = self.in_flight.remove(&index) else {
            return;
        };
        let Some(t) = self.run.transmissions.get_mut(index) else {
            return;
        };
        let Some(receiver) = self.members.get_mut(usize::from(t.to)) else {
            return;
        };
        match receiver.node.receive(&bytes) {
            Ok(new) => t.new_obs = u8::try_from(new).unwrap_or(u8::MAX),
            Err(_) => t.outcome = Outcome::Corrupt,
        }
    }
}

/// The protocol stamp for a sim time in milliseconds.
fn stamp(ms: u64) -> Stamp {
    let secs = ms.checked_div(1_000).unwrap_or_default();
    Stamp::from_secs(u32::try_from(secs).unwrap_or(u32::MAX))
}

/// `num / den` as a float, or zero if `den` is zero.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "sim counts and times stay far below 2^24, where f32 is exact"
)]
fn ratio(num: u64, den: impl TryInto<u64>) -> f32 {
    let den = den.try_into().unwrap_or_default();
    if den == 0 {
        return 0.0;
    }
    num as f32 / den as f32
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Config, Outcome, run};
    use shoal_protocol::{MAX_FRAME_BYTES, Strategy};

    fn short(seed: u64, loss: f32) -> Config {
        Config {
            duration_s: 2 * 3_600,
            ..Config::new(seed, Strategy::ValuePerByte, loss)
        }
    }

    #[test]
    fn records_a_sample_per_tick_and_a_transmission_per_receiver() {
        let r = run(&short(1, 0.3));
        assert_eq!(r.ticks.len(), 361, "two hours of 20 s ticks, both ends");
        let slots = 2 * 360 + 1;
        assert_eq!(
            r.transmissions.len(),
            slots * 11,
            "eleven receivers per slot"
        );
        assert!(
            r.ticks.iter().all(|t| t.vehicles.len() == 12),
            "every vehicle sampled every tick"
        );
    }

    /// @relation(R2.1, scope=function)
    #[test]
    fn every_transmission_is_timed_sized_and_resolved() {
        let r = run(&short(2, 0.3));
        for t in &r.transmissions {
            assert!(t.arrival_ms > t.sent_ms, "arrives after it is sent");
            assert!(usize::from(t.bytes) <= MAX_FRAME_BYTES, "fits the modem");
            assert_ne!(t.from, t.to, "nobody receives their own frame");
        }
        let count = |o: Outcome| r.transmissions.iter().filter(|t| t.outcome == o).count();
        assert!(count(Outcome::Delivered) > 0, "some frames get through");
        assert!(count(Outcome::Lost) > 0, "some are lost");
        assert!(count(Outcome::OutOfRange) > 0, "some are out of range");
        assert!(count(Outcome::Corrupt) > 0, "some fail their checksum");
    }

    #[test]
    fn no_loss_means_nothing_lost() {
        let r = run(&short(3, 0.0));
        assert!(
            r.transmissions.iter().all(|t| t.outcome != Outcome::Lost),
            "a lossless channel loses nothing"
        );
    }

    /// @relation(R4.3, scope=function)
    #[test]
    fn a_replaced_source_appears_kilometers_from_the_corpse() {
        let life_ms = 4 * 3_600 * 1_000;
        let r = run(&Config {
            duration_s: 4 * 3_600 + 20,
            vehicles: 2,
            trackers: 1,
            ..Config::new(1, Strategy::RoundRobin, 0.0)
        });
        let before = r
            .ticks
            .iter()
            .rev()
            .find(|t| t.time_ms < life_ms)
            .expect("a tick before the replacement");
        let after = r
            .ticks
            .iter()
            .find(|t| t.time_ms >= life_ms)
            .expect("a tick at the replacement");
        let jump = before.plume_center.distance(after.plume_center);
        assert!(
            jump >= 3_900.0,
            "new source is 4 km from the corpse, allowing one advection step, got {jump} m"
        );
    }

    /// @relation(R1.4, scope=function)
    #[test]
    fn a_bit_error_is_discarded_even_when_the_frame_arrives_after_the_end() {
        use crate::channel::Channel;

        let r = run(&Config {
            duration_s: 30,
            vehicles: 2,
            trackers: 1,
            channel: Channel {
                loss: 0.0,
                corrupt: 1.0,
                range_m: 100_000.0,
            },
            ..Config::new(1, Strategy::RoundRobin, 0.0)
        });
        assert!(!r.transmissions.is_empty(), "frames were sent");
        assert!(
            r.transmissions
                .iter()
                .all(|t| t.outcome == Outcome::Corrupt),
            "a flipped bit is discarded, including a frame still in the water at the end"
        );
    }

    /// @relation(R2.4, scope=function)
    #[test]
    fn final_reception_is_resolved_without_starting_another_tick_or_slot() {
        use crate::channel::Channel;

        for (corrupt, expected) in [(0.0, Outcome::Delivered), (1.0, Outcome::Corrupt)] {
            let r = run(&Config {
                duration_s: 20,
                vehicles: 2,
                trackers: 1,
                channel: Channel {
                    loss: 0.0,
                    corrupt,
                    range_m: 100_000.0,
                },
                ..Config::new(1, Strategy::RoundRobin, 0.0)
            });
            assert_eq!(
                r.ticks.last().map(|tick| tick.time_ms),
                Some(20_000),
                "stop physics at the run limit"
            );
            assert!(
                r.transmissions.iter().all(|t| t.sent_ms <= 20_000),
                "no new broadcast past the run limit"
            );
            let final_frame = r.transmissions.last().expect("at least one reception");
            assert!(
                final_frame.arrival_ms > 20_000,
                "exercise an arrival that outlasts the run"
            );
            assert_eq!(
                final_frame.outcome, expected,
                "record the checked final outcome"
            );
        }
    }

    /// @relation(R2.2, scope=function)
    #[test]
    fn status_age_is_recorded_for_every_peer() {
        let r = run(&short(4, 0.3));
        let last = r.ticks.last().expect("ran");
        for v in &last.vehicles {
            assert_eq!(v.beliefs.len(), 11, "one belief per peer");
            assert!(
                v.beliefs.iter().all(|b| b.age_s <= 2 * 3_600),
                "no age exceeds the run"
            );
        }
        let heard = last
            .vehicles
            .iter()
            .flat_map(|v| &v.beliefs)
            .filter(|b| b.position.is_some())
            .count();
        assert!(heard > 0, "some statuses got through in two hours");
    }
}
