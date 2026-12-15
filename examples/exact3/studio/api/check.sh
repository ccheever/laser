#!/bin/bash
source /home/ccheever/k-port/lanes/idp-fixture-studio/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
exec python3 oracle/run.py "$@"
