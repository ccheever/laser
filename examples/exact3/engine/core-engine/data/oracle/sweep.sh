#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
source ../oracle/env.sh
export CE_ENGINE=$(cd .. && pwd)
export TMPDIR="$CARGO_TARGET_DIR/ce-data-mutations"
mkdir -p "$TMPDIR"
for f in "$@"; do
    export CE_SUBJECT=$f
    kmutate "$f.lsrk" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/check.py mutant' --out "oracle/$f-mutations.tsv" || status=$?
done
exit ${status:-0}
