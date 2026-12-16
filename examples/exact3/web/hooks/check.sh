#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}" CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/hookcheck"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
unset EXACT_CONTROL_AUDIT EXACT_CONTROL_WRITER_ABSENT
exec python3 -B oracle/check.py "$@"
