#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    requested_target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR=${requested_target:-$CARGO_TARGET_DIR}
    export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
fi
export RUST_TREE=${RUST_TREE:-${EXACT3_BASE:-}}
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    export CARGO_TARGET_DIR="$scratch/target"
fi
export LASER_CACHE_DIR=${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}
export K_PIN=${K_PIN:-$LASER_PIN}
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
python3 oracle/run.py "$@"
