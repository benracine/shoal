# Spec: Documentation quality (V1)

## Objective

Make shoal's documentation the thing a careful reader trusts first: one clear path from the simulation to the evidence, every claim owned in one place, hosted pages that feel like the product rather than a dump of markdown.

Success: after Docs → Overview → Scenario, a tired smart non-specialist can explain the 80 bps packing problem, what a run shows, and what the ocean and channel force, without jargon panic. After Architecture they can point at the crates, invariants, and frame path. They can also answer where requirements and hazards are verified.

## Commands

```sh
just ci markdown pages reqs
just docs          # render site/dist/docs from markdown
just lint          # includes markdownlint + soft-wrap check
just reqs          # requirements + trace
just softwrap      # one source line per paragraph
```

## Project structure

```text
README.md                 → summary + result (GitHub first screen; media stays here)
docs/principles.md        → how we specify, build, prove, and defer
docs/overview.md          → hosted overview (prose; no GIF/image chain)
docs/README.md            → repository reading guide and hosted Docs introduction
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
- **Home lede is singular.** `docs/README.md` owns the Home intro paragraph. The renderer promotes that first paragraph to `.lede` and must not inject a second, competing sentence. The Home body separates the numbered experiment chapters from reference material.
- **One site header.** Docs, Rust API, Rerun, and 3D View use the same four visible destinations in that order, including on phones and with JavaScript disabled. GitHub is a separate link. Mark the current destination by page or section, and do not make readers scroll a horizontal strip to reach a top-level destination.
- **One contents list.** Docs opens a contents page with Start here, numbered Chapters, and Reference. The renderer uses the same groups for the desktop sidebar and the phone Contents disclosure. Chapter numbers, Previous/Next links, arrow keys, and swipes all follow the numbered group. The walkthrough and references stay outside the sequence.
- **Reference pages.** Glossary, Subject index, Requirements, and other reference pages remain reachable without stepping through them as chapters. StrictDoc retains its own tree and uses the Contents disclosure so the two navigation lists do not compete for space.
- **Five-minute walkthrough.** Link from the landing page and Docs to two recorded answers: agreement versus accuracy, then scattered loss versus a blackout. Both answers remain readable without a live service. The replay bookmark starts paused at the requested recorded time. A separate local link opens the interview preset after the reader starts Scenario Lab; visiting the walkthrough never runs a batch.
- **Rust API has a way back.** The API landing page uses the shared site header. Generated crate, item, and source pages link back to the API index and Shoal Docs without replacing Rustdoc's own navigation or search.
- **Touch navigation.** A left swipe on the chapter or its blank margins follows Next; a right swipe follows Previous. Use the same links as keyboard navigation. Ignore vertical or diagonal gestures, screen-edge gestures, multiple touches, selected text, navigation, controls, and horizontally scrolling content. Ordinary link taps still open the link; a deliberate swipe can start on linked prose. The replay itself does not turn pages on swipe.
- **Results and Requirements share generated chrome.** Results remains a numbered chapter. Requirements keeps its URL and current-page highlight but has no chapter marker or Previous/Next links.
- **No duplicate table of contents.** The Docs landing page displays the contents directly rather than repeating it in a menu. The first prose chapter steps back to Contents.

## Narrative arc

The main text follows the order of an experimental report: Overview introduces the problem and summarizes the finding; Scenario explains the model, the three packing rules, and the comparison; Results shows the measurements and explains their limits. Readers can open the reference replay from Overview without reading ahead.

Architecture explains the code after Results. The three follow-up studies come next. Principles, Requirements, Research, Decisions, Roadmap, and Contributing are reference material. Existing chapter URLs and shared navigation remain in place. The simulation, scoring, requirements, and ADRs do not change.

## Site views and API reference

The shared header links directly to Docs, Rust API, Rerun, and 3D View. The replay itself identifies Rerun. The browser URL determines the active view. The documentation chapter links remain separate from the three main views. The replay uses React and Base UI for the timeline control and the recording tabs, while keeping the existing renderer and a native-control fallback. When the Bevy build is available, both renderer pages use the same heading, margins, and JavaScript/Bevy links under 3D View. Each retains a direct URL; neither runs a separate simulation.

The Pages workflow builds public workspace Rustdoc into `/rustdoc/`. The Docs index links to it. Preserve the generated static files, source links, and search index.

## Results presentation

Lead with the finding, then show the published 100-seed figure, its metric, and the limits of the experiment. Do not display the old 10-seed table alongside that figure. The chart and explanation must be available without JavaScript. The Pages CI check exercises chapter navigation and rejects loading the old Results table.

## Architecture diagrams

Start with the UML component view (which crates depend on which), then the UML activity view (how the event loop dispatches work), then the UML sequence view (who does what for one delivered frame). Use PlantUML for component and activity notation and check in the source and the rendered SVGs. Use Mermaid for the sequence, which GitHub and Pages already render. Keep ground truth and recording out of the glider data path.

## Page rhythm

Each prose page opens with a quiet `Chapter N of M` marker, an H1 that matches its doc-nav label, then one short purpose paragraph (one or two sentences) with cross-links only to sibling homes for facts the page does not own. Section headings stay parallel where the topic allows. Prefer plain English complete sentences. Soft-wrap only. Avoid hire-manager / interviewer framing and "The question:" block-quote hooks. Each chapter ends with Previous/Next page-turns in DOC_NAV order; the last prose section may mention a sibling topic once, but must not invent a second nav row.

## Viewer navigation

Keep a single, clearly labeled starting path. Group reference recordings and downloads apart from the default paired replay. The same renderer switcher appears on both 3D pages and the paired Rerun page; keeping time across switches does not change the recording. Show the reading shortcuts where keyboard and phone visitors can discover them.

## Visual chrome

The site header uses one stylesheet, `navigation.css`. On narrow screens the four destinations share a full-width row with no horizontal scrolling; the Contents disclosure sits below it. Chapter footers, keyboard navigation, and swipe use the same Previous/Next links across Docs contents, the numbered chapters, Rust API, Rerun, and 3D View, in that order. The order works in both directions and skips standalone references. Arrow and touch events that start in player controls or a rendering surface stay with the player. Results and prose chapters share a reading width, margins, and chapter heading scale. Wide tables scroll within their own container. Published UML image links render as labeled figures, not literal Markdown. The StrictDoc tree and Rustdoc search retain their own styles and behavior.

## Boundaries

- **Always do:** plain English, soft wrap, Mermaid by default, one fact one home, conclusion first, physics that match the crates.
- **Ask first:** renaming public URLs under Pages, changing the README hero media.
- **Never do:** invent research citations; write ADR bodies; hire-manager / interviewer framing; em dashes or en dashes in new prose (prefer commas, parentheses, a hyphen range like `0-50%`, or a second sentence).
