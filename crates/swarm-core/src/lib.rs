//! Pure simulation model: ocean environment and vehicles. No I/O.

pub mod environment;
pub mod vehicle;

pub use environment::{Environment, Vec2};
pub use vehicle::{Mode, Vehicle};

/// Advances the environment and every vehicle by `dt` seconds.
pub fn step(env: &mut Environment, vehicles: &mut [Vehicle], dt: f32) {
    env.step(dt);
    for v in vehicles.iter_mut() {
        v.step(env, dt);
    }
}
