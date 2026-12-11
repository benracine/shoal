# Spec: Moving the source of a passive plume

## Question

When a source stops releasing material at one location and starts at another, what happens to the old release? Compare material history against an abrupt reset without changing the existing Shoal runs.

## Model

Use a deterministic two-dimensional passive tracer over Shoal's prescribed eddy current. Inject an equal-mass Gaussian puff every 60 seconds at a fixed source. At 30 minutes switch injection to a second fixed source 750 m east. Advance the existing puffs before each new release. The source switch does not move, relabel, or remove any old puff. A matched reset control uses the same releases, discarding pre-switch material at the switch.

Each puff has a center in meters, an isotropic variance in square meters, and a fixed mass in kilograms. Advance the center with the local current. Increase variance by twice the effective diffusivity times the step duration. Evaluate areal concentration as the sum of Gaussian mass densities. Diffusion reduces peak concentration without removing mass. No chemical decay, vertical mixing, shear deformation, or boundary physics. The displayed window does not limit the puffs.

## Physical quantities

Use single-precision SI quantities for tracer mass, horizontal variance, diffusivity, step duration, and areal mass density. The Gaussian exponent is dimensionless. Keep numeric operation order and fused updates so probe values, paired track samples, and replay colors stay unchanged. Convert to kilograms and milligrams per square meter only at reporting boundaries. The reference scenario’s unitless sensor strength is unchanged.

## Evidence

Record the old and new materials side by side with the reset control on one timeline using the same color scale. Export mass and areal concentration at fixed probes at each release. Verify conservation at the switch, independent current motion of existing material, decrease in peak with spreading, and the comparison's identical post-switch releases. Do not replace the curved plume in the baseline or reconnect experiments.

The hosted Docs page appears under Follow-up experiments and in Chapters, outside the sequential reading path. A Pages build that packages the recording offers the paired Rerun recording and probe CSV as downloads; docs-only builds still explain how to reproduce them.

## Sensitivity check

Build a separate transect through the original midpoint at 40 minutes. Hold centers fixed between the two added-shear cases and compare circular puffs with mass-normalized elliptical puffs stretched by the added linear shear. Keep the release schedule, diffusion, and old/new source identities. Record retained and reset amounts every 25 m; this check does not overwrite the baseline plot, recording, or probe CSV.

## Samples along glider tracks

Use two prescribed glider tracks crossing the source corridor in opposite directions at a fixed 0.3 m/s ground speed. Sample the same existing puffs every 60 seconds at the same locations in both histories. Before the switch, reports must agree; afterward, any retained-minus-reset difference must be the contribution from the old source. These analytic control paths are not the fleet’s published tracks. The samples are ideal areal density values, not a sensor, vehicle, or scoring model. Export a separate `track-samples.csv` with `cargo run --release --locked -p shoal-sim --bin passive_plume -- --tracks-only`; do not overwrite the fixed-probe CSV or either replay.
