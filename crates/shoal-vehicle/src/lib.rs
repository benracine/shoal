//! Underwater glider model, carried by the current while it flies.
//!
//! Most of a fleet surveys: each surveyor holds its heading, reflecting off
//! the domain edges, and samples whatever water it crosses. A few trackers
//! chase the plume: a tracker heads for its own estimate of the plume, if it
//! has one, and climbs the concentration gradient once it detects it. A
//! tracker's estimate is only as good as what its peers told it.

use shoal_environment::{Environment, Vec2};

/// A vehicle's job in the fleet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Holds its survey heading and samples whatever it crosses.
    Surveyor,
    /// Chases the plume.
    Tracker,
}

/// Behavior a vehicle is currently following.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A surveyor on its survey line.
    Surveying,
    /// Plume not detected and no estimate: travel along the search heading.
    Searching,
    /// Plume not detected: head for this vehicle's estimate of the plume.
    Converging,
    /// Plume detected: climb the concentration gradient.
    Tracking,
}

/// A vehicle's state.
#[derive(Clone, Debug)]
pub struct Vehicle {
    /// Stable identifier, unique within a fleet.
    pub id: u32,
    /// Its job.
    pub role: Role,
    /// Position in the domain, meters.
    pub position: Vec2,
    /// Through-water speed, m/s.
    pub speed: f32,
    /// Unit heading used while searching; reflects off domain edges.
    pub search_heading: Vec2,
    /// Concentration measured at the last step.
    pub reading: f32,
    /// Behavior chosen from the last reading.
    pub mode: Mode,
}

/// Finite-difference offset for gradient sensing, meters.
const SENSE_OFFSET: f32 = 25.0;
/// Sensor noise floor: below this the plume is undetectable.
pub const DETECTION_THRESHOLD: f32 = 1e-3;
/// Within this distance of its estimate, a vehicle searches instead, meters.
pub const ARRIVAL_RADIUS: f32 = 300.0;

impl Vehicle {
    /// Creates a searching tracker; `search_heading` is normalized.
    #[must_use]
    pub fn new(id: u32, position: Vec2, speed: f32, search_heading: Vec2) -> Self {
        Self {
            id,
            role: Role::Tracker,
            position,
            speed,
            search_heading: search_heading.normalized(),
            reading: 0.0,
            mode: Mode::Searching,
        }
    }

    /// The same vehicle as a surveyor.
    #[must_use]
    pub const fn surveyor(mut self) -> Self {
        self.role = Role::Surveyor;
        self.mode = Mode::Surveying;
        self
    }

    /// Central-difference concentration gradient (unscaled) at the vehicle.
    fn gradient(&self, env: &Environment) -> Vec2 {
        let p = self.position;
        let ex = Vec2::new(SENSE_OFFSET, 0.0);
        let ey = Vec2::new(0.0, SENSE_OFFSET);
        let dx = env.concentration(p + ex) - env.concentration(p - ex);
        let dy = env.concentration(p + ey) - env.concentration(p - ey);
        Vec2::new(dx, dy)
    }

    /// The estimate, if there is one and it is not already here.
    fn far_goal(&self, goal: Option<Vec2>) -> Option<Vec2> {
        goal.filter(|g| g.distance(self.position) > ARRIVAL_RADIUS)
    }

    /// Unit through-water heading for the current mode, given this vehicle's
    /// estimate of the plume center.
    #[must_use]
    pub fn heading(&self, env: &Environment, goal: Option<Vec2>) -> Vec2 {
        match self.mode {
            Mode::Tracking => self.gradient(env).normalized(),
            Mode::Surveying => self.search_heading,
            Mode::Searching | Mode::Converging => self
                .far_goal(goal)
                .map_or(self.search_heading, |g| (g - self.position).normalized()),
        }
    }

    /// Moves the vehicle for `dt` seconds, keeps it inside the domain by
    /// reflecting the search heading, then takes a reading and picks a mode.
    pub fn step(&mut self, env: &Environment, dt: f32, goal: Option<Vec2>) {
        let velocity = self.heading(env, goal).scale(self.speed) + env.current(self.position);
        let mut next = self.position + velocity.scale(dt);

        if next.x < 0.0 || next.x > env.size {
            self.search_heading.x = -self.search_heading.x;
            next.x = next.x.clamp(0.0, env.size);
        }
        if next.y < 0.0 || next.y > env.size {
            self.search_heading.y = -self.search_heading.y;
            next.y = next.y.clamp(0.0, env.size);
        }

        self.position = next;
        self.reading = env.concentration(next);
        self.mode = if self.role == Role::Surveyor {
            Mode::Surveying
        } else if self.reading >= DETECTION_THRESHOLD {
            Mode::Tracking
        } else if self.far_goal(goal).is_some() {
            Mode::Converging
        } else {
            Mode::Searching
        };
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{ARRIVAL_RADIUS, DETECTION_THRESHOLD, Mode, Vehicle};
    use shoal_environment::{Environment, Vec2};

    const SIZE: f32 = 10_000.0;

    fn inside(env: &Environment, p: Vec2) -> bool {
        (0.0..=env.size).contains(&p.x) && (0.0..=env.size).contains(&p.y)
    }

    #[test]
    fn new_normalizes_heading_and_searches() {
        let v = Vehicle::new(0, Vec2::new(1.0, 1.0), 0.3, Vec2::new(3.0, 4.0));
        assert!(
            (v.search_heading.length() - 1.0).abs() <= 1e-6,
            "heading is a unit vector"
        );
        assert_eq!(v.mode, Mode::Searching, "vehicles start searching");
    }

    /// @relation(R4.2, scope=function)
    #[test]
    fn vehicles_stay_inside_domain() {
        let mut env = Environment::new(SIZE);
        let corners = [
            (Vec2::new(1.0, 1.0), Vec2::new(-1.0, -1.0)),
            (Vec2::new(SIZE - 1.0, 1.0), Vec2::new(1.0, -1.0)),
            (Vec2::new(1.0, SIZE - 1.0), Vec2::new(-1.0, 1.0)),
            (Vec2::new(SIZE - 1.0, SIZE - 1.0), Vec2::new(1.0, 1.0)),
        ];
        let mut vehicles: Vec<Vehicle> = (0_u32..)
            .zip(corners)
            .map(|(id, (p, h))| Vehicle::new(id, p, 5.0, h))
            .collect();
        for _ in 0_u32..2_000 {
            env.step(60.0);
            for v in &mut vehicles {
                v.step(&env, 60.0, None);
                assert!(inside(&env, v.position), "v{} left the domain", v.id);
            }
        }
    }

    #[test]
    fn converges_on_a_distant_estimate() {
        let env = Environment::new(SIZE);
        let mut v = Vehicle::new(0, Vec2::new(500.0, 500.0), 0.3, Vec2::new(1.0, 0.0));
        let goal = Vec2::new(500.0, 3_000.0);
        v.step(&env, 1.0, Some(goal));
        assert_eq!(v.mode, Mode::Converging, "a distant estimate pulls");
        let heading = v.heading(&env, Some(goal));
        assert!(
            heading.y > 0.99,
            "heads north to the estimate, got {heading:?}"
        );
        let near = Some(v.position + Vec2::new(ARRIVAL_RADIUS * 0.5, 0.0));
        v.step(&env, 1.0, near);
        assert_eq!(v.mode, Mode::Searching, "searches once it arrives");
    }

    #[test]
    fn surveyors_hold_their_line_through_the_plume() {
        let env = Environment::new(SIZE);
        let start = env.plume_center - Vec2::new(env.plume_sigma, 0.0);
        let mut v = Vehicle::new(0, start, 0.3, Vec2::new(0.0, 1.0)).surveyor();
        let goal = Some(Vec2::new(0.0, 0.0));
        v.step(&env, 1.0, goal);
        assert!(v.reading >= DETECTION_THRESHOLD, "it is in the plume");
        assert_eq!(v.mode, Mode::Surveying, "but keeps surveying");
        assert_eq!(v.heading(&env, goal), Vec2::new(0.0, 1.0), "on its line");
    }

    /// @relation(R4.1, scope=function)
    #[test]
    fn detects_plume_and_tracks() {
        let mut env = Environment::new(SIZE);
        let start = env.plume_center + Vec2::new(env.plume_sigma, 0.0);
        let mut v = Vehicle::new(0, start, 0.3, Vec2::new(1.0, 0.0));
        v.step(&env, 1.0, None);
        assert!(v.reading >= DETECTION_THRESHOLD, "reading above threshold");
        assert_eq!(v.mode, Mode::Tracking, "vehicle switches to tracking");
        env.step(1.0);
        let heading = v.heading(&env, None);
        let to_center = env.plume_center - v.position;
        assert!(
            heading.x.mul_add(to_center.x, heading.y * to_center.y) > 0.0,
            "tracking heads toward the plume center"
        );
    }
}
