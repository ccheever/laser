#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
case "${1:-all}" in
    k|join|mutations) ;;
    *) : "${RUST_TREE:?Set RUST_TREE to the Exact3 checkout}" ;;
esac
export TMPDIR="${CARGO_TARGET_DIR:?}/native"
mkdir -p "$TMPDIR"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$TMPDIR/bin"
ln -sfn "$(rustc --print target-libdir)/../bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
exec python3 -B oracle/check.py "$@"
