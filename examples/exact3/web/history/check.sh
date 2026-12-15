#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/history" CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
if [[ "${1:-}" == differential ]]; then export TMPDIR="$TMPDIR/differential"; fi
if [[ "${1:-}" == bench ]]; then export TMPDIR="$TMPDIR/bench-run"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" == stock ]]; then exec python3 -B oracle/stock.py; fi
if [[ "${1:-}" == audit ]]; then shift; exec python3 -B oracle/audit.py "$@"; fi
exec python3 -B oracle/check.py "$@"
