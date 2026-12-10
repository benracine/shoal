# Principles

Shoal connects its requirements to the code and checks that cover them. The [requirements browser](../requirements/) shows the links in both directions: start at a requirement and find its evidence, or start at a linked test and see what it verifies.

## Follow one requirement

R4.1 covers a tracker's next dive after it detects the plume. The requirement links to the vehicle component, and the Rust test `next_dive_aims_at_the_strongest_sample` links back to R4.1 with an `@relation` marker. Other requirements link to hazard records where they address a particular failure.

`just reqs` checks that implemented requirements have verification links. `just test` runs the Rust tests. A complete link in the traceability matrix does not mean the corresponding test has passed.

## What the checks cover

Property tests check the frame codec and merge behavior. The simulator also checks that repeated runs with the same inputs produce the same event log. The default Rerun layout lets you inspect a recorded run, including glider estimates, peer status age, and frame outcomes.

The checks cover the simulator and protocol. They do not validate the ocean model or demonstrate performance at sea.
