#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/shapes-work"
if [[ "${1:-}" == dependencies ]]; then
    export TMPDIR="$CARGO_TARGET_DIR/shapes-dependencies"
fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B ../../base/refresh.py vendor/base
python3 -B ../../base/refresh.py ../vendor/base/006
case "${1:-check}" in
    replay|check|refresh|projection|project-bench)
        PYTHONPATH="$PWD/oracle" CARGO_PROFILE_DEV_DEBUG=0 python3 -B row/check.py "$@"
        if [[ "${1:-}" == projection || "${1:-}" == project-bench ]]; then exit 0; fi
        ;;
esac
exec python3 -B oracle/check.py "$@"
