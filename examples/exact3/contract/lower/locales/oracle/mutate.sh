#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export CL_LOWER="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR"
runner='python3 -B oracle/mutate.py'
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then runner='. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/mutate.py'; fi
failed=0
for m in "$@"; do
    kmutate "$m.lsrk" --root . --run "$runner $m" --out "$TMPDIR/$m.tsv" || failed=1
done
exit "$failed"
