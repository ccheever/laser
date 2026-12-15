#!/bin/bash
source /Users/ccheever/k-port/lanes/game-kin-id-player/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch/${PWD##*/}"
mkdir -p "$S"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
