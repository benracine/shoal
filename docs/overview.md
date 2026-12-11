# Overview

Shoal is a Rust simulation of underwater gliders tracking a plume. Each glider samples the water it passes through and builds its own estimate of where the plume is. It can share readings with the others, but it has to choose which ones to send.

## The constraint

One glider can talk at a time over the [80-bit-per-second acoustic link](https://acomms.whoi.edu/micro-modem/). In the twelve-glider study, each gets a turn every two minutes. A 32-byte message holds the sender's status and up to four readings. A glider can miss a message entirely if it's out of range.

## Scope

The [six-glider replay](walkthrough.md) shows why it matters when a message goes missing. The [twelve-glider study](results.md) holds the fleet and ocean fixed and compares three ways of choosing readings. Its results describe that model, not a deployment at sea.

## Reference run

The [reference replay](https://benracine.github.io/shoal/?replay=reference) shows one twelve-hour run. Watch the estimates after the source moves: some gliders are still working with readings from the old plume.

To make a recording locally, use `just sim` and then `just view`. See [Contributing](../CONTRIBUTING.md) for setup.
