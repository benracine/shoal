# How the messages move

Shore issues one order: send possible whale calls ahead of routine survey data. The gliders do the listening themselves. What changes between the runs is how the order and the gliders’ evidence travel, not who is in charge or what the listener hears.

## The order goes out

The shore gateway transmits according to a fixed schedule. In the direct-only run a glider receives the order only when it can hear the gateway. With peer relay, a glider that gets the order can keep a copy and forward it in a later slot. If the listener receives the order, it applies it once. Its acknowledgment can travel back separately, so shore can learn that the order was applied without receiving any whale evidence.

## Evidence comes back

The listener records the same calls in both runs, whether or not it receives the order. A call is split across two frames. Shore uses the original observer, call ID, and fragment number to put the pieces back together. It retains the observation time even if the fragments arrive out of order. Three complete calls from that observer, within a 15-minute observation window, make the recording ready for human review. If the listener has no underwater path, it still uploads when it surfaces.

## Where to read the code

- [The recorder](../crates/shoal-sim/examples/whale_watch.rs) steps through each case, schedules sends, and records deliveries. Start with `simulate`, then follow `deliver`.
- [The evidence ledger](../crates/shoal-sim/examples/whale_watch_support/evidence.rs) counts distinct complete calls and checks their original observation times.
- [The browser replay](https://github.com/benracine/shoal/blob/main/site/bevy/whale-timeline.mjs) reads the recorded events. The [Rerun export](../crates/shoal-sim/examples/whale_watch_support/rrd.rs) writes the same run’s evidence and order receipts onto one timeline. Neither viewer runs the experiment again.

Next: [How we checked it](whale-watch-verification.md).
