# Architecture

Shoal runs the ocean, the gliders, and the acoustic link in one process. Each glider keeps its own observations and last-known peer positions. There is no fleet-wide copy of that state.

## Component diagram

Which crates depend on which? The dashed arrows point from a crate to a dependency. The simulator uses all three libraries; the vehicle library also uses the environment. The protocol library has no dependency on the other Shoal crates.

![UML component diagram: shoal-sim depends on environment, vehicle and protocol; vehicle also depends on environment.](images/shoal-components.svg)

## Simulation loop

**Activity diagram.** The simulator takes the next event off its queue. A tick moves and samples the gliders, a slot starts one broadcast, and an arrival gives one receiver a frame to check. After the run limit it skips further ticks and slots, but still handles any frames already in flight.

![UML activity diagram: read events from the queue, skip ticks and slots past the run limit, dispatch ticks, slots or arrivals, and return records when the queue is empty.](images/shoal-activity.svg)

## One frame, from sender to receiver

**Sequence diagram.** This is a successful delivery to one peer, B. The simulator applies range, loss, and possible corruption separately for each peer. A can broadcast a detection collected on an earlier tick.

```mermaid
sequenceDiagram
    participant S as Simulator
    participant A as A's node
    participant B as B's node
    S->>A: compose(now)
    A-->>S: Frame
    Note over S: Encode and schedule B's arrival
    S->>B: receive(bytes) at arrival
    B->>B: Check frame and merge
    B-->>S: New observation count
    Note over S,B: On the next tick
    S->>B: estimate(now)
    B-->>S: Updated estimate, if available
```

A frame holds at most 32 bytes: the sender's status, up to four observations, and a checksum. A bad frame is discarded without changing B's observations. A good frame updates them, but does not immediately recompute the estimate or change the glider's heading.

## State and messages

The node keeps observations by key and accepts newer status for each vehicle. A repeat of the same observation does not add another copy. Each estimate uses the observations that its node has received or collected locally, so two gliders can disagree.

The simulator knows the true plume center and uses it to score the estimates. Gliders sample local concentration; they do not receive the true center. A completed reference run supplies the tick and transmission records for Rerun. The sweep uses run summaries to write CSV and Parquet instead.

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

## Diagram source

GitHub and Pages render the Mermaid sequence directly. The component and activity diagrams use PlantUML so they can use UML's own notation. The `.puml` sources are beside their SVGs in `docs/images/`; regenerate both SVGs after editing their sources.

```sh
plantuml -tsvg -nometadata docs/images/shoal-components.puml docs/images/shoal-activity.puml
```

## Deferred

See the [roadmap](roadmap.md) for planned work.

- **Mission ops UI:** the Pages [Results](../site/ops.html) board shows the experiment. A proposed React console would read the event log or Parquet output.
- **Current-aware routing:** [`route`](../crates/shoal-environment/src/route.rs) plans minimum-time paths on the eddy (`just route` / `route_demo`); the path planner is not used to steer vehicles in the reference run.
- Also deferred: a satellite gateway with a QUIC shore link, delta CRDTs with version vectors, Merkle-tree sync, Kani proofs, [cargo-mutants](https://mutants.rs/) on protocol crates, and real ocean data.
