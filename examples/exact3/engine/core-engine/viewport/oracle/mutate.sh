#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
cd "$(dirname "$0")/.."
: "${RUST_TREE:=$LANE_ROOT/rust}"
export CE_HOME="$(cd .. && pwd)" RUST_TREE TMPDIR="$CARGO_TARGET_DIR/ce-viewport"
mkdir -p "$TMPDIR"
for name in "$@"; do
    status=0
    kmutate "$name.lsrk" --root . --seed 1 --max 40 --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '"$name" \
        --out "$TMPDIR/$name.tsv" || status=$?
    if (( status>1 )); then exit "$status"; fi
done
