#!/usr/bin/env bash
source "$(dirname "$0")/../../../../lane-env.sh"
set -euo pipefail
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
export SVG_PIN="$(cat "$KPORT/compiler-pin")"
if [[ ${1:-} == bench ]]; then
    bash oracle/run.sh bench
    exit
fi
if [[ $# != 0 ]]; then echo "usage: ./check.sh [bench]" >&2; exit 2; fi
# A failed or interrupted run must never leave a new success record.
printf '{"passed": false, "compiler": "%s"}\n' "$SVG_PIN" >evidence.json
(cd "$R" && cargo test --offline --locked --release -p exact-svg-parse) 2>&1 | tee "$D/stock.log"
bash oracle/reference.sh 2>&1 | tee "$D/reference.log"
bash oracle/run.sh 2>&1 | tee "$D/svg.log"
python3 oracle/mutate.py 2>&1 | tee "$D/mutations.log"
bash oracle/integrate.sh 2>&1 | tee "$D/integration.log"
test "$SVG_PIN" = "$(cat "$KPORT/compiler-pin")" || { echo "Compiler changed during run" >&2; exit 1; }
python3 oracle/evidence.py
