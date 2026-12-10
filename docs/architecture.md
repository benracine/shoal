# Architecture

A glider can read the plume only at its current position. The simulator keeps the true plume position separately and uses it to score each glider's estimate. This page follows a reading from the sensor to a peer, then maps that path to the Rust crates.

## Simulation loop

```mermaid
flowchart TD
    run["shoal-sim run<br/>integer time, one seed"]
    env["Environment<br/>eddy current, plume"]
    veh["Vehicles<br/>survey, or track their estimate"]
    node["Protocol node<br/>picture, strategy, CRC"]
    chan["Channel<br/>10 s slots, loss, range"]
    log[("Event log")]
    rr["Rerun blueprint"]
    run --> env
    run --> veh
    run --> node
    env -->|current, concentration| veh
    node -->|32-byte frame| chan
    chan -->|deliver, lose, or reject| node
    run --> log
    log --> rr
    rr --> rrd[("shoal.rrd")]
```

The next diagram follows one reading from the sensor to a peer.

```mermaid
flowchart TD
    plume(["Plume<br/>(truth)"])
    subgraph A["Vehicle A"]
        direction TB
        aobs["Sensor reading"] --> astate["Shared state"]
        astate --> astrat["Sending strategy"]
    end
    chan{{"Acoustic channel<br/>slots, loss, range"}}
    subgraph B["Vehicle B"]
        direction TB
        bstate["Shared state<br/>(CRDT merge)"] --> best["Plume estimate"]
    end
    err["Picture error"]
    plume -->|sensed| aobs
    astrat -->|32-byte frame| chan
    chan -->|delivered| bstate
    best --> err
    plume -.->|compared with| err
```

## State and messages

A node stores plume observations in a grow-only map and keeps the latest status for each vehicle. Merging a duplicate observation or receiving observations in a different order does not change the merged state for the same set of inputs. A vehicle can still have a different estimate from its peers when they have received different observations. The estimator downweights old readings, and the replay carries their age separately.

## Invariants

- **Determinism:** one seeded RNG, integer sim time, ordered collections. The same seed and config produce the same event log on every platform.
- **Sans-IO protocol code:** state and strategy code takes events and "now" and returns messages; it never touches clocks, sockets, threads, or Rerun.
- **Recording:** only the simulator crate writes to Rerun. New simulation state should be visible in playback.

## Code map

Design-component UIDs in [`requirements/design.sdoc`](../requirements/design.sdoc) match these crates for the requirements matrix.

- **`shoal-environment` (`D-ENV`):** `Vec2`, the eddy, the plume, and current-aware grid routing (`route`).
- **`shoal-vehicle` (`D-VEH`):** motion, sensing, and steering. Depends on the environment, never the reverse.
- **`shoal-protocol` (`D-PROTO`):** the shared picture, the frame codec, and the three sending strategies (value-per-byte applies an informed-minority boost). Sans-IO.
- **`shoal-sim` (`D-SIM`):** the discrete-event driver, the channel, and the only crate that writes Rerun. Examples include `route_demo`.
- **`site` (`D-SITE`):** hosted viewer, docs (including Results and StrictDoc), on one origin.

The public viewer page must be useful before the interactive replay loads. Without JavaScript or working browser graphics, a reader can still see the main result, open the Results and Requirements pages, watch the captured clip, or download the recording. The embedded, version-matched viewer starts only when opened.

The `sweep` binary writes CSV and Parquet; `scripts/chart_sweep.py` aggregates with DataFusion when available and writes the README chart.

## Deferred

See the [roadmap](roadmap.md) for planned work.

- **Mission ops UI:** the Pages [Results](../site/ops.html) board is shows the experiment. A proposed React console would read the event log or Parquet output.
- **Current-aware routing:** [`route`](../crates/shoal-environment/src/route.rs) plans minimum-time paths on the eddy (`just route` / `route_demo`); the path planner is not used to steer vehicles in the reference run.
- Also deferred: a satellite gateway with a QUIC shore link, delta CRDTs with version vectors, Merkle-tree sync, Kani proofs, [cargo-mutants](https://mutants.rs/) on protocol crates, and real ocean data.
