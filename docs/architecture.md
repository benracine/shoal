# Architecture

Shoal runs the ocean, the gliders, and the acoustic link in one process. Each glider has a protocol node with its own observations and last-known peer positions. There is no fleet-wide copy of that state.

## Simulation loop

**How does a reading reach another glider?** The simulator samples each glider every 20 seconds, starting at its launch position. After launch, it advances the ocean and moves each glider before sampling. A reading at or above the detection threshold becomes an observation. It can stay on that glider for several ticks before the glider gets a turn to broadcast.

```mermaid
flowchart TD
    accTitle: From a local observation to a peer's estimate
    accDescr: The sender stores a detection on a tick and broadcasts a frame on its slot. Delivery can fail for each peer. A peer checks a frame at arrival and includes accepted observations in its estimate on the next tick.
    sample["Tick: A stores a local detection"]
    slot["A's slot: broadcast one frame"]
    channel{"Frame reaches B?"}
    decode{"B decodes frame on arrival"}
    merge["B updates its local picture"]
    tick["Next tick: B recomputes its estimate"]
    loss["No arrival"]
    reject["Frame discarded"]
    sample -->|If selected| slot
    slot --> channel
    channel -->|In range and not lost| decode
    channel -->|Out of range or lost| loss
    decode -->|Valid| merge
    decode -->|Invalid| reject
    merge --> tick
```

The frame holds up to 32 bytes: A's status, up to four selected observations, and a checksum. A sends it once; the simulator applies range, loss, and possible corruption separately for each peer. If a frame gets through, the arrival is scheduled after airtime plus travel time. B checks the frame format and checksum before changing its state. Receiving a frame does not trigger steering or recompute the estimate. That estimate is refreshed on a tick and can inform a tracker's heading at a later dive boundary.

## State and messages

The node keeps observations by key and accepts newer status for each vehicle. A repeat of the same observation does not add another copy. Each estimate uses the observations that its node has received or collected locally, so two gliders can disagree.

The simulator knows the true plume center and uses it to score the estimates. Gliders sample local concentration; they do not receive the true center. A completed reference run supplies the tick and transmission records for Rerun. The sweep uses run summaries to write CSV and Parquet instead.

## Invariants

- **Determinism:** one seeded RNG, integer sim time, ordered collections. The same seed and config produce the same event log on every platform.
- **Sans-IO protocol code:** state and strategy code takes events and "now" and returns messages; it never touches clocks, sockets, threads, or Rerun.
- **Recording:** only the simulator crate writes to Rerun. New simulation state should be visible in playback.

## Code map

**Where does that work live in Rust?** An arrow points from a crate to a crate it depends on. The arrows here do not show messages. In particular, the protocol crate has no dependency on the ocean, glider, or simulator crates.

```mermaid
flowchart TD
    accTitle: Shoal workspace crate dependencies
    accDescr: The simulator depends on the protocol, vehicle, and environment crates. The vehicle crate also depends on the environment. The protocol has no dependency on the other Shoal crates.
    sim["shoal-sim"]
    vehicle["shoal-vehicle"]
    env["shoal-environment"]
    protocol["shoal-protocol"]
    sim --> protocol
    sim --> vehicle
    sim --> env
    vehicle --> env
```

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

- **Mission ops UI:** the Pages [Results](../site/ops.html) board shows the experiment. A proposed React console would read the event log or Parquet output.
- **Current-aware routing:** [`route`](../crates/shoal-environment/src/route.rs) plans minimum-time paths on the eddy (`just route` / `route_demo`); the path planner is not used to steer vehicles in the reference run.
- Also deferred: a satellite gateway with a QUIC shore link, delta CRDTs with version vectors, Merkle-tree sync, Kani proofs, [cargo-mutants](https://mutants.rs/) on protocol crates, and real ocean data.
