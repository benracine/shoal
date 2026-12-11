# Overview

Shoal is a Rust simulation of underwater gliders tracking a plume. Each glider samples the water it passes through and builds its own estimate of where the plume is. It can share readings with the others, but it has to choose which ones to send.

## The constraint

In the twelve-glider study, a different glider can send every ten seconds. Each waits two minutes for its own turn, but it can pick up messages on the other eleven turns. The [underwater link](https://acomms.whoi.edu/micro-modem/) runs at 80 bits per second in the model. A 32-byte message has room for the sender's status and up to four readings.

## Scope

[Network Partition vs. Independent Loss](reconnect.md) shows why it matters when a message goes missing. [Acoustic Frame Packing](results.md) holds the fleet and ocean fixed and compares three ways of choosing readings. Its results describe that model, not a deployment at sea.

## Reference run

The [reference replay](https://benracine.github.io/shoal/?replay=reference) shows one twelve-hour run. Watch the estimates after the source moves: some gliders are still working with readings from the old plume.

To make a recording locally, use `just sim` and then `just view`. See [Contributing](../CONTRIBUTING.md) for setup.
