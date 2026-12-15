#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -euo pipefail
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/../tiles"
mkdir -p "$S"
export TMPDIR="$S" TILES_ABI="$S/abi/tiles.rs" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == seeds ]]; then shift; exec oracle/seed.sh "$@"; fi
exec python3 oracle/check.py "$@"
