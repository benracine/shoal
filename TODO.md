# TODO

> **Mission:** decide what an ocean robot fleet should say when it can
> barely talk. Twelve gliders take turns on one 80 bps acoustic channel:
> one 32-byte frame per 10 s slot, so each vehicle speaks every 2 minutes,
> and up to half the frames are lost. A deterministic Rust
> sim measures how far each vehicle's picture of a drifting plume strays
> from the truth under each sending strategy. Every message, drop, and stale
> belief replays in Rerun. 2 weeks.
>
> **#1 rule:** Rerun and rich UIs tell the whole story at a glance.

## Decisions

- **Core question:** what to send, not whether state converges.
  Convergence demos are common; a channel this tight forces real choices.
  The CRDT merge is plumbing, not the headline.
- **Top priority:** Rerun and rich UIs tell the whole story easily (P0).
  A viewer should grasp what happened, and why, without reading code or
  logs. No task is done until its state shows up in playback.
- **Channel:** one shared half-duplex acoustic channel, round-robin time
  slots of 10 s, 32-byte frames, 0 % to 50 % loss, limited range. This is
  the hard part, so it is modeled first and modeled carefully.
- **Shared state:** a grow-only map of plume observations plus
  last-writer-wins status per vehicle (position, health).
- **Strategies compared:**
  - **Round-robin:** send the next unsent item in a fixed order.
  - **Freshest-first:** send the newest observations.
  - **Value per byte:** send what most reduces the receiver's picture error
    per byte, given what the sender believes the receiver already has.
- **Honest staleness:** every belief carries its age. Stale data is shown
  as stale (faded, labeled) in Rerun, never as current.
- **Metrics:** picture error (distance from each vehicle's plume estimate
  to the true plume center), status age, and bytes sent.
- **Determinism:** single-threaded, seeded discrete-event simulator with
  integer sim time. Protocol code is sans-IO.
- **Results:** CI runs a seed sweep (strategy, loss rate), writes Parquet,
  and DataFusion SQL produces the one chart in the README.
- **Ocean:** deliberately simple (one eddy, one Gaussian plume), and the
  README says so. Twelve underwater gliders, one type.
- **Judgment on record:** three short decision records in `docs/adr/`,
  written by Ben: CRDT merge vs. consensus, own simulator vs. turmoil, and
  value-per-byte scheduling.
- **Traceability:** TODO.md is informal. StrictDoc requirements trace to the
  tests that verify them, checked in CI.
- **Hosting:** public GitHub repo; GitHub Pages serves curated `.rrd`
  recordings and results. The README is the front page.
- **History:** small, honest commits from day one; the README says how AI
  was used.
- **Cut, on purpose:** React console, satellite gateway and QUIC shore link,
  delta CRDTs with version vectors, Merkle trees, Kani, real ocean data.
  Revisit only after the core result ships.
- **Timeline:** 2 weeks.

## Reference numbers

From research; the acoustic numbers drive the channel model now, the rest
only if a cut item returns.

- **Acoustic comms:** 32–256 byte frames, 80 bps to ~5 kbps, 20–50% loss,
  ~0.67 s/km latency, one shared half-duplex channel (TDMA slots ~10 s),
  2–6 km range, energy cost per message
- **Satellite comms:** Iridium SBD, 340 B up / 270 B down, 10–30 s latency;
  gliders only receive commands when they surface
- **Vehicle physics:** gliders 0.25–0.35 m/s, heading changes only at dive
  boundaries (every 3–6 h), can't beat currents over ~0.4 m/s, position
  uncertainty grows while submerged
- **Environment:** plume tens of km long, ~2 km wide, drifting 0.05–0.3 m/s,
  patchy rather than a smooth blob

## Stack

- **Sim and protocol:** Rust; a hand-written, single-threaded, seeded
  discrete-event simulator; sans-IO protocol crates.
- **Story and results:** [Rerun](https://rerun.io/) recordings;
  [Arrow](https://arrow.apache.org/) / Parquet and
  [DataFusion](https://datafusion.apache.org/) for seed-sweep results.
- **Assurance:** [proptest](https://github.com/proptest-rs/proptest),
  [cargo-mutants](https://mutants.rs/), StrictDoc.
- **Tooling:** just, strict clippy, markdownlint, GitHub Actions and Pages.

## Requirements

Source of truth: [`requirements/`](requirements/) (StrictDoc `.sdoc` files,
one per L1 requirement). Browse with `strictdoc server requirements`.
Frozen until the code catches up: add a requirement only alongside the
test that verifies it.

- Written to INCOSE rules with EARS patterns (see the
  `writing-incose-requirements` skill).
- L1 requirements cite a source: the mission, a target employer, or a
  hazard. Every other requirement has exactly one parent.
- Every implemented leaf is verified by at least one passing test, linked
  with an `@relation` marker in the test. CI fails on an untested leaf.

## Done

- [x] **MVP:** `just sim` writes `swarm.rrd`; `just view` shows vehicles
  finding and following a drifting plume in the Rerun web viewer, with a
  blueprint layout and 1200x playback
- [x] Strict clippy and rustfmt config
- [x] Requirements rewritten to INCOSE/EARS and traced to tests
- [x] Project skills: INCOSE requirements, Rust conventions, numerical
  optimization

## Tasks

Build order. The channel and the strategies come first; the ocean stays as
it is.

- [ ] **T1 Repo:** public GitHub repo; local CI script mirrored in GitHub
  Actions, green on push
- [ ] **T2 Crates:** split `swarm-core` into `swarm-environment` and
  `swarm-vehicle`; move fleet stepping into the sim; 12 vehicles
- [ ] **T3 Event sim:** seeded discrete-event core with integer sim time;
  determinism test (same seed, same event-log hash)
- [ ] **T4 Channel:** round-robin slots, 32-byte frames, loss, range;
  Rerun shows each transmission as an arrow, drops in red, and channel
  occupancy over time
- [ ] **T5 Shared picture:** observation map and status registers; each
  vehicle estimates the plume from its own copy; picture error and status
  age charts; stale beliefs faded
- [ ] **T6 Strategies:** round-robin, freshest-first, and value per byte
- [ ] **T7 Result:** seed sweep in CI writes Parquet; DataFusion produces
  picture error and bytes vs. loss rate per strategy; chart in the README
- [ ] **T8 Decision records:** Ben writes the three ADRs
- [ ] **T9 First five minutes:** README leads with the result, a one-click
  hosted recording of one revealing seed, and a GIF
