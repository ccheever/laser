#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
if [[ "${1:-}" == --joined ]]; then
    cd ..
    exec python3 -B oracle/section.py store "$2"
fi
export PYTHONDONTWRITEBYTECODE=1
exec python3 -B oracle/check.py "$@"
