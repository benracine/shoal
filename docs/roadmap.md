# Roadmap

What is next after the shipped baseline, and what stays deferred. The open question is which sending strategy keeps the fleet's picture closest to the truth on an 80 bps acoustic channel. The handoff is in the sim. The 100-seed chart and the Rerun GIF live on the README.

Tracked on GitHub: open issues are [next](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Anext) and [later](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Alater); the issue audit trail for shipped work is closed under [done](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aclosed+label%3Adone).

What the fleet *is* lives in [architecture](architecture.md) and the [scenario](scenario.md). Normative "shall" statements and their tests live in [requirements](../requirements/). Why the big choices hold belongs in [decisions](adr/) (author-owned). This page is only the queue: next, then later.

## Shipped (baseline)

The reference sim, channel, shared picture, three packing strategies (including informed-minority boost on value-per-byte), plume handoff, hosted Rerun playback, and the 100-seed README chart are in. Do not keep a finished checklist here; close the issue under `done` and fold lasting description into architecture, scenario, or requirements instead.

## Next

- [ ] **Decisions:** fill in the three ADR drafts ([#2](https://github.com/benracine/shoal/issues/2))

## Later, maybe

See [Architecture · deferred](architecture.md#deferred). Thin footholds already landed where noted.

- [ ] **Depth:** glider yo-yo sensing; one extra byte per observation ([#4](https://github.com/benracine/shoal/issues/4))
- [ ] **Modem sound:** short pitch-shifted clips of a WHOI Rate-0 style packet in the Rerun timeline
- [ ] **Mission ops (React):** grow the Pages [strategy board](https://benracine.github.io/shoal/ops.html) into a React console over the event log / Parquet (Firefly-style ground software)
- [ ] **Current-aware steering:** wire [`shoal-environment::route`](../crates/shoal-environment/src/route.rs) into surveyor / dive planning and show the path in Rerun (Sofar-style route cost)
