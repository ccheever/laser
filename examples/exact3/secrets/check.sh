#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/secrets/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/secrets"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
exec python3 oracle/run.py "$@"
