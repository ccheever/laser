#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
if [ "${1:-}" = guards ]; then exec python3 -B oracle/guards.py; fi
python3 -B oracle/check.py "$@"
if [ "$#" -eq 0 ]; then
    python3 -B oracle/guards.py
    python3 -B oracle/audit.py
fi
