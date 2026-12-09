# Requirements

The assurance story for shoal: what the mission needs, which hazards that need fights, which design piece owns each leaf, and which test or analysis proves it.

Browse the hosted tree at [benracine.github.io/shoal/requirements](https://benracine.github.io/shoal/requirements/). Locally: `just reqs-ui` to browse, `just reqs` to check. Source files are StrictDoc `.sdoc` plus `requirements.sgra`.

## What a reviewer opens first

1. **Project index** — L1 documents (R1–R4), plus hazards and design components.
2. **Traceability matrix** — parent hierarchy, hazard links, design links, and verification files.
3. **Source coverage** — which Rust and Python files carry `@relation` markers.

## Traceability (NPR 7150.2D foothold)

The matrix columns are a thin cut of SWE-052 bi-directional links:

| Matrix column | 7150.2D link | How it is stored |
| --- | --- | --- |
| Parent | Higher-level ↔ software requirements | `Parent` relation, L1→L2→L3 |
| Parent[Hazard] | Software requirements ↔ system hazards | `Parent` with `VALUE: H-…` then `ROLE: Hazard` |
| Parent[Design] | Software requirements ↔ design components | `Parent` with `VALUE: D-…` then `ROLE: Design` |
| File | Software requirements ↔ verification | `@relation` markers on tests and inspection scripts |

Design↔code and requirements↔nonconformances are not traced yet. Source coverage is marker coverage, not statement coverage of every line.

## Writing rules

- INCOSE Guide to Writing Requirements shape, EARS sentence patterns (see the `writing-incose-requirements` skill).
- L1 cites a SOURCE (mission or hazard). Every other requirement has exactly one hierarchy parent, one level up.
- Each leaf names a verification method: Test, Analysis, Inspection, or Demonstration.
- Each leaf cites exactly one design component (`D-ENV`, `D-VEH`, `D-PROTO`, `D-SIM`, or `D-SITE`). Hazard-mitigating leaves also cite a hazard.
- An `Implemented` leaf is cited by at least one passing test (see [Contributing](../CONTRIBUTING.md#requirements-and-tests)).
- Frozen until the code catches up: add a requirement only alongside the test that verifies it.
