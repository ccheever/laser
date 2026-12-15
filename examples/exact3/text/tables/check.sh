#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
export RUST_TEST_THREADS=4
cd "$LANE_ROOT/laser/examples/exact3/text/tables"
if [[ "$#" == 1 && "$1" == bench ]]; then
    bash oracle/reference.sh
    python3 assemble.py
    bash oracle/bench.sh
    exit
fi
if [[ "$#" != 0 ]]; then echo 'usage: check.sh [bench]' >&2; exit 2; fi
pin=$(cat "$KPORT/compiler-pin")
echo '{"ok":false,"reason":"check not completed"}' > evidence.json
bash oracle/run.sh 2>&1 | tee "$TMPDIR/differential.log"
bash oracle/adapter/run.sh 2>&1 | tee "$TMPDIR/integration.log"
python3 oracle/evidence.py "$pin"
