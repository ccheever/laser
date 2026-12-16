#!/bin/zsh
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "${0:A:h}/.."
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/forma-dtcg-tmp" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
export PYTHONPATH="oracle${PYTHONPATH:+:$PYTHONPATH}"
if [[ "${1:-}" == audit ]]; then shift; exec python3 oracle/group_audit.py dtcg "$@"; fi
exec python3 dtcg/oracle/slice.py
