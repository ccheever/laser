#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ -n ${LANE_ROOT:-} ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
fi
export TMPDIR="${CE_WINDOWS_TMP:-$CARGO_TARGET_DIR/ce-windows}"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
exec python3 -B oracle/check.py "$@"
