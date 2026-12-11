# Overview

What happens when a plume moves and half the fleet can’t hear the other half? Start with [the six-glider replay](walkthrough.md). Then see how different ways of packing a 32-byte message fare in the [twelve-glider sweep](results.md).

## The constraint

The model uses an [80-bit-per-second acoustic link](https://acomms.whoi.edu/micro-modem/). One glider can transmit at a time. Each gets 32 bytes about once every two minutes, and a frame can be lost. While submerged, a glider estimates the plume's location from its own readings and the frames it receives. No central controller gives the fleet a common estimate.

## Scope

The [scenario](scenario.md) explains the three packing rules and how the runs were scored. It is one simulated ocean and one fleet configuration. The comparison does not establish which rule would work best on a real deployment.

## Reference run

The [hosted replay](https://benracine.github.io/shoal/?replay=reference) shows one twelve-hour run. Watch the estimates after the plume moves to a new source. Some gliders are still working from readings of the old plume. This recording shows one run; the chart summarizes the full sweep.

To make a recording locally, use `just sim` and then `just view`. See [Contributing](../CONTRIBUTING.md) for setup.
