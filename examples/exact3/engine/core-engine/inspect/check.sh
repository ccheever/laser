#!/usr/bin/env bash
# Run from any checkout with ~/k-port/env.sh (or a lane env) sourced. Tools
# and trees come from the environment: LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
# CARGO_TARGET_DIR, and the Exact3 tree at the pin in RUST_TREE (default
# EXACT3_BASE). Evidence is written to $CARGO_TARGET_DIR/ce-inspect-check/
# evidence.json, or to the file CE_EVIDENCE names.
#   ./check.sh          every stage; exit 0 only when all pass
#   ./check.sh k        rung 1 and the K replay only (no Rust builds)
#   ./check.sh bench    timing and peak memory
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE to the Exact3 tree at the pin}}"
export PYTHONOPTIMIZE=0 RUST_TEST_THREADS=2 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/ce-inspect-check" LEAN_NUM_THREADS=2 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
