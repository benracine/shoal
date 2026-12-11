//! What a run adds up to, and a digest that proves it is reproducible.

use shoal_vehicle::{Mode, Role};

use crate::run::{Outcome, Run, Tick, VehicleSample};

/// The numbers one run contributes to the strategy comparison.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    /// Median picture error over every vehicle and tick, meters.
    pub median_error_m: f32,
    /// 95th-percentile picture error, meters.
    pub p95_error_m: f32,
    /// Median of each vehicle's mean status age, seconds.
    pub median_status_age_s: f32,
    /// Fraction of tracker-ticks spent inside the plume.
    pub tracking_fraction: f32,
    /// Bytes broadcast.
    pub bytes_sent: u64,
    /// Receptions per outcome, in [`Outcome::ALL`] order.
    pub outcomes: [u64; 4],
}

/// Estimate coverage and location error without a default-position substitution.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EstimateCoverage {
    /// Fraction of glider samples with an available estimate.
    pub fraction: f32,
    /// Median plume error among available estimates, meters.
    pub median_m: Option<f32>,
    /// 90th-percentile error among available estimates, meters.
    pub p90_m: Option<f32>,
}

impl Run {
    /// Sums up the run.
    #[must_use]
    pub fn summary(&self) -> Summary {
        let samples = self.ticks.iter().flat_map(|t| &t.vehicles);
        let mut errors: Vec<f32> = samples.clone().map(|v| v.error_m).collect();
        let mut ages: Vec<f32> = samples
            .clone()
            .map(VehicleSample::mean_status_age_s)
            .collect();
        let trackers = samples.clone().filter(|v| v.role == Role::Tracker);
        let tracking = trackers
            .clone()
            .filter(|v| v.mode == Mode::Tracking)
            .count();
        let tracker_ticks = trackers.count();
        let mut outcomes = [0_u64; 4];
        for t in &self.transmissions {
            let slot = Outcome::ALL.iter().position(|&o| o == t.outcome);
            if let Some(n) = slot.and_then(|i| outcomes.get_mut(i)) {
                *n = n.saturating_add(1);
            }
        }
        let bytes_sent = self
            .transmissions
            .iter()
            .filter(|t| t.to == first_receiver(t.from))
            .map(|t| u64::from(t.bytes))
            .sum();
        Summary {
            median_error_m: quantile(&mut errors, 0.5),
            p95_error_m: quantile(&mut errors, 0.95),
            median_status_age_s: quantile(&mut ages, 0.5),
            tracking_fraction: fraction(tracking, tracker_ticks),
            bytes_sent,
            outcomes,
        }
    }

    /// Separately score coverage and error without the default position.
    #[must_use]
    pub fn estimate_coverage(&self) -> EstimateCoverage {
        let samples = self.ticks.iter().flat_map(|t| &t.vehicles);
        let total = samples.clone().count();
        let mut errors: Vec<f32> = samples
            .filter(|sample| sample.estimate.is_some())
            .map(|sample| sample.error_m)
            .collect();
        let available = errors.len();
        EstimateCoverage {
            fraction: fraction(available, total),
            median_m: (available > 0).then(|| quantile(&mut errors, 0.5)),
            p90_m: (available > 0).then(|| quantile(&mut errors, 0.9)),
        }
    }

    /// FNV-1a over every recorded number, bit for bit. Two runs with the
    /// same digest recorded the same event log.
    #[must_use]
    pub fn digest(&self) -> u64 {
        let mut h = Fnv::default();
        for t in &self.transmissions {
            h.u64(t.sent_ms);
            h.u64(t.arrival_ms);
            h.bytes(&[t.from, t.to, t.bytes, t.obs, t.new_obs]);
            h.bytes(t.outcome.name().as_bytes());
        }
        for tick in &self.ticks {
            hash_tick(&mut h, tick);
        }
        h.0
    }
}

/// Mixes one tick into `h`.
fn hash_tick(h: &mut Fnv, tick: &Tick) {
    h.u64(tick.time_ms);
    h.f32(tick.plume_center.x);
    h.f32(tick.plume_center.y);
    for sample in &tick.vehicles {
        hash_sample(h, sample);
    }
}

/// Mixes one vehicle sample into `h`.
fn hash_sample(h: &mut Fnv, sample: &VehicleSample) {
    h.f32(sample.position.x);
    h.f32(sample.position.y);
    h.f32(sample.error_m);
    h.u64(u64::from(sample.obs_held));
    for belief in &sample.beliefs {
        h.u64(u64::from(belief.age_s));
    }
}

/// Every frame goes to all peers; count its bytes once, at its first
/// receiver.
const fn first_receiver(from: u8) -> u8 {
    if from == 0 { 1 } else { 0 }
}

/// The `q` quantile by nearest rank; sorts `values`. Zero if empty.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the rank is clamped to the slice, which is far below 2^24 long"
)]
fn quantile(values: &mut [f32], q: f32) -> f32 {
    values.sort_unstable_by(f32::total_cmp);
    let last = values.len().saturating_sub(1);
    let rank = (q.clamp(0.0, 1.0) * last as f32).round() as usize;
    values.get(rank.min(last)).copied().unwrap_or_default()
}

/// `num / den`, or zero if `den` is zero.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "counts stay far below 2^24, where f32 is exact"
)]
fn fraction(num: usize, den: usize) -> f32 {
    if den == 0 {
        return 0.0;
    }
    num as f32 / den as f32
}

/// 64-bit FNV-1a: tiny, fixed, and stable across Rust versions, unlike
/// `std`'s hasher.
#[derive(Debug)]
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }
}

impl Fnv {
    /// Mixes in raw bytes.
    fn bytes(&mut self, data: &[u8]) {
        for &b in data {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
    }

    /// Mixes in a `u64`.
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    /// Mixes in an `f32`'s exact bits.
    fn f32(&mut self, v: f32) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::quantile;
    use crate::run::{Config, run};
    use shoal_protocol::Strategy;

    fn short(seed: u64) -> Config {
        Config {
            duration_s: 3_600,
            ..Config::new(seed, Strategy::ValuePerByte, 0.3)
        }
    }

    /// Digest of `short(42)`, recorded on macOS. CI recomputes it on Linux,
    /// so a platform-dependent result fails the build.
    const GOLDEN: u64 = 0x6b08_b91a_2fa6_7cf9;

    /// @relation(R3.1, scope=function)
    #[test]
    fn same_seed_same_event_log_on_every_platform() {
        let a = run(&short(42)).digest();
        assert_eq!(a, run(&short(42)).digest(), "same seed, same log");
        assert_ne!(a, run(&short(43)).digest(), "different seed, different log");
        assert_eq!(
            a, GOLDEN,
            "digest drifted from the recorded value: {a:#018x}"
        );
    }

    #[test]
    fn quantiles_by_nearest_rank() {
        let mut v = [5.0_f32, 1.0, 3.0, 2.0, 4.0];
        assert!((quantile(&mut v, 0.5) - 3.0).abs() < f32::EPSILON, "median");
        assert!((quantile(&mut v, 1.0) - 5.0).abs() < f32::EPSILON, "max");
        assert!(quantile(&mut [], 0.5).abs() < f32::EPSILON, "empty is zero");
    }

    #[test]
    fn unavailable_estimates_do_not_improve_the_available_only_score() {
        let mut record = run(&short(1));
        for sample in record.ticks.iter_mut().flat_map(|t| &mut t.vehicles) {
            sample.estimate = None;
            sample.error_m = 500.0;
        }
        let absent = record.estimate_coverage();
        assert_eq!(absent.median_m, None, "all unavailable has no median");
        assert!(
            absent.fraction.abs() < f32::EPSILON,
            "no sample is available"
        );
        let one = record
            .ticks
            .first_mut()
            .and_then(|tick| tick.vehicles.first_mut())
            .expect("short run has at least one sample");
        one.estimate = Some(shoal_environment::Vec2::new(0.0, 0.0));
        one.error_m = 2_000.0;
        let coverage = record.estimate_coverage();
        assert!(
            coverage.fraction > 0.0 && coverage.fraction < 1.0,
            "partly available"
        );
        assert_eq!(
            coverage.median_m.map(f32::to_bits),
            Some(2_000.0_f32.to_bits()),
            "only the available estimate is scored"
        );
        assert_eq!(
            coverage.p90_m.map(f32::to_bits),
            Some(2_000.0_f32.to_bits()),
            "only the available estimate is scored"
        );
        assert!(
            (record.summary().median_error_m - 500.0).abs() < f32::EPSILON,
            "the old score still includes fallback"
        );
    }

    #[test]
    fn summary_counts_one_frame_per_slot() {
        let r = run(&short(1));
        let s = r.summary();
        assert!(
            s.bytes_sent >= 360 * 8,
            "every slot sends at least a header and status"
        );
        let total: u64 = s.outcomes.iter().sum();
        assert_eq!(
            total,
            u64::try_from(r.transmissions.len()).expect("fits"),
            "every reception counted"
        );
        assert!(s.median_error_m <= s.p95_error_m, "median at most p95");
    }
}
