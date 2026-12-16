#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/ta${TA_SUFFIX:-}"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang" CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
if [[ ${1:-} == wasm ]]; then exec python3 -Bu oracle/wasm.py; fi
exec python3 -Bu oracle/gate.py "$@"
