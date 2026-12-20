//! Reproduce the initial whale-watch controlled contact-trace experiment.
//! Link opportunities and microphone observations are prescribed fixtures.

use std::{collections::BTreeMap, fs, io};

use serde::Serialize;

#[path = "whale_watch_support/geometry.rs"]
mod geometry;
mod whale_watch_support;
use whale_watch_support::evidence::{CallId, Evidence, Half, Piece, Receipt};

/// Gateway followed by the two carrier gliders and the listening glider.
const NODES: [u8; 4] = [0, 1, 2, 3];
/// Original shore gateway.
const SHORE: u8 = 0;
/// Glider with the scripted listening observations.
const LISTENER: u8 = 3;
/// All schedules use an identical transmission opportunity every ten seconds.
const SLOT_S: u32 = 10;
/// Every underwater attempt occupies one padded 32-byte frame.
const FRAME_BYTES: usize = 32;
/// Payload-only airtime at the simulator's 80 bit/s rate.
const FRAME_AIRTIME_MS: usize = 3_200;
/// Watch ends after both arms have had a surface fallback.
const END_S: u32 = 3_900;
/// Shared scheduled satellite upload.
const SURFACE_S: u32 = 3_480;
/// Exogenous script: ship enters the watch area at this time.
const DEADLINE_S: u32 = 2_520;
/// Shore issues the command before the qualifying series.
const ISSUE_S: u32 = 1_200;
/// Synthetic source observations, kept identical in both arms.
const CALLS_S: [u32; 3] = [1_500, 1_860, 2_160];

/// Matched treatment, not a change in command authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Policy {
    /// Direct gateway and identical scheduled surface fallback.
    Star,
    /// Same options plus peer carriage.
    Relay,
}

/// Three explicit contact traces; these are not calibrated acoustics.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ContactCase {
    /// The listener is gateway-shadowed but has useful peer contacts.
    RidgeWindow,
    /// All node pairs can talk directly.
    Clear,
    /// The listener has no underwater contact at all.
    Partition,
}

impl ContactCase {
    /// Symmetric availability by slot; excludes geometry and listening physics.
    fn permits(self, from: u8, to: u8, second: u32) -> bool {
        let edge = (from.min(to), from.max(to));
        match self {
            Self::Clear => true,
            Self::Partition => edge.1 != LISTENER,
            Self::RidgeWindow => match edge {
                (0, 1) => true,
                (1, 2) => (1_200..1_280).contains(&second),
                (0, 2) => second >= 1_950,
                (1, 3) => second >= 2_110,
                (2, 3) => (1_200..1_950).contains(&second),
                _ => false,
            },
        }
    }
}

/// Distinct packet identities; the relay is never part of an identity.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Key {
    /// The single shore-originated policy update.
    Order,
    /// An acknowledgment from one source glider.
    Ack(u8),
    /// One pitch-contour half from an original call.
    Part(u16, u8),
}

/// One payload chosen for an underwater slot.
#[derive(Clone, Copy, Debug)]
enum Payload {
    /// Unmodified original order.
    Order,
    /// Origin of a receipt proving local application.
    Ack(u8),
    /// Observation fragment.
    Part(Piece),
    /// Competing routine telemetry; it is not store-and-forward evidence.
    Routine,
}

/// Local knowledge and recorded payloads available for retry.
#[derive(Debug, Default)]
struct Vehicle {
    /// Whether the glider applied the order.
    applied: bool,
    /// Original payloads tracked by identity with last attempt time.
    cache: BTreeMap<Key, (Payload, Option<u32>)>,
}

impl Vehicle {
    /// Fixed capacity covers the single command, three acks and six fragments.
    fn remember(&mut self, key: Key, payload: Payload) {
        if self.cache.len() < 16 {
            let _item = self.cache.entry(key).or_insert((payload, None));
        }
    }

    /// Least-recently attempted payload, with unsent data first.
    fn queued(&mut self, second: u32) -> (Payload, bool) {
        let Some((_, (payload, attempted))) = self
            .cache
            .iter_mut()
            .min_by_key(|(key, (_, at))| (*at, **key))
        else {
            return (Payload::Routine, false);
        };
        let retry = attempted.replace(second).is_some();
        (*payload, retry)
    }
}

/// A plot-ready observation or delivery outcome; no future lookahead.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Event {
    /// Shore originated its command.
    Issued,
    /// A vehicle installed the current command.
    Applied {
        /// Vehicle that applied the order.
        vehicle: u8,
        /// Immediate transmitter.
        via: u8,
    },
    /// Shore learned an original glider's applied state.
    Confirmed {
        /// Original vehicle named in an applied acknowledgment.
        vehicle: u8,
    },
    /// A scheduled acoustic send completed whether or not someone heard it.
    Sent {
        /// Acoustic transmitter.
        from: u8,
        /// Physically available recipients in the prescribed contact trace, before policy.
        available: Vec<u8>,
        /// Receivers that got the payload under this policy.
        to: Vec<u8>,
        /// This transmitter previously attempted this payload identity.
        retry: bool,
        /// Payload family, for replay captions.
        payload: &'static str,
    },
    /// Original microphone capture, not yet available at shore.
    Heard {
        /// Original call sequence number.
        call: u16,
    },
    /// One additional fragment of a call reached shore.
    Fragment {
        /// Original call sequence number.
        call: u16,
        /// Which half of the complete contour this was.
        half: u8,
        /// Immediate transmitter, or zero for surface upload.
        via: u8,
        /// Origin that listened and captured the observation.
        observer: u8,
        /// Original observation time, seconds.
        observed_s: u32,
        /// Synthetic pitch features in hertz.
        contour_hz: [u16; 4],
    },
    /// A fragment was received again; it cannot advance evidence.
    Duplicate {
        /// Original call sequence number.
        call: u16,
        /// Which half of the contour the frame contained.
        half: u8,
        /// Immediate transmitter of the duplicate.
        via: u8,
    },
    /// Shore can now review the synthetic call series.
    ReviewReady,
    /// Direct surface upload, equal in both policy arms.
    SurfaceUpload,
}

/// Times identify boundaries of ten-second slots, not modem-level arrival predictions.
#[derive(Debug, Serialize)]
struct Timed {
    /// Simulation time, seconds from watch start.
    second: u32,
    /// Recorded outcome.
    #[serde(flatten)]
    event: Event,
}

/// Final metrics for each contact trace and policy.
#[derive(Debug, Serialize)]
struct Run {
    /// Shared source of contact opportunities.
    case: ContactCase,
    /// Varied network policy.
    policy: Policy,
    /// First time shore could review three unique calls.
    ready_s: Option<u32>,
    /// Review-ready delay since the last original call.
    since_last_call_s: Option<u32>,
    /// Whether evidence arrived strictly before the story deadline.
    before_deadline: bool,
    /// Actual transmissions, including retries and failures.
    frames: usize,
    /// Payload-only airtime from the exact transmission count.
    airtime_ms: usize,
    /// Repeat acoustic frames; multicast still spends just one frame per slot.
    retry_frames: usize,
    /// Duplicate acoustic fragment deliveries at shore.
    duplicate_fragments: usize,
    /// Ledger for playback and metric reconstruction.
    events: Vec<Timed>,
}

impl Run {
    /// Append an event at the slot boundary or shared fixture instant.
    fn record(&mut self, second: u32, event: Event) {
        self.events.push(Timed { second, event });
    }
}

/// Separate evidence assembly from transaction acknowledgments.
#[derive(Debug, Default)]
struct Watch {
    /// Ledger of reassembled original call records.
    evidence: Evidence,
    /// Per-original-glider confirmations known on shore.
    confirmed: Vec<u8>,
    /// Observations kept for the same surface fallback in both arms.
    recording: Vec<Piece>,
}

impl Watch {
    /// Accept a fragment at shore and advance readiness at most once.
    fn receive(&mut self, run: &mut Run, second: u32, piece: Piece, via: u8) {
        let call = piece.id.sequence;
        let (half, contour_hz) = match piece.half {
            Half::Start(values) => (0, values),
            Half::End(values) => (1, values),
        };
        match self.evidence.receive(piece) {
            Receipt::Added => run.record(
                second,
                Event::Fragment {
                    call,
                    half,
                    via,
                    observer: piece.id.source,
                    observed_s: piece.observed_s,
                    contour_hz,
                },
            ),
            Receipt::Duplicate if via != SHORE => {
                run.duplicate_fragments = run.duplicate_fragments.saturating_add(1);
                run.record(second, Event::Duplicate { call, half, via });
            }
            Receipt::Duplicate | Receipt::Conflict | Receipt::Full => {}
        }
        if run.ready_s.is_none() && self.evidence.ready() {
            run.ready_s = Some(second);
            run.record(second, Event::ReviewReady);
        }
    }

    /// Generate fixed pitch features independently of route or command state.
    fn hear(&mut self, listener: &mut Vehicle, second: u32, call: u16) {
        for (half_index, half) in [
            (0, Half::Start([105, 112, 125, 142])),
            (1, Half::End([160, 174, 192, 217])),
        ] {
            let piece = Piece {
                id: CallId {
                    source: LISTENER,
                    sequence: call,
                },
                observed_s: second,
                half,
            };
            self.recording.push(piece);
            listener.remember(Key::Part(call, half_index), Payload::Part(piece));
        }
    }
}

/// Completed reception of a frame by one recipient.
#[derive(Clone, Copy)]
struct Delivery {
    /// What crossed the link.
    payload: Payload,
    /// Immediate transmitter.
    sender: u8,
    /// Recipient of the frame.
    receiver: u8,
    /// Time at the end of the modeled slot.
    second: u32,
}

/// Deliver a received frame either to shore or one glider's local cache.
fn deliver(
    run: &mut Run,
    watch: &mut Watch,
    vehicles: &mut BTreeMap<u8, Vehicle>,
    delivery: Delivery,
) {
    let Delivery {
        payload,
        sender,
        receiver,
        second,
    } = delivery;
    if receiver == SHORE {
        match payload {
            Payload::Part(piece) => watch.receive(run, second, piece, sender),
            Payload::Ack(vehicle) if !watch.confirmed.contains(&vehicle) => {
                watch.confirmed.push(vehicle);
                run.record(second, Event::Confirmed { vehicle });
            }
            Payload::Order | Payload::Ack(_) | Payload::Routine => {}
        }
        return;
    }
    let Some(vehicle) = vehicles.get_mut(&receiver) else {
        return;
    };
    match payload {
        Payload::Order if !vehicle.applied => {
            vehicle.applied = true;
            vehicle.remember(Key::Ack(receiver), Payload::Ack(receiver));
            if run.policy == Policy::Relay {
                vehicle.remember(Key::Order, Payload::Order);
            }
            run.record(
                second,
                Event::Applied {
                    vehicle: receiver,
                    via: sender,
                },
            );
        }
        Payload::Part(piece) if piece.id.source != receiver => vehicle.remember(
            Key::Part(
                piece.id.sequence,
                u8::from(matches!(piece.half, Half::End(_))),
            ),
            payload,
        ),
        Payload::Ack(origin) if origin != receiver => vehicle.remember(Key::Ack(origin), payload),
        Payload::Order | Payload::Part(_) | Payload::Ack(_) | Payload::Routine => {}
    }
}

/// Choose one frame from the sender's local history; do not use future contacts.
fn outgoing(vehicles: &mut BTreeMap<u8, Vehicle>, second: u32, sender: u8) -> (Payload, bool) {
    if sender == SHORE {
        return if second >= ISSUE_S {
            (Payload::Order, second > ISSUE_S)
        } else {
            (Payload::Routine, false)
        };
    }
    let Some(vehicle) = vehicles.get_mut(&sender) else {
        return (Payload::Routine, false);
    };
    let is_normal_evidence_turn = second.div_euclid(40).rem_euclid(3) == 0;
    if vehicle.applied || is_normal_evidence_turn {
        vehicle.queued(second)
    } else {
        (Payload::Routine, false)
    }
}

/// Physical opportunities for the sender before applying any routing policy.
struct Slot {
    /// Start time in simulation seconds.
    second: u32,
    /// Scheduled node.
    sender: u8,
    /// Reachable peers, excluding the sender.
    available: Vec<u8>,
}

/// Build one slot using the selected contact model.
fn contact_slot(second: u32, sender: u8, permits: &impl Fn(u8, u8, u32) -> bool) -> Slot {
    let available = NODES
        .into_iter()
        .filter(|receiver| *receiver != sender && permits(sender, *receiver, second))
        .collect();
    Slot {
        second,
        sender,
        available,
    }
}

/// One shared schedule, with policy deciding only permissible peer delivery.
fn transmit(run: &mut Run, watch: &mut Watch, vehicles: &mut BTreeMap<u8, Vehicle>, slot: Slot) {
    let Slot {
        second,
        sender,
        available,
    } = slot;
    let (payload, retry) = outgoing(vehicles, second, sender);
    let targets: Vec<_> = available
        .iter()
        .copied()
        .filter(|receiver| run.policy == Policy::Relay || *receiver == SHORE || sender == SHORE)
        .collect();
    let tag = match payload {
        Payload::Order => "order",
        Payload::Ack(_) => "ack",
        Payload::Part(_) => "call_fragment",
        Payload::Routine => "routine",
    };
    let completes_s = second.saturating_add(SLOT_S);
    run.frames = run.frames.saturating_add(1);
    run.retry_frames = run.retry_frames.saturating_add(usize::from(retry));
    run.record(
        completes_s,
        Event::Sent {
            from: sender,
            available,
            to: targets.clone(),
            retry,
            payload: tag,
        },
    );
    for receiver in targets {
        deliver(
            run,
            watch,
            vehicles,
            Delivery {
                payload,
                sender,
                receiver,
                second: completes_s,
            },
        );
    }
}

/// Run one treatment arm against a fixed contact trace.
fn simulate(case: ContactCase, policy: Policy) -> Run {
    simulate_with_contacts(case, policy, |from, to, second| {
        case.permits(from, to, second)
    })
}

/// Run the same mission with an independently supplied contact model.
fn simulate_with_contacts(
    case: ContactCase,
    policy: Policy,
    permits: impl Fn(u8, u8, u32) -> bool,
) -> Run {
    let mut run = Run {
        case,
        policy,
        ready_s: None,
        since_last_call_s: None,
        before_deadline: false,
        frames: 0,
        airtime_ms: 0,
        retry_frames: 0,
        duplicate_fragments: 0,
        events: Vec::new(),
    };
    let mut watch = Watch::default();
    let mut vehicles: BTreeMap<u8, Vehicle> = NODES
        .into_iter()
        .filter(|n| *n != SHORE)
        .map(|n| (n, Vehicle::default()))
        .collect();
    for (slot, second) in (0..END_S).step_by(10).enumerate() {
        if let Some(i) = CALLS_S.iter().position(|at| *at == second)
            && let Some(listener) = vehicles.get_mut(&LISTENER)
        {
            let id = u16::try_from(i.saturating_add(1)).unwrap_or_default();
            watch.hear(listener, second, id);
            run.record(second, Event::Heard { call: id });
        }
        if second == ISSUE_S {
            run.record(second, Event::Issued);
        }
        if second == SURFACE_S {
            run.record(second, Event::SurfaceUpload);
            for piece in core::mem::take(&mut watch.recording) {
                watch.receive(&mut run, second, piece, SHORE);
            }
        }
        let sender = u8::try_from(slot.rem_euclid(NODES.len())).unwrap_or_default();
        transmit(
            &mut run,
            &mut watch,
            &mut vehicles,
            contact_slot(second, sender, &permits),
        );
    }
    let [_, _, final_call] = CALLS_S;
    run.since_last_call_s = run.ready_s.map(|t| t.saturating_sub(final_call));
    run.before_deadline = meets_deadline(run.ready_s);
    run.airtime_ms = run.frames.saturating_mul(FRAME_AIRTIME_MS);
    run
}

/// Evidence at the instant of the deadline is not early.
fn meets_deadline(ready: Option<u32>) -> bool {
    ready.is_some_and(|second| second < DEADLINE_S)
}

/// Reproducible export consumed by eventual viewers and result checks.
#[derive(Debug, Serialize)]
struct Recording {
    /// Explicit version of this prototype format.
    schema_version: u8,
    /// Source calls in all treatment arms.
    calls_s: [u32; 3],
    /// Exogenous scene deadline.
    deadline_s: u32,
    /// Fallback contact shared by all treatments.
    surface_s: u32,
    /// Fixed frame length.
    frame_bytes: usize,
    /// Arms paired by contact case.
    runs: Vec<Run>,
}

/// Write the opt-in 3D experiment without changing the scripted recording.
///
/// # Errors
/// Returns an error if the report cannot be created or written.
fn write_geometry_study(path: &std::ffi::OsStr) -> Result<(), Box<dyn core::error::Error>> {
    let runs: Vec<_> = [0.0_f64, 55.0_f64]
        .into_iter()
        .flat_map(|offset| [Policy::Star, Policy::Relay].map(|policy| geometry_arm(offset, policy)))
        .collect();
    let report = serde_json::json!({
        "schema_version": 1_u8,
        "model": "straight_path_obstruction_only",
        "deadline_s": DEADLINE_S,
        "surface_s": SURFACE_S,
        "calls_s": CALLS_S,
        "runs": runs,
    });
    serde_json::to_writer(fs::File::create(path)?, &report)?;
    Ok(())
}

/// Calculate physical contacts before applying the routing treatment.
fn geometry_arm(offset: f64, policy: Policy) -> serde_json::Value {
    let run = simulate_with_contacts(ContactCase::RidgeWindow, policy, |from, to, second| {
        geometry::permits(from, to, second, offset)
    });
    serde_json::json!({
        "listener_depth_offset_m": offset,
        "policy": policy,
        "review_ready_s": run.ready_s,
        "before_deadline": run.before_deadline,
        "airtime_ms": run.airtime_ms,
        "events": run.events,
    })
}

/// Run either the published fixture or the opt-in geometry experiment.
///
/// # Errors
/// Returns an error for invalid arguments or if the recording cannot be written.
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let output = args.next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: whale_watch OUTPUT.json [RIDGE.rrd [CLEAR.rrd PARTITION.rrd]]",
        )
    })?;
    if output == "--geometry-study" {
        let path = args
            .next()
            .filter(|_| args.next().is_none())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "usage: whale_watch --geometry-study OUTPUT.json",
                )
            })?;
        return write_geometry_study(&path);
    }
    write_control(output, args)
}

/// Write the unchanged public fixture and, when requested, its native recordings.
///
/// # Errors
/// Returns an error for invalid paths or if any output cannot be written.
fn write_control(
    output: std::ffi::OsString,
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(), Box<dyn core::error::Error>> {
    let ridge = args.next();
    let clear = args.next();
    let partition = args.next();
    let paths = [&output, ridge.as_ref().unwrap_or(&output)];
    let controls_match = clear.is_some() == partition.is_some();
    let controls_distinct = clear.as_ref().is_none_or(|c| !paths.contains(&c))
        && partition
            .as_ref()
            .is_none_or(|p| !paths.contains(&p) && clear.as_ref() != Some(p));
    if ridge.as_ref() == Some(&output)
        || !controls_match
        || !controls_distinct
        || args.next().is_some()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected distinct JSON and RRD paths, with either both or neither control",
        )
        .into());
    }
    let runs = [
        ContactCase::RidgeWindow,
        ContactCase::Clear,
        ContactCase::Partition,
    ]
    .into_iter()
    .flat_map(|case| [Policy::Star, Policy::Relay].map(|policy| simulate(case, policy)))
    .collect();
    let recording = Recording {
        schema_version: 2,
        calls_s: CALLS_S,
        deadline_s: DEADLINE_S,
        surface_s: SURFACE_S,
        frame_bytes: FRAME_BYTES,
        runs,
    };
    serde_json::to_writer(fs::File::create(output)?, &recording)?;
    for (case, path) in [
        (ContactCase::RidgeWindow, ridge),
        (ContactCase::Clear, clear),
        (ContactCase::Partition, partition),
    ] {
        if let Some(path) = path {
            whale_watch_support::rrd::write(&recording, std::path::Path::new(&path), case)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Outcome checks under matched exogenous inputs.
    use super::{ContactCase, Event, Policy, SURFACE_S, simulate};

    /// Both policies see the same opportunities, but a star disallows peer carriage.
    /// @relation(R7.1, scope=function)
    #[test]
    fn opportunities_and_airtime_are_matched() {
        for case in [
            ContactCase::RidgeWindow,
            ContactCase::Clear,
            ContactCase::Partition,
        ] {
            let direct = simulate(case, Policy::Star);
            let relay = simulate(case, Policy::Relay);
            let opportunities = |run: &super::Run| -> Vec<_> {
                run.events
                    .iter()
                    .filter_map(|item| match &item.event {
                        Event::Sent {
                            from, available, ..
                        } => Some((item.second, *from, available.clone())),
                        _ => None,
                    })
                    .collect()
            };
            assert_eq!(opportunities(&direct), opportunities(&relay));
            assert_eq!(direct.frames, 390);
            assert_eq!(direct.airtime_ms, relay.airtime_ms);
            assert!(direct.events.iter().all(|item| match &item.event {
                Event::Sent { from, to, .. } if *from != super::SHORE =>
                    to.iter().all(|node| *node == super::SHORE),
                _ => true,
            }));
        }
    }

    /// Recompute the same geometric opportunities for both routing policies.
    ///
    /// # Panics
    /// Panics if available contacts or airtime differ within a treatment pair.
    #[test]
    fn geometry_matches_treatments_but_changes_contacts_with_depth() {
        /// Timestamp, sender and available peer IDs.
        type Contact = (u32, u8, Vec<u8>);

        /// Copy only the opportunities presented to the policy, not its decisions.
        fn opportunities(run: &super::Run) -> Vec<Contact> {
            run.events
                .iter()
                .filter_map(|record| {
                    if let Event::Sent {
                        from, available, ..
                    } = &record.event
                    {
                        Some((record.second, *from, available.clone()))
                    } else {
                        None
                    }
                })
                .collect()
        }
        let run = |depth, policy| {
            super::simulate_with_contacts(ContactCase::RidgeWindow, policy, |from, to, second| {
                super::geometry::permits(from, to, second, depth)
            })
        };
        let shallow = run(0.0_f64, Policy::Star);
        let deep = run(55.0_f64, Policy::Star);
        for (depth, direct) in [(0.0_f64, &shallow), (55.0_f64, &deep)] {
            let relay = run(depth, Policy::Relay);
            assert_eq!(opportunities(direct), opportunities(&relay));
            assert_eq!(direct.airtime_ms, relay.airtime_ms);
        }
        assert_ne!(opportunities(&shallow), opportunities(&deep));
    }

    /// Repeated forwarded commands preserve a single application per vehicle.
    /// @relation(R7.2, scope=function)
    #[test]
    fn command_retries_do_not_reapply_or_complete_evidence() {
        let run = simulate(ContactCase::RidgeWindow, Policy::Relay);
        let mut applied = std::collections::BTreeSet::new();
        let mut listener_receipt = None;
        for item in &run.events {
            match item.event {
                Event::Applied { vehicle, .. } => assert!(applied.insert(vehicle)),
                Event::Confirmed {
                    vehicle: super::LISTENER,
                } => listener_receipt = Some(item.second),
                _ => {}
            }
        }
        assert_eq!(applied.len(), 3);
        assert!(run.retry_frames > 0);
        assert!(listener_receipt.is_some_and(|t| run.ready_s.is_some_and(|ready| t < ready)));
    }

    /// One second before is early; the same instant and missing evidence are not.
    /// @relation(R7.3, scope=function)
    #[test]
    fn ship_deadline_is_exclusive() {
        assert!(super::meets_deadline(Some(
            super::DEADLINE_S.saturating_sub(1)
        )));
        assert!(!super::meets_deadline(Some(super::DEADLINE_S)));
        assert!(!super::meets_deadline(None));
    }

    /// Relay advances the first review-ready evidence when direct contact is blocked.
    /// @relation(R7.4, scope=function)
    #[test]
    fn relay_can_beat_the_scheduled_surface() {
        let direct = simulate(ContactCase::RidgeWindow, Policy::Star);
        let relay = simulate(ContactCase::RidgeWindow, Policy::Relay);
        assert_eq!(direct.ready_s, Some(SURFACE_S), "same scheduled fallback");
        assert!(relay.before_deadline, "relay is useful on this trace");
        assert!(
            !direct.before_deadline,
            "fallback misses the story deadline"
        );
        assert_eq!(
            direct.frames, relay.frames,
            "matched airtime opportunity and usage"
        );
        let mut carriers = relay
            .events
            .iter()
            .filter_map(|t| match t.event {
                Event::Fragment { via, .. }
                    if relay.ready_s.is_some_and(|ready| t.second <= ready) =>
                {
                    Some(via)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        carriers.sort_unstable();
        carriers.dedup();
        assert_eq!(carriers, [1, 2], "first complete evidence uses both peers");
        let heard = |run: &super::Run| -> Vec<_> {
            run.events
                .iter()
                .filter_map(|t| match t.event {
                    Event::Heard { call } => Some((t.second, call)),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(heard(&relay), heard(&direct), "same source observations");
    }

    /// Build a narrow test fixture, not a fourth published contact trace.
    fn split_relay_fixture(start_source: Option<u8>) -> super::Run {
        use super::{CallId, Half, Key, LISTENER, Payload, Piece, Run, Vehicle, Watch, transmit};

        let mut run = Run {
            case: ContactCase::RidgeWindow,
            policy: Policy::Relay,
            ready_s: None,
            since_last_call_s: None,
            before_deadline: false,
            frames: 0,
            airtime_ms: 0,
            retry_frames: 0,
            duplicate_fragments: 0,
            events: Vec::new(),
        };
        let piece = |source, sequence, observed_s, half| Piece {
            id: CallId { source, sequence },
            observed_s,
            half,
        };
        let start = Half::Start([105, 112, 125, 142]);
        let end = Half::End([160, 174, 192, 217]);
        let mut watch = Watch::default();
        // Establish exactly two complete calls so the third determines readiness.
        for (call, observed_s) in [(1, 1_500), (2, 1_860)] {
            for half in [start, end] {
                watch.receive(&mut run, 2_100, piece(LISTENER, call, observed_s, half), 2);
            }
        }
        let mut a = Vehicle {
            applied: true,
            ..Vehicle::default()
        };
        let mut b = Vehicle {
            applied: true,
            ..Vehicle::default()
        };
        if let Some(source) = start_source {
            a.remember(
                Key::Part(3, 0),
                Payload::Part(piece(source, 3, 2_160, start)),
            );
        }
        b.remember(
            Key::Part(3, 1),
            Payload::Part(piece(LISTENER, 3, 2_160, end)),
        );
        let mut vehicles = std::collections::BTreeMap::from([(1, a), (2, b)]);
        // Both relays have a shore link during these actual transmitter slots.
        for (second, sender) in [(2_180, 2), (2_220, 2), (2_250, 1)] {
            let slot = super::contact_slot(second, sender, &|from, to, at| {
                ContactCase::RidgeWindow.permits(from, to, at)
            });
            transmit(&mut run, &mut watch, &mut vehicles, slot);
        }
        run
    }

    /// Return the time, half, last hop, observer, and observation time of call three.
    fn third_call_receipts(run: &super::Run) -> impl Iterator<Item = (u32, u8, u8, u8, u32)> + '_ {
        run.events.iter().filter_map(|t| {
            let Event::Fragment {
                call: 3,
                half,
                via,
                observer,
                observed_s,
                ..
            } = t.event
            else {
                return None;
            };
            Some((t.second, half, via, observer, observed_s))
        })
    }

    /// W3: opposite-order halves reach shore through different last hops.
    ///
    /// # Panics
    /// Panics if a missing or foreign half makes the watch ready, or if the
    /// matching half does not produce one readiness event at its arrival.
    /// @relation(R7.4, scope=function)
    #[test]
    fn split_relays_keep_the_original_call_identity() {
        for source in [None, Some(2), Some(super::LISTENER)] {
            let run = split_relay_fixture(source);
            let observed = third_call_receipts(&run).collect::<Vec<_>>();
            let mut expected = vec![(2_190, 1, 2, super::LISTENER, 2_160)];
            if let Some(observer) = source {
                expected.push((2_260, 0, 1, observer, 2_160));
            }
            assert_eq!(observed, expected);
            assert_eq!(run.duplicate_fragments, 1);
            assert!(run.events.iter().any(|t| t.second == 2_230
                && matches!(
                    t.event,
                    Event::Duplicate {
                        call: 3,
                        half: 1,
                        via: 2
                    }
                )));
            let readiness = run
                .events
                .iter()
                .filter_map(|t| matches!(t.event, Event::ReviewReady).then_some(t.second))
                .collect::<Vec<_>>();
            let ready = (source == Some(super::LISTENER)).then_some(2_260);
            assert_eq!(readiness, ready.as_slice());
            assert_eq!(run.ready_s, ready);
        }
    }

    /// No relay can carry messages across a total partition.
    /// @relation(R7.3, scope=function)
    #[test]
    fn partition_requires_surface_in_both_arms() {
        for policy in [Policy::Star, Policy::Relay] {
            let run = simulate(ContactCase::Partition, policy);
            assert_eq!(run.ready_s, Some(SURFACE_S), "fallback remains available");
        }
    }

    /// Direct reporting stays useful on a good link.
    #[test]
    fn a_clear_direct_path_is_not_handicapped() {
        let direct = simulate(ContactCase::Clear, Policy::Star);
        let relay = simulate(ContactCase::Clear, Policy::Relay);
        assert!(direct.before_deadline, "direct path meets deadline");
        assert!(
            direct.ready_s <= relay.ready_s,
            "relay needs no advantage here"
        );
    }
}
