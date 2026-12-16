#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d "${CARGO_TARGET_DIR:?}/providers.XXXXXXXX")
export TMPDIR="$work"
echo "Build and logs in $work"
python3 oracle/foreign.py "$work" "$@"
