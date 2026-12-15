#!/bin/bash
source "$(cd "$(dirname "$0")"/../../../.. && pwd)/lane-env.sh"
set -eu
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
cd "$TMPDIR"
exec python3 "$LANE_ROOT/laser/examples/exact3/scene/oracle/check.py" "$@"
