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
unset KS_GROUP
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B storage/oracle/focused.py --joined
fi
if [[ $# -ne 0 ]]; then
    exec python3 -B storage/oracle/join.py "$@"
fi
python3 -B storage/oracle/foundations.py
python3 -B storage/oracle/join.py
python3 -B storage/oracle/focused.py
python3 -B storage/oracle/collect.py
