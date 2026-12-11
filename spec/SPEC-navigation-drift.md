# Spec: Navigation drift

## Question

How much does a shared plume estimate move when every glider samples the same water as before but tags readings with its estimated position?

## Comparison

Run one three-hour sampling scenario under three conditions: perfect position, dead reckoning from the launch fix, and the same dead reckoning with an exact GPS fix each hour. Every run uses the same real positions, concentrations, plume, and broadcast order. Each glider integrates its known motion through the water but omits the actual eddy current from its position estimate. This is a sensitivity test for a fully unmodeled current, not a calibrated navigation error model.

Gliders sample at true positions but encode positions from their navigator in their statuses and observations. A fix corrects the current position, not tags already sent. The experiment uses the existing frame codec and local plume estimator; all broadcasts arrive immediately so acoustic loss and propagation do not confound the comparison. Track motion is prescribed and never steered by the estimated position.

## Evidence

The standalone binary writes a CSV with true and reported coordinates, concentration, fix status, individual plume error, and fleet disagreement. A Rerun recording has a map of true and reported positions beside three plots: position error, plume error, and fleet disagreement. Missing estimates remain blank in the CSV and do not count as zero error or agreement. The reference sim, reconnect experiment, and their recordings are unchanged.

## Sensitivity checks

As a separate export, impose equal tag-drift magnitudes with aligned or spread directions while preserving truth, or add independent bounded position errors to the hourly fixes. Alternate directions and GPS offsets must never change the sampled water or the contact schedule. Summarize the resulting navigation and plume errors, agreement, and sample availability in a separate CSV; the original recording and samples must be unchanged.
