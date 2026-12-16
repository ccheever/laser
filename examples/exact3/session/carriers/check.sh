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
if [[ -z "${K_PIN:-${LASER_PIN:-}}" ]]; then
    export K_PIN=unidentified
else
    export K_PIN=${K_PIN:-$LASER_PIN}
fi
if [[ -z "${EXACT3_PIN:-}" && -n "$RUST_TREE" && -e "$RUST_TREE/.git" ]]; then
    export EXACT3_PIN=$(git -C "$RUST_TREE" rev-parse HEAD)
fi
export EXACT3_PIN=${EXACT3_PIN:-unidentified}
case "${1:-}" in
    build|bench|record|refresh|replay|pipe|pipe-opt|'') ;;
    *) echo 'usage: ./check.sh [build|bench|record|refresh|replay|pipe|pipe-opt]' >&2; exit 2 ;;
esac
if [[ "${1:-}" != build && ! -f "$RUST_TREE/session/src/carried.rs" ]]; then
    echo 'set RUST_TREE to the pinned Exact3 workspace' >&2
    exit 2
fi
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
python3 oracle/run.py "$@"
