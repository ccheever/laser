#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
