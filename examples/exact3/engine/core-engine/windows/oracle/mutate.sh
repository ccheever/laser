#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -uo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ -n ${LANE_ROOT:-} ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
fi
export TMPDIR="${CE_WINDOWS_TMP:-$CARGO_TARGET_DIR/ce-windows}"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --seed 1212 --max 40 --jobs 2 --out "$TMPDIR/$file.tsv" \
        --run "if [ -n \"\$LANE_ROOT\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutation.py $file"
done
