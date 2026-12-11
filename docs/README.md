# Home

Shoal tests how twelve simulated underwater gliders share measurements of a drifting plume. Each glider gets a 32-byte message about once every two minutes. What should it send?

- **Watch a replay:** [Shoal in five minutes](walkthrough.md) starts with two recorded comparisons you can open without installing anything.
- **Understand the model:** [Scenario](scenario.md) describes the simulated ocean, gliders, and acoustic link.
- **Inspect the Rust:** [Architecture](architecture.md#follow-one-requirement) takes one requirement through the implementation and the test that checks it.

## The experiment

1. [Overview](overview.md): the problem, the main finding, and a replay of one run.
2. [Scenario](scenario.md): the simulated ocean, the rules for packing a frame, and how the runs were scored.
3. [Results](results.md): how the three rules compare and what the experiment leaves open.

## Follow-up experiments

- [When the fleet reconnects](reconnect.md) compares packing rules after a long interruption.
- [Navigation drift](navigation-drift.md) measures how incorrect sample locations move the shared plume estimate.
- [Plume source change](passive-plume.md) shows what stays in the water after the source moves.

## Reference

- [Glossary](glossary.md): short definitions of the terms used in Shoal.
- [Subject index](subject-index.md): find where a topic is explained or tested.
- [Architecture](architecture.md): how a measurement moves through the Rust code.
- [API](https://benracine.github.io/shoal/rustdoc/): crate reference, source, and search.
- [Principles](principles.md) and [Requirements](../requirements/): development rules and the requirements linked to tests.
- [Research](research.md): which parameters have field sources and which are assumptions.
- [Decisions](adr/), [Roadmap](roadmap.md), and [Contributing](../CONTRIBUTING.md): design records, open work, and local setup.
