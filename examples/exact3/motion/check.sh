#!/bin/bash
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/motion-lead}/lane-env.sh"
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
export PATH="/opt/homebrew/opt/llvm@22/bin:$PATH"
exec python3 -B oracle/check.py "$@"
