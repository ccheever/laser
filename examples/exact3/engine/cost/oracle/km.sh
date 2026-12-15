#!/usr/bin/env bash
set -eo pipefail
if [[ -n "$LANE_ROOT" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ec-faults"
mkdir -p "$TMPDIR"
for f in "$@"; do
    kmutate "$f" --jobs 2 --root "$PWD" --run 'if [ -n "$LANE_ROOT" ]; then source "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/faults.py '"$f" --out "$TMPDIR/$f.tsv"
done
