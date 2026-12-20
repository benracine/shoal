# How we checked it

A packet arriving is not the same thing as evidence arriving. The checks below keep the result from getting ahead of what shore actually knows.

## Same contact opportunities and airtime

[R7.1](../requirements/r7-whale-watch.sdoc#R7-1). [The matched-opportunity test](../crates/shoal-sim/examples/whale_watch.rs#test-opportunities_and_airtime_are_matched) checks the scheduled senders, available receivers, frame timing, and airtime in both runs. It also checks that the direct-only policy does not send frames from one glider to another.

## Apply the order once

[R7.2](../requirements/r7-whale-watch.sdoc#R7-2). [The command-retry test](../crates/shoal-sim/examples/whale_watch.rs#test-command_retries_do_not_reapply_or_complete_evidence) checks that no glider applies the order twice, even with repeated sends. In this run shore learns that the listener applied the order before the call evidence is ready. The recorder treats those as separate events.

## Keep the surface fallback and respect the deadline

[R7.3](../requirements/r7-whale-watch.sdoc#R7-3). [The surface-fallback test](../crates/shoal-sim/examples/whale_watch.rs#test-partition_requires_surface_in_both_arms) checks that both runs can deliver at surfacing when there is no underwater route. [The deadline test](../crates/shoal-sim/examples/whale_watch.rs#test-ship_deadline_is_exclusive) checks three outcomes: a second early counts, exactly on the deadline does not, and missing evidence does not.

## Count original calls, not fragments

[R7.4](../requirements/r7-whale-watch.sdoc#R7-4). [The reassembly test](../crates/shoal-sim/examples/whale_watch_support/evidence.rs#test-only_complete_unique_calls_count) checks that a missing half or repeated fragment does not count as another call, and that a call can be reassembled out of order. [The window test](../crates/shoal-sim/examples/whale_watch_support/evidence.rs#test-inclusive_window_uses_observation_time) uses the time the glider heard each call, not delivery time. [The observer test](../crates/shoal-sim/examples/whale_watch_support/evidence.rs#test-observers_do_not_combine_counts) checks that complete calls from different gliders are not combined to meet the threshold.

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

## Verify the published result

`just whale` prints when shore had enough evidence in each run. It checks the result against a copy reviewed in the repository. It does not need a viewer or a running server.

For an independent comparison with Pages, download the [release receipt](../whale-deadline-receipt.json) and the [published ledger](../whale-recording.json). Check out the commit in the receipt’s `build.commit` field, run `just whale`, then compare your audit with both downloaded files:

```sh
python3 scripts/verify_whale_result.py output/whale/whale-evidence.json \
  --release whale-deadline-receipt.json whale-recording.json
```

The check rejects a receipt from another commit or a published ledger that does not match its receipt. It compares the deadline and all six result times, not the bytes in the native viewer recording.
