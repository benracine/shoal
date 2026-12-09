---
name: writing-incose-requirements
description: >-
  Writes and reviews requirements to the INCOSE Guide to Writing Requirements
  (GtWR) and EARS patterns, stored as StrictDoc .sdoc files and traced to the
  tests that verify them. Use when creating, editing, reviewing, or tracing
  anything in requirements/, when the user mentions requirements, INCOSE,
  EARS, StrictDoc, sdoc, traceability, or verification, or when a new feature
  or test needs a requirement.
---

# Writing INCOSE Requirements

## Model

- **L1 (needs):** what the mission needs, stated as outcomes. Each L1 has a SOURCE (mission, field practice, hazard). Never name a company. Verified by its children.
- **L2 (system requirements):** what the system shall do, solution-free.
- **L3 (component requirements):** what one crate or the console shall do. Leaves only. Every leaf is verified by at least one automated test.
- Hazards (dropped link, partition, stale state, clock skew, corrupt frame) are L1 sources too. Each hazard yields at least one "unwanted behavior" requirement.

## Statement pattern

Use one EARS pattern per requirement. Subject is always a named system or component from the glossary, never "it" or "the user interface".

| Pattern | Template |
| --- | --- |
| Ubiquitous | The `<system>` shall `<response>`. |
| Event | When `<trigger>`, the `<system>` shall `<response>`. |
| State | While `<state>`, the `<system>` shall `<response>`. |
| Unwanted | If `<fault>`, then the `<system>` shall `<response>`. |
| Optional | Where `<feature>`, the `<system>` shall `<response>`. |

`<response>` names the action, its object, and a measurable bound: a number with units, a tolerance, and the conditions it holds under.

## Rules (GtWR, condensed)

Every requirement must be **necessary, appropriate to its level, unambiguous, complete, singular, feasible, verifiable, correct, and conforming**. The set must be **complete, consistent, feasible, comprehensible, and able to be validated**. In practice:

1. One "shall" per requirement. No "and/or", no "/", no lists of behaviors. Split instead.
2. Active voice; the subject is the thing that does the work.
3. Solution-free at L1 and L2: say what, not how. "CRDT", "QUIC", "Rerun" appear only at L3 or in RATIONALE, unless the mission demands them.
4. Measurable: replace every vague term. Banned words: *every* without a defined set, *all*, *appropriate*, *adequate*, *easy*, *fast*, *robust*, *efficient*, *user-friendly*, *real-time*, *minimize*, *maximize*, *as possible*, *etc.*, *and so on*, *including but not limited to*, *support*, *handle*, *should*, *will*, *may*.
5. No escape clauses ("if practical", "where possible").
6. Explicit conditions and ranges: "for dropout rates from 0% to 50%", "within 600 s of sim time", "for fleets of 10 to 20 vehicles".
7. Units on every number; SI; sim time and wall time are distinct terms.
8. Use "each" for universal quantification over a defined set.
9. No pronouns, no parentheses carrying meaning, no "not" when a positive form exists.
10. Define every term once in the glossary and use it identically everywhere.
11. RATIONALE carries the why, the source, and any numbers' provenance. The STATEMENT never explains itself.

## Verification

Each leaf names one method and at least one test:

- **Test (T):** automated, deterministic, seeded, pass/fail. Default.
- **Analysis (A):** a seed sweep with a pass threshold, run in CI, results queried with DataFusion. Use for statistical claims (convergence time percentiles, bytes per sync).
- **Inspection (I):** a script checks an artifact (the .rrd contains entity paths X, the published page links Y).
- **Demonstration (D):** last resort, for the hosted UI only. Still scripted where possible.

Write the acceptance criterion so a test can assert it directly. If you cannot imagine the assert, the requirement is not verifiable; rewrite it.

## StrictDoc layout

Grammar fields per requirement: `UID`, `LEVEL`, `STATUS` (Proposed or Implemented), `TITLE`, `STATEMENT`, `RATIONALE`, `PRIORITY` (P0 to P2), `SOURCE` (L1 only), `VERIFICATION` (Test, Analysis, Inspection, Demonstration; leaves only), a hierarchy `Parent` relation (L2 and L3), and on leaves a `Parent` + `ROLE: Design` (and `ROLE: Hazard` when the leaf mitigates one). Hazards and design components are separate `HAZARD` / `DESIGN` nodes in `hazards.sdoc` and `design.sdoc`. The grammar lives in `requirements/requirements.sgra`.

A leaf becomes Implemented in the same change that adds its citing test. A parent is Implemented only when all of its children are.

Trace leaves to tests from the test side with a StrictDoc marker in the test's doc comment, so the link lives next to the code it describes:

```rust
/// @relation(R4.2.1, scope=function)
#[test]
fn partitioned_fleet_converges_after_heal() { /* ... */ }
```

`scripts/check_trace.py` fails CI when an Implemented leaf has no test, a test cites an unknown, non-leaf, or Proposed UID, a marker is not directly above a test, a parent is not exactly one level up, a leaf lacks exactly one Design link, or a Hazard / Design UID is missing.

## Workflow

1. State the need (L1) with its SOURCE before writing anything below it.
2. Derive L2s; each must be necessary for its parent. Drop any that is not.
3. Derive L3 leaves per component; pick the EARS pattern and the verification method; draft the test name.
4. Review each statement against the rules above. Rewrite, do not annotate.
5. Write or stub the test with its `@relation` marker.
6. Run `just reqs` and fix every failure.

## Example rewrite

Before (hokey: vague subject, unmeasurable, no condition):

> Every run shall be logged to Rerun.

After:

> **R2.2.1 (L3, Test).** When the simulator delivers or drops a message, the simulator shall record one event at that message's sim time, carrying the sender, receiver, link type, size in bytes, and outcome.
>
> RATIONALE: Every dropout and reconciliation must be replayable (mission). The recording is the evidence a viewer uses to see why state diverged.

Test: `message_outcomes_are_recorded`, which runs a seeded scenario and asserts the recorded event count equals sends, and each field is present.

For the full rule list with more before/after pairs, see [rules.md](rules.md).
