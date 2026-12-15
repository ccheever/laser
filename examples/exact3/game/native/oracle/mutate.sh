#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
mkdir -p oracle/mutations
for f in "$@"; do
    cmd="./check.sh replay $f"
    if [ -n "${LANE_ROOT:-}" ]; then cmd='. "$LANE_ROOT/lane-env.sh"; '"$cmd"; fi
    kmutate "$f.lsrk" --root . --run "$cmd" --max "${FAULTS:-40}" --timeout "${MUTATION_TIMEOUT:-180}" --out "oracle/mutations/$f.tsv" || test -s "oracle/mutations/$f.tsv"
done
