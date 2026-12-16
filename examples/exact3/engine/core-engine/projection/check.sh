#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/ce-projection"
mkdir -p "$TMPDIR"
mkdir -p "$TMPDIR/bin"
ln -sfn "$(rustc --print target-libdir)/../bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
export PYTHONOPTIMIZE=0
if [[ ${1:-} = samples ]]; then exec python3 -B oracle/samples.py; fi
if [[ ${1:-} = bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
