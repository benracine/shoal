//! Movement and sensing for the reference fleet's surveyors and trackers.
//!
//! **Both roles** glide through the water, drift with the current, and sample
//! concentration at their current position. The simulator passes both roles'
//! detections to their own communication nodes; the difference is steering.
//!
//! - [Surveyors](Role::Surveyor) hold their heading regardless of what they
//!   detect or hear from other gliders. They turn back at the domain boundary.
//! - [Trackers](Role::Tracker) reconsider their heading at the end of each
//!   simulated three-hour dive. They aim back toward their strongest local
//!   detection if it is more than 50 m away. Otherwise they aim toward their
//!   own plume estimate if it is more than 300 m away, or stay on their
//!   current heading. Like surveyors, they turn back at the boundary.
//!
//! A tracker does not steer directly toward a peer's reported position. Peer
//! readings can influence its estimate, not the location of its own samples.

use shoal_environment::{Environment, Vec2};

/// A vehicle’s assigned steering role. See [`Mode`] for the states each role can report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Holds its survey heading except at a boundary. Always reports [`Mode::Surveying`].
    Surveyor,
    /// Uses observations and an estimate to choose the next dive heading.
    Tracker,
}

/// Sensing state after the latest step, distinct from the [`Role`] assigned
/// when a vehicle is created.
///
/// Surveyors always report [`Mode::Surveying`]. Trackers report
/// [`Mode::Searching`], [`Mode::Converging`], or [`Mode::Tracking`]. A change in a
/// tracker's mode does not turn it mid-dive. The tracker chooses a new heading
/// at the dive boundary; any vehicle can turn back at the domain edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Surveyor only. The heading does not depend on readings or an estimate.
    Surveying,
    /// Tracker only. No detection in the latest sample and no estimate more
    /// than 300 m away.
    Searching,
    /// Tracker only. No detection in the latest sample, but the vehicle's
    /// plume estimate is more than 300 m away.
    Converging,
    /// Tracker only. The latest sample met the detection cutoff.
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
    /// Unit heading held until the next dive boundary. Reflects off domain edges.
    pub search_heading: Vec2,
    /// Unitless reference-plume reading at the last step, from 0 to 1.
    /// One is the model peak; this does not represent a mass concentration.
    pub reading: f32,
    /// Sensing state for the latest step; see [`Mode`] for the role-to-state rules.
    pub mode: Mode,
    /// Seconds flown on the current dive.
    pub dive_s: f32,
    /// Tracker’s strongest reading this dive: position in meters and a unitless value from 0 to 1.
    pub peak: Option<(Vec2, f32)>,
}

/// How long a tracker holds its heading, seconds. A glider changes heading
/// at the end of a dive; field dives run three to six hours.
pub const DIVE_S: f32 = 3.0 * 3_600.0;
/// Detection cutoff on the unitless reference-plume scale.
pub const DETECTION_THRESHOLD: f32 = 1e-3;
/// Within this distance of its estimate, a vehicle searches instead, meters.
pub const ARRIVAL_RADIUS: f32 = 300.0;
/// A peak sample closer than this is treated as "still here", meters.
const PEAK_HOLD_M: f32 = 50.0;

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
            dive_s: 0.0,
            peak: None,
        }
    }

    /// The same vehicle as a surveyor.
    #[must_use]
    pub const fn surveyor(mut self) -> Self {
        self.role = Role::Surveyor;
        self.mode = Mode::Surveying;
        self
    }

    /// The estimate, if there is one and it is not already here.
    fn far_goal(&self, goal: Option<Vec2>) -> Option<Vec2> {
        goal.filter(|g| g.distance(self.position) > ARRIVAL_RADIUS)
    }

    /// Unit through-water heading held for the current dive.
    #[must_use]
    pub const fn heading(&self) -> Vec2 {
        self.search_heading
    }

    /// Moves the vehicle for `dt` seconds and keeps it inside the domain.
    /// A tracker picks a new heading only when the dive ends.
    pub fn step(&mut self, env: &Environment, dt: f32, goal: Option<Vec2>) {
        self.advance(env, dt);
        self.reading = env.concentration(self.position);
        self.note_peak();
        self.mode = self.mode_after(goal);
        self.dive_s += dt;
        if self.role == Role::Tracker && self.dive_s >= DIVE_S {
            self.search_heading = self.next_heading(goal);
            self.dive_s = 0.0;
            self.peak = None;
        }
    }

    /// Flies the committed heading and reflects it off the domain edges.
    fn advance(&mut self, env: &Environment, dt: f32) {
        let velocity = self.search_heading.scale(self.speed) + env.current(self.position);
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
    }

    /// Keeps the strongest reading of this dive, preferring a later tie.
    fn note_peak(&mut self) {
        if self.role != Role::Tracker {
            return;
        }
        let replace = self.peak.is_none_or(|(_, reading)| {
            self.reading.total_cmp(&reading) != core::cmp::Ordering::Less
        });
        if replace {
            self.peak = Some((self.position, self.reading));
        }
    }

    /// Sensing state. The heading does not follow it until the dive ends.
    fn mode_after(&self, goal: Option<Vec2>) -> Mode {
        if self.role == Role::Surveyor {
            Mode::Surveying
        } else if self.reading >= DETECTION_THRESHOLD {
            Mode::Tracking
        } else if self.far_goal(goal).is_some() {
            Mode::Converging
        } else {
            Mode::Searching
        }
    }

    /// Heading for the next dive: back toward the strongest sample, else
    /// toward the estimate, else straight on.
    fn next_heading(&self, goal: Option<Vec2>) -> Vec2 {
        self.toward_peak().unwrap_or_else(|| {
            self.far_goal(goal)
                .map_or(self.search_heading, |g| (g - self.position).normalized())
        })
    }

    /// Direction to this dive's strongest sample, when it was a detection
    /// and it is not where the vehicle is standing.
    fn toward_peak(&self) -> Option<Vec2> {
        let (at, reading) = self.peak?;
        if reading < DETECTION_THRESHOLD {
            return None;
        }
        let to = at - self.position;
        (to.length() > PEAK_HOLD_M).then(|| to.normalized())
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{ARRIVAL_RADIUS, DETECTION_THRESHOLD, DIVE_S, Mode, Vehicle};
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
        let mut v = Vehicle::new(0, Vec2::new(5_000.0, 5_000.0), 0.0, Vec2::new(1.0, 0.0));
        let goal = Vec2::new(5_000.0, 8_000.0);
        v.step(&env, DIVE_S, Some(goal));
        assert_eq!(v.mode, Mode::Converging, "a distant estimate pulls");
        let heading = v.heading();
        assert!(
            heading.y > 0.99,
            "the next dive heads north to the estimate, got {heading:?}"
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
        assert_eq!(v.heading(), Vec2::new(0.0, 1.0), "on its line");
    }

    /// @relation(R4.1, scope=function)
    #[test]
    fn next_dive_aims_at_the_strongest_sample() {
        let env = Environment::new(SIZE);
        let start = env.plume_center + Vec2::new(1_200.0, 0.0);
        let mut v = Vehicle::new(0, start, 0.3, Vec2::new(-1.0, 0.0));
        let steps = 540_u16;
        assert!(
            f32::from(steps).mul_add(20.0, -DIVE_S).abs() <= 1.0,
            "the loop covers one dive"
        );
        for _ in 0..steps {
            v.step(&env, 20.0, None);
        }
        let heading = v.heading();
        let to_center = env.plume_center - v.position;
        assert!(
            heading.x.mul_add(to_center.x, heading.y * to_center.y) > 0.0,
            "the next dive aims back toward the plume, heading {heading:?}"
        );
    }
}
