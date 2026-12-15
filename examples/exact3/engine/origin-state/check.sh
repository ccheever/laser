#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
source "${LANE_ROOT:-$(cd ../../../../.. && pwd)}/lane-env.sh"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
mkdir -p "$S/ref" "$S/bin"
ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$S/bin:$PATH"
exec python3 oracle/run.py "$@"
