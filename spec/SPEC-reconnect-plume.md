# Split, move, and reconnect

Run a separate, repeatable experiment with six virtual gliders on two prescribed sampling tracks. Initially they can share observations. Cut only cross-group links, replace the plume near the second group during the cut, and restore cross-group contact opportunities later. Also run an independent-loss control with the same expected loss due to the cut, over eligible cross-group links. Hold the sampling tracks, seed, loss opportunity, and total frame budget fixed across packing policies.

Use a transparent depth sensitivity model, not an acoustic propagation claim. Each sampler has a triangular dive cycle. Horizontal range is reduced by depth mismatch, and physical range is checked before the experimental loss rule. Run a flat-depth control too.

Compare newest-first, strongest-first, and a peer-summary policy. The summary advertises a compact fingerprint of recent detections. Six summary bytes displace one observation in the same 32-byte frame. A matching fingerprint is only a hint; it never establishes that a peer holds a record. Protect the complete experimental envelope with a checksum. Keep the default Shoal protocol and published sweep unchanged.

Export per-run CSV with observed cross-group deliveries, airtime bytes, fraction of post-reconnect samples without an estimate, and time for a majority of the first group to estimate within 1.5 km of the new plume. A blank recovery time means that threshold was not reached. Export paired Rerun recordings for both loss patterns at the same seed, depth model, and packing rule. Include contact and estimate CSVs. Do not treat this controlled synthetic scenario as field validation.

Publish the same showcase pair (seed 1, depth-cycle, peer-summary) as a single Rerun recording with one elapsed-time cursor. Open it by default from the Rerun page. Show matched west/east maps for both loss patterns and plot west-group error among available estimates and the number of estimates within the existing 1.5 km recovery threshold. Provide jumps to the plume move and scheduled reconnection. Preserve the original reference recording and its captured clip as separate links.
