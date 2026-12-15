#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export CL_LOWER="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR"
failed=0
for m in "$@"; do
    kmutate "$m.lsrk" --root . --run "python3 -B oracle/mutate.py $m" --out "$TMPDIR/$m.tsv" || failed=1
done
exit "$failed"
