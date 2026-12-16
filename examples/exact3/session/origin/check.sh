#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    requested=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR=${requested:-$CARGO_TARGET_DIR}
    export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE=${RUST_TREE:-${EXACT3_BASE:-}}
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR=${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}
export TMPDIR="$CARGO_TARGET_DIR/ses_origin"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} == mutant ]]; then exec python3 oracle/mutations.py "$@"; fi
exec python3 oracle/run.py "$@"
