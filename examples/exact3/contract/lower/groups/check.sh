#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$CARGO_TARGET_DIR/lower_groups"
mkdir -p "$TMPDIR"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
