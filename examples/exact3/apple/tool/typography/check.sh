#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export PYTHONDONTWRITEBYTECODE=1
unset PYTHONOPTIMIZE
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/typography" LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TYPO_OUT="$TMPDIR/results"
mkdir -p "$TYPO_OUT" "$LASER_CACHE_DIR"
case ${1:-} in
    build|replay|sweep|bench|join) ;;
    *)
        if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then RUST_TREE="$LANE_ROOT/rust"; fi
        RUST_TREE=${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned checkout}}
        export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
        ;;
esac
case ${1:-} in
    integration) exec python3 -B oracle/adapter/linked.py "${@:2}" ;;
    swift|sweep|device|isolate|join)
        case $1 in
            swift) driver=probes ;;
            sweep) driver=sweeps ;;
            join) driver=join ;;
            *) driver=adapter/$1 ;;
        esac
        exec python3 -B "oracle/$driver.py" ;;
    *) exec python3 -B oracle/check.py "$@" ;;
esac
