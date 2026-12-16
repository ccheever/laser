#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    smoke|build|bench|record|check) ;;
    *) echo 'usage: ./check.sh [check|smoke|build|bench|record]' >&2; exit 2 ;;
esac
if [[ "$mode" != build ]]; then
    if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
        export RUST_TREE="$LANE_ROOT/rust"
    fi
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned reference}}"
fi
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/providers_check.py
fi
python3 oracle/check.py "$mode"
