//! Paired runs that isolate the effect of inaccurate observation tags.

#[expect(
    clippy::redundant_pub_crate,
    reason = "output helpers are visible only to the binary"
)]
mod output;
#[expect(
    clippy::redundant_pub_crate,
    reason = "sensitivity export is visible only to the binary"
)]
mod sensitivity;

use core::error::Error;
use std::path::Path;

use shoal_environment::{Environment, Vec2};
use shoal_protocol::{FrameError, Grid, Node, Obs, Stamp, Status, Strategy, level};
use shoal_vehicle::DETECTION_THRESHOLD;

/// Time between samples and broadcasts (seconds).
const STEP_S: u16 = 20;
/// End of the three-hour test (seconds).
const END_S: u16 = 10_800;
/// Time between exact fixes in the periodic condition (seconds).
const FIX_S: u16 = 3_600;
/// Fly one leg, then reverse along the through-water heading.
const LEG_S: u16 = 2_700;
/// Square domain (meters), the same size as the reference scenario.
const GRID: Grid = Grid { size: 10_000.0 };
/// Three gliders make disagreement visible without cluttering the map.
const FLEET: u8 = 3;
/// Run in fixed order, from the control to the two drift variants.
const CASES: [Navigation; 3] = [
    Navigation::Perfect,
    Navigation::LaunchOnly,
    Navigation::Hourly,
];

/// Which position fixes the navigator receives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Navigation {
    /// True position is known at every sample; this is the control.
    Perfect,
    /// The launch fix is the only fix.
    LaunchOnly,
    /// An exact fix arrives every hour.
    Hourly,
}

impl Navigation {
    /// Output identifier.
    const fn name(self) -> &'static str {
        match self {
            Self::Perfect => "perfect",
            Self::LaunchOnly => "launch_only",
            Self::Hourly => "hourly_fix",
        }
    }

    /// Whether this sample starts at a position fix.
    const fn fixes(self, seconds: u16) -> bool {
        match self {
            Self::Perfect => true,
            Self::LaunchOnly => seconds == 0,
            Self::Hourly => seconds.is_multiple_of(FIX_S),
        }
    }
}

/// One glider; the navigation estimate never drives the truth model.
#[derive(Debug)]
struct Glider {
    /// Actual position in the ocean.
    truth: Vec2,
    /// Position available to the node.
    reported: Vec2,
    /// Prescribed through-water velocity on the outbound leg.
    outbound: Vec2,
    /// This glider’s frame codec, observation store, and plume estimator.
    node: Node,
}

impl Glider {
    /// Start close enough for each glider to sample a different part of the plume.
    fn new(id: u8) -> Self {
        let lane = f32::from(id);
        #[expect(clippy::suboptimal_flops, reason = "explicit starting lane offsets")]
        let initial = Vec2::new(6_740.0 + lane * 180.0, 4_700.0 + lane * 220.0);
        Self {
            truth: initial,
            reported: initial,
            outbound: Vec2::new(0.9, 0.12_f32.mul_add(lane, -0.12))
                .normalized()
                .scale(0.3),
            node: Node::new(id, FLEET, Strategy::FreshestFirst, GRID),
        }
    }

    /// Advance truth in the eddy and dead reckoning through the water alone.
    fn move_and_fix(&mut self, env: &Environment, seconds: u16, fix: bool) {
        if seconds != 0 {
            let previous = seconds.saturating_sub(STEP_S);
            let leg = previous.checked_div(LEG_S).unwrap_or_default();
            let heading_sign = if leg.is_multiple_of(2) { 1.0 } else { -1.0 };
            let water = self.outbound.scale(heading_sign);
            let dt = f32::from(STEP_S);
            self.truth = self.truth + (water + env.current(self.truth)).scale(dt);
            self.reported = self.reported + water.scale(dt);
        }
        if fix {
            self.reported = self.truth;
        }
    }

    /// Sample actual water, but tag it with the navigator’s position.
    fn sample(&mut self, env: &Environment, now: Stamp) -> f32 {
        let concentration = env.concentration(self.truth);
        let (x, y) = (GRID.cell(self.reported.x), GRID.cell(self.reported.y));
        self.node.locate(Status { stamp: now, x, y });
        if concentration >= DETECTION_THRESHOLD {
            self.node.observe(
                now,
                Obs {
                    x,
                    y,
                    level: level(concentration),
                },
            );
        }
        concentration
    }

    /// Record externally visible state after this slot’s broadcast.
    fn snapshot(&self, concentration: f32, now: Stamp) -> Sample {
        Sample {
            id: self.node.id(),
            truth: self.truth,
            reported: self.reported,
            concentration,
            estimate: self.node.estimate(now).map(|(x, y)| Vec2::new(x, y)),
        }
    }
}

/// One vehicle’s measurement and estimate at one sample time.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    /// Glider ID.
    id: u8,
    /// Where the sample came from.
    truth: Vec2,
    /// Where the navigator believes the sample came from, before quantization.
    reported: Vec2,
    /// Concentration measured at the true position.
    concentration: f32,
    /// Own estimate of the plume center after the broadcast, if available.
    estimate: Option<Vec2>,
}

/// One sample time for a single navigation case.
#[derive(Debug, PartialEq)]
struct Tick {
    /// Simulation time, seconds.
    seconds: u16,
    /// Reference plume center, not sent to any glider.
    center: Vec2,
    /// Whether the navigator was corrected just before taking this sample.
    fix: bool,
    /// Glider given the broadcast slot.
    sender: u8,
    /// Measurements and estimates for the fleet.
    samples: Vec<Sample>,
}

impl Tick {
    /// Largest pairwise separation, or no result when fewer than two of the three gliders have estimates.
    fn disagreement(&self) -> Option<f32> {
        let mut estimates = self.samples.iter().filter_map(|s| s.estimate);
        let first = estimates.next()?;
        let second = estimates.next()?;
        let pair = first.distance(second);
        Some(estimates.fold(pair, |max, next| {
            max.max(first.distance(next)).max(second.distance(next))
        }))
    }
}

/// Send one real frame over a controlled lossless link, with no simulated flight time.
///
/// # Errors
/// Returns a frame error if a frame cannot be encoded or merged.
fn broadcast(gliders: &mut [Glider], sender: u8, now: Stamp) -> Result<(), FrameError> {
    if let Some(source) = gliders.iter_mut().find(|g| g.node.id() == sender) {
        let bytes = source.node.compose(now).encode()?;
        for receiver in gliders.iter_mut().filter(|g| g.node.id() != sender) {
            receiver.node.expect_frame();
            let _merged = receiver.node.receive(&bytes)?;
        }
    }
    Ok(())
}

/// Run one controlled sample and broadcast schedule.
///
/// # Errors
/// Returns a frame error when a broadcast fails.
fn run(nav: Navigation) -> Result<Vec<Tick>, FrameError> {
    run_with(nav, |_, _| {})
}

/// Apply a synthetic error after navigation and before each reading is tagged.
///
/// # Errors
/// Returns a frame error when a broadcast fails.
fn run_with(
    nav: Navigation,
    mut perturb: impl FnMut(&mut Glider, u16),
) -> Result<Vec<Tick>, FrameError> {
    let mut env = Environment::new(GRID.size);
    let mut gliders: Vec<_> = (0..FLEET).map(Glider::new).collect();
    let mut trace = Vec::new();
    for (slot, seconds) in (0..=END_S).step_by(usize::from(STEP_S)).enumerate() {
        if seconds != 0 {
            env.step(f32::from(STEP_S));
        }
        let now = Stamp::from_secs(u32::from(seconds));
        let fix = nav.fixes(seconds);
        let readings = gliders
            .iter_mut()
            .map(|g| {
                g.move_and_fix(&env, seconds, fix);
                perturb(g, seconds);
                g.sample(&env, now)
            })
            .collect::<Vec<_>>();
        let sender = slot
            .checked_rem(usize::from(FLEET))
            .and_then(|index| u8::try_from(index).ok())
            .unwrap_or_default();
        broadcast(&mut gliders, sender, now)?;
        let samples = gliders
            .iter()
            .zip(readings)
            .map(|(g, c)| g.snapshot(c, now))
            .collect();
        trace.push(Tick {
            seconds,
            center: env.plume_center,
            fix,
            sender,
            samples,
        });
    }
    Ok(trace)
}

/// Write a CSV and a prepared Rerun recording under `output/navigation-drift/`.
///
/// # Errors
/// Returns an error if frame processing or output fails.
fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().nth(1).as_deref() == Some("--sensitivity") {
        return sensitivity::export();
    }
    let runs = CASES
        .into_iter()
        .map(|nav| Ok((nav, run(nav)?)))
        .collect::<Result<Vec<_>, FrameError>>()
        .map_err(|err| std::io::Error::other(format!("frame: {err:?}")))?;
    let folder = Path::new("output/navigation-drift");
    std::fs::create_dir_all(folder)?;
    output::csv(&runs, &folder.join("samples.csv"))?;
    output::record(&runs, &folder.join("navigation-drift.rrd"))?;
    Ok(())
}

#[cfg(test)]
#[expect(clippy::missing_panics_doc, reason = "assertions are the test")]
mod tests {
    use super::*;

    /// @relation(R2.6, scope=function)
    #[test]
    fn paired_runs_keep_water_and_contact_schedule_fixed() {
        let control = run(Navigation::Perfect).unwrap();
        let drifting = run(Navigation::LaunchOnly).unwrap();
        let corrected = run(Navigation::Hourly).unwrap();
        assert_eq!(
            drifting,
            run(Navigation::LaunchOnly).unwrap(),
            "deterministic replay"
        );
        assert_eq!(control.len(), 541, "record launch and ending sample");
        assert_paired(&control, &drifting);
        assert_paired(&control, &corrected);
        assert!(
            drifting
                .last()
                .unwrap()
                .samples
                .iter()
                .all(|p| p.truth.distance(p.reported) > 500.0),
            "current accumulates position error"
        );
        assert!(
            control
                .iter()
                .flat_map(|t| &t.samples)
                .all(|p| p.truth == p.reported),
            "perfect-position control does not drift"
        );
    }

    /// Check the position and concentration stay independent of navigation.
    fn assert_paired(control: &[Tick], experiment: &[Tick]) {
        assert_eq!(control.len(), experiment.len(), "same sample count");
        for (a, b) in control.iter().zip(experiment) {
            assert_eq!(
                (a.seconds, a.center, a.sender),
                (b.seconds, b.center, b.sender),
                "same scenario"
            );
            for (p, q) in a.samples.iter().zip(&b.samples) {
                assert_eq!(
                    (p.truth, p.concentration.to_bits()),
                    (q.truth, q.concentration.to_bits()),
                    "same ocean sample"
                );
                assert!(
                    !b.fix || q.truth == q.reported,
                    "GPS correction happens before the sample"
                );
            }
        }
    }

    /// @relation(R2.7, scope=function)
    #[test]
    fn fix_corrects_new_tags_without_rewriting_old_observations() {
        let env = Environment::new(GRID.size);
        let mut g = Glider::new(0);
        g.truth = env.plume_center;
        g.reported = env.plume_center + Vec2::new(400.0, 0.0);
        let _old_reading = g.sample(&env, Stamp(1));
        let old_key = shoal_protocol::ObsKey {
            origin: 0,
            stamp: Stamp(1),
        };
        let old = *g.node.picture().observations().get(&old_key).unwrap();
        assert_eq!(
            old.x,
            GRID.cell(g.reported.x),
            "position on the wire is the navigation estimate"
        );
        assert_ne!(
            old.x,
            GRID.cell(g.truth.x),
            "true sample location is not used as the tag"
        );
        g.move_and_fix(&env, 0, true);
        let _fresh_reading = g.sample(&env, Stamp(2));
        let latest = g
            .node
            .picture()
            .observations()
            .get(&shoal_protocol::ObsKey {
                origin: 0,
                stamp: Stamp(2),
            })
            .unwrap();
        assert_eq!(
            latest.x,
            GRID.cell(g.truth.x),
            "new samples use the fresh fix"
        );
        assert_eq!(
            g.node.picture().observations().get(&old_key),
            Some(&old),
            "past observations keep their tags"
        );
    }
}
