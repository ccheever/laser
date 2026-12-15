#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/viewport"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2
if [[ ${1:-} == compare ]]; then exec python3 -B oracle/compare.py; fi
if [[ ${1:-} == audit ]]; then exec python3 -B oracle/audit.py; fi
if [[ ${1:-} == recheck ]]; then exec python3 -B oracle/recheck.py; fi
if [[ ${1:-} == stock-failures ]]; then exec python3 -B oracle/stock_failures.py; fi
exec python3 -B oracle/check.py "$@"
