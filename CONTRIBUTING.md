# Contributing

How to set up the repo, run the usual commands, and match the prose and code rules. Start from the [docs hub](docs/README.md); the engineering loop is spelled out in [Principles](docs/principles.md).

## Setup

Requires Rust (pinned in `rust-toolchain.toml`), [just](https://just.systems/), Python 3, [StrictDoc](https://strictdoc.readthedocs.io/) (`uv tool install strictdoc`), and Node (for markdownlint). Optional: `cargo-deny`.

Build output goes to `~/.cache/cargo-target/swarm` (set in `.cargo/config.toml`) so it stays out of synced folders.

## Everyday commands

```sh
just sim      # run a scenario, write output/shoal.rrd
just view     # open output/shoal.rrd in the Rerun web viewer
just sweep    # seed sweep → output/sweep.csv + .parquet
just chart    # aggregate sweep into docs/images/strategy-sweep.svg
just route    # current-aware path demo across the eddy
just preview  # refresh docs/images/shoal-preview.svg from a short run
just softwrap # one source line per paragraph (viewer wraps)
just docs     # render markdown docs into site/dist/docs (no recording needed)
just site     # build the full Pages artifact: viewer + docs + requirements
just test     # run tests
just lint     # rustfmt, clippy, markdownlint
just reqs     # check requirements and their test links
just ci       # everything GitHub Actions runs, in the same order
```

`just docs` is the fast loop for prose. `just site` still builds everything the hosted site needs, including StrictDoc under `/requirements/`.

`scripts/ci.sh` is the single definition of CI stages. GitHub Actions runs the same script in named jobs: **Housekeeping** (fmt, clippy, deny, markdown) gates **Compile**, **Prove**, **Document**, and **Specify** (requirements trace and the Pages pin check). A green `just ci` locally means a green build.

## Documentation

The docs are part of the product. Start from the [docs reading path](docs/README.md). Keep `docs/` (prose, ADRs, research) and `requirements/` (StrictDoc + test links) as separate source trees; they join in the Pages artifact. For anything larger than a one-line fix, write or update the spec and the requirements it implies before changing code (see [AGENTS.md](AGENTS.md)).

## Prose

Prefer **plain English** in **complete sentences**. Use a technical term only when a plain word would be wrong or vague, then say the plain meaning next to it the first time (for example, “one speaker at a time (half-duplex)”). Avoid telegram fragments on reader-facing pages (README, hosted docs, site chrome); crate docs and requirements may stay precise.

**Soft wrap only.** Write each paragraph (and each list item) as one source line and let the editor or viewer wrap it. Do not hard-wrap prose at a column. Markdownlint keeps `MD013` off for that reason. `python3 scripts/softwrap_md.py` rewrites the tree; `--check` exits non-zero if anything is still hard-wrapped.

## Code standards

- Clippy runs at near safety-critical strictness: no `unwrap`, `expect`, panics, indexing, `as` casts, or unchecked integer arithmetic. Fix the code; when a suppression is truly needed, use `#[expect(lint, reason = "...")]` on the smallest item.
- Simulation and protocol code must stay deterministic and free of I/O. See [Architecture · invariants](docs/architecture.md#invariants).
- A feature is done when its state shows up in Rerun playback.

## Diagrams

Use [Mermaid](https://mermaid.js.org/) in fenced `mermaid` blocks; GitHub renders them inline. Prefer `flowchart TD` over `LR` unless a left-to-right layout is clearly clearer. Never draw diagrams in ASCII. PlantUML is acceptable only for a diagram Mermaid cannot express, checked in alongside a rendered SVG, since GitHub does not render PlantUML.

## Requirements and tests

Requirements live in [`requirements/`](requirements/); see its [README](requirements/README.md). A test that verifies a requirement says so in its doc comment:

```rust
/// @relation(R4.1, scope=function)
#[test]
fn next_dive_aims_at_the_strongest_sample() { /* ... */ }
```

Mark the requirement `Implemented` in the same commit. `just reqs` fails if an implemented requirement has no test, or a test cites one that is not implemented.

## Decisions

Significant choices get a short record in [`docs/adr/`](docs/adr/): context, decision, alternatives, consequences. Copy the newest one as a template.

## Commits

Small commits, each building and passing `just ci`. Subject line in the imperative, under 72 characters; the body says why.
