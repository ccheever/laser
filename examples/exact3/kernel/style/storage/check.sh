#!/bin/bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${LASER:?}"
export TMPDIR="$CARGO_TARGET_DIR/ks-storage-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B storage/oracle/driver.py "$@"
