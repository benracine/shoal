#!/usr/bin/env bash
# Single source of truth for CI: GitHub Actions runs these same stages.
#
#   scripts/ci.sh                 run every stage in order, fail fast
#   scripts/ci.sh clippy test     run only the named stages, in the given order
#   scripts/ci.sh --list          list stages
#
# Optional stages (deny, nextest) skip when their tool is missing unless
# CI_REQUIRE_OPTIONAL=1, which GitHub Actions sets after installing them.
# Must stay compatible with macOS /bin/bash 3.2.
set -euo pipefail

cd "$(dirname "$0")/.."

MARKDOWNLINT_VERSION="0.24.2"
STAGES="fmt clippy build test doc markdown reqs pages deny"
OPTIONAL_STAGES="deny nextest"

now() { perl -MTime::HiRes=time -e 'printf "%.3f\n", time'; }

have() { command -v "$1" > /dev/null 2>&1; }

skip_or_fail() {
    if [ "${CI_REQUIRE_OPTIONAL:-0}" = "1" ]; then
        echo "error: $1 is required (CI_REQUIRE_OPTIONAL=1) but not installed" >&2
        return 1
    fi
    echo "skip: $1 not installed ($2)"
    return 0
}

stage_fmt() { cargo fmt --all --check; }

stage_clippy() {
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
}

stage_build() { cargo build --workspace --all-targets --all-features --locked; }

stage_test() { cargo test --workspace --all-features --locked; }

stage_doc() {
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps \
        --document-private-items --locked
}

stage_markdown() {
    npx -y "markdownlint-cli2@${MARKDOWNLINT_VERSION}"
    python3 scripts/softwrap_md.py --check
}

stage_reqs() {
    reqs_out="$(mktemp -d)"
    trap 'rm -rf "$reqs_out"' EXIT
    strictdoc export . --config strictdoc_config.py --output-dir "$reqs_out" --no-parallelization > /dev/null
    test -f "$reqs_out/html/traceability_matrix.html"
    test -f "$reqs_out/html/_static/custom.css"
    python3 scripts/check_trace.py
    python3 -m unittest discover -s scripts -p test_check_trace.py
}

stage_pages() {
    # Source-level R2.3 inspection; the Pages workflow also checks the built dist.
    python3 scripts/check_pages.py
    node scripts/check_docs_navigation.cjs
}

stage_deny() {
    if ! have cargo-deny; then
        skip_or_fail cargo-deny "cargo install cargo-deny --locked"
        return
    fi
    cargo deny --all-features --locked check
}

stage_nextest() {
    if ! have cargo-nextest; then
        skip_or_fail cargo-nextest "cargo install cargo-nextest --locked"
        return
    fi
    cargo nextest run --workspace --all-features --locked
}

is_stage() {
    local s
    for s in $STAGES $OPTIONAL_STAGES; do
        [ "$s" = "$1" ] && return 0
    done
    return 1
}

if [ "${1:-}" = "--list" ]; then
    echo "default: $STAGES"
    echo "optional (skip if tool missing): $OPTIONAL_STAGES"
    exit 0
fi

if [ "$#" -gt 0 ]; then
    selected="$*"
else
    selected="$STAGES"
fi

for s in $selected; do
    if ! is_stage "$s"; then
        echo "error: unknown stage '$s' (try --list)" >&2
        exit 2
    fi
done

summary=""
total_start="$(now)"
for s in $selected; do
    echo
    echo "==> [$s]"
    start="$(now)"
    # errexit is ignored inside `if` conditions, so run the stage outside one.
    set +e
    (
        set -e
        "stage_$s"
    )
    rc=$?
    set -e
    elapsed="$(perl -e "printf '%.1f', $(now) - $start")"
    if [ "$rc" -ne 0 ]; then
        echo "==> [$s] FAILED (exit $rc) after ${elapsed}s" >&2
        exit 1
    fi
    echo "==> [$s] ok (${elapsed}s)"
    summary="${summary}$(printf '  %-9s %7ss' "$s" "$elapsed")"$'\n'
done

echo
echo "CI passed:"
printf '%s' "$summary"
printf '  %-9s %7ss\n' total "$(perl -e "printf '%.1f', $(now) - $total_start")"
