#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/receipts/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if ! command -v wasm-ld >/dev/null; then
    ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/rust-lld" "$TMPDIR/wasm-ld"
    ln -sf wasm-ld "$TMPDIR/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    export PATH="$TMPDIR:$PATH"
fi
if [[ ${1:-} == bench ]]; then exec python3 -B oracle/bench.py; fi
python3 -B oracle/check.py "$@"
