#!/bin/bash
source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/num"
d="$LANE_ROOT/scratch"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == bench ]]; then
    exec bash oracle/bench.sh
fi
[[ $# == 0 ]] || exit 2
# Publish only after all stages succeed. Keep diagnostics under scratch.
rm -f evidence.json
bash oracle/stock.sh 2>&1 | tee "$d/reference.log"
bash oracle/harvest.sh | tee "$d/harvest.log"
bash oracle/join.sh
cat "$d/tests.lsrk" "$d/extra.lsrk" > "$d/literals.lsrk"
"$LASER" test "$d/literals.lsrk" --target=native64 --json | tee "$d/literals.json"
python3 oracle/batches.py | tee "$d/three-arm.log"
python3 -u oracle/mutate.py | tee "$d/refused.log"
bash oracle/build.sh | tee "$d/normal.log"
cp "$d/replay-build.json" "$d/normal-build.json"
bash oracle/build.sh --force-all-checks | tee "$d/all-checks.log"
bash oracle/integrate.sh 2>&1 | tee "$d/adapter.log"
python3 oracle/evidence.py
