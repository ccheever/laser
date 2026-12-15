#!/bin/bash
set -eu
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../.." && pwd)}/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/delivery"
exec python3 -B oracle/check.py "$@"
