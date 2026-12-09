# Overview

The packing problem on an 80 bps channel, why this demo exists, the 100-seed result, and how to run a recording. Fleet mix and timing live in the [scenario](scenario.md). The system map is in [architecture](architecture.md). Playback stays on the [hosted site](https://benracine.github.io/shoal/).

## The constraint

Twelve underwater gliders share one acoustic channel at **[80 bits per second](https://acomms.whoi.edu/micro-modem/)** (WHOI Rate-0 style). Each turn carries 32 bytes. Frame loss can reach 50%. After they dive there is no control room and no boss in the water.

Radio does not work through seawater, so the fleet takes turns on sound. Noise, echoes, and distance drop many frames ([why](scenario.md#how-they-talk)). Roles are fixed before launch: who surveys, who chases. Each vehicle builds its own fleet picture from local sensing and whatever peer data arrives.

On each turn a glider must choose which observations fit in those 32 bytes so peers can still track a drifting plume. The project is named **shoal** for a fish group that keeps formation without a leader.

## Why this demo exists

Multi-vehicle work underwater hits a recurring limit: acoustic links are slow, lossy, and half-duplex (one speaker at a time), yet the vehicles still need a shared environmental picture. Field and research programs use that picture for plume tracking, spill mapping, and survey handoff when radio is unavailable. This project isolates one slice of the problem. Given a fixed 32-byte budget and realistic frame loss, which packing rule keeps each vehicle's plume estimate closest to truth?

It is a deterministic simulation with field-reported channel numbers, not a claim that any one modem or mission is reproduced end to end. The [research notes](research.md) mark what is in the model versus deferred.

## What you watch

A twelve-hour reference run places four trackers and eight surveyors on a 10 km square ocean. A steady eddy advects a patchy plume that is replaced every four hours. Trackers hold one heading for a three-hour dive, then steer from their own strongest reading or estimate. Surveyors keep a survey line and sample what they cross. You can replay the ocean, each vehicle's picture error, status age, and channel outcomes in [Rerun](https://rerun.io/) on the [hosted viewer](https://benracine.github.io/shoal/).

## Result

Across 100 seeds and four frame-loss rates, **value per byte** keeps median picture error lowest. Round-robin is roughly twice as far from the truth. Freshest-first is close but still behind. The sweep chart and packing diagrams live on the [GitHub README](https://github.com/benracine/shoal#shoal) and the [strategy board](https://benracine.github.io/shoal/ops.html).

## Run

```sh
just sim    # 12 h scenario → output/shoal.rrd
just view   # open in the Rerun web viewer
just sweep  # CSV + Parquet across seeds and loss rates
just chart  # refresh the README chart
```
