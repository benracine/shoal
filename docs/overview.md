# Overview

Shoal is a simulation of twelve underwater gliders tracking a drifting chemical plume. It compares three ways to decide which readings to send when the whole fleet shares one slow acoustic channel.

## The constraint

The model uses an [80-bit-per-second acoustic link](https://acomms.whoi.edu/micro-modem/). One glider can transmit at a time. Each gets 32 bytes about once every two minutes, and a frame can be lost. While submerged, a glider estimates the plume's location from its own readings and the frames it receives. No central controller gives the fleet a common estimate.

## Scope

The experiment changes the rule for packing those 32 bytes and the probability of frame loss. Across 100 seeds at each of four loss rates, the rule that prioritizes useful readings per byte had the lowest median error. Its lead over sending the newest readings was small. See [Scenario](scenario.md) for the setup and [Results](../site/ops.html) for the measurements and their limits.

## Reference run

The [hosted replay](https://benracine.github.io/shoal/) shows one twelve-hour run. Watch what happens to the vehicles' estimates when the simulated plume is replaced. The replay also shows last-known positions and frame deliveries. The comparison on the Results page comes from the sweep, not this recording.

To make a recording locally, use `just sim` and then `just view`. See [Contributing](../CONTRIBUTING.md) for setup.
