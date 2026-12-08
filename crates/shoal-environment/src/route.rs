//! Current-aware routing on a square grid.
//!
//! Distance is the wrong cost when the eddy can fight or help the glider.
//! Edge cost is travel time: cell spacing divided by through-water speed
//! plus the current projected along the hop. Impassable when the effective
//! speed drops to zero or below.

use core::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::{Environment, Vec2};

/// A discrete cell on the routing grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Cell {
    /// Column index, east from the origin.
    pub i: u16,
    /// Row index, north from the origin.
    pub j: u16,
}

/// One hop of a planned path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waypoint {
    /// Grid cell.
    pub cell: Cell,
    /// World position at the cell center, meters.
    pub position: Vec2,
    /// Cumulative travel time from the start, seconds.
    pub time_s: f32,
}

/// A finished route, or why planning failed.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// Reachable path from start to goal.
    Path {
        /// Ordered waypoints, including start and goal.
        waypoints: Vec<Waypoint>,
        /// Total travel time, seconds.
        time_s: f32,
    },
    /// No finite-time path under the speed and current field.
    Unreachable,
}

/// Plans a minimum-time path on an `n`×`n` grid spanning the environment.
///
/// `speed` is through-water speed in m/s. Neighbors are the four cardinal
/// hops; diagonals are omitted so edge costs stay axis-aligned.
#[must_use]
pub fn plan(env: &Environment, start: Cell, goal: Cell, n: u16, speed: f32) -> Route {
    if n == 0 || speed <= 0.0 || !in_bounds(start, n) || !in_bounds(goal, n) {
        return Route::Unreachable;
    }
    if start == goal {
        return trivial(env, start, n);
    }
    dijkstra(env, start, goal, n, speed).map_or(Route::Unreachable, |parent| {
        Rebuilder {
            env,
            parent: &parent,
            n,
            speed,
        }
        .path(start, goal)
    })
}

/// Single-cell path used when start equals goal.
fn trivial(env: &Environment, cell: Cell, n: u16) -> Route {
    Route::Path {
        waypoints: vec![Waypoint {
            cell,
            position: cell_center(env, cell, n),
            time_s: 0.0,
        }],
        time_s: 0.0,
    }
}

/// Runs Dijkstra and returns parent pointers if `goal` is settled.
fn dijkstra(
    env: &Environment,
    start: Cell,
    goal: Cell,
    n: u16,
    speed: f32,
) -> Option<Vec<Option<Cell>>> {
    let cell_count = usize::from(n).saturating_mul(usize::from(n));
    let mut best = vec![u64::MAX; cell_count];
    let mut parent = vec![None; cell_count];
    let mut heap = BinaryHeap::new();
    if let Some(slot) = best.get_mut(index(start, n)) {
        *slot = 0;
    }
    heap.push(State {
        cost_us: 0,
        cell: start,
    });
    let mut search = Search {
        env,
        best: &mut best,
        parent: &mut parent,
        heap: &mut heap,
        n,
        speed,
    };
    while let Some(State { cost_us, cell }) = search.heap.pop() {
        if cell == goal {
            return Some(parent);
        }
        search.relax(cell, cost_us);
    }
    None
}

/// Mutable Dijkstra tables for one planning call.
struct Search<'a> {
    /// Ocean currents.
    env: &'a Environment,
    /// Best known cost per cell, microseconds.
    best: &'a mut [u64],
    /// Parent cell per settled cell.
    parent: &'a mut [Option<Cell>],
    /// Open set.
    heap: &'a mut BinaryHeap<State>,
    /// Grid side length.
    n: u16,
    /// Through-water speed.
    speed: f32,
}

impl Search<'_> {
    /// Expands one settled cell into its cardinal neighbors.
    fn relax(&mut self, cell: Cell, cost_us: u64) {
        let Some(&known) = self.best.get(index(cell, self.n)) else {
            return;
        };
        if cost_us > known {
            return;
        }
        for next in cardinal_neighbors(cell, self.n) {
            let Some(dt) = edge_time_s(self.env, cell, next, self.n, self.speed) else {
                continue;
            };
            let next_cost = cost_us.saturating_add(seconds_to_micros(dt));
            let next_idx = index(next, self.n);
            let Some(slot) = self.best.get_mut(next_idx) else {
                continue;
            };
            if next_cost >= *slot {
                continue;
            }
            *slot = next_cost;
            if let Some(p) = self.parent.get_mut(next_idx) {
                *p = Some(cell);
            }
            self.heap.push(State {
                cost_us: next_cost,
                cell: next,
            });
        }
    }
}

/// Borrows search results long enough to emit waypoints.
struct Rebuilder<'a> {
    /// Ocean the edge times were measured against.
    env: &'a Environment,
    /// Parent pointers from Dijkstra.
    parent: &'a [Option<Cell>],
    /// Grid side length.
    n: u16,
    /// Through-water speed.
    speed: f32,
}

impl Rebuilder<'_> {
    /// Walks parents back into a [`Route::Path`], replaying edge times.
    fn path(self, start: Cell, goal: Cell) -> Route {
        let Some(cells) = walk_parents(self.parent, start, goal, self.n) else {
            return Route::Unreachable;
        };
        let mut waypoints = Vec::with_capacity(cells.len());
        let mut time_s = 0.0_f32;
        let mut prev = start;
        for (k, cell) in cells.into_iter().enumerate() {
            if k > 0 {
                match edge_time_s(self.env, prev, cell, self.n, self.speed) {
                    Some(dt) => time_s += dt,
                    None => return Route::Unreachable,
                }
            }
            waypoints.push(Waypoint {
                cell,
                position: cell_center(self.env, cell, self.n),
                time_s,
            });
            prev = cell;
        }
        Route::Path { waypoints, time_s }
    }
}

/// Collects cells from `goal` back to `start` using `parent`.
fn walk_parents(parent: &[Option<Cell>], start: Cell, goal: Cell, n: u16) -> Option<Vec<Cell>> {
    let mut cells = Vec::new();
    let mut cursor = goal;
    cells.push(cursor);
    while cursor != start {
        let prev = parent.get(index(cursor, n)).copied().flatten()?;
        cursor = prev;
        cells.push(cursor);
    }
    cells.reverse();
    Some(cells)
}

/// Travel time in seconds along the cardinal hop from `from` to `to`, or
/// `None` if the current cancels the glider.
fn edge_time_s(env: &Environment, from: Cell, to: Cell, n: u16, speed: f32) -> Option<f32> {
    let a = cell_center(env, from, n);
    let b = cell_center(env, to, n);
    let delta = b - a;
    let dist = delta.length();
    if dist <= 0.0 {
        return Some(0.0);
    }
    let heading = delta.normalized();
    let mid = Vec2::new(f32::midpoint(a.x, b.x), f32::midpoint(a.y, b.y));
    let current = env.current(mid);
    let along = current.x.mul_add(heading.x, current.y * heading.y);
    let effective = speed + along;
    if effective <= 1e-4 {
        return None;
    }
    Some(dist / effective)
}

/// Four-connected neighbors inside the grid.
fn cardinal_neighbors(cell: Cell, n: u16) -> impl Iterator<Item = Cell> {
    let mut out = [None; 4];
    if let Some(i) = cell.i.checked_sub(1) {
        out[0] = Some(Cell { i, j: cell.j });
    }
    let right = cell.i.saturating_add(1);
    if right < n {
        out[1] = Some(Cell {
            i: right,
            j: cell.j,
        });
    }
    if let Some(j) = cell.j.checked_sub(1) {
        out[2] = Some(Cell { i: cell.i, j });
    }
    let up = cell.j.saturating_add(1);
    if up < n {
        out[3] = Some(Cell { i: cell.i, j: up });
    }
    out.into_iter().flatten()
}

/// True when `cell` lies on an `n`×`n` board.
const fn in_bounds(cell: Cell, n: u16) -> bool {
    cell.i < n && cell.j < n
}

/// Row-major index for `cell`.
fn index(cell: Cell, n: u16) -> usize {
    usize::from(cell.j)
        .saturating_mul(usize::from(n))
        .saturating_add(usize::from(cell.i))
}

/// World coordinates of the cell center.
fn cell_center(env: &Environment, cell: Cell, n: u16) -> Vec2 {
    let step = env.size / f32::from(n);
    Vec2::new(
        (f32::from(cell.i) + 0.5) * step,
        (f32::from(cell.j) + 0.5) * step,
    )
}

/// Converts seconds to integer microseconds for the priority queue.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "travel times stay far below u64::MAX microseconds on this domain"
)]
fn seconds_to_micros(seconds: f32) -> u64 {
    let us = libm::roundf(seconds * 1_000_000.0);
    if us <= 0.0 { 0 } else { us as u64 }
}

/// Min-heap entry by travel time; cell breaks ties for determinism.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct State {
    /// Cumulative cost, microseconds.
    cost_us: u64,
    /// Cell being settled.
    cell: Cell,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap; reverse so the smallest cost pops first.
        match other.cost_us.cmp(&self.cost_us) {
            Ordering::Equal => {}
            non_eq @ (Ordering::Less | Ordering::Greater) => return non_eq,
        }
        match self.cell.j.cmp(&other.cell.j) {
            Ordering::Equal => {}
            non_eq @ (Ordering::Less | Ordering::Greater) => return non_eq,
        }
        self.cell.i.cmp(&other.cell.i)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Cell, Route, plan};
    use crate::Environment;

    const SIZE: f32 = 10_000.0;
    const N: u16 = 20;
    const SPEED: f32 = 0.3;

    #[test]
    fn trivial_route_is_zero_time() {
        let env = Environment::new(SIZE);
        let cell = Cell { i: 3, j: 4 };
        match plan(&env, cell, cell, N, SPEED) {
            Route::Path { time_s, waypoints } => {
                assert!(time_s.abs() < f32::EPSILON, "zero time");
                assert_eq!(waypoints.len(), 1, "one waypoint");
            }
            Route::Unreachable => panic!("start equals goal"),
        }
    }

    #[test]
    fn still_water_path_beats_a_detour() {
        let mut env = Environment::new(SIZE);
        env.eddy_speed = 0.0;
        let start = Cell { i: 2, j: 2 };
        let goal = Cell { i: 8, j: 2 };
        let Route::Path { time_s, waypoints } = plan(&env, start, goal, N, SPEED) else {
            panic!("still water must connect");
        };
        assert!(waypoints.len() >= 2, "at least start and goal");
        let straight = (f32::from(goal.i - start.i) * (SIZE / f32::from(N))) / SPEED;
        assert!(
            (time_s - straight).abs() < 1.0,
            "time {time_s} should match straight {straight}"
        );
    }

    #[test]
    fn adverse_current_makes_the_trip_slower_than_still_water() {
        let mut calm = Environment::new(SIZE);
        calm.eddy_speed = 0.0;
        let eddy = Environment::new(SIZE);
        let start = Cell { i: 4, j: 10 };
        let goal = Cell { i: 16, j: 10 };
        let Route::Path { time_s: calm_t, .. } = plan(&calm, start, goal, N, SPEED) else {
            panic!("calm");
        };
        let Route::Path { time_s: eddy_t, .. } = plan(&eddy, start, goal, N, SPEED) else {
            panic!("eddy");
        };
        assert!(
            eddy_t > calm_t + 1.0,
            "crossing the eddy mid-line should cost more ({eddy_t} vs {calm_t})"
        );
    }

    #[test]
    fn zero_speed_is_unreachable() {
        let env = Environment::new(SIZE);
        assert_eq!(
            plan(&env, Cell { i: 0, j: 0 }, Cell { i: 1, j: 0 }, N, 0.0),
            Route::Unreachable,
            "no propulsion"
        );
    }
}
