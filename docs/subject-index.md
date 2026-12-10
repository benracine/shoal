# Subject index

Jump to the section that answers your question. For a quick definition, use the [Glossary](glossary.md).

- **Acoustic modem and bandwidth:** [The 80-bit link and 32-byte limit](overview.md#the-constraint), [where the model numbers come from](research.md).
- **Architecture diagrams:** [Components](architecture.md#component-diagram), [event loop](architecture.md#simulation-loop), [frame sequence](architecture.md#one-frame-from-sender-to-receiver).
- **Charts and results:** [Strategy comparison](../site/ops.html), [how the baseline runs were scored](scenario.md#what-the-project-compares).
- **Checksums and corrupt frames:** [How frames travel](scenario.md#how-they-talk), [failure cases and checks](principles.md#two-frame-failure-modes).
- **Current and drift:** [Reference ocean](scenario.md#a-reference-run), [model defaults](scenario.md#defaults).
- **Depth and connectivity:** [Depth sensitivity in the reconnect experiment](reconnect.md#setup).
- **Determinism:** [Simulator invariants](architecture.md#invariants), [repeatability checks](principles.md#what-the-checks-cover).
- **Frame layout:** [Sender to receiver](architecture.md#one-frame-from-sender-to-receiver), [summary bytes](reconnect.md#what-goes-in-a-frame).
- **Glider steering:** [Tracker behavior](scenario.md#a-reference-run), [requirement R4.1 and its test](principles.md#follow-one-requirement).
- **Hazards and requirements:** [One traceable example](principles.md#follow-one-requirement), [hosted requirements](../requirements/).
- **Loss, scattered or sustained:** [Link model](scenario.md#how-they-talk), [matched-loss comparison](reconnect.md#setup).
- **Mutation testing:** [What a surviving mutation means](principles.md#mutation-testing).
- **Observation age and peer status age:** [Reading age in the estimate](scenario.md#a-reference-run), [recorded and tested behavior](principles.md#what-the-checks-cover).
- **Packing rules:** [Baseline strategies](scenario.md#what-the-project-compares), [reconnect strategies](reconnect.md#what-goes-in-a-frame).
- **Partition:** [When contact is cut and restored](reconnect.md#setup), [what happened when it returned](reconnect.md#first-result).
- **Plume and ground truth:** [Source motion and replacement](scenario.md#a-reference-run), [what the gliders know](architecture.md#state-and-messages).
- **Recovery score:** [What counts as recovery](reconnect.md#what-to-look-for).
- **Replays:** [Baseline recording](overview.md#reference-run), [3D reconnect comparison](reconnect.md#a-3d-replay).
- **Rust code and public API:** [Crate map](architecture.md#code-map), [Rust API](https://benracine.github.io/shoal/rustdoc/).
- **Seeds and sweep:** [Run matrix and error metric](scenario.md#what-the-project-compares), [results](../site/ops.html).
- **Slots and transmission schedule:** [How they talk](scenario.md#how-they-talk).
- **Traceability:** [Requirement, design, hazard, and test links](principles.md#follow-one-requirement).
- **Verification and release:** [Build and verification checks](principles.md#verification-and-release), [test coverage and limits](principles.md#what-the-checks-cover).
