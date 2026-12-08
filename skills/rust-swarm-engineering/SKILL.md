---
name: rust-swarm-engineering
description: >-
  Writes Rust for this workspace under its safety-critical-strict lints:
  sans-IO protocol design, deterministic simulation, Rerun logging
  conventions, and the test ladder (unit, proptest, Kani, cargo-mutants).
  Use when writing, reviewing, or refactoring any Rust in crates/, adding a
  crate or dependency, fixing clippy errors, or designing networking,
  sync, or simulation code.
---

# Rust Swarm Engineering

## Workspace shape

- One crate per domain concept, each pure: no I/O, no logging, no
  randomness without an injected seed.
  - `crates/shoal-environment`: `Vec2`, currents, plume truth.
  - `crates/shoal-vehicle`: vehicle state, sensing, behavior. Depends on
    environment, never the reverse.
- Protocol crates (sync, codecs, CRDTs) are **sans-IO**: functions take
  bytes or events plus "now", and return bytes, events, and the next
  wake-up time. No sockets, clocks, threads, or async inside.
- `crates/shoal-sim`: the deterministic discrete-event driver and the only
  place that touches Rerun. A future gateway crate wraps the same protocol
  in quinn.
- Shared versions and lints live in the root `Cargo.toml`. Each crate sets
  `[lints] workspace = true` and uses `dep.workspace = true`.

## Living with the lints

The config denies `unwrap`, `expect`, `panic`, indexing, `as` casts,
unchecked integer arithmetic, `print*`, and missing docs. Write code that
passes; do not reach for suppressions first.

| Instead of | Write |
| --- | --- |
| `v[i]` | `v.get(i)` and handle `None`, or iterate |
| `x as f32` | `f32::from(x)`, `u32::try_from(x)?`, or a named helper |
| `a + b` on integers | `checked_add`, `saturating_add`, or `wrapping_add` |
| `opt.unwrap()` | `let Some(x) = opt else { return ... };` or `?` |
| `println!` | Rerun log, or return data to the caller |
| `a == b` on floats | tolerance helper (see the numerical skill) |

Errors: one `enum` per crate boundary with `thiserror`-style manual
`Display` impls; no `Box<dyn Error>` in libraries. Binaries may return
`anyhow`-style errors only from `main`.

Suppressions use `#[expect(lint, reason = "...")]` on the smallest item,
never `allow`, never crate-wide. A reason that only restates the lint name
is not a reason.

## Determinism

- One seeded RNG per run, passed down explicitly. Derive per-vehicle
  streams from `(seed, vehicle_id)`; never share mutable RNG across
  components in iteration-order-dependent ways.
- No `HashMap`/`HashSet` iteration where order reaches output; use
  `BTreeMap` or sort first.
- Sim time is an integer (`u64` milliseconds) newtype; floats are for
  physics, never for ordering events. Ties in the event queue break on a
  sequence number.
- Transcendental float functions (`exp`, `sin`) may differ across
  platforms. If a test compares event-log hashes across OSes, route them
  through the `libm` crate.
- A determinism test runs a scenario twice and compares event-log hashes.

## Rerun conventions

- Entity paths: `ocean/...` (spatial truth), `fleet/v{id}/...`
  (per-vehicle state and belief), `net/...` (messages, links, drops),
  `sync/...` (merges, digests, divergence), `metrics/...` (scalars).
- Timelines: `sim_time` always; add `step` when stepping matters.
- Static data (bathymetry, current field, link ranges) goes in
  `log_static`.
- Colors carry meaning consistently: green tracking, white searching,
  link type by hue, dropped messages red.
- Ship a blueprint with every recording; nobody should have to arrange
  panels to understand a run.
- Logging is a pure function of sim state: `fn log_step(rec, &World)`.
  Keep it out of model and protocol crates.

## Test ladder

1. **Unit tests** beside the code, `#[cfg(test)] mod tests`, every assert
   with a message.
2. **proptest** for laws: CRDT merge is commutative, associative,
   idempotent; codecs round-trip; sync converges for arbitrary message
   orderings and drops.
3. **Kani** for bounded proofs of merge laws and codec bounds on integer
   types. Kani has no async and weak float support; keep proof targets
   integer-only.
4. **cargo-mutants** on protocol crates; surviving mutants mean missing
   asserts.
5. Each test that verifies a requirement carries
   `/// @relation(<UID>, scope=function)` (see the requirements skill).

## Before finishing

Run `just ci` (or `cargo fmt --all --check` then
`cargo clippy --workspace --all-targets -- -D warnings` then
`cargo test --workspace`) and fix everything. Build output lives outside
Dropbox via `.cargo/config.toml`; do not change that.
