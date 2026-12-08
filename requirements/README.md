# Requirements

StrictDoc `.sdoc` files, one per top-level (L1) requirement, using the
grammar in `requirements.sgra`. Browse with `just reqs-ui`; check with
`just reqs`.

- Written to INCOSE rules with EARS sentence patterns.
- L1 requirements cite a source: the mission or a hazard. Every other
  requirement has exactly one parent, one level up.
- Each leaf names a verification method: Test, Analysis, Inspection, or
  Demonstration.
- An `Implemented` leaf is cited by at least one passing test (see
  [CONTRIBUTING.md](../CONTRIBUTING.md#requirements-and-tests)).
- Frozen until the code catches up: add a requirement only alongside the
  test that verifies it.
