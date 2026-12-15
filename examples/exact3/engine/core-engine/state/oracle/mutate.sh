#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
cd "$(dirname "$0")/.."
export CE_TYPES="$(realpath ../types.lsrk)"
export TMPDIR="$CARGO_TARGET_DIR/ce-state"
for name in "$@"; do
    kmutate "$name.lsrk" --root . --seed 1 --max 40 --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutation.py '"$name" \
        --out "$TMPDIR/$name.tsv"
done
