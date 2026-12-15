#!/usr/bin/env bash
set -eo pipefail
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/layout-columns}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
