# Requirements

Shoal links mission requirements to hazards, design components, and verification evidence.

This tree is the engineering source of truth. The [whale-watch experiment design](whale-watch-design.sdoc) records the comparison and acceptance plan; the [requirements](r7-whale-watch.sdoc) carry the normative rules and trace links. The public book explains the study and links back here.

Browse the hosted tree at [benracine.github.io/shoal/requirements](https://benracine.github.io/shoal/requirements/). Locally: `just reqs-ui` to browse, `just reqs` to check. Source files are StrictDoc `.sdoc` plus `requirements.sgra`.

## Where to look

1. **Project index**: L1 documents (R1-R4), plus hazards and design components.
2. **Traceability matrix**: parent hierarchy, hazard links, design links, and verification files.
3. **Source coverage**: which Rust and Python files carry `@relation` markers.

## Bidirectional traceability

The matrix shows the links Shoal records. Follow a link from a requirement to its evidence, or work back from the evidence to the requirement.

| Matrix column | What it connects | How it is stored |
| --- | --- | --- |
| Parent | Higher-level ↔ software requirements | `Parent` relation, L1→L2→L3 |
| Parent[Hazard] | Software requirements ↔ system hazards | `Parent` with `VALUE: H-…` then `ROLE: Hazard` |
| Parent[Design] | Software requirements ↔ design components | `Parent` with `VALUE: D-…` then `ROLE: Design` |
| File | Software requirements ↔ verification | `@relation` markers on tests and inspection scripts |

Design↔code and requirements↔nonconformances are not traced yet. Source coverage is marker coverage, not statement coverage of every line.

## Writing rules

- Requirements use INCOSE guidance and EARS sentence patterns.
- L1 cites a SOURCE (mission or hazard). Every other requirement has exactly one hierarchy parent, one level up.
- Each leaf names a verification method: Test, Analysis, Inspection, or Demonstration.
- Each leaf cites exactly one design component (`D-ENV`, `D-VEH`, `D-PROTO`, `D-SIM`, or `D-SITE`). Hazard-mitigating leaves also cite a hazard.
- An `Implemented` leaf is linked to at least one verification check (see [Contributing](../CONTRIBUTING.md#requirements-and-tests)).
