#!/bin/bash
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/contract-types-lead}/lane-env.sh"
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
if ! test -e "$TMPDIR/bin/ar"; then
    ln -s "$(command -v llvm-ar || echo /opt/homebrew/opt/llvm@22/bin/llvm-ar)" "$TMPDIR/bin/ar"
fi
export PATH="$TMPDIR/bin:/opt/homebrew/opt/llvm@22/bin:$PATH"
exec python3 -u oracle/run.py "$@"
