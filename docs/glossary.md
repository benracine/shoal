# Glossary

Look up a term from the docs or replay. The [Subject index](subject-index.md) points to longer explanations.

## Acoustic link

A connection that sends data through water as sound. Shoal models one shared link at 80 bits per second. See [How they talk](scenario.md#how-they-talk).

## Bidirectional traceability

The ability to go from a requirement to its verification check and from the check back to the requirement. A trace link tells you what a test covers, not whether it passed. See [Follow one requirement](principles.md#follow-one-requirement).

## Broadcast

One transmission to any glider that can hear it. The same frame may reach one glider and miss another. See [One frame, from sender to receiver](architecture.md#one-frame-from-sender-to-receiver).

## Checksum

A small value calculated from the frame bytes and checked again by the receiver. Shoal uses it to catch corruption. A matching checksum does not prove who sent the frame. See [Two frame failure modes](principles.md#two-frame-failure-modes).

## Corruption

A frame arrives with changed bits. In the reference scenario the model can flip one bit on a frame that would otherwise make it through. See [Scenario defaults](scenario.md#defaults).

## Deterministic simulation

A simulator that gives the same event log when run again with the same configuration and seed. If a run surprises you, the same inputs let you replay it. See [Invariants](architecture.md#invariants).

## Discrete-event simulation

A simulator that advances to the next event on a queue. Shoal uses events for motion and sampling ticks, transmission slots, and frame arrivals. See [Simulation loop](architecture.md#simulation-loop).

## Eddy

A circular current. In the reference scenario it carries the plume and changes glider motion over the ground. See [Scenario defaults](scenario.md#defaults).

## Estimate

A glider's best guess at the plume center based on the measurements it has. The simulator knows the true center for scoring, but does not give it to the glider. See [A reference run](scenario.md#a-reference-run).

## Frame

The bytes sent in one transmission. Shoal's reference frame has a 32-byte limit and carries status, up to four observations, and a checksum. See [How they talk](scenario.md#how-they-talk).

## Freshest-first

A packing rule that sends the newest available readings first. See [What the project compares](scenario.md#what-the-project-compares).

## Hazard

A condition that could lead to an unwanted outcome. In Shoal, leaving the operating area is one example; a linked requirement says what the glider must do to prevent it. See [Follow one requirement](principles.md#follow-one-requirement).

## Independent loss

Loss decided separately for each eligible delivery. In the reconnect experiment it scatters the drops across the hour instead of cutting contact for one long stretch. See [Reconnect setup](reconnect.md#setup).

## Mutation testing

Make one small change to the code and rerun the tests. If they still pass, check whether a test missed the change or the change had no effect. See [Mutation testing in Shoal](principles.md#mutation-testing).

## Observation

A reading taken at a glider's location and time. Gliders combine their own observations with observations that came in over the link. See [State and messages](architecture.md#state-and-messages).

## Packing rule

How a sender chooses which observations fit in its next frame. Compare [the three rules in the reference scenario](scenario.md#what-the-project-compares) and [the rules used in the reconnect experiment](reconnect.md#what-goes-in-a-frame).

## Partition

A period when groups of gliders cannot exchange frames with one another, even though communication within a group can continue. See [Reconnect setup](reconnect.md#setup).

## Peer summary

A six-byte fingerprint of recent observations in the reconnect experiment. It helps a sender guess what a peer might still need, but takes enough space to displace one observation. See [What goes in a frame](reconnect.md#what-goes-in-a-frame).

## Plume

A patch of elevated chemical concentration that drifts and spreads. Gliders sample it locally and try to estimate its center. See [A reference run](scenario.md#a-reference-run).

## Recovery time

Seconds from minute 40 to the first of three consecutive samples in which at least two of the three west gliders estimate the center within 1.5 km. A blank score means the threshold was never met. See [What to look for](reconnect.md#what-to-look-for).

## Rerun

The viewer for Shoal's recorded runs. The recording lets you inspect results over time without starting the simulator again. See [Reference run](overview.md#reference-run).

## Round-robin

A packing rule that cycles through observations in a fixed order. See [What the project compares](scenario.md#what-the-project-compares).

## Seed

The number used to start a repeatable random sequence. A seed sweep repeats the comparison with many seeds so the result is not tied to one set of random draws. See [What the project compares](scenario.md#what-the-project-compares).

## Slot

One turn on the shared acoustic link. In the reference scenario each slot lasts 10 seconds, and the gliders take turns in a fixed order. See [How they talk](scenario.md#how-they-talk).

## Staleness

How old a piece of information is. Observation age uses the reading’s timestamp; peer status age uses the timestamp of the most recent known status for that peer. See [A reference run](scenario.md#a-reference-run) and [What the checks cover](principles.md#what-the-checks-cover).

## StrictDoc

The tool that turns Shoal's requirements and their links into browsable pages. See [Principles](principles.md).

## Surveyor and tracker

A surveyor samples along a preassigned heading. A tracker can change heading between dives based on detections or its own estimate. See [A reference run](scenario.md#a-reference-run).

## Value per byte

A packing rule that ranks observations by how useful they are expected to be to peers for the bytes they cost. In the baseline it gives extra weight to readings from gliders still detecting the plume. See [What the project compares](scenario.md#what-the-project-compares).
