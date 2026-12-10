# Glossary

The terms used in Shoal's docs and replays. To find a topic rather than a definition, use the [Subject index](subject-index.md).

## Acoustic link

An underwater radio's counterpart: it carries data using sound. Shoal models a shared link with a nominal rate of 80 bits per second. The schedule, range, and loss rules determine what arrives. See [How they talk](scenario.md#how-they-talk).

## Bidirectional traceability

The ability to go from a requirement to its verification check and from the check back to the requirement. A trace link tells you what a test covers, not whether it passed. See [Follow one requirement](principles.md#follow-one-requirement).

## Broadcast

One transmission that several receivers can hear. A frame can reach one glider and fail to reach another. See [One frame, from sender to receiver](architecture.md#one-frame-from-sender-to-receiver).

## Checksum

A small value calculated from the frame bytes and checked again by the receiver. Shoal uses it to catch corruption. A matching checksum does not prove who sent the frame. See [Two frame failure modes](principles.md#two-frame-failure-modes).

## Corruption

A change to the bytes of a frame in transit. In the reference scenario the model can flip a bit after the frame has survived range and loss. See [Scenario defaults](scenario.md#defaults).

## Deterministic simulation

A simulator that gives the same event log when run again with the same configuration and seed. This makes it possible to reproduce a surprising result or compare two rules on equal terms. See [Invariants](architecture.md#invariants).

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

In the reconnect comparison, cross-group deliveries can be dropped separately rather than all being cut during the same interval. This produces scattered gaps with a similar expected number of drops. See [Reconnect setup](reconnect.md#setup).

## Mutation testing

Changing the code on purpose, one small change at a time, to see which tests fail. A change that survives gives you something to investigate; it can also leave the behavior unchanged. See [Mutation testing in Shoal](principles.md#mutation-testing).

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

In the reconnect experiment, time after minute 40 until at least two of three west gliders have estimates within 1.5 km of the true plume center for three consecutive samples. An empty value means the run never reached the threshold. See [What to look for](reconnect.md#what-to-look-for).

## Rerun

The viewer for Shoal's recorded runs. The recording lets you inspect results over time without starting the simulator again. See [Reference run](overview.md#reference-run).

## Round-robin

A packing rule that cycles through observations in a fixed order. See [What the project compares](scenario.md#what-the-project-compares).

## Seed

The number used to start a repeatable random sequence. A seed sweep repeats the comparison with many seeds so the result is not tied to one set of random draws. See [What the project compares](scenario.md#what-the-project-compares).

## Slot

One turn on the shared acoustic link. In the reference scenario each slot lasts 10 seconds, and the gliders take turns in a fixed order. See [How they talk](scenario.md#how-they-talk).

## Staleness

How long it has been since a reading was taken or a status update was received. In Shoal these are different clocks: observation age comes from the reading, while peer status age measures time since the last received status. See [A reference run](scenario.md#a-reference-run) and [What the checks cover](principles.md#what-the-checks-cover).

## StrictDoc

The tool that turns Shoal's requirements and their links into browsable pages. See [Principles](principles.md).

## Surveyor and tracker

A surveyor samples along a preassigned heading. A tracker can change heading between dives based on detections or its own estimate. See [A reference run](scenario.md#a-reference-run).

## Value per byte

A packing rule that ranks observations by how useful they are expected to be to peers for the bytes they cost. In the baseline it gives extra weight to readings from gliders still detecting the plume. See [What the project compares](scenario.md#what-the-project-compares).
