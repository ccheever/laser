#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    prior_target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    if [[ -n "${SES_INDEX_PIN:-}" ]]; then
        [[ "$SES_INDEX_PIN" = "$K_PIN" ]]
    fi
    if [[ -n "$prior_target" ]]; then
        export CARGO_TARGET_DIR="$prior_target"
    fi
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf "$scratch"' EXIT
    export CARGO_TARGET_DIR="$scratch/target"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
python3 -B oracle/run.py "$@"
