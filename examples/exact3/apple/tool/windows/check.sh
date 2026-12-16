#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_NET_OFFLINE=true
export WINDOWS_WORK="$CARGO_TARGET_DIR/apple-windows"
mkdir -p "$WINDOWS_WORK"
export TMPDIR="$WINDOWS_WORK"
exec python3 -B oracle/check.py "$@"
