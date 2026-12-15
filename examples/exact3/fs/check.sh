#!/bin/bash
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../.." && pwd)}/lane-env.sh"
set -eu
cd "$LANE_ROOT/laser/examples/exact3/fs"
export TMPDIR="$LANE_ROOT/scratch"
exec python3 oracle/run.py "$@"
