#!/bin/bash
set -eu
source "$(dirname "$0")/../../../../../lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/sdui/server"
export TMPDIR="$LANE_ROOT/scratch"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
ln -sf "$(dirname "$(command -v wasm-ld)")/../rust-lld" "$TMPDIR/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR:$PATH"
exec python3 -B oracle/check.py "$@"
