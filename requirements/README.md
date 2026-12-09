# Requirements

StrictDoc `.sdoc` files, one per top-level (L1) requirement, plus `hazards.sdoc` and `design.sdoc`. Grammar lives in `requirements.sgra`. Browse the hosted HTML at [benracine.github.io/shoal/requirements](https://benracine.github.io/shoal/requirements/), or locally with `just reqs-ui`. Check with `just reqs`.

## Traceability (NPR 7150.2D foothold)

The hosted **traceability matrix** columns are a thin cut of SWE-052 bi-directional links:

| Matrix column | 7150.2D link | How it is stored |
| --- | --- | --- |
| Parent | Higher-level ↔ software requirements | `Parent` relation, L1→L2→L3 |
| Parent[Hazard] | Software requirements ↔ system hazards | `Parent` with `VALUE: H-…` and `ROLE: Hazard` |
| Parent[Design] | Software requirements ↔ design components | `Parent` with `VALUE: D-…` and `ROLE: Design` |
| File | Software requirements ↔ verification | `@relation` markers on tests and inspection scripts |

Source coverage shows which source files carry those verification markers. Design↔code and requirements↔nonconformances are not traced yet.

## Rules

- Written to INCOSE rules with EARS sentence patterns.
- L1 requirements cite a SOURCE: the mission or a hazard. Every other requirement has exactly one hierarchy parent, one level up.
- Each leaf names a verification method: Test, Analysis, Inspection, or Demonstration.
- Each leaf cites exactly one design component. Hazard-mitigating leaves also cite a hazard.
- An `Implemented` leaf is cited by at least one passing test (see [CONTRIBUTING.md](../CONTRIBUTING.md#requirements-and-tests)).
- Frozen until the code catches up: add a requirement only alongside the test that verifies it.
