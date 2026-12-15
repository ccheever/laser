#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
export GRAPH_API="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR/graph"
mkdir -p "$TMPDIR"
for GRAPH_FOCUS in "$@"; do
    GRAPH_FOCUS=${GRAPH_FOCUS%.lsrk}
    export GRAPH_FOCUS
    report="$TMPDIR/$GRAPH_FOCUS.tsv"
    rm -f "$report"
    status=0
    kmutate "$GRAPH_FOCUS.lsrk" --root . \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -Bu oracle/mutant.py' \
        --seed "${GRAPH_SEED:-17}" --jobs "${GRAPH_JOBS:-2}" --timeout 55 --out "$report" || status=$?
    [[ "$status" -le 1 && -s "$report" && $(wc -l < "$report") -eq 41 ]] || exit 1
done
