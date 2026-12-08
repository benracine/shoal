# Roadmap

Two weeks to one result: which sending strategy keeps the fleet's picture closest to the truth on an 80 bps acoustic channel. The handoff is in the sim. The ten-seed chart is in the README; scale the sweep and ship the GIF next.

Tracked on GitHub: open issues are [next](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Anext) and [later](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Alater); shipped work is closed under [done](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aclosed+label%3Adone).

## Done

- [x] Plume sim with a Rerun recording, blueprint layout, and watchable playback ([#5](https://github.com/benracine/shoal/issues/5))
- [x] Strict clippy and rustfmt ([#6](https://github.com/benracine/shoal/issues/6))
- [x] Requirements written to INCOSE/EARS and traced to tests ([#7](https://github.com/benracine/shoal/issues/7))
- [x] **Repo:** local CI script mirrored in GitHub Actions; public repo at `benracine/shoal` ([#8](https://github.com/benracine/shoal/issues/8))
- [x] **Crates:** `shoal-environment`, `shoal-vehicle`, `shoal-protocol`, and `shoal-sim`; 12 vehicles ([#9](https://github.com/benracine/shoal/issues/9))
- [x] **Event sim:** seeded discrete-event core with integer sim time; determinism test ([#10](https://github.com/benracine/shoal/issues/10))
- [x] **Channel:** round-robin slots, 32-byte frames, loss, range; Rerun shows each transmission ([#11](https://github.com/benracine/shoal/issues/11))
- [x] **Shared picture:** observation map and status registers; picture error and status age charts ([#12](https://github.com/benracine/shoal/issues/12))
- [x] **Strategies:** round-robin, freshest-first, and value per byte ([#13](https://github.com/benracine/shoal/issues/13))
- [x] **Source handoff:** replacement at least 4 km away; estimate leaves the corpse ([#14](https://github.com/benracine/shoal/issues/14))
- [x] **Dive heading:** three-hour held heading from the vehicle's own samples ([#15](https://github.com/benracine/shoal/issues/15))
- [x] **Patchy plume:** several rises, not one smooth blob ([#16](https://github.com/benracine/shoal/issues/16))
- [x] **Pages:** hosted recording with embedded Rerun 0.45 ([#17](https://github.com/benracine/shoal/issues/17)) — [benracine.github.io/shoal](https://benracine.github.io/shoal/). The workflow only rebuilds when sim/site/requirements change, so README-only pushes do not restart the recording.
- [x] **Result:** seed sweep writes CSV/Parquet; chart in the README ([#1](https://github.com/benracine/shoal/issues/1)) — ten-seed chart shipped; scale to 100 seeds for R1.2/R3.2 Analysis

## Next

- [ ] **Decision records:** fill in the three ADR drafts ([#2](https://github.com/benracine/shoal/issues/2))
- [ ] **First five minutes:** README leads with an animated SVG preview (`just preview`); still want a captured Rerun GIF ([#3](https://github.com/benracine/shoal/issues/3))
- [ ] **Scale the sweep:** 100 seeds for the Analysis claims in R1.2 / R3.2

## Later, maybe

See [Architecture · deferred](ARCHITECTURE.md#deferred). Thin footholds already landed where noted.

- [ ] **Depth:** glider yo-yo sensing; one extra byte per observation ([#4](https://github.com/benracine/shoal/issues/4))
- [ ] **Modem sound:** short pitch-shifted clips of a WHOI Rate‑0 style packet in the Rerun timeline
- [x] **Informed-minority packing:** Couzin-style prior so detections from vehicles currently in the plume outrank equal-weight silence in value-per-byte (`Node::value` applies `informed_minority_boost`)
- [ ] **Mission ops (React):** grow the Pages [mission board](https://benracine.github.io/shoal/ops.html) into a React console over the event log / Parquet (Firefly-style ground software)
- [ ] **Current-aware steering:** wire [`shoal-environment::route`](crates/shoal-environment/src/route.rs) into surveyor / dive planning and show the path in Rerun (Sofar-style route cost)
