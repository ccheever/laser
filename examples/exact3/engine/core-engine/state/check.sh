#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ce-state.XXXXXXXX")"
    export CARGO_TARGET_DIR
    printf 'Using CARGO_TARGET_DIR=%s\n' "$CARGO_TARGET_DIR" >&2
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
mkdir -p "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR/ce-state"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-.}}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 LEAN_NUM_THREADS=2 RUST_TEST_THREADS=2
mkdir -p "$TMPDIR/bin"
export PATH="$TMPDIR/bin:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
ln -sfn "$(command -v wasm-ld)" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
if [[ ${1:-} == ring-worker ]]; then exec python3 -Bu oracle/ring_worker.py; fi
if [[ ${1:-} == combined ]]; then exec python3 -Bu oracle/combined_check.py "${@:2}"; fi
exec python3 -Bu oracle/check.py "$@"
