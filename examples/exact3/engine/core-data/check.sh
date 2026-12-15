#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")"
source "${LANE_ROOT:-$(cd ../../../../.. && pwd)}/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
ln -sf "$(command -v wasm-ld)" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
python3 oracle/run.py "$@"
