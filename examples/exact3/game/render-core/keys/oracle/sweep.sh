#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/../.."
replay=$1
shift
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
for file in "$@"; do
    kmutate "keys/$file.lsrk" --root . --run "python3 keys/oracle/mutate.py '$replay' $file.lsrk" --out "$replay/$file.tsv" --jobs 1 || failed=1
done
exit "${failed:-0}"
