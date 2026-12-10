# Architecture

System map for someone about to change the code. The packing lesson lives in [overview](overview.md) and [scenario](scenario.md); how we build in [principles](principles.md); field numbers in [research](research.md); the big choices in [decisions](adr/).

## Bird's-eye view

Twelve vehicles track a drifting plume. Each keeps its own picture of the plume, built from its own observations plus whatever its peers managed to send over one shared acoustic channel. Each run compares a sending strategy against ground truth and records everything to Rerun.

Vehicles do not see the truth directly. Each senses the plume where it is, keeps its own copy of the shared state, and steers by its own estimate. The simulator scores each estimate against the truth.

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

How one observation travels from vehicle A to vehicle B:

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

How runs become evidence:

```mermaid
flowchart TD
    run["One seeded run"] --> log[("Event log")]
    log --> rrd["Rerun recording<br/>(the story)"]
    sweep["Seed sweep"] --> pq[("Parquet")]
    pq --> df["DataFusion SQL"] --> chart["README chart<br/>(the result)"]
```

One channel slot, from the sender's choice to the receivers' pictures:

```mermaid
sequenceDiagram
    participant S as Sim
    participant A as Vehicle A
    participant C as Channel
    participant B as Vehicle B
    S->>A: your slot (10 s)
    A->>A: strategy fills 32 bytes
    A->>C: frame
    alt delivered (in range, not lost)
        C->>B: frame
        B->>B: merge, re-estimate plume
    else dropped
        C--xB: lost
    end
    S->>S: record outcome, picture error, status age
```

## Core ideas

What the sim proves today: with the same ocean and the same 32-byte budget, packing by value per byte keeps median picture error lowest across the seed sweep. The pieces that make that claim hold are below.

- **The channel is the hard part.** One shared half-duplex acoustic channel with round-robin 10 s slots, 32-byte frames, 0% to 50% frame loss, and limited range. Modeled first and modeled carefully.
- **Shared state** is a grow-only map of plume observations plus last-writer-wins status per vehicle (position, health). Merges are order-independent, so duplicates and reordering are harmless; the open question is what to send.
- **Sending strategies** decide what goes in each frame:
  - **Round-robin:** the next unsent item in a fixed order.
  - **Freshest-first:** the newest observations.
  - **Value per byte:** what most reduces the receiver's picture error per byte, given what the sender believes the receiver already has.
- **Honest staleness:** every belief carries its age, and stale data is shown as stale, never as current.
- **Metrics:** picture error (distance from each vehicle's plume estimate to the true plume center), status age, and bytes sent.
- **The ocean is a stage:** one steady eddy and a patchy plume that is replaced every four hours. Twelve underwater gliders, two jobs: four trackers chase the plume; eight surveyors hold a heading and sample whatever they cross. A tracker holds its heading for a three-hour dive and senses the plume only where it is.

## Invariants

- **Determinism:** one seeded RNG, integer sim time, ordered collections. The same seed and config produce the same event log on every platform.
- **Sans-IO protocol code:** state and strategy code takes events and "now" and returns messages; it never touches clocks, sockets, threads, or Rerun.
- **Rerun is the UI:** a feature is not done until its state appears in playback. Logging lives only in the simulator crate.

## Code map

Design-component UIDs in [`requirements/design.sdoc`](../requirements/design.sdoc) match these crates for the requirements matrix.

- **`shoal-environment` (`D-ENV`):** `Vec2`, the eddy, the plume, and current-aware grid routing (`route`).
- **`shoal-vehicle` (`D-VEH`):** motion, sensing, and steering. Depends on the environment, never the reverse.
- **`shoal-protocol` (`D-PROTO`):** the shared picture, the frame codec, and the three sending strategies (value-per-byte applies an informed-minority boost). Sans-IO.
- **`shoal-sim` (`D-SIM`):** the discrete-event driver, the channel, and the only crate that writes Rerun. Examples include `route_demo`.
- **`site` (`D-SITE`):** hosted viewer, docs (including Results and StrictDoc), on one origin.

The public viewer page must be useful before the interactive replay loads. Without JavaScript or working browser graphics, a reader can still see the main result, open the Results and Requirements pages, watch the captured clip, or download the recording. The embedded, version-matched viewer starts only when opened.

The `sweep` binary writes CSV and Parquet; `scripts/chart_sweep.py` aggregates with DataFusion when available and writes the README chart.

## Stack

- **Sim and protocol:** Rust, with a hand-written single-threaded discrete-event simulator.
- **Story and results:** [Rerun](https://rerun.io/); [Arrow](https://arrow.apache.org/) / Parquet and [DataFusion](https://datafusion.apache.org/) for seed-sweep results.
- **Assurance:** [proptest](https://github.com/proptest-rs/proptest) property tests and [StrictDoc](https://strictdoc.readthedocs.io/) requirements traced to tests, hazards, and design components.

## Deferred

Thin footholds already exist where noted. See the [roadmap](roadmap.md) for ordering.

- **Mission ops UI:** the Pages [Results](../site/ops.html) board is the first cut; a React console over the event log / Parquet comes later (Firefly-style ground software).
- **Current-aware routing:** [`route`](../crates/shoal-environment/src/route.rs) plans minimum-time paths on the eddy (`just route` / `route_demo`); wiring it into surveyor / dive headings and Rerun is next (Sofar-style route cost).
- Still cut for now: a satellite gateway with a QUIC shore link, delta CRDTs with version vectors, Merkle-tree sync, Kani proofs, [cargo-mutants](https://mutants.rs/) on protocol crates, and real ocean data.
