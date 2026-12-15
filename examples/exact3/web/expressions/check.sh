#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export TMPDIR="$CARGO_TARGET_DIR/webexpressions"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2
if ! command -v wasm-ld >/dev/null; then
    export PATH="$(rustc --print target-libdir)/../bin/gcc-ld:$PATH"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null && command -v wasm-ld >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
exec python3 -B oracle/check.py "$@"
