#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_PROFILE_RELEASE_LTO=false
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
cd "$(dirname "$0")"
case "${1:-}" in
    ""|isolated|integrate)
        python3 -B oracle/check.py "$@"
        exec python3 -B oracle/audit.py "$@" ;;
esac
exec python3 -B oracle/check.py "$@"
