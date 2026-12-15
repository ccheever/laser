#!/bin/bash
set -eu
cd "$(dirname "$0")"
source "$(cd ../../../../../.. && pwd)/lane-env.sh"
exec python3 "$LANE_ROOT/laser/examples/exact3/engine/wire/oracle/run.py" style "$@"
