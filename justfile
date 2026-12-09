rerun_version := "0.45.0"

default:
    @just --list

# Run the simulation and write output/shoal.rrd
sim:
    cargo run --release -p shoal-sim

# Seed sweep → output/sweep.csv + .parquet (SHOAL_SWEEP_SEEDS / SHOAL_SWEEP_OUT)
sweep:
    cargo run --release -p shoal-sim --bin sweep

# Aggregate sweep CSV/Parquet into docs/images/strategy-sweep.svg
chart:
    python3 scripts/chart_sweep.py

# Current-aware path across the eddy (Sofar-style route cost foothold)
route:
    cargo run -p shoal-sim --example route_demo --locked

# Animated early-run SVG preview
preview:
    cargo run -p shoal-sim --example preview_svg --locked -- docs/images/shoal-preview.svg

# Offline ocean GIF from the same early-run path as `preview` (needs ffmpeg)
gif:
    cargo run -p shoal-sim --example preview_gif --locked -- docs/images/shoal-preview.gif

# Serve output/shoal.rrd locally and open it in the matching Rerun web viewer
view:
    python3 scripts/serve_rrd.py {{rerun_version}} output/shoal.rrd

test:
    scripts/ci.sh test

# fmt check, clippy (deny warnings), markdownlint, soft-wrap check
lint:
    scripts/ci.sh fmt clippy markdown

# Rewrite Markdown so each paragraph is one source line (viewer wraps)
softwrap:
    python3 scripts/softwrap_md.py

# Point .agents/skills at skills/ so agents see the committed copies (no drift)
link-skills:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p .agents/skills
    for skill in skills/*; do
      name="$(basename "$skill")"
      [[ -d "$skill" ]] || continue
      target=".agents/skills/$name"
      rm -rf "$target"
      ln -s "../../skills/$name" "$target"
      echo "linked $target -> ../../skills/$name"
    done
# Validate StrictDoc requirements and requirement <-> test traceability
reqs:
    scripts/ci.sh reqs

# Browse requirements in StrictDoc's web UI (matrix + dark theme)
reqs-ui:
    strictdoc server . --config strictdoc.toml

# Full local CI, identical to GitHub Actions; pass stage names to run a subset
ci *stages:
    scripts/ci.sh {{stages}}

# List CI stages
ci-list:
    scripts/ci.sh --list

# Render markdown docs (+ ADR hub) without needing a recording or npm
docs:
    python3 scripts/render_docs.py site/dist/docs

# Build the GitHub Pages artifact from output/shoal.rrd (viewer + docs + requirements)
site:
    scripts/build_site.sh output/shoal.rrd

# Pin check for the hosted viewer (R2.3); pass site/dist after `just site`
pages-check *args:
    python3 scripts/check_pages.py {{args}}

check: ci
