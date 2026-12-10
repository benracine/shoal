# Principles

[StrictDoc](https://strictdoc.readthedocs.io/) turns the requirements in `requirements/*.sdoc` into a browsable reference. Each requirement has a stable ID and links to related requirements, design components, hazards where applicable, and verification. The [traceability matrix](https://benracine.github.io/shoal/requirements/traceability_matrix.html) brings those links together.

Bidirectional traceability means you can start with a requirement and find the check that covers it, or start with a test's `@relation` marker and find the requirement it verifies. The reverse link matters when behavior changes: it tells you which requirement to review before you change a test.

## Follow one requirement

R4.1 covers a tracker's next dive after it detects the plume. The requirement links to the vehicle component, and the Rust test `next_dive_aims_at_the_strongest_sample` links back to R4.1 with an `@relation` marker. For a hazard example, R4.2 requires gliders to stay inside the operating area and links to the hazard `H-OUT-OF-AREA`.

`just reqs` checks that implemented requirements have verification links. `just test` runs the Rust tests. A complete link in the traceability matrix does not mean the corresponding test has passed.

## Verification and release

- **Requirements and hazards.** The matrix connects mission goals to software requirements and records which requirements address a hazard. Each leaf names the component responsible for it and how it will be verified.
- **Changes and tests.** When behavior changes, update the affected requirement and the check that verifies it together. The trace check catches missing links; the tests check behavior.
- **Reproducible builds and releases.** The repository pins the Rust toolchain, dependencies, and replay viewer version. GitHub Actions checks changes and builds Pages from `main`.

## Two frame failure modes

- **Wrong fleet identity (R1.5).** After checking the frame format and checksum, the receiving node checks the sender and every observation origin against its configured fleet. If any identity fails validation, neither the picture nor the receive counters change. This does not authenticate the sender.
- **Arrival after the last tick (R2.4).** The simulator finishes frames already in flight before it returns the run record. A late frame can still be accepted or rejected. The check covers both outcomes and confirms that no extra physics tick or broadcast starts after the run limit.

## Mutation testing

The Protocol mutation tests workflow runs when a pull request changes the protocol crate and can also be started manually. It changes the code in `Node::receive` in a temporary copy and runs the protocol tests against each mutation. The report shows which changes the tests caught and which survived. Survivors are flagged for review; some may leave behavior unchanged. A broken baseline or failed runner is still a failed job.

## What the checks cover

Property tests check the frame codec and merge behavior. The simulator also checks that repeated runs with the same inputs produce the same event log. The default Rerun layout lets you inspect a recorded run, including glider estimates, peer status age, and frame outcomes.

The project does not trace every design element to its implementation or link requirements to defect reports. The source coverage view counts trace markers, not executed statements. The checks do not validate the ocean model or demonstrate performance at sea.
