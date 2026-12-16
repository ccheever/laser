#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ -z ${RUST_TREE:-} && -n ${EXACT3_BASE:-} ]]; then export RUST_TREE="$EXACT3_BASE"; fi
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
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
