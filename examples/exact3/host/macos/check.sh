#!/usr/bin/env bash
set -euo pipefail
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/mac-check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
cd "$(dirname "$0")"
source oracle/sdk.sh
exec python3 -B oracle/check.py "$@"
