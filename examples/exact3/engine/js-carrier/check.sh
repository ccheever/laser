#!/bin/bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true
exec python3 -B oracle/run.py "$@"
