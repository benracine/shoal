# Requirements

StrictDoc `.sdoc` files, one per top-level (L1) requirement, using the
grammar in `requirements.sgra`. Browse the hosted HTML at
[benracine.github.io/shoal/requirements](https://benracine.github.io/shoal/requirements/),
or locally with `just reqs-ui`. Check with `just reqs`.

The hosted export includes a **traceability matrix** (requirement ↔ parent
and requirement ↔ test/source file) and a dark theme that matches the rest
of the site. Tests cite leaves with `/// @relation(<UID>, scope=function)`
(or `# @relation` in Python) so the matrix and `scripts/check_trace.py` stay
bidirectional.

- Written to INCOSE rules with EARS sentence patterns.
- L1 requirements cite a source: the mission or a hazard. Every other
  requirement has exactly one parent, one level up.
- Each leaf names a verification method: Test, Analysis, Inspection, or
  Demonstration.
- An `Implemented` leaf is cited by at least one passing test (see
  [CONTRIBUTING.md](../CONTRIBUTING.md#requirements-and-tests)).
- Frozen until the code catches up: add a requirement only alongside the
  test that verifies it.
