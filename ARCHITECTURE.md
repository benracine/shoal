# Architecture

A map of the system for someone about to change it. The *why* behind the
big choices lives in [decision records](docs/adr/); the numbers behind the
models live in [research notes](docs/research.md).

## Bird's-eye view

Twelve vehicles track a drifting plume. Each keeps its own picture of the
plume, built from its own observations plus whatever its peers managed to
send over one shared acoustic channel. Each run compares a sending
strategy against ground truth and records everything to Rerun.

```mermaid
flowchart LR
    cfg[/"seed + config"/] --> sim["Discrete-event simulator"]
    sim --> ocean["Ocean: eddy, plume"]
    sim --> vehicles["Vehicles"]
    sim --> channel["Acoustic channel"]
    vehicles --> state["Shared state: CRDT merge"]
    vehicles --> strategy["Sending strategy"]
    strategy --> channel
    channel --> state
    sim --> log[("Event log")]
    log --> rrd["Rerun recording"]
    log --> parquet[("Parquet")]
    parquet --> results["DataFusion results"]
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

- **The channel is the hard part.** One shared half-duplex acoustic
  channel with round-robin 10 s slots, 32-byte frames, 0 % to 50 % frame
  loss, and limited range. Modeled first and modeled carefully.
- **Shared state** is a grow-only map of plume observations plus
  last-writer-wins status per vehicle (position, health). Merges are
  order-independent, so duplicates and reordering are harmless; the open
  question is what to send.
- **Sending strategies** decide what goes in each frame:
  - **Round-robin:** the next unsent item in a fixed order.
  - **Freshest-first:** the newest observations.
  - **Value per byte:** what most reduces the receiver's picture error per
    byte, given what the sender believes the receiver already has.
- **Honest staleness:** every belief carries its age, and stale data is
  shown as stale, never as current.
- **Metrics:** picture error (distance from each vehicle's plume estimate
  to the true plume center), status age, and bytes sent.
- **The ocean is deliberately simple:** one steady eddy and one Gaussian
  plume. Twelve underwater gliders of one type.

## Invariants

- **Determinism:** one seeded RNG, integer sim time, ordered collections.
  The same seed and config produce the same event log on every platform.
- **Sans-IO protocol code:** state and strategy code takes events and
  "now" and returns messages; it never touches clocks, sockets, threads,
  or Rerun.
- **Rerun is the UI:** a feature is not done until its state appears in
  playback. Logging lives only in the simulator crate.

## Code map

- **`swarm-core`:** the pure model today: `Vec2`, eddy current, plume,
  vehicles. Splitting into `swarm-environment` and `swarm-vehicle`.
- **`swarm-sim`:** runs a scenario and writes the Rerun recording with its
  blueprint.

Planned: a channel crate, a shared-state crate, a strategies crate, and a
results binary that writes Parquet.

## Stack

- **Sim and protocol:** Rust, with a hand-written single-threaded
  discrete-event simulator.
- **Story and results:** [Rerun](https://rerun.io/);
  [Arrow](https://arrow.apache.org/) / Parquet and
  [DataFusion](https://datafusion.apache.org/) for seed-sweep results.
- **Assurance:** [proptest](https://github.com/proptest-rs/proptest),
  [cargo-mutants](https://mutants.rs/), and
  [StrictDoc](https://strictdoc.readthedocs.io/) requirements traced to
  tests.

## Out of scope

Considered and cut so the core result ships: an operator console, a
satellite gateway with a QUIC shore link, delta CRDTs with version
vectors, Merkle-tree sync, Kani proofs, and real ocean data.
