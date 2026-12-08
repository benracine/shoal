# Roadmap

Two weeks to one result: which sending strategy keeps the fleet's picture closest to the truth on an 80 bps acoustic channel. The handoff is in the sim. Next is the seed-sweep chart. Depth waits until that result exists.

## Done

- [x] Plume sim with a Rerun recording, blueprint layout, and 1200x playback
- [x] Strict clippy and rustfmt
- [x] Requirements written to INCOSE/EARS and traced to tests
- [x] **Repo:** local CI script mirrored in GitHub Actions; public repo at `benracine/shoal`, CI green on push
- [x] **Crates:** `shoal-environment`, `shoal-vehicle`, `shoal-protocol`, and `shoal-sim`; 12 vehicles
- [x] **Event sim:** seeded discrete-event core with integer sim time; determinism test (same seed, same event-log hash)
- [x] **Channel:** round-robin slots, 32-byte frames, loss, range; Rerun shows each transmission as an arrow, drops in red, and channel occupancy
- [x] **Shared picture:** observation map and status registers; each vehicle estimates the plume from its own copy; picture error and status age charts; stale beliefs faded
- [x] **Strategies:** round-robin, freshest-first, and value per byte
- [x] **Source handoff:** one plume dies and another appears at least 4 km away; the estimate follows the heavier recent detections, so it leaves the corpse instead of aiming at the gap
- [x] **Dive heading:** a tracker holds its heading for 3 hours and aims the next dive at its own strongest sample, or at its estimate if it never detected the plume
- [x] **Patchy plume:** the plume is several rises, not one smooth blob
- [x] **Pages:** GitHub Actions publishes a static site on each push to main. StrictDoc HTML for the requirements, the markdown docs, and `shoal.rrd` built in CI (the file stays gitignored). The page embeds Rerun 0.45 beside the recording on the same origin. A link to `app.rerun.io` with the Pages URL does not work: Pages sends no cross-origin header, which is why `just view` still runs a local server

## Next

- [ ] **Result:** seed sweep in CI writes Parquet; DataFusion produces picture error and bytes vs. loss rate per strategy; chart in the README
- [ ] **Decision records:** fill in the three ADRs (all still drafts)
- [ ] **First five minutes:** README leads with the chart, the Pages link, and a GIF

## Later, maybe

See [ARCHITECTURE.md](ARCHITECTURE.md#out-of-scope). Nothing here starts before the result above ships.

- [ ] **Depth:** a glider yo-yo that senses the plume only while it crosses the layer. One extra byte per observation, so a 32-byte frame holds three. Low priority. A 3D view of the same plane changes nothing the chart measures.
