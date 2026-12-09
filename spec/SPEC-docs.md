# Spec: Documentation quality — V1

## Objective

Make shoal's documentation the thing a careful reader trusts first: one clear path from the question to the evidence, every claim owned in one place, hosted pages that feel like the product rather than a dump of markdown.

Success: a new reader can answer (1) what question the project asks, (2) what the 100-seed result is, (3) how the channel and fleet work, (4) where requirements and hazards are verified, without rearranging the docs mentally.

## Commands

```sh
just docs          # render site/dist/docs from markdown
just softwrap      # one source line per paragraph
just lint          # includes markdownlint + soft-wrap check
just reqs          # requirements + trace
just ci markdown pages reqs
```

## Project structure

```text
README.md                 → pitch + result (GitHub first screen)
docs/README.md            → reading path / index (source of truth for the hub)
docs/scenario.md          → reference mission numbers and behavior
docs/architecture.md      → system map for someone about to change code
docs/research.md          → field numbers and provenance gaps
docs/roadmap.md           → done / next / later
docs/adr/                 → decisions (author-owned; do not fill)
requirements/             → StrictDoc + hazards + design + verification
site/ + scripts/render_docs.py → hosted docs chrome
spec/SPEC-docs.md         → this document
```

## Boundaries

- **Always do:** plain English, soft wrap, Mermaid only, one fact one home, conclusion first.
- **Ask first:** renaming public URLs under Pages, changing the README hero media.
- **Never do:** invent research citations; write ADR bodies; hire-manager / interviewer framing; em dashes.
