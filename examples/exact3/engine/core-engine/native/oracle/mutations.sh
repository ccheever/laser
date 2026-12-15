#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
export CE_TYPES="$PWD/../types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/native"
for name in "$@"; do
    kmutate "$name.lsrk" --root . --max 1 --seed 1 --jobs 1 --out "$TMPDIR/$name.tsv" --run "if [ -n \"\$LANE_ROOT\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutate.py $name" || echo "Review $name"
done
