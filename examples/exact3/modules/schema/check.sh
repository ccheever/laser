#!/bin/bash
source /Users/ccheever/k-port/lanes/modules-schema/lane-env.sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk
exec python3 -B oracle/run.py "$@"
