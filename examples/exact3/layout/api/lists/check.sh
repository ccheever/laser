#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    case "${1:-check}" in
        source|build|vectors) ;;
        *) export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}" ;;
    esac
fi
set -u
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
export TMPDIR="$CARGO_TARGET_DIR/layout-lists"
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/gate.py "$@"
