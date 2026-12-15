#!/bin/bash
source /Users/ccheever/k-port/lanes/game-collide-steer/lane-env.sh
set -euo pipefail
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch/${PWD##*/}"
mkdir -p "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
