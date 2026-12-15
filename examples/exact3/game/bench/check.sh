#!/bin/bash
source /Users/ccheever/k-port/lanes/game-clips-scene/lane-env.sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
exec python3 oracle/check.py "$@"
