#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/core-engine/mutations"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then
    set -- linear inset packing stacking_absent sides border stacking lib lifecycle queue
fi
result=0
for name in "$@"; do
    echo "$name"
    dir=paint
    if [[ $name == lib || $name == lifecycle || $name == queue ]]; then
        dir=engine
    fi
    kmutate "$dir/$name.lsrk" --root . --out "$TMPDIR/$name.tsv" \
        --run ". \"\$LANE_ROOT/lane-env.sh\" && python3 -B oracle/mutation.py $name" || result=$?
done
exit "$result"
