#!/bin/bash
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" CARGO_NET_OFFLINE=true
cd "$LANE_ROOT/laser/examples/exact3/game/render-core"
work=$(mktemp -d "$TMPDIR/render.XXXXXXXX")
echo "Build and logs in $work"
mkdir "$work/bin"
ln -s "$(command -v llvm-ar)" "$work/bin/ar"
export PATH="$work/bin:$HOME/.bun-1.4.5/bin:$PATH"
python3 oracle/schedule/check.py "$work" "${1:-check}"
