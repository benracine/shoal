# Spec: Documentation quality (V1)

## Objective

Make shoal's documentation the thing a careful reader trusts first: one clear path from the simulation to the evidence, every claim owned in one place, hosted pages that feel like the product rather than a dump of markdown.

Success: after Home → Overview → Scenario, a tired smart non-specialist can explain the 80 bps packing problem, what a run shows, and what the ocean and channel force, without jargon panic. After Architecture they can point at the crates, invariants, and frame path. They can also answer where requirements and hazards are verified.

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
docs/principles.md        → how we specify, build, prove, and defer
docs/overview.md          → hosted overview (prose; no GIF/image chain)
docs/README.md            → reading path / index (source of truth for Home)
docs/scenario.md          → reference mission numbers and behavior
docs/architecture.md      → system map for someone about to change code
docs/research.md          → field numbers and provenance gaps
docs/roadmap.md           → Shipped / Next / Later
docs/adr/                 → decisions (author-owned; do not fill)
requirements/             → StrictDoc + hazards + design + verification
site/ops.html             → Results board (reading-path label; URL kept)
site/docs-keys.js         → ArrowLeft/ArrowRight follow chapter page-turns
site/ + scripts/render_docs.py → hosted docs chrome
spec/SPEC-docs.md         → this document
```

## Information architecture

- **One overview source for Pages.** Hosted `overview.html` renders `docs/overview.md`. Root `README.md` keeps the GIF/SVG media chain for GitHub; it is not re-published as the overview.
- **Home lede is singular.** `docs/README.md` owns the Home intro paragraph. The renderer promotes that first paragraph to `.lede` and must not inject a second, competing sentence. A short **Why this order** paragraph follows in the Home body before the numbered list.
- **One site header.** The viewer, docs, Results, and hosted Requirements use the same generated sticky strip, with the brand, the reading path, and the `viewer` and `code` links. Mark the current page. Results and Requirements remain chapters, not separate top-level tabs. The header works without JavaScript.
- **One chrome map across the site.** A single sticky `.docs-chrome` strip: brand, the reading-path nav, then muted leave escapes (`viewer` · `code`). No stacked product bar above a second doc strip. Chapter footers may offer Previous/Next in the same DOC_NAV order (page-turn, not a second map of destinations). Home's Previous is the viewer (site root); the viewer is not a DOC_NAV entry and the last chapter has no Next to code. Left and Right arrow keys follow those same `.chapter-prev` / `.chapter-next` hrefs (ignored while typing in a field, when a modifier key is held, or when focus is inside the Rerun host `#viewer` / a canvas / an iframe). The viewer page loads the same key script with a hidden `.chapter-next` to Home so Right from chrome enters the book; Left on the viewer is a no-op (start). On narrow viewports the strip also shows a compact prev/here/next jump from those same neighbors (Viewer next → Home, Home prev → Viewer) so readers are not limited to scrolling the eleven-link rail.
- **Doc-nav matches the reading path.** Strip order: Home → Overview → Results → Scenario → Architecture → Principles → Requirements → Research → Decisions → Roadmap → Contributing. Results is the packing-strategy board at `ops.html` (plain English label; URL kept for stability). Requirements points at the hosted StrictDoc root (`../requirements/`). Decisions sits with the other doc pages, not orphaned after Contributing.
- **Active states.** Doc-nav marks the current page id (including `adr`, `results`, `principles`, `requirements`, and Home). Leave escapes never take `aria-current`.
- **Results and Requirements share generated book chrome.** Hosted StrictDoc pages and the Results board get the same sticky `.docs-chrome` strip (current chapter marked), `Chapter N of M`, nearby-chapter jump, and Previous/Next page-turns from `DOC_NAV` via inject scripts. Do not hand-maintain a divergent Results bar. The StrictDoc tree stays below; do not resurrect a thin three-link site bar or a top-level `requirements` peer.
- **No second CTA row** on Home. Home numbered list is the first-time lesson order; the sticky strip is the only jump nav. Chapter endings use Previous/Next only; do not add a second "back to home" or "continue to X" door under the pager.
- **Rejected orders (do not thrash).** Evidence-first without a Principles page hides the lifecycle frame readers asked for. Scenario-before-Overview asks for ocean physics before the packing question. Principles-before-Overview taxes the first-timer with process before the packing question. Principles after Requirements (or later) buries the loop past the assurance tree.

## Narrative arc

Home → Overview → Results → Scenario → Architecture → Principles is the first-time lesson. Later pages are reference after that lesson.

1. **Overview:** the constraint (80 bps, no central controller underwater), scope (what packing problem the simulation isolates), the reference run, the 100-seed packing result, how to run.
2. **Results:** the interactive packing-strategy board (picture error vs frame loss). Same destination as legacy `ops.html`; never a top-level peer of docs.
3. **Scenario:** what happens in the reference run; what the plume, eddy, motion, and channel force; the three packing strategies. Physics claims must match `shoal-environment`, `shoal-vehicle`, and the sim channel, with field numbers owned in research notes.
4. **Architecture:** crates, invariants, and the frame path from sender to peer picture, for someone about to change code.
5. **Principles:** the development loop (spec → code → tests/trace → Rerun → roadmap), plus the rules already practiced in AGENTS/CONTRIBUTING/architecture; frames Requirements and the appendix.

Home names that order in plain English and states why. Tone stays plain product and engineering voice: not slang, not academic fog, not a hiring pitch, LinkedIn note, or cold-email visit. Gloss a technical term on first use.

## Page rhythm

Each prose page opens with a quiet `Chapter N of M` marker, an H1 that matches its doc-nav label, then one short purpose paragraph (one or two sentences) with cross-links only to sibling homes for facts the page does not own. Section headings stay parallel where the topic allows. Prefer plain English complete sentences. Soft-wrap only. Avoid hire-manager / interviewer framing and "The question:" block-quote hooks. Each chapter ends with Previous/Next page-turns in DOC_NAV order; the last prose section may mention a sibling topic once, but must not invent a second nav row.

## Visual chrome

Shared `style.css` tokens plus `docs.css` for reading width, tables, code, Mermaid panels, and `.chapter-nav` page-turns. Book pages and the viewer load `docs-keys.js` so ArrowLeft and ArrowRight navigate via the rendered Previous/Next links (one order, no second map; viewer Right → Home when focus is not in the Rerun surface). The viewer, docs pages, the Results board, and hosted StrictDoc share one sticky `.docs-chrome` strip (brand + reading path + muted `viewer` / `code` escapes). On narrow viewports the reading-path nav is a single horizontal scroll rail (`flex-wrap: nowrap`) plus a compact `.doc-jump` prev/here/next row from the same DOC_NAV neighbors. Wide tables sit in a horizontal scroll wrapper. Inline code and Mermaid panels use the same panel/line tokens as the rest of the site. Mermaid uses the dark theme variables that match `--bg` / `--panel` / `--text`. Hosted docs copy only images still linked from published markdown (README GIF/hero stay on GitHub). Requirements chrome styles live in `requirements/dark.css` so StrictDoc keeps the book strip without pulling full `docs.css` into its layout; a light mute on StrictDoc's own header under the strip is fine, but do not rebuild StrictDoc's tree.

## Boundaries

- **Always do:** plain English, soft wrap, Mermaid only, one fact one home, conclusion first, physics that match the crates.
- **Ask first:** renaming public URLs under Pages, changing the README hero media.
- **Never do:** invent research citations; write ADR bodies; hire-manager / interviewer framing; em dashes or en dashes in new prose (prefer commas, parentheses, a hyphen range like `0-50%`, or a second sentence).
