//! Record a controlled, civilian tracer survey with and without a synthetic ridge.
//! The JSON event log, not the viewer, determines what the fleet and shore know.

use core::num::NonZeroU16;
use serde::Serialize;
use shoal_environment::{Environment, Vec2};
use shoal_sim::channel::{Channel, SLOT_MS};
use std::{
    collections::{BTreeMap, VecDeque},
    fs, io,
};
use uom::si::{f64::Length, length::meter};

mod ridge_support;

use ridge_support::{Application, Bottom, Command, PROFILE, Point, Status};

/// Gateway is zero; gliders A, B and C are one through three.
const NODES: [u8; 4] = [0, 1, 2, 3];
/// The acoustic gateway has an idealized topside link to shore.
const GATEWAY: u8 = 0;
/// One fixed slot duration in seconds.
const SLOT_S: u32 = 10;
/// Last time at which positions and samples are recorded, in seconds.
const END_S: u32 = 480;
/// Gate begins sending only after one round of normal survey traffic.
const ISSUE_MS: u32 = 80_000;
/// Synthetic acoustic range, held fixed in both runs.
const RANGE_M: f64 = 650.0;
/// Command and cadence in seconds, both encoded as unsigned 16-bit values.
const ORDER: Command = Command {
    id: 1,
    interval_s: match NonZeroU16::new(30) {
        Some(value) => value,
        None => NonZeroU16::MIN,
    },
};
/// Initial nominal sampling interval, seconds.
const NORMAL_S: u32 = 60;

/// A science observation from a moving glider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
struct Sample {
    /// When the water was sampled, in simulation milliseconds.
    source_ms: u32,
    /// Normalized synthetic detector level, in thousandths.
    milli_level: u16,
}

/// Status and most recent science observation, attributed to their true origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Report {
    /// Glider that produced this report, independent of the transmitter.
    origin: u8,
    /// Source timestamp and applied command identifier.
    status: Status,
    /// Most recent measurement made by the origin at report formation.
    sample: Sample,
}

/// One modeled frame has a two-byte envelope, optional four-byte command and
/// up to two 13-byte reports. No serialization or modem compatibility is claimed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
struct Frame {
    /// Original shore command, if present.
    command: Option<Command>,
    /// Newly generated and/or forwarded report.
    reports: [Option<Report>; 2],
}

impl Frame {
    /// Modeled occupied bytes: envelope, then the elements actually present.
    fn bytes(self) -> usize {
        2_usize
            .saturating_add(usize::from(self.command.is_some()).saturating_mul(4))
            .saturating_add(
                self.reports
                    .into_iter()
                    .flatten()
                    .count()
                    .saturating_mul(13),
            )
    }
}

/// Current state of one glider or the gateway.
#[derive(Debug, Default)]
struct Node {
    /// Last command known to this node.
    application: Application,
    /// Most recent local observation. Gateway does not sample.
    sample: Sample,
    /// Most recent accepted report per source.
    known: BTreeMap<u8, Report>,
    /// Origins awaiting a relay slot, first seen first served.
    waiting: VecDeque<u8>,
}

impl Node {
    /// Keep the freshest report and queue its origin once. Do not relay our own echo.
    fn learn(&mut self, receiver: u8, report: Report) -> bool {
        if receiver == report.origin
            || self
                .known
                .get(&report.origin)
                .is_some_and(|prior| prior.status.source_ms >= report.status.source_ms)
        {
            return false;
        }
        if receiver != GATEWAY && !self.waiting.contains(&report.origin) {
            self.waiting.push_back(report.origin);
        }
        let _previous = self.known.insert(report.origin, report);
        true
    }

    /// The gateway only emits shore's command; a glider can originate a report
    /// and relay the oldest queued origin alongside a copy of the command.
    fn frame(&mut self, node: u8, now: u32) -> Frame {
        if node == GATEWAY {
            return Frame {
                command: (now >= ISSUE_MS).then_some(ORDER),
                reports: [None, None],
            };
        }
        let command = self.application.command;
        let own = Report {
            origin: node,
            status: Status {
                source_ms: now,
                applied_id: command.map(|value| value.id),
            },
            sample: self.sample,
        };
        let relay = self
            .waiting
            .pop_front()
            .and_then(|id| self.known.get(&id))
            .copied();
        Frame {
            command,
            reports: [Some(own), relay],
        }
    }
}

/// Event vocabulary consumed by the viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Event {
    /// A physical sample was collected by one glider.
    Sample {
        /// Sensor owner.
        glider: u8,
        /// Recorded observation.
        sample: Sample,
    },
    /// Transmission began in the sender's slot.
    Send {
        /// Slot owner.
        sender: u8,
        /// Modeled occupied bytes.
        bytes: usize,
    },
    /// A peer/gateway in modeled range was obstructed by seabed.
    Shadow {
        /// Transmitter.
        sender: u8,
        /// Obstructed listener.
        receiver: u8,
    },
    /// A full frame completed reception.
    Receive {
        /// Transmitter.
        sender: u8,
        /// Listener.
        receiver: u8,
        /// Received contents.
        frame: Frame,
    },
    /// A glider changed cadence.
    Applied {
        /// Glider that applied the command.
        glider: u8,
        /// Peer or gateway that forwarded it.
        via: u8,
        /// Original shore order.
        command: Command,
    },
    /// The gateway received a more recent report for this origin.
    ShoreReport {
        /// Last glider to transmit the report.
        via: u8,
        /// Original attributed report.
        report: Report,
    },
}

/// Event with a stable timestamp and an order within that timestamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Timed {
    /// Milliseconds since the modeled survey began.
    ms: u32,
    /// Observed event.
    #[serde(flatten)]
    event: Event,
}

/// Full trajectory and event history for one run.
#[derive(Debug, PartialEq, Serialize)]
struct Run {
    /// East and depth in meters, once per second. Index zero is the surface gateway.
    positions: Vec<[Point; 4]>,
    /// Easing-free east coordinate of the main tracer patch at each sample second.
    plume_east_m: Vec<f32>,
    /// Events in replay order.
    events: Vec<Timed>,
}

/// Compute small prescribed tracks in a shared section. All positions are synthetic.
/// These tracks describe a short rising segment, not a full glider dive or autopilot.
fn positions(second: u32) -> [Point; 4] {
    let east = i16::try_from(second.div_euclid(4)).unwrap_or_default();
    let rise = u16::try_from(second.div_euclid(8)).unwrap_or_default();
    [
        Point(0, 10),
        Point(310_i16.saturating_add(east), 100),
        Point(950_i16.saturating_add(east), 130),
        Point(795_i16.saturating_add(east), 104_u16.saturating_sub(rise)),
    ]
}

/// Result of one modeled path check at the transmission instant.
enum Path {
    /// Listener too far to hear this frame.
    OutOfRange,
    /// Seabed intersects the direct line.
    Shadow,
    /// Milliseconds until complete reception.
    Arrives(u32),
}

/// Calculates direct reception time. Endpoint motion during propagation is omitted.
///
/// # Panics
/// Panics if a modeled frame at this experiment's range would extend past the slot.
fn outcome(bottom: Bottom, a: Point, b: Point, bytes: usize) -> Path {
    let horizontal = f64::from(i32::from(a.0).saturating_sub(i32::from(b.0)));
    let vertical = f64::from(i32::from(a.1).saturating_sub(i32::from(b.1)));
    let distance = horizontal.hypot(vertical);
    if distance > RANGE_M {
        return Path::OutOfRange;
    }
    if bottom.obstructs(a, b) {
        return Path::Shadow;
    }
    let offset = Channel::arrival_ms(bytes, Length::new::<meter>(distance));
    assert!(offset < SLOT_MS, "a full frame clears this slot");
    Path::Arrives(u32::try_from(offset).unwrap_or_default())
}

/// An arrival queued by the shared slot schedule.
#[derive(Clone, Copy)]
struct Delivery {
    /// Complete reception time.
    ms: u32,
    /// Transmitter.
    sender: u8,
    /// Listener.
    receiver: u8,
    /// Original frame.
    frame: Frame,
}

/// Record delivery, then apply the received command and merge attributed reports.
fn receive(run: &mut Run, node: &mut Node, delivery: Delivery) {
    let Delivery {
        ms,
        sender,
        receiver,
        frame,
    } = delivery;
    run.events.push(Timed {
        ms,
        event: Event::Receive {
            sender,
            receiver,
            frame,
        },
    });
    if let Some(command) = frame.command
        && receiver != GATEWAY
        && node.application.apply(command)
    {
        run.events.push(Timed {
            ms,
            event: Event::Applied {
                glider: receiver,
                via: sender,
                command,
            },
        });
    }
    for report in frame.reports.into_iter().flatten() {
        if node.learn(receiver, report) && receiver == GATEWAY {
            run.events.push(Timed {
                ms,
                event: Event::ShoreReport {
                    via: sender,
                    report,
                },
            });
        }
    }
}

/// Quantize an explicitly normalized synthetic detector response, not a concentration unit.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "response is clamped and quantized to thousandths"
)]
fn reading(env: &Environment, point: Point, second: u32) -> Sample {
    let local = Vec2::new(f32::from(point.0), 500.0);
    let response = (env.concentration(local).clamp(0.0, 1.0) * 1_000.0).round();
    Sample {
        source_ms: second.saturating_mul(1_000),
        milli_level: response as u16,
    }
}

/// Sample on nominal cadence boundaries. This fixture uses synchronized simulated time.
fn sample(
    run: &mut Run,
    nodes: &mut [Node; 4],
    env: &Environment,
    second: u32,
    points: [Point; 4],
) {
    for ((id, node), point) in NODES.into_iter().zip(nodes).zip(points).skip(1) {
        let cadence = node
            .application
            .command
            .map_or(NORMAL_S, |order| u32::from(order.interval_s.get()));
        if second.is_multiple_of(cadence) {
            node.sample = reading(env, point, second);
            run.events.push(Timed {
                ms: node.sample.source_ms,
                event: Event::Sample {
                    glider: id,
                    sample: node.sample,
                },
            });
        }
    }
}

/// Open one slot and enqueue eligible arrivals on the shared simulation clock.
fn send(
    run: &mut Run,
    nodes: &mut [Node; 4],
    second: u32,
    bottom: Bottom,
    pending: &mut Vec<Delivery>,
) {
    let points = positions(second);
    let turn = second.div_euclid(SLOT_S).rem_euclid(4);
    let slot = usize::try_from(turn).unwrap_or_default();
    let now = second.saturating_mul(1_000);
    if let (Some(node), Some(a), Some(&sender)) =
        (nodes.get_mut(slot), points.get(slot), NODES.get(slot))
    {
        let frame = node.frame(sender, now);
        if frame == Frame::default() {
            return;
        }
        let bytes = frame.bytes();
        run.events.push(Timed {
            ms: now,
            event: Event::Send { sender, bytes },
        });
        for (receiver, b) in NODES
            .into_iter()
            .zip(points)
            .filter(|(id, _)| *id != sender)
        {
            match outcome(bottom, *a, b, bytes) {
                Path::OutOfRange => (),
                Path::Shadow => run.events.push(Timed {
                    ms: now,
                    event: Event::Shadow { sender, receiver },
                }),
                Path::Arrives(offset) => pending.push(Delivery {
                    ms: now.saturating_add(offset),
                    sender,
                    receiver,
                    frame,
                }),
            }
        }
        pending.sort_unstable_by_key(|delivery| (delivery.ms, delivery.receiver));
    }
}

/// Run one deterministic experiment. Only the seabed changes between the paired runs.
fn simulate(bottom: Bottom) -> Run {
    let mut run = Run {
        positions: Vec::new(),
        plume_east_m: Vec::new(),
        events: Vec::new(),
    };
    let mut nodes = core::array::from_fn(|_| Node::default());
    let mut pending: Vec<Delivery> = Vec::new();
    let mut env = Environment::new(1_200.0);
    for second in 0..=END_S {
        let now = second.saturating_mul(1_000);
        let due = pending.partition_point(|delivery| delivery.ms <= now);
        for delivery in pending.drain(..due) {
            if let Some(node) = nodes.get_mut(usize::from(delivery.receiver)) {
                receive(&mut run, node, delivery);
            }
        }
        let points = positions(second);
        run.positions.push(points);
        run.plume_east_m.push(env.plume_center.x);
        sample(&mut run, &mut nodes, &env, second, points);
        if second < END_S && second.is_multiple_of(SLOT_S) {
            send(&mut run, &mut nodes, second, bottom, &mut pending);
        }
        env.step(1.0);
    }
    run
}

/// Versioned replay of the ridge run and the matched control.
#[derive(Debug, Serialize)]
struct Recording {
    /// Schema version, checked by the viewer.
    version: u8,
    /// Cross section used to determine obstruction.
    ridge: [Point; 3],
    /// Both runs use this window.
    duration_s: u32,
    /// Time the operator first issued the command.
    issue_ms: u32,
    /// Ridge-enabled main replay.
    study: Run,
    /// Matched flat-bottom replay.
    control: Run,
}

/// Write a complete replay to the supplied path.
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "usage: ridge OUTPUT.json"))?;
    let recording = Recording {
        version: 1,
        ridge: PROFILE,
        duration_s: END_S,
        issue_ms: ISSUE_MS,
        study: simulate(Bottom::Ridge),
        control: simulate(Bottom::Flat),
    };
    serde_json::to_writer(io::BufWriter::new(fs::File::create(path)?), &recording)?;
    Ok(())
}

#[cfg(test)]
#[expect(clippy::missing_panics_doc, reason = "tests panic on failure")]
mod tests {
    use super::{Bottom, Event, GATEWAY, ISSUE_MS, NODES, ORDER, Point, Run, simulate};

    /// Time of first matching event, if recorded.
    fn time(run: &Run, predicate: impl Fn(Event) -> bool) -> Option<u32> {
        run.events
            .iter()
            .find(|entry| predicate(entry.event))
            .map(|entry| entry.ms)
    }

    /// First application timestamp for a given glider.
    fn applied(run: &Run, id: u8) -> Option<u32> {
        time(
            run,
            |event| matches!(event, Event::Applied {glider, ..} if glider == id),
        )
    }

    #[test]
    fn ridge_delays_east_but_does_not_stop_the_survey() {
        let ridge = simulate(Bottom::Ridge);
        let flat = simulate(Bottom::Flat);
        assert_eq!(
            ridge.positions, flat.positions,
            "control uses identical geometry for tracks"
        );
        assert!(
            flat.events
                .iter()
                .all(|entry| !matches!(entry.event, Event::Shadow { .. })),
            "no flat shadow in this fixture"
        );
        let a = applied(&ridge, 1);
        let b = applied(&ridge, 2);
        let c = applied(&ridge, 3);
        assert!(
            matches!((a,c,b), (Some(a),Some(c),Some(b)) if ISSUE_MS < a && a < c && c < b),
            "adoption should cross from A to C to B: {a:?}, {c:?}, {b:?}"
        );
        assert!(
            matches!((applied(&flat, 2),b), (Some(flat),Some(ridge)) if flat < ridge),
            "flat control should reach east sooner"
        );
        assert!(
            ridge.events.iter().any(|entry| {
                matches!(entry.event, Event::Sample { glider: 3, .. })
                    && entry.ms > ISSUE_MS
                    && Some(entry.ms) < c
            }),
            "east glider samples before it can hear the order"
        );
        assert!(ridge.events.iter().any(|entry| {
            matches!(entry.event, Event::Receive {sender: 2, receiver: 3, frame} if frame.reports.into_iter().flatten().any(|report| report.origin == 2))
                && entry.ms > ISSUE_MS && Some(entry.ms) < c
        }), "east peers share science during the obstruction");
    }

    #[test]
    fn shore_receives_confirmation_later_and_retains_the_origin() {
        let ridge = simulate(Bottom::Ridge);
        for id in NODES.into_iter().filter(|&id| id != GATEWAY) {
            let initial = applied(&ridge, id);
            let ack = time(
                &ridge,
                |event| matches!(event, Event::ShoreReport {via: 1, report} if report.origin == id && report.status.applied_id == Some(ORDER.id)),
            );
            assert!(
                matches!((initial,ack),(Some(a),Some(b)) if a < b),
                "shore must confirm {id} after application: {initial:?} {ack:?}"
            );
            assert_eq!(
                ridge
                    .events
                    .iter()
                    .filter(
                        |entry| matches!(entry.event, Event::Applied {glider, ..} if glider == id)
                    )
                    .count(),
                1,
                "each glider applies only once"
            );
        }
    }

    #[test]
    fn slots_and_source_clock_never_confuse_a_send_with_a_receipt() {
        let ridge = simulate(Bottom::Ridge);
        let mut last = 0;
        let mut sources = [None; 4];
        for entry in &ridge.events {
            assert!(entry.ms >= last, "ordered replay");
            last = entry.ms;
            match entry.event {
                Event::Send { bytes, .. } => {
                    assert!(bytes <= 32, "single frame budget");
                    assert!(entry.ms.is_multiple_of(10_000), "single slot clock");
                }
                Event::ShoreReport { report, .. } => {
                    assert!(
                        report.status.source_ms < entry.ms,
                        "report must predate delivery"
                    );
                    assert!(
                        report.sample.source_ms <= report.status.source_ms,
                        "science timestamps stay independent of transport"
                    );
                    if let Some(source) = sources.get_mut(usize::from(report.origin)) {
                        assert!(
                            source.is_none_or(|prior| prior < report.status.source_ms),
                            "delayed repeats do not replace newer status"
                        );
                        *source = Some(report.status.source_ms);
                    }
                }
                _ => (),
            }
        }
    }

    #[test]
    fn touching_the_crest_is_blocked_but_one_meter_above_is_clear() {
        let a = Point(300, 90);
        let b = Point(800, 90);
        assert!(Bottom::Ridge.obstructs(a, b), "grazing");
        assert!(!Bottom::Flat.obstructs(a, b), "flat control");
        assert!(
            !Bottom::Ridge.obstructs(Point(300, 89), Point(800, 89)),
            "clearance"
        );
        assert!(Bottom::Ridge.obstructs(b, a), "symmetric");
    }
}
