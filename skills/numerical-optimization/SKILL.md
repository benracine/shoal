---
name: numerical-optimization
description: >-
  Frames and solves numerical problems in the swarm sim: plume source
  seeking, plume parameter estimation, task assignment, current-aware
  routing, sync scheduling under bandwidth limits, integrators, gradient
  estimation, float tolerances, and parameter sweeps. Use when writing or
  reviewing physics, estimation, planning, or optimization code, choosing
  an algorithm or solver crate, setting tolerances or step sizes, or
  designing a seed sweep.
---

# Numerical Optimization

## Frame it before coding

Write down, in the doc comment of the solver:

1. Decision variables, with units.
2. Objective (always "minimize"; negate to maximize).
3. Constraints: hard (domain bounds, speed, bytes per frame) vs. soft
   (penalties, with weights justified).
4. What is noisy, what is known, and what is only locally observable.
5. The success metric a test will assert.

## Problem map

- **Source seeking on a noisy plume:** gradient ascent with averaged
  central differences; SPSA when sensing is sparse. Cheap and local, one
  sensor per vehicle.
- **Plume center and spread from shared observations:** Gauss-Newton or
  Levenberg-Marquardt fit of a Gaussian, warm-started each step. Few
  parameters, smooth residuals.
- **Tracking the plume over time:** Kalman filter on the fitted parameters
  (EKF if nonlinear). Gives an uncertainty to show in Rerun.
- **Assigning vehicles to plume sectors:** auction algorithm. Distributed
  and tolerant of stale bids, so it doubles as a networking story.
- **Routing through currents:** Dijkstra or A* on a grid with
  time-to-traverse edge cost. Currents can exceed glider speed, so distance
  is the wrong cost.
- **What to send in a 32-256 byte frame:** greedy by value per byte
  (fractional knapsack). Near-optimal, explainable, and logs well.
- **Parameter studies:** Latin hypercube or Sobol sampling, not full grids.
  Covers the space with far fewer runs.

Prefer a small, hand-written, well-tested solver over a framework when the
problem has fewer than ~10 variables. Reach for `nalgebra` for linear
algebra and `argmin` for general optimizers; add either only with a stated
reason.

## Floating point

- Physics in `f32` is fine for display; use `f64` for estimation, fits,
  and anything accumulated over many steps.
- Never compare floats with `==`. Use
  `|a - b| <= abs_tol + rel_tol * max(|a|, |b|)` and name the tolerances
  with units.
- Sort and take maxima with `total_cmp`; decide explicitly what NaN means
  and test it.
- Use `mul_add` for dot products and polynomial evaluation.
- Sum many values with pairwise or Kahan summation when the count is large.

## Step sizes

- **Integrators:** explicit Euler is acceptable only if a test shows the
  error is bounded for the chosen `dt`. Prefer RK4 for advection. Keep
  `speed * dt` well below the smallest feature (plume sigma, grid cell).
- **Finite differences:** for central differences the round-off-optimal
  step is about `cbrt(eps) * scale` (about `5e-3 * scale` in `f32`,
  `6e-6 * scale` in `f64`). With sensor noise, the step must be large
  enough that the signal difference exceeds the noise; derive it, do not
  guess it.
- **Optimizer steps:** state the step rule (fixed, backtracking line
  search, trust region) and the stopping rule (gradient norm, relative
  change, iteration cap). Every loop has an iteration cap.

## Verification

1. **Known answer:** synthetic data with known parameters; assert the
   solver recovers them within a stated tolerance.
2. **Convergence order:** halve `dt` or `h`; error must fall by the
   expected factor (2 for Euler, 16 for RK4, 4 for central differences).
3. **Invariants via proptest:** outputs stay in bounds; assignment is a
   valid matching; knapsack never exceeds the frame size.
4. **Sweeps as Analysis:** run seeds in CI, write Parquet, assert a
   percentile threshold with DataFusion SQL.

## Make it visible

Log solver internals to Rerun under the deciding vehicle: objective vs.
iteration, residuals, the estimate with its uncertainty ellipse against
ground truth, and the auction's bids and winners. A viewer should see why
a vehicle chose what it chose.
