#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
cd "$(dirname "$0")/.."
export CE_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/ce-state"
mkdir -p "$TMPDIR"
for name in "$@"; do
    rm -f "$TMPDIR/$name.tsv"
    rc=0
    kmutate "$name.lsrk" --root . --seed 1 --max 40 --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutation.py '"$name" \
        --out "$TMPDIR/$name.tsv" || rc=$?
    if ((rc != 0 && rc != 1)); then exit "$rc"; fi
    python3 -B oracle/audit.py "$name"
done
