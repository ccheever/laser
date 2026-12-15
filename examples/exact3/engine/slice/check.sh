#!/bin/bash
source /Users/ccheever/k-port/lanes/slice-painted-host/lane-env.sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" CARGO_HOME="$LANE_ROOT/scratch/cargo"
export PATH="/opt/homebrew/opt/llvm@22/bin:$PATH"
exec python3 -B oracle/run.py "$@"
