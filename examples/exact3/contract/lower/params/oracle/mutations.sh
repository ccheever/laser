#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export CL_LEAD="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/cl_params"
mkdir -p "$TMPDIR"
for f in "$@"; do
  kmutate "$f.lsrk" --root . --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/mutate.py >"$CARGO_TARGET_DIR/cl_params/km-debug" 2>&1' --seed 1245 --max 4 --jobs 1 --out "$TMPDIR/$f.tsv"
done
