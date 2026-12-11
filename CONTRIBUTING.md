# Contributing

Set up Shoal locally and run the same checks used in CI. See [Principles](docs/principles.md) for how tests link to requirements.

## Setup

Requires [mdBook 0.5.2](https://github.com/rust-lang/mdBook/releases/tag/v0.5.2) for the site, Rust (pinned in `rust-toolchain.toml`), [just](https://just.systems/), Python 3, [StrictDoc](https://strictdoc.readthedocs.io/) (`python3 -m pip install -r .github/requirements-pages.txt`), and Node (for Tailwind and markdownlint). Optional: `cargo-deny`.

Build output goes to `~/.cache/cargo-target/swarm` (set in `.cargo/config.toml`) so it stays out of synced folders.

## Everyday commands

```sh
just chart    # aggregate sweep into docs/images/strategy-sweep.svg
just ci       # everything GitHub Actions runs, in the same order
just docs     # build the mdBook into site/dist/docs (no recording needed)
just lint     # rustfmt, clippy, markdownlint
just preview  # refresh docs/images/shoal-preview.svg from a short run
just reqs     # check requirements and their test links
just route    # current-aware path demo across the eddy
just sim      # run a scenario, write output/shoal.rrd
just site     # build the full Pages artifact: viewer + docs + requirements
just softwrap # one source line per paragraph (viewer wraps)
just sweep    # seed sweep → output/sweep.csv + .parquet
just test     # run tests
just view     # open output/shoal.rrd in the Rerun web viewer
```

`just docs` is the fast loop for prose. `just site` still builds everything the hosted site needs, including StrictDoc under `/requirements/`. To generate the complete recording set and check the browser replay against it, run `bash scripts/build_recordings.sh`. Pages may reuse a verified recording set when only the site or prose changed. Every pull request still builds the site and tests the 40-minute comparison in a browser.

`scripts/ci.sh` is the single definition of CI stages. GitHub Actions runs the same script in named jobs: **Housekeeping** (fmt, clippy, deny, markdown) gates **Compile**, **Prove**, **Document**, and **Specify** (requirements trace and the Pages pin check). The Pages check also covers chapter navigation and the Results page.

## Documentation

The [docs index](docs/README.md) links the reader-facing chapters. Pages builds those chapters with mdBook from `docs/`, and the separate StrictDoc browser from `requirements/`. The Pages build stages the chapter URLs and shared header from the same navigation data used by the rest of the site.

**Soft wrap only.** Write each paragraph (and each list item) as one source line and let the editor or viewer wrap it. Do not hard-wrap prose at a column. Markdownlint keeps `MD013` off for that reason. `python3 scripts/softwrap_md.py` rewrites the tree; `--check` exits non-zero if anything is still hard-wrapped.

### Site layout

The Pages build compiles `site/shell.css` with the pinned Tailwind CLI. Edit the shared palette, header, rails, gutters, and widths there. Keep widget styles with the viewer and book-only adjustments in `book/shoal-book.css`. Tailwind Preflight is off so it does not reset mdBook or Rustdoc.

With a built Pages preview (including Bevy) and Playwright installed, run `SHOAL_PUBLIC_PREVIEW=http://127.0.0.1:8917/shoal/ node scripts/check_unified_shell_browser.cjs` to check the layout at phone, tablet, and desktop widths.

## Code standards

- Clippy checks for no `unwrap`, `expect`, panics, indexing, `as` casts, or unchecked integer arithmetic. Fix the code; when a suppression is truly needed, use `#[expect(lint, reason = "...")]` on the smallest item.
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
