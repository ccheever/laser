#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B shapes/oracle/run.py --joined
fi
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
if [[ ${1:-} == bench ]]; then
    export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/shapes-bench"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/shapes-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "${1:-}" in
    sweep) exec python3 -B shapes/oracle/sweep.py ;;
    build) unset RUST_TREE ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned reference}}" ;;
esac
exec python3 -B shapes/oracle/group.py "$@"
