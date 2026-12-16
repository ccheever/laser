#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/tui/reload"
mkdir -p "$TMPDIR"
exec python3 -E -B oracle/focused_test.py reload
