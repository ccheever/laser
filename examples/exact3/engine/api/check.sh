#!/usr/bin/env bash
set -euo pipefail
source /home/ccheever/k-port/lanes/engine-api/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/engine/api"
s="$LANE_ROOT/scratch"
export TMPDIR="$s" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == bench ]]; then
    if [[ ! -x "$s/compare" || oracle/main.rs -nt "$s/compare" || ! -f evidence.json ]]; then bash check.sh; fi
    "$s/compare" bench
    exit
fi
rm -f evidence.json
bash oracle/ignored.sh stock
bash oracle/harvest.sh
bash oracle/ignored.sh harvest
bash oracle/vectors.sh
python3 oracle/pack.py
python3 oracle/pack.py --small
bash oracle/check.sh | tee "$s/check.log"
python3 oracle/mutate.py > "$s/mutations.log"
bash oracle/adapter/run.sh
bash oracle/ignored.sh adapter
python3 oracle/evidence.py
