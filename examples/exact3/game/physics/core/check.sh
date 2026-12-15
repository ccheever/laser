#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:=${LANE_ROOT:?set RUST_TREE to the Exact3 checkout}/rust}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
export S="${PC_SCRATCH:-${CARGO_TARGET_DIR:?}/physics-core-check}"
mkdir -p "$S"
export S="$(cd "$S" && pwd -P)"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
