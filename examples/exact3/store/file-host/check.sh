#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" && -z "${RUST_TREE:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="$LANE_ROOT/rust"
    if [[ -d "$LANE_ROOT/scratch/cargo/registry" ]]; then
        export CARGO_HOME="$LANE_ROOT/scratch/cargo"
    fi
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/file_host_tmp"
mkdir -p "$TMPDIR"
export RUST_TEST_THREADS=2
case "${1:-}" in
    wasm) exec python3 -B oracle/portable.py ;;
    group) shift
        if [[ "$#" == 1 ]]; then exec python3 -B oracle/verified.py "$1"; fi
        export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/file_host_groups/$1"
        mkdir -p "$CARGO_TARGET_DIR"
        exec python3 -B oracle/group.py "$@" ;;
    core) exec python3 -B oracle/verified.py core ;;
    bench) exec python3 -B oracle/run.py "$@" ;;
    *) exec python3 -B oracle/combined.py "$@" ;;
esac
