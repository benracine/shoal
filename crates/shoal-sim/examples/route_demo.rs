//! Prints a current-aware path across the eddy (Sofar-style route cost).

use shoal_environment::{Cell, Environment, Route, plan_route};

#[expect(clippy::print_stdout, reason = "example output")]
fn main() {
    let env = Environment::new(10_000.0);
    let start = Cell { i: 2, j: 10 };
    let goal = Cell { i: 18, j: 10 };
    match plan_route(&env, start, goal, 20, 0.3) {
        Route::Path { waypoints, time_s } => {
            println!(
                "path {} waypoints, {time_s:.0} s through the eddy",
                waypoints.len()
            );
            for wp in waypoints
                .iter()
                .step_by(waypoints.len().saturating_div(5).max(1))
            {
                println!(
                    "  cell ({}, {}) at ({:.0}, {:.0}) m  t={:.0} s",
                    wp.cell.i, wp.cell.j, wp.position.x, wp.position.y, wp.time_s
                );
            }
        }
        Route::Unreachable => println!("unreachable"),
    }
}
