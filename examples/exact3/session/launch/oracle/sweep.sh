#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export SESSION_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p oracle/retested
for file in "$@"; do
    feature=${file%.lsrk}
    kmutate "$feature.lsrk" --root . --out "oracle/retested/$feature.tsv" \
      --run 'if test -n "$LANE_ROOT"; then source "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py '"$feature"
    python3 -B oracle/fingerprint.py "$feature"
done
