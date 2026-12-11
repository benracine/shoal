//! Compare persistent passive tracer with an abrupt plume reset.

#[expect(
    clippy::redundant_pub_crate,
    reason = "output helpers are visible only to the binary"
)]
mod output;

#[expect(
    clippy::redundant_pub_crate,
    reason = "track output is visible only to the binary"
)]
mod tracks;

use core::error::Error;
use core::f32::consts::TAU;
use core::ops::{Add, AddAssign};
use std::path::Path;

use shoal_environment::{Environment, Vec2};
use uom::si::area::square_meter;
use uom::si::diffusion_coefficient::square_meter_per_second;
use uom::si::f32::{Area, ArealMassDensity, DiffusionCoefficient, Mass, Time};
use uom::si::mass::kilogram;
use uom::si::ratio::ratio;
use uom::si::time::second;

/// Time between releases and updates (seconds).
const STEP_S: u16 = 60;
/// Time at which the source moves east (seconds).
const SWITCH_S: u16 = 1_800;
/// End of replay (seconds).
const END_S: u16 = 5_400;
/// Old injection location, meters east and north in the model domain.
const WEST: Vec2 = Vec2::new(6_000.0, 4_900.0);
/// New injection location, meters east and north.
const EAST: Vec2 = Vec2::new(6_750.0, 4_900.0);
/// Fixed probe between the source locations.
const MIDDLE: Vec2 = Vec2::new(6_375.0, 4_900.0);
/// Isotropic horizontal diffusivity (square meters per second).
const DIFFUSIVITY: f32 = 5.0;
/// Width squared of an initial puff (square meters).
const INITIAL_VARIANCE: f32 = 150.0 * 150.0;
/// Mass per release (kilograms), equivalent to 0.1 kg/s averaged over the release interval.
const MASS_PER_RELEASE: f32 = 6.0;

/// Which injection location produced a puff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// Before the switch.
    West,
    /// After the switch.
    East,
}

impl Source {
    /// Active source at a sample time.
    const fn at(seconds: u16) -> Self {
        if seconds < SWITCH_S {
            Self::West
        } else {
            Self::East
        }
    }

    /// The source is stationary in each phase.
    const fn location(self) -> Vec2 {
        match self {
            Self::West => WEST,
            Self::East => EAST,
        }
    }
}

/// A mass-normalized circular Gaussian in the horizontal plane.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Puff {
    /// The origin stays fixed as metadata, even when the material moves.
    source: Source,
    /// Center, meters east and north.
    center: Vec2,
    /// Variance along each axis, square meters.
    variance: Area,
    /// Tracer mass, kilograms.
    mass: Mass,
}

impl Puff {
    /// Release one new puff.
    fn release(source: Source) -> Self {
        Self {
            source,
            center: source.location(),
            variance: Area::new::<square_meter>(INITIAL_VARIANCE),
            mass: Mass::new::<kilogram>(MASS_PER_RELEASE),
        }
    }

    /// Move with the current and spread without changing mass.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "variance update multiplies finite f32 SI quantities"
    )]
    fn advance(&mut self, ocean: &Environment, dt: Time) {
        // Midpoint sample of the steady current for the center trajectory.
        let elapsed_s = dt.get::<second>();
        let mid = self.center + ocean.current(self.center).scale(elapsed_s * 0.5);
        self.center = self.center + ocean.current(mid).scale(elapsed_s);
        let diffusivity = DiffusionCoefficient::new::<square_meter_per_second>(DIFFUSIVITY);
        self.variance = (2.0 * diffusivity).mul_add(dt, self.variance);
    }

    /// Areal concentration at a point, kilograms per square meter.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "finite f32 quantities and positive variance floor"
    )]
    fn density(self, point: Vec2) -> ArealMassDensity {
        let offset = point - self.center;
        let squared = offset.x.mul_add(offset.x, offset.y * offset.y);
        let exponent = -Area::new::<square_meter>(squared) / (2.0 * self.variance);
        self.mass / (TAU * self.variance) * libm::expf(exponent.get::<ratio>())
    }
}

/// Contributions from the two sources. Units follow the quantity being summed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Split<Q> {
    /// Contribution from puffs released at the first source.
    west: Q,
    /// Contribution from puffs released at the second source.
    east: Q,
}

impl<Q: Copy> Split<Q> {
    /// Accumulate one contribution.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "used only for sums of floating-point tracer quantities"
    )]
    fn add(&mut self, source: Source, value: Q)
    where
        Q: AddAssign,
    {
        match source {
            Source::West => self.west += value,
            Source::East => self.east += value,
        }
    }

    /// All material in the history-preserving run.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "used only for sums of floating-point tracer quantities"
    )]
    fn total(self) -> Q
    where
        Q: Add<Output = Q>,
    {
        self.west + self.east
    }

    /// Convert both source totals at one reporting boundary.
    fn map<R>(self, convert: impl Fn(Q) -> R) -> Split<R> {
        Split {
            west: convert(self.west),
            east: convert(self.east),
        }
    }

    /// The only difference in the reset control is removal of pre-switch puffs.
    const fn reset(self, active: Source) -> Q {
        match active {
            Source::West => self.west,
            Source::East => self.east,
        }
    }
}

/// Shared plume history at one release time.
#[derive(Debug, PartialEq)]
struct Tick {
    /// Seconds from the first release.
    seconds: u16,
    /// Source now releasing tracer.
    active: Source,
    /// All puffs, including those no longer being replenished.
    puffs: Vec<Puff>,
}

impl Tick {
    /// Total mass from each source (kilograms).
    fn mass(&self) -> Split<Mass> {
        self.sum(|p| p.mass)
    }

    /// Areal concentration from each source (kilograms per square meter).
    fn concentration(&self, point: Vec2) -> Split<ArealMassDensity> {
        self.sum(|p| p.density(point))
    }

    /// Fold one quantity for each puff into the source totals.
    fn sum<Q: AddAssign + Copy + Default>(&self, contribution: impl Fn(Puff) -> Q) -> Split<Q> {
        let mut split = Split::default();
        for &p in &self.puffs {
            split.add(p.source, contribution(p));
        }
        split
    }
}

/// Advance only material that was already in the water.
fn advance(puffs: &mut [Puff], ocean: &Environment) {
    for puff in puffs {
        puff.advance(ocean, Time::new::<second>(f32::from(STEP_S)));
    }
}

/// Append one new emission without changing previously released material.
fn inject(puffs: &mut Vec<Puff>, seconds: u16) {
    puffs.push(Puff::release(Source::at(seconds)));
}

/// Build one deterministic trace; the reset projection shares every new puff.
fn run() -> Vec<Tick> {
    let ocean = Environment::new(10_000.0);
    let mut puffs = Vec::new();
    let mut ticks = Vec::new();
    for seconds in (0..=END_S).step_by(usize::from(STEP_S)) {
        advance(&mut puffs, &ocean);
        inject(&mut puffs, seconds);
        ticks.push(Tick {
            seconds,
            active: Source::at(seconds),
            puffs: puffs.clone(),
        });
    }
    ticks
}

/// Generate CSV and Rerun outputs beside, not in place of, the reference run.
///
/// # Errors
/// Returns an error if the experiment outputs cannot be written.
fn main() -> Result<(), Box<dyn Error>> {
    let folder = Path::new("output/passive-plume");
    std::fs::create_dir_all(folder)?;
    let ticks = run();
    if std::env::args().nth(1).as_deref() == Some("--tracks-only") {
        tracks::csv(&ticks, &folder.join("track-samples.csv"))?;
        return Ok(());
    }
    output::csv(&ticks, &folder.join("probes.csv"))?;
    output::record(&ticks, &folder.join("passive-plume.rrd"))?;
    Ok(())
}

#[cfg(test)]
#[expect(clippy::missing_panics_doc, reason = "assertions are the test")]
mod tests {
    use super::*;

    /// @relation(R5.1, scope=function)
    #[test]
    fn switching_the_source_only_appends_new_material() {
        let ocean = Environment::new(10_000.0);
        let mut puffs = vec![Puff::release(Source::West)];
        advance(&mut puffs, &ocean);
        let old = puffs[0];
        inject(&mut puffs, SWITCH_S);
        assert_eq!(
            puffs[0], old,
            "no parameter of the old puff changed at the switch"
        );
        assert_eq!(
            puffs[1],
            Puff::release(Source::East),
            "the new puff is emitted at the new source"
        );
    }

    /// @relation(R5.2, scope=function)
    #[test]
    fn an_old_puff_keeps_moving_and_spreading_without_losing_mass() {
        let ocean = Environment::new(10_000.0);
        let initial = Puff::release(Source::West);
        let mut puff = initial;
        advance(core::slice::from_mut(&mut puff), &ocean);
        assert!(
            puff.center.distance(initial.center) > 1.0,
            "the old material keeps moving"
        );
        assert!(
            ((puff.variance - initial.variance).get::<square_meter>() - 600.0).abs() < 0.01,
            "one minute increases variance by 600 square meters"
        );
        assert!(
            puff.density(puff.center) < initial.density(initial.center),
            "same mass over more area lowers the peak"
        );
        assert_eq!(
            puff.mass.get::<kilogram>().to_bits(),
            initial.mass.get::<kilogram>().to_bits(),
            "transport and diffusion do not remove mass"
        );
        let n = 48_i16;
        let cell = libm::sqrtf(puff.variance.get::<square_meter>()) * 0.125;
        let mass = (-n..=n)
            .flat_map(|y| (-n..=n).map(move |x| (x, y)))
            .map(|(x, y)| {
                let point = puff.center + Vec2::new(f32::from(x) * cell, f32::from(y) * cell);
                (puff.density(point) * Area::new::<square_meter>(cell * cell)).get::<kilogram>()
            })
            .sum::<f32>();
        assert!(
            (mass - initial.mass.get::<kilogram>()).abs() < 0.01,
            "integrated density recovers injected mass"
        );
    }

    #[test]
    fn reset_projection_only_drops_old_material() {
        let ticks = run();
        assert_eq!(ticks, run(), "all plume states repeat exactly");
        let before = ticks.iter().find(|t| t.seconds == 1_740).unwrap();
        let after = ticks.iter().find(|t| t.seconds == SWITCH_S).unwrap();
        assert!(
            (before.mass().total() - after.mass().west)
                .get::<kilogram>()
                .abs()
                < 0.01,
            "no old mass disappears at the switch"
        );
        assert!(
            (after.mass().reset(after.active).get::<kilogram>() - MASS_PER_RELEASE).abs() < 0.01,
            "the reset keeps only mass from the new source"
        );
        let both = after.concentration(MIDDLE).map(output::mg_per_m2);
        assert!(
            both.west > 0.0 && both.east > 0.0,
            "both releases are measurable at the same point in the model"
        );
        assert_eq!(
            both.reset(after.active).to_bits(),
            both.east.to_bits(),
            "the new concentration is unchanged by resetting old material"
        );
    }
}
