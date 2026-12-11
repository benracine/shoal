# Architecture

The simulator knows where the plume is. Each glider gets only the water samples it collects and the messages that reach it. Even though the ocean, gliders, and acoustic link run in one process, the gliders keep separate records of what they've seen.

## Component diagram

The dashed arrows point from each crate to the crates it uses. The simulator uses all three libraries; the vehicle library also uses the environment. The protocol library has no dependency on the other Shoal crates. See the [simulator’s crate dependencies](../crates/shoal-sim/Cargo.toml).

![UML component diagram: shoal-sim depends on environment, vehicle and protocol; vehicle also depends on environment.](images/shoal-components.svg)

## Simulation loop

This diagram describes the reference simulator. The reconnect experiment also queues nominal arrivals; at each sample it uses only frames whose arrival time is no later than the sample. The separate drift experiment delivers frames immediately so that link timing cannot affect the comparison.

**Activity diagram.** The simulator takes the next event off its queue. A tick moves and samples the gliders, a slot starts one broadcast, and an arrival gives one receiver a frame to check. After the run limit it skips further ticks and slots, but still handles any frames already in flight. Follow the dispatch in [the event loop](../crates/shoal-sim/src/run.rs#L257-L284).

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

A frame holds at most 32 bytes: the sender's status, up to four observations, and a checksum. A bad frame is discarded without changing B's observations. A good frame updates them, but does not immediately recompute the estimate or change the glider's heading. Follow [frame composition](../crates/shoal-protocol/src/node.rs#L111-L133), [encoding and decoding](../crates/shoal-protocol/src/codec.rs#L46-L113), [arrival in the simulator](../crates/shoal-sim/src/run.rs#L486-L503), and [the receiver’s picture update](../crates/shoal-protocol/src/node.rs#L135-L162).

## State and messages

The node keeps observations by key and accepts newer status for each vehicle. A repeat of the same observation does not add another copy. Each estimate uses the observations that its node has received or collected locally, so two gliders can disagree.

The simulator knows the true plume center and uses it to score the estimates. Gliders sample local concentration; they do not receive the true center. A completed reference run supplies the tick and transmission records for Rerun. The sweep uses run summaries to write CSV and Parquet instead.

## Invariants

- **Determinism:** initialized random streams, integer simulation time, and ordered collections make runs repeatable for the same seed and configuration.
- **Sans-IO protocol code:** state and strategy code takes events and "now" and returns messages; it never touches clocks, sockets, threads, or Rerun.
- **Recording:** only the simulator crate writes to Rerun. New simulation state should be visible in playback.

## Code map

Design-component UIDs in [`requirements/design.sdoc`](../requirements/design.sdoc) match these crates for the requirements matrix.

- **`shoal-environment` (`D-ENV`):** `Vec2`, the eddy, the plume, and current-aware grid routing (`route`).
- **`shoal-vehicle` (`D-VEH`):** motion, sensing, and steering. Depends on the environment, never the reverse.
- **`shoal-protocol` (`D-PROTO`):** the shared picture, the frame codec, and the three sending strategies (value-per-byte applies an informed-minority boost). Sans-IO.
- **`shoal-sim` (`D-SIM`):** the discrete-event driver, the channel, and the only crate that writes Rerun. Examples include `route_demo`.
- **`site` (`D-SITE`):** hosted viewer, docs (including Results and StrictDoc), on one origin.

The viewer page shows a captured clip and offers the recording as a download. The interactive viewer loads only when you open it.

The `sweep` binary writes CSV and Parquet; `scripts/chart_sweep.py` aggregates with DataFusion when available and writes the README chart.

## Follow one requirement

A bit can flip while a message is in flight. The receiver has to catch that before it adds a reading to its map. [Requirement R1.4](../requirements/r1-fleet-picture.sdoc#L96-L113) says to discard a frame that fails its integrity check, and record it as dropped. In [the receiver](../crates/shoal-protocol/src/node.rs#L135-L162), decoding must succeed before the picture changes. The [arrival handler](../crates/shoal-sim/src/run.rs#L486-L503) records a failed receive as `Corrupt`, not `Delivered`.

The [linked simulator test](../crates/shoal-sim/src/run.rs#L610-L633) forces bit errors and checks that every affected frame is marked corrupt, including frames that finish arriving after the last simulation tick. Its `@relation(R1.4)` marker points back to the requirement. The protocol [unit test](../crates/shoal-protocol/src/node.rs#L600-L610) separately checks that a corrupt frame leaves the observations empty and the sender status unknown.

```sh
cargo test --locked -p shoal-sim a_bit_error_is_discarded_even_when_the_frame_arrives_after_the_end
```

See the [published requirements](https://benracine.github.io/shoal/requirements/) to browse the hazards, requirements, and tests together.

## Diagram source

GitHub and Pages render the Mermaid sequence directly. The component and activity diagrams use PlantUML so they can use UML's own notation. The `.puml` sources are beside their SVGs in `docs/images/`; regenerate both SVGs after editing their sources.

```sh
plantuml -tsvg -nometadata docs/images/shoal-components.puml docs/images/shoal-activity.puml
```

## Deferred

See the [roadmap](roadmap.md) for planned work.

- **Mission ops UI:** the Pages [packing-rule chart](../site/ops.html) shows the experiment. A proposed React console would read the event log or Parquet output.
- **Current-aware routing:** [`route`](../crates/shoal-environment/src/route.rs) plans minimum-time paths on the eddy (`just route` / `route_demo`); the path planner is not used to steer vehicles in the reference run.
- Also deferred: a satellite gateway with a QUIC shore link, delta CRDTs with version vectors, Merkle-tree sync, Kani proofs, expanding mutation testing beyond the protocol receive path, and real ocean data.
