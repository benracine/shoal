#!/usr/bin/env bash
# Reproduce the audited whale-watch experiment without building GitHub Pages.
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-}" in
    '') view=false ;;
    --view) view=true ;;
    -h|--help)
        printf '%s\n' 'Usage: bash scripts/local_whale_replay.sh [--view]'
        exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; exit 2 ;;
esac
if [[ $# -gt 1 ]]; then
    printf '%s\n' 'Usage: bash scripts/local_whale_replay.sh [--view]' >&2
    exit 2
fi

for tool in cargo python3; do
    if ! command -v "$tool" >/dev/null; then
        printf 'Install %s before running the local replay.\n' "$tool" >&2
        exit 1
    fi
done
if "$view"; then
    version="$(sed -n 's/^rerun_version := "\(.*\)"/\1/p' justfile)"
    if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
        printf '%s\n' 'Could not read the pinned Rerun version from justfile.' >&2
        exit 1
    fi
    installed="$(rerun --version 2>/dev/null || true)"
    if [[ ! " $installed " =~ [[:space:]]${version//./[.]}[[:space:]] ]]; then
        printf 'Install native Rerun %s or omit --view to generate files without opening them.\n' "$version" >&2
        exit 1
    fi
fi

out="$PWD/output/whale"
mkdir -p "$out"
stage="$(mktemp -d "$out/.local-build.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
cargo test --locked -p shoal-sim --example whale_watch
cargo run --locked -p shoal-sim --example whale_watch -- \
    "$stage/whale-recording.json" "$stage/whale-watch.rrd"
test -s "$stage/whale-watch.rrd"
python3 scripts/check_whale_recording.py "$stage/whale-recording.json" >"$stage/whale-evidence.json"
for artifact in whale-recording.json whale-watch.rrd whale-evidence.json; do
    mv -f "$stage/$artifact" "$out/$artifact"
    printf '%s\n' "$out/$artifact"
done
if "$view"; then
    rerun "$out/whale-watch.rrd"
fi
