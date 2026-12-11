#!/usr/bin/env bash
# Produce or check all recordings consumed by the hosted site.
set -euo pipefail
cd "$(dirname "$0")/.."

files=(
    shoal.rrd
    reconnect/reconnect-paired.rrd
    reconnect/reconnect-paired-legacy.rrd
    navigation-drift/navigation-drift.rrd
    navigation-drift/samples.csv
    passive-plume/passive-plume.rrd
    passive-plume/probes.csv
)
index=output/recordings.sha256

checksum() (
    cd output
    for file in "${files[@]}"; do
        if [ ! -s "$file" ] || [ -L "$file" ]; then
            echo "Missing or invalid recording input: $file" >&2
            return 1
        fi
    done
    shasum -a 256 "${files[@]}"
)

case "${1:-}" in
    --verify)
        actual="$(checksum)" && [ -f "$index" ] && [ "$actual" = "$(cat "$index")" ]
        exit
        ;;
    "") ;;
    *) echo "Usage: $0 [--verify]" >&2; exit 2 ;;
esac

mkdir -p output
rm -f "$index"
for file in "${files[@]}"; do rm -f "output/$file"; done
run() { cargo run --release --locked -p shoal-sim --bin "$@"; }

run shoal-sim
run reconnect -- --paired-only
# The full reconnect trial emits the source CSVs used to verify the browser replay.
run reconnect
python3 scripts/pack_reconnect_viewer.py --check
run navigation_drift
run passive_plume

actual="$(checksum)"
printf '%s\n' "$actual" > "$index"
