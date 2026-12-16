#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export RESIDENT_SESSION="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/resident-tmp"
mkdir -p "$TMPDIR" mutations
for file in $(cat sources.order); do
    kmutate "$file" --root . --run './check.sh replay' --out "mutations/${file%.lsrk}.tsv"
done
