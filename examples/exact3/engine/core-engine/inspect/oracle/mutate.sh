#!/usr/bin/env bash
# Sweep each named K file: at most 40 faults, two jobs. The fast stage
# replays this file's committed vectors through K (wasm32); for canonical
# the whole stage adds the 96 captured application images.
set -u
status=0
cd "$(dirname "$0")/.."
: "${LASER:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/ce-inspect" CE_TYPES="$PWD/../types.lsrk" CE_WASM="$PWD/../oracle/wasm_test.js" LEAN_NUM_THREADS=2
mkdir -p "$TMPDIR"
for group in "$@"; do
    if [ "$group" = canonical ]; then
        stages=(--fast "python3 -B oracle/mutate.py $group" --run "python3 -B oracle/mutate.py $group --live")
    else
        stages=(--run "python3 -B oracle/mutate.py $group")
    fi
    kmutate "$group.lsrk" --root . --max 40 --jobs 2 "${stages[@]}" --out "$TMPDIR/$group.tsv" || status=1
done
exit "$status"
