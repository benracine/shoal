//! Synthetic ocean: one steady eddy current and a drifting Gaussian plume.
//!
//! Positions are in meters within a square domain `[0, size)`. Transcendental
//! functions come from `libm`, not the platform C library, so results are
//! bit-identical on every platform.

/// A 2D vector in meters (positions) or meters per second (velocities).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// East component.
    pub x: f32,
    /// North component.
    pub y: f32,
}

impl Vec2 {
    /// Creates a vector from its components.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Euclidean length.
    #[must_use]
    pub fn length(self) -> f32 {
        libm::hypotf(self.x, self.y)
    }

    /// Euclidean distance to `other`.
    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        libm::hypotf(self.x - other.x, self.y - other.y)
    }

    /// Multiplies both components by `k`.
    #[must_use]
    pub fn scale(self, k: f32) -> Self {
        Self::new(self.x * k, self.y * k)
    }

    /// Unit vector, or zero if the length is zero.
    #[must_use]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 0.0 {
            self.scale(1.0 / len)
        } else {
            Self::default()
        }
    }
}

impl core::ops::Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl core::ops::Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// The ocean state: a steady eddy current and a plume advected by it.
#[derive(Clone, Debug)]
pub struct Environment {
    /// Side length of the square domain, meters.
    pub size: f32,
    /// Eddy center, meters.
    pub eddy_center: Vec2,
    /// Peak tangential current speed, m/s.
    pub eddy_speed: f32,
    /// Radius at which the eddy current peaks, meters.
    pub eddy_radius: f32,
    /// Plume center, meters. Advected by the current.
    pub plume_center: Vec2,
    /// Plume standard deviation, meters. Grows as the plume spreads.
    pub plume_sigma: f32,
    /// Plume spreading rate, meters of sigma per second.
    pub plume_spread: f32,
    /// Elapsed simulation time, seconds.
    pub time: f32,
}

impl Environment {
    /// Default scenario for a square domain of side `size` meters.
    #[must_use]
    pub fn new(size: f32) -> Self {
        Self {
            size,
            eddy_center: Vec2::new(size * 0.5, size * 0.5),
            eddy_speed: 0.2,
            eddy_radius: size * 0.3,
            plume_center: Vec2::new(size * 0.7, size * 0.5),
            plume_sigma: size * 0.04,
            plume_spread: 0.01,
            time: 0.0,
        }
    }

    /// Counter-clockwise eddy (Rankine-like): speed rises linearly to
    /// `eddy_speed` at `eddy_radius`, then decays as 1/r.
    #[must_use]
    pub fn current(&self, p: Vec2) -> Vec2 {
        let d = p - self.eddy_center;
        let r = d.length();
        if r <= 0.0 {
            return Vec2::default();
        }
        let speed = if r < self.eddy_radius {
            self.eddy_speed * r / self.eddy_radius
        } else {
            self.eddy_speed * self.eddy_radius / r
        };
        Vec2::new(-d.y, d.x).scale(speed / r)
    }

    /// Plume concentration in `[0, 1]`.
    #[must_use]
    pub fn concentration(&self, p: Vec2) -> f32 {
        let d = p - self.plume_center;
        let s2 = self.plume_sigma * self.plume_sigma;
        #[expect(
            clippy::suboptimal_flops,
            reason = "fused multiply-add would change rounding and the recorded results"
        )]
        let r2 = d.x * d.x + d.y * d.y;
        libm::expf(-r2 / (2.0 * s2))
    }

    /// Advects the plume by the current and spreads it over `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let drift = self.current(self.plume_center).scale(dt);
        self.plume_center = self.plume_center + drift;
        #[expect(
            clippy::suboptimal_flops,
            reason = "fused multiply-add would change rounding and the recorded results"
        )]
        {
            self.plume_sigma += self.plume_spread * dt;
        }
        self.time += dt;
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Environment, Vec2};

    const SIZE: f32 = 10_000.0;
    const TOL: f32 = 1e-6;

    #[test]
    fn current_is_zero_at_eddy_center() {
        let env = Environment::new(SIZE);
        assert_eq!(
            env.current(env.eddy_center),
            Vec2::default(),
            "no current at the eddy center"
        );
    }

    #[test]
    fn current_is_tangential() {
        let env = Environment::new(SIZE);
        for p in [
            Vec2::new(1_000.0, 2_000.0),
            Vec2::new(5_100.0, 5_000.0),
            Vec2::new(9_000.0, 9_500.0),
        ] {
            let radial = p - env.eddy_center;
            let v = env.current(p);
            let dot = radial.x.mul_add(v.x, radial.y * v.y);
            assert!(
                dot.abs() <= TOL * radial.length(),
                "current at {p:?} is not tangential"
            );
        }
    }

    #[test]
    fn current_peaks_at_eddy_radius() {
        let env = Environment::new(SIZE);
        let at = |r: f32| env.current(env.eddy_center + Vec2::new(r, 0.0)).length();
        let peak = at(env.eddy_radius);
        assert!(
            (peak - env.eddy_speed).abs() <= TOL,
            "peak speed is eddy_speed"
        );
        assert!(at(env.eddy_radius * 0.5) < peak, "slower inside the radius");
        assert!(
            at(env.eddy_radius * 1.5) < peak,
            "slower outside the radius"
        );
    }

    #[test]
    fn concentration_peaks_at_plume_center() {
        let env = Environment::new(SIZE);
        let peak = env.concentration(env.plume_center);
        assert!(
            (peak - 1.0).abs() <= TOL,
            "concentration is 1 at the center"
        );
        let off = env.plume_center + Vec2::new(env.plume_sigma, 0.0);
        assert!(env.concentration(off) < peak, "concentration falls off");
    }

    #[test]
    fn concentration_is_in_unit_interval() {
        let env = Environment::new(SIZE);
        for i in 0_u16..=20 {
            for j in 0_u16..=20 {
                let p = Vec2::new(f32::from(i) * 500.0, f32::from(j) * 500.0);
                let c = env.concentration(p);
                assert!((0.0..=1.0).contains(&c), "concentration {c} at {p:?}");
            }
        }
    }

    #[test]
    fn step_spreads_plume_and_advances_time() {
        let mut env = Environment::new(SIZE);
        let sigma = env.plume_sigma;
        env.step(60.0);
        assert!(env.plume_sigma > sigma, "plume spreads");
        assert!((env.time - 60.0).abs() <= TOL, "time advances by dt");
    }
}
