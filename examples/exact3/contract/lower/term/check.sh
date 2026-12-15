#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
