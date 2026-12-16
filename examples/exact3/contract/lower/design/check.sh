#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ $# -eq 0 || $1 == loans ]]; then
    python3 -B "$(dirname "$0")/oracle/loans.py"
    if [[ $# -gt 0 ]]; then exit 0; fi
fi
if [[ $# -eq 0 || $1 == faults ]]; then
    python3 -B "$(dirname "$0")/oracle/faults.py"
    if [[ $# -gt 0 ]]; then exit 0; fi
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
