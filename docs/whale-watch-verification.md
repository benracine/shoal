# How we checked it

A packet arriving is not the same thing as evidence arriving. The checks below keep the result from getting ahead of what shore actually knows.

| Requirement | What the tests check |
| --- | --- |
| [R7.1](../requirements/r7-whale-watch.sdoc#R7-1): same contact opportunities and airtime | `opportunities_and_airtime_are_matched` checks every scheduled sender and available receiver, frame timing and the direct-only policy. |
| [R7.2](../requirements/r7-whale-watch.sdoc#R7-2): apply the order once | `command_retries_do_not_reapply_or_complete_evidence` checks that repeat packets do not reapply the order. An acknowledgment cannot fill in a missing call. |
| [R7.3](../requirements/r7-whale-watch.sdoc#R7-3): keep the surface fallback and respect the deadline | `partition_requires_surface_in_both_arms` checks the fallback. `ship_deadline_is_exclusive` checks just before the deadline, exactly at it, and no delivery. |
| [R7.4](../requirements/r7-whale-watch.sdoc#R7-4): count original calls, not fragments | `only_complete_unique_calls_count`, `inclusive_window_uses_observation_time`, and `observers_do_not_combine_counts` check missing, repeated and out-of-order pieces, the timing window and observer identity. |

The [whale-watch requirements](../requirements/r7-whale-watch.sdoc) include links back to the source and verification. [All project requirements](../requirements/) also cover the earlier experiments.

## Reproduce the comparison

```sh
cargo test --locked -p shoal-sim --example whale_watch
mkdir -p output/whale
cargo run --locked -p shoal-sim --example whale_watch -- output/whale/whale-recording.json output/whale/whale-watch.rrd
python3 scripts/check_whale_recording.py output/whale/whale-recording.json
```

The [recording audit](../scripts/check_whale_recording.py) computes the outcomes again from the event ledger. It checks which links were available, what was delivered, and when shore had enough evidence in all six runs. The 42:00 deadline is part of the experiment, not a safety rule for real operations. These tests verify the model and the export; they don’t validate the model against data from the ocean.

<!-- WHALE_VERIFICATION_ARTIFACTS -->
