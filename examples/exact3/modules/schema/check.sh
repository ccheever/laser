#!/bin/bash
source "$LANE_ROOT/lane-env.sh"
set -eu
cd "$(dirname "$0")"
source oracle/environment.sh
exec python3 -B oracle/run.py "$@"
