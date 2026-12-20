# Whale-watch direct path through 3D terrain

Does a glider's dive change the path its report can take to shore? Run two depth profiles on the same horizontal tracks. Compare direct reporting and peer relay on each profile. Hold the simulated call times, packet schedule, surfacing fallback and shore deadline fixed.

- Points are in local meters: east, north, depth positive below the surface. The ridge is a finite rectangular footprint with a flat crown. A direct path is blocked if its segment intersects the terrain at or below the crown. A path can cross above the crown or go around either end.
- Evaluate positions at the scheduled transmit time. The two routing policies get the same physical opportunities for a given dive. The depth-profile intervention applies only to the listening glider.
- This is a straight-path obstruction experiment, not an acoustic propagation model. It does not estimate received signal strength or account for refraction, noise, scattering, or reflected paths. A blocked direct path does not imply silence at sea.
- The original three scripted cases remain the regression control and keep their existing schema and output. The separate geometry report gives the four verdicts plus the physical contacts, not a replacement release recording.

Acceptance: test equal horizontal tracks with different depths, a path around the ridge, a crown boundary, reciprocity, and equal available contacts between policies. Re-run the original example and compare the original event ledger. Viewer integration and field calibration are follow-up work.

Run the separate study with `cargo run --locked -p shoal-sim --example whale_watch -- --geometry-study geometry.json`. The report distinguishes depth treatment and routing policy and carries the original event vocabulary; the published viewers deliberately do not consume this experimental format.
