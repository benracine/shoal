//! Inputs and reproducible summaries for the Scenario Lab API.

use serde::{Deserialize, Serialize};
use shoal_protocol::Strategy;
use shoal_sim::{Config, Outcome, Summary, run};

/// Maximum Cartesian grid size.
const MAX_CASES: usize = 48;
/// Maximum elapsed simulation hours summed across the grid.
const MAX_SIM_HOURS: usize = 144;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
/// Available civilian ocean-science scenarios.
pub(super) enum Preset {
    /// One simulated hour.
    Quick,
    /// The twelve-hour reference run.
    Reference,
}

impl Preset {
    /// Hours charged to the batch budget.
    const fn hours(self) -> usize {
        match self {
            Self::Quick => 1,
            Self::Reference => 12,
        }
    }

    /// Constructs an engine configuration for one case.
    fn config(self, case: Case) -> Config {
        let mut config = Config::new(
            u64::from(case.seed),
            case.strategy.simulator(),
            f32::from(case.loss_percent) / 100.0,
        );
        if matches!(self, Self::Quick) {
            config.duration_s = 3_600;
        }
        config
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
/// Protocol packing strategies exposed on the wire.
pub(super) enum Packing {
    /// Rotate through available observations.
    RoundRobin,
    /// Prioritize the newest observations.
    FreshestFirst,
    /// Prioritize observations by estimated value per byte.
    ValuePerByte,
}

impl Packing {
    /// Translates the wire enum into the simulator enum.
    const fn simulator(self) -> Strategy {
        match self {
            Self::RoundRobin => Strategy::RoundRobin,
            Self::FreshestFirst => Strategy::FreshestFirst,
            Self::ValuePerByte => Strategy::ValuePerByte,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// One requested grid of simulation cases.
pub(super) struct Request {
    /// Scenario to run.
    pub(super) preset: Preset,
    /// Independent random seeds.
    pub(super) seeds: Vec<u32>,
    /// Packet-drop probability as an integer percentage.
    pub(super) loss_percent: Vec<u8>,
    /// Observation packing policies.
    pub(super) strategies: Vec<Packing>,
}

impl Request {
    /// Sorts and validates grid axes and work budget.
    ///
    /// # Errors
    /// Returns a message when an axis or the total work is invalid.
    pub(super) fn validated(mut self) -> Result<Self, &'static str> {
        distinct(&mut self.seeds, 12, "Enter 1 to 12 distinct seeds.")?;
        distinct(
            &mut self.loss_percent,
            6,
            "Enter 1 to 6 distinct loss percentages.",
        )?;
        distinct(
            &mut self.strategies,
            3,
            "Choose 1 to 3 distinct strategies.",
        )?;
        if self.loss_percent.last().is_some_and(|loss| *loss > 100) {
            return Err("Loss percentages must be integers from 0 to 100.");
        }
        let cases = self
            .seeds
            .len()
            .saturating_mul(self.loss_percent.len())
            .saturating_mul(self.strategies.len());
        if cases > MAX_CASES || cases.saturating_mul(self.preset.hours()) > MAX_SIM_HOURS {
            return Err("A batch can use at most 48 runs and 144 simulated hours.");
        }
        Ok(self)
    }

    /// Executes a validated grid without retaining the event logs.
    pub(super) fn compute(&self, keep_going: impl Fn() -> bool) -> Option<Batch> {
        let rows = self
            .seeds
            .iter()
            .flat_map(|&seed| self.for_seed(seed))
            .map(|case| {
                keep_going().then(|| {
                    let simulated = run(&self.preset.config(case));
                    Row::new(case, simulated.summary(), simulated.digest())
                })
            })
            .collect::<Option<_>>()?;
        let template = self.preset.config(Case {
            seed: 0,
            strategy: Packing::RoundRobin,
            loss_percent: 0,
        });
        Some(Batch {
            preset: self.preset,
            duration_s: template.duration_s,
            vehicles: template.vehicles,
            trackers: template.trackers,
            domain_m: template.domain_m,
            speed_m_s: template.speed,
            acoustic_range_m: template.channel.range_m,
            corruption_probability: template.channel.corrupt,
            rows,
        })
    }
    /// Evaluates each loss and strategy combination for this seed.
    fn for_seed(&self, seed: u32) -> impl Iterator<Item = Case> + '_ {
        self.loss_percent.iter().flat_map(move |&loss_percent| {
            self.strategies.iter().map(move |&strategy| Case {
                seed,
                strategy,
                loss_percent,
            })
        })
    }
}

/// Sorts an axis and rejects an invalid length or repeated entry.
///
/// # Errors
/// Returns the given message if the axis violates either rule.
fn distinct<T: Ord>(
    values: &mut [T],
    max: usize,
    message: &'static str,
) -> Result<(), &'static str> {
    if values.is_empty() || values.len() > max {
        return Err(message);
    }
    values.sort_unstable();
    if values
        .windows(2)
        .any(|pair| matches!(pair, [a, b] if a == b))
    {
        return Err(message);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// One point in the input grid.
struct Case {
    /// Engine random seed.
    seed: u32,
    /// Acoustic packet packing strategy.
    strategy: Packing,
    /// Additional random packet loss, in percent.
    loss_percent: u8,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
/// Selects one reproducible case for a Rerun recording.
pub(super) struct RecordingRequest {
    /// Scenario identity.
    preset: Preset,
    /// Engine random seed.
    seed: u32,
    /// Acoustic packet packing strategy.
    strategy: Packing,
    /// Additional random packet loss, in percent.
    loss_percent: u8,
}

impl RecordingRequest {
    /// Builds the configuration for the selected recording.
    ///
    /// # Errors
    /// Rejects percentages outside 0–100.
    pub(super) fn config(self) -> Result<Config, &'static str> {
        if self.loss_percent > 100 {
            return Err("Loss percentage must be an integer from 0 to 100.");
        }
        Ok(self.preset.config(Case {
            seed: self.seed,
            strategy: self.strategy,
            loss_percent: self.loss_percent,
        }))
    }
}

#[derive(Clone, Debug, Serialize)]
/// Resolved scenario configuration and result rows.
pub(super) struct Batch {
    /// Scenario identity.
    preset: Preset,
    /// Run length in seconds.
    duration_s: u32,
    /// Number of simulated gliders.
    vehicles: u8,
    /// Number of target trackers.
    trackers: u8,
    /// Side length of the simulation domain, in meters.
    domain_m: f32,
    /// Glider speed in meters per second.
    speed_m_s: f32,
    /// Maximum acoustic range in meters.
    acoustic_range_m: f32,
    /// Probability of corrupting a packet.
    corruption_probability: f32,
    /// Output in canonical seed, loss, and strategy order.
    rows: Vec<Row>,
}

#[derive(Clone, Debug, Serialize)]
/// Outcome and provenance for one simulated case.
struct Row {
    #[serde(flatten)]
    /// Input that produced this row.
    case: Case,
    /// Hexadecimal event-log digest.
    digest: String,
    /// Median plume-center error, in meters.
    median_error_m: f32,
    /// 95th percentile plume-center error, in meters.
    p95_error_m: f32,
    /// Median age of status information in seconds.
    median_status_age_s: f32,
    /// Fraction of tracker-ticks spent inside the plume.
    tracking_fraction: f32,
    /// Total link bytes sent.
    bytes_sent: u64,
    /// Counts grouped by reception outcome.
    receptions: Vec<ReceptionCount>,
}

impl Row {
    /// Copies the engine summary into the HTTP schema.
    fn new(case: Case, s: Summary, digest: u64) -> Self {
        Self {
            case,
            digest: format!("{digest:016x}"),
            median_error_m: s.median_error_m,
            p95_error_m: s.p95_error_m,
            median_status_age_s: s.median_status_age_s,
            tracking_fraction: s.tracking_fraction,
            bytes_sent: s.bytes_sent,
            receptions: Outcome::ALL
                .into_iter()
                .zip(s.outcomes)
                .map(|(o, count)| ReceptionCount {
                    outcome: o.name(),
                    count,
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
/// Number of receptions for one outcome.
struct ReceptionCount {
    /// Name of the reception outcome.
    outcome: &'static str,
    /// Count for this outcome.
    count: u64,
}

#[cfg(test)]
mod tests {
    use super::{Packing, Preset, Request};

    const OVER_BUDGET: &str = "A batch can use at most 48 runs and 144 simulated hours.";

    fn batch(preset: Preset, seeds: u32, loss_percentages: u8) -> Request {
        Request {
            preset,
            seeds: (0..seeds).collect(),
            loss_percent: (0..loss_percentages).collect(),
            strategies: vec![Packing::RoundRobin],
        }
    }

    // The fixture uses a grid of seeds and loss percentages, not a raw run count.
    // The decision is A || B, where A is runs > 48 and B is hours > 144.
    // (false, false) accepts 48 one-hour runs.
    // (true, false) rejects 50 one-hour runs. Only A changes; Rust skips B.
    /// Checks that the run-count limit can reject a batch on its own.
    ///
    /// # Panics
    ///
    /// Panics if either boundary case returns an unexpected validation result.
    /// @relation(R6.2, scope=function)
    #[test]
    fn batch_budget_mcdc_run_limit_independently_rejects() {
        assert_eq!(batch(Preset::Quick, 12, 4).validated().err(), None);
        assert_eq!(
            batch(Preset::Quick, 10, 5).validated().err(),
            Some(OVER_BUDGET)
        );
    }

    // (false, false) accepts 12 twelve-hour runs (144 hours).
    // (false, true) rejects 14 twelve-hour runs (168 hours). Only B changes.
    /// Checks that the simulated-time limit can reject a batch on its own.
    ///
    /// # Panics
    ///
    /// Panics if either boundary case returns an unexpected validation result.
    /// @relation(R6.2, scope=function)
    #[test]
    fn batch_budget_mcdc_hour_limit_independently_rejects() {
        assert_eq!(batch(Preset::Reference, 12, 1).validated().err(), None);
        assert_eq!(
            batch(Preset::Reference, 7, 2).validated().err(),
            Some(OVER_BUDGET)
        );
    }
}
