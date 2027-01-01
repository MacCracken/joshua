#!/bin/bash
# Run the benchmarks and add the results to bench-history.csv.
#
# Arguments are passed on to criterion, for example a filter or `--measurement-time 3`.
# (The first rows of the file have no timestamp: they are from before it was recorded.)
set -euo pipefail
cd "$(dirname "$0")/.."

HISTORY=bench-history.csv
TIMESTAMP=$(date -u +%Y-%m-%dT%H:%M:%SZ)
COMMIT=$(git rev-parse --short HEAD)
# Numbers from uncommitted code must not look like numbers of the commit below them.
if [ -n "$(git status --porcelain -- src benches Cargo.toml)" ]; then
    COMMIT="$COMMIT-dirty"
fi

# If this fails, nothing is recorded.
OUTPUT=$(
    cargo bench --bench benchmarks -- --output-format bencher "$@"
    cargo bench --bench integrations --all-features -- --output-format bencher "$@"
)
echo "$OUTPUT"

# Criterion groups the digits of numbers: "27,222 ns/iter".
ROWS=$(sed -nE '/^test .* bench: /{s/([0-9]),([0-9])/\1\2/g; s|^test ([^ ]+) \.\.\. bench: +([0-9]+) ns/iter \(\+/- ([0-9]+)\)$|\1,\2,\3|p}' <<<"$OUTPUT")
if [ -z "$ROWS" ]; then
    echo "error: no results found in the output, nothing recorded" >&2
    exit 1
fi
sed "s|^|$TIMESTAMP,$COMMIT,|" <<<"$ROWS" >>"$HISTORY"
