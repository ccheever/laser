#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
  old_target="${CARGO_TARGET_DIR:-}"
  source "$LANE_ROOT/lane-env.sh"
  export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
  if [[ -n "$old_target" ]]; then export CARGO_TARGET_DIR="$old_target"; fi
fi
export CARGO_NET_OFFLINE=true
cd "$(dirname "${BASH_SOURCE[0]}")"
export CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/web-output"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "${1:-check}"
