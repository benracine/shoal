rerun_version := "0.45.0"

default:
    @just --list

# Run the simulation and write swarm.rrd
sim:
    cargo run --release -p swarm-sim

# Serve swarm.rrd locally and open it in the matching Rerun web viewer
view:
    python3 scripts/serve_rrd.py {{rerun_version}} swarm.rrd

test:
    scripts/ci.sh test

# fmt check, clippy (deny warnings), markdownlint
lint:
    scripts/ci.sh fmt clippy markdown

# Validate StrictDoc requirements and requirement <-> test traceability
reqs:
    scripts/ci.sh reqs

# Browse requirements in StrictDoc's web UI
reqs-ui:
    strictdoc server requirements

# Full local CI, identical to GitHub Actions; pass stage names to run a subset
ci *stages:
    scripts/ci.sh {{stages}}

# List CI stages
ci-list:
    scripts/ci.sh --list

check: ci
