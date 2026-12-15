#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/fields" LEAN_NUM_THREADS=2 RUST_TEST_THREADS=2
mkdir -p "$TMPDIR"
if [[ ${1:-} == build ]]; then export RUST_TREE=${RUST_TREE:-.}; else export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"; fi
host=$(rustc -vV | sed -n "s/^host: //p")
mkdir -p "$TMPDIR/bin"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
if [[ ${1:-} == lead ]]; then exec python3 -B oracle/lead.py; fi
exec python3 -B oracle/check.py "$@"
