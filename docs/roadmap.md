# Roadmap

What is next after the shipped baseline, and what stays deferred. Tracked on GitHub as [next](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Anext), [later](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Alater), and closed [done](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aclosed+label%3Adone). The fleet itself lives in [architecture](architecture.md) and [scenario](scenario.md); normative "shall" statements in [requirements](../requirements/).

## Shipped (baseline)

The reference sim, channel, shared picture, three packing strategies (including informed-minority boost on value-per-byte), plume handoff, hosted Rerun playback, and the 100-seed README chart are in. Do not keep a finished checklist here; close the issue under `done` and fold lasting description into architecture, scenario, or requirements instead.

## Next

- [ ] **Decisions:** fill in the three ADR drafts ([#2](https://github.com/benracine/shoal/issues/2))

## Later, maybe

See [Architecture · deferred](architecture.md#deferred). Thin footholds already landed where noted.

- [ ] **Depth:** glider yo-yo sensing; one extra byte per observation ([#4](https://github.com/benracine/shoal/issues/4))
- [ ] **Modem sound:** short pitch-shifted clips of a WHOI Rate-0 style packet in the Rerun timeline
- [ ] **Mission ops (React):** grow the Pages [Results](../site/ops.html) board into a React console over the event log / Parquet (Firefly-style ground software)
- [ ] **Current-aware steering:** wire [`shoal-environment::route`](../crates/shoal-environment/src/route.rs) into surveyor / dive planning and show the path in Rerun (Sofar-style route cost)
