#!/usr/bin/env bash
set -euo pipefail
source /home/ccheever/k-port/lanes/engine-api/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/engine/api"
s="$LANE_ROOT/scratch"
export TMPDIR="$s" PYTHONDONTWRITEBYTECODE=1
rm -f evidence.json
bash oracle/harvest.sh
bash oracle/vectors.sh
python3 oracle/pack.py
python3 oracle/pack.py --small
bash oracle/check.sh | tee "$s/check.log"
python3 oracle/mutate.py > "$s/mutations.log"
bash oracle/adapter/run.sh
python3 oracle/evidence.py
