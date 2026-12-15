#!/bin/bash
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/kernel-style-lead}/lane-env.sh"
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
export PATH="/opt/homebrew/opt/llvm@22/bin:$PATH"
mkdir -p "$TMPDIR/style-bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/style-bin/ar"
export PATH="$TMPDIR/style-bin:$PATH"
exec python3 -B oracle/check.py "$@"
