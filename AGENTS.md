# Agent instructions

Read [ARCHITECTURE.md](ARCHITECTURE.md) and [CONTRIBUTING.md](CONTRIBUTING.md) first; they apply to agents too.

## Rules

- **Rerun tells the story.** A change is not done until its state appears in playback, with a blueprint a viewer does not have to rearrange.
- **Plain English first** on README, hosted docs, and site chrome. Use a technical term only when a plain word is not precise enough; gloss it on first use (see CONTRIBUTING.md). Soft-wrap markdown only; do not hard-wrap prose.
- **Diagrams in Mermaid,** never ASCII; prefer `TD` over `LR` (see CONTRIBUTING.md).
- **Stay in scope.** Work from [ROADMAP.md](ROADMAP.md) in order. Do not start anything listed as deferred in ARCHITECTURE.md unless the roadmap names a thin foothold already landed.
- **Run `just ci` before finishing** and fix everything it reports.
- **Requirements are frozen.** Change `requirements/` only together with the test that verifies the change.
- **Do not write the ADRs in `docs/adr/`.** The author writes those; you may fix formatting or links.
- **No AI attribution in commits:** no `Co-authored-by` or other trailers naming an AI tool.
- **Commit and push early and often.** Prefer small focused commits over one large dump, and push each batch to `origin` so the author can review on GitHub. Do not wait for a perfect whole feature unless they say to hold the push.
- **Do not change** the pinned toolchain, the Rerun version, or the cargo target directory without asking.

## Skills

Project skills live in [`skills/`](skills/) (installable via `npx skills add benracine/shoal`). Cursor also loads them through symlinks under `.cursor/skills/`.

- `rust-swarm-engineering`: lint-clean Rust, determinism, Rerun conventions, test ladder.
- `writing-incose-requirements`: requirement statements and test links.
- `numerical-optimization`: estimation, scheduling, tolerances, sweeps.
