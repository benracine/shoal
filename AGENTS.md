# Agent instructions

Read [docs/architecture.md](docs/architecture.md) and [CONTRIBUTING.md](CONTRIBUTING.md) first; they apply to agents too.

## Rules

- **Rerun tells the story.** A change is not done until its state appears in playback, with a blueprint a viewer does not have to rearrange.
- **Plain English first** on README, hosted docs, and site chrome. Use a technical term only when a plain word is not precise enough; gloss it on first use (see CONTRIBUTING.md). Soft-wrap markdown only; do not hard-wrap prose.
- **Diagrams in Mermaid,** never ASCII; prefer `TD` over `LR` (see CONTRIBUTING.md).
- **Stay in scope.** Work from [docs/roadmap.md](docs/roadmap.md) in order. Do not start anything listed as deferred in [docs/architecture.md](docs/architecture.md) unless the roadmap names a thin foothold already landed.
- **Run `just ci` before finishing** and fix everything it reports.
- **Spec before code.** For anything larger than a one-line fix, load the global `spec-driven-development` skill and write or update the spec (and the StrictDoc requirements it implies) before implementation. Documentation and requirements are the source of truth.
- **Requirements are frozen.** Change `requirements/` only together with the test that verifies the change.
- **Do not write the ADRs in `docs/adr/`.** The author writes those; you may fix formatting or links.
- **No AI attribution in commits:** no `Co-authored-by` or other trailers naming an AI tool.
- **Commit and push early and often.** Prefer small focused commits over one large dump, and push each batch to `origin` so the author can review on GitHub. Do not wait for a perfect whole feature unless they say to hold the push.
- **Do not change** the pinned toolchain, the Rerun version, or the cargo target directory without asking.

## Skills

[`skills/`](skills/) is the only place to edit project skills. Other tools discover them through local symlinks; do not copy them and do not run `npx skills add benracine/shoal` inside this repo.

After clone (or whenever a skill is added under `skills/`), run `just link-skills`. That points `.agents/skills/<name>` at `skills/<name>`. `.agents/` and `.cursor/` stay gitignored.

Third-party skills install into `.agents/skills/` via the skills CLI as usual. Prefer `npx skills add … -g` when a skill is not specific to this repo. This machine already has Addy Osmani's `spec-driven-development` globally (`npx skills add addyosmani/agent-skills --skill spec-driven-development -g`).

Consumers of these skills (other repos) install with `npx skills add benracine/shoal`.

- `rust-swarm-engineering`: lint-clean Rust, determinism, Rerun conventions, test ladder.
- `writing-incose-requirements`: requirement statements and test links.
- `numerical-optimization`: estimation, scheduling, tolerances, sweeps.
- `spec-driven-development` (global): write the spec before code; gate plan and implementation on that spec.
