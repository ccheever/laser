#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-} == build ]]; then
    : "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
    export TMPDIR="${CARGO_TARGET_DIR:-$LASER_CACHE_DIR}/dt/tmp"
    mkdir -p "$TMPDIR"
    exec python3 -B oracle/combined.py "$@"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != k && ${1:-} != joined ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/dt/tmp"
mkdir -p "$TMPDIR"
case ${1:-} in
    seam) exec python3 -B oracle/seam_gate.py "${2:?shared module}" ;;
    bench) exec python3 -B oracle/check.py bench ;;
    ""|k|joined) exec python3 -B oracle/combined.py "$@" ;;
    *) exec python3 -B oracle/combined.py "$@" ;;
esac
