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
    set -- linear inset packing stacking_absent sides border stacking lib lifecycle queue launch run
fi
for name in "$@"; do
    dir=paint
    if [[ -f engine/$name.lsrk ]]; then
        dir=engine
    fi
    kmutate "$dir/$name.lsrk" --root . --out "$TMPDIR/$name.tsv" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutation.py $name"
done
python3 -B oracle/mutation.py --audit "$@"
