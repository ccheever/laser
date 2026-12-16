#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export TMPDIR="$CARGO_TARGET_DIR/storage/tmp" CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if ! command -v wasm-ld >/dev/null; then
    export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
fi
major=$(clang -dumpversion | cut -d. -f1)
if command -v wasm-ld >/dev/null && ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sfn "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
if [[ ${1:-} == fault ]]; then exec python3 -B oracle/fault.py; fi
python3 -B oracle/check.py "$@"
