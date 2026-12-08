# Roadmap

Two weeks to one result: which sending strategy keeps the fleet's picture
closest to the truth on an 80 bps acoustic channel. The channel and the
strategies come first; the ocean stays as it is. Moves to GitHub Issues
once the repo is public.

## Done

- [x] Plume sim with a Rerun recording, blueprint layout, and 1200x
  playback
- [x] Strict clippy and rustfmt
- [x] Requirements written to INCOSE/EARS and traced to tests

## Next

- [ ] **Repo:** local CI script mirrored in GitHub Actions; public GitHub
  repo, CI green on push
- [ ] **Crates:** split `swarm-core` into `shoal-environment` and
  `shoal-vehicle`, rename `swarm-sim` to `shoal-sim` (and `swarm.rrd` to
  `shoal.rrd`); move fleet stepping into the sim; 12 vehicles
- [x] **Event sim:** seeded discrete-event core with integer sim time;
  determinism test (same seed, same event-log hash)
- [x] **Channel:** round-robin slots, 32-byte frames, loss, range; Rerun
  shows each transmission as an arrow, drops in red, and channel occupancy
- [x] **Shared picture:** observation map and status registers; each
  vehicle estimates the plume from its own copy; picture error and status
  age charts; stale beliefs faded
- [x] **Strategies:** round-robin, freshest-first, and value per byte
- [ ] **Result:** seed sweep in CI writes Parquet; DataFusion produces
  picture error and bytes vs. loss rate per strategy; chart in the README
- [ ] **Decision records:** fill in the three ADRs
- [ ] **First five minutes:** README leads with the result, a one-click
  hosted recording of one revealing seed, and a GIF

## Later, maybe

See [ARCHITECTURE.md](ARCHITECTURE.md#out-of-scope). Nothing here starts
before the result above ships.
