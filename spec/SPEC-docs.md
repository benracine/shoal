# Spec: Documentation quality (V1)

## Objective

Make shoal's documentation the thing a careful reader trusts first: one clear path from the simulation to the evidence, every claim owned in one place, hosted pages that feel like the product rather than a dump of markdown.

Success: after Hub → Overview → Scenario, a tired smart non-specialist can explain the 80 bps packing problem, what a run shows, and what the ocean and channel force, without jargon panic. After Architecture they can point at the crates, invariants, and frame path. They can also answer where requirements and hazards are verified.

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
README.md                 → summary + result (GitHub first screen; media stays here)
docs/overview.md          → hosted overview (prose; no GIF/image chain)
docs/README.md            → reading path / index (source of truth for the hub)
docs/scenario.md          → reference mission numbers and behavior
docs/architecture.md      → system map for someone about to change code
docs/research.md          → field numbers and provenance gaps
docs/roadmap.md           → Shipped / Next / Later
docs/adr/                 → decisions (author-owned; do not fill)
requirements/             → StrictDoc + hazards + design + verification
site/ + scripts/render_docs.py → hosted docs chrome
spec/SPEC-docs.md         → this document
```

## Information architecture

- **One overview source for Pages.** Hosted `overview.html` renders `docs/overview.md`. Root `README.md` keeps the GIF/SVG media chain for GitHub; it is not re-published as the overview.
- **Hub lede is singular.** `docs/README.md` owns the hub intro paragraph. The renderer promotes that first paragraph to `.lede` and must not inject a second, competing sentence.
- **Doc-nav matches the reading path.** Strip order: Hub → Overview → Scenario → Architecture → Requirements → Research → Decisions → Roadmap → Contributing. Requirements points at the hosted StrictDoc root (`../requirements/`). Decisions sits with the other doc pages, not orphaned at the end after Contributing.
- **Active states.** Site bar marks `docs` on every docs page; doc-nav marks the current page id (including `adr` and the hub).
- **No second CTA row** on the hub. Chrome owns jump navigation.

## Narrative arc

Hub → Overview → Scenario → Architecture reads as one short lesson. Later pages are reference after that lesson.

1. **Overview:** the constraint (80 bps, no central controller underwater), scope (what packing problem the simulation isolates), the reference run, the 100-seed packing result, how to run.
2. **Scenario:** what happens in the reference run; what the plume, eddy, motion, and channel force; the three packing strategies. Physics claims must match `shoal-environment`, `shoal-vehicle`, and the sim channel, with field numbers owned in research notes.
3. **Architecture:** crates, invariants, and the frame path from sender to peer picture, for someone about to change code.

Hub names that order in plain English. Tone stays plain product and engineering voice: not slang, not academic fog, not a hiring pitch, LinkedIn note, or cold-email visit. Gloss a technical term on first use.

## Page rhythm

Each prose page opens with an H1 that matches its doc-nav label, then one short purpose paragraph with cross-links to sibling homes for facts. Section headings stay parallel where the topic allows. Prefer plain English complete sentences. Soft-wrap only. Avoid hire-manager / interviewer framing and "The question:" block-quote hooks.

## Visual chrome

Shared `style.css` tokens plus `docs.css` for reading width, tables, code, and Mermaid panels. Doc-nav stays sticky under the site bar. Wide tables sit in a horizontal scroll wrapper. Inline code and Mermaid panels use the same panel/line tokens as the rest of the site. Mermaid uses the dark theme variables that match `--bg` / `--panel` / `--text`. Hosted docs copy only images still linked from published markdown (README GIF/hero stay on GitHub). Requirements pages keep the injected top bar so the handoff from docs feels like one site.

## Boundaries

- **Always do:** plain English, soft wrap, Mermaid only, one fact one home, conclusion first, physics that match the crates.
- **Ask first:** renaming public URLs under Pages, changing the README hero media.
- **Never do:** invent research citations; write ADR bodies; hire-manager / interviewer framing; em dashes or en dashes in new prose (prefer commas, parentheses, a hyphen range like `0-50%`, or a second sentence).
