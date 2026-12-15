#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"
    else export RUST_TREE="${EXACT3_BASE:?}"
    fi
fi
export TMPDIR="$CARGO_TARGET_DIR/snapshot"
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export LEAN_NUM_THREADS=2 RUST_TEST_THREADS=2
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PATH="$TMPDIR/bin:$PATH"
if [[ ${1:-} == test ]]; then exec python3 -Bu oracle/check.py "$@"; fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    host=$(rustc -vV | sed -n 's/^host: //p')
    mkdir -p "$TMPDIR/bin"
    ln -sfn "$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$major"
fi
exec python3 -Bu oracle/check.py "$@"
