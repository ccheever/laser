#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/cli-manifest"
mkdir -p "$TMPDIR"
unset EXACT_TYPESCRIPT_PLACEMENT EXACT_RUST_PLACEMENT EXACT_APPDROP_ORIGIN
python3 ../oracle/snapshot.py
exec python3 -u oracle/check.py "$@"
