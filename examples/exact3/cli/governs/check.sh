#!/usr/bin/env bash
set -eu
source "${LANE_ROOT:?source lane-env.sh}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" CARGO_NET_OFFLINE=true
export PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
