# Hub

This is the table of contents. Read the chapters in order the first time. After that, use the strip at the top or the Previous/Next links at the end of each page.

**Why this order.** First the engineering loop ([Principles](principles.md)), so the rest of the site makes sense as evidence and constraints rather than a pile of pages. Then the packing lesson itself: the problem ([Overview](overview.md)), the measured answer ([Results](../site/ops.html)), the ocean and channel that force it ([Scenario](scenario.md)), and the crates that implement it ([Architecture](architecture.md)). After that lesson, the normative and background pages stay in appendix order: what must hold, where the numbers came from, why the big choices, what is next, how to contribute.

1. **[Principles](principles.md)**: how we specify, build, prove, and defer work.
2. **[Overview](overview.md)**: the 80 bps packing problem, the 100-seed result, and how to run a recording.
3. **[Results](../site/ops.html)**: picture error vs frame loss for the three packing rules.
4. **[Scenario](scenario.md)**: what happens in a reference run, and what the plume, currents, and acoustic channel force.
5. **[Architecture](architecture.md)**: crates, invariants, and how a frame updates a peer's picture.
6. **[Requirements](../requirements/)**: L1→L3 needs, hazards, design components, and the tests that verify leaves.
7. **[Research](research.md)**: field numbers behind the channel and vehicle models, with provenance called out.
8. **[Decisions](adr/)**: why CRDT merge, why a custom simulator, why value per byte (drafts until the author fills them).
9. **[Roadmap](roadmap.md)**: next work and later options; shipped baseline points at architecture, requirements, and closed `done` issues.
10. **[Contributing](../CONTRIBUTING.md)**: setup, `just` recipes, prose and clippy rules.
