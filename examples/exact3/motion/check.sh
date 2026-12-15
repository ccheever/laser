#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export TMPDIR="$LANE_ROOT/scratch"
    export MOTION_RUST="$LANE_ROOT/rust"
else
    : "${MOTION_RUST:=$EXACT3_BASE}"
    export MOTION_RUST
    export LANE_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/motion.XXXXXXXX")"
    export TMPDIR="$LANE_ROOT/scratch"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    export LASER_CACHE_DIR="$TMPDIR/laser-cache"
    mkdir -p "$TMPDIR"
fi
set -eu
cd "$(dirname "$0")"
if [[ -d "/opt/homebrew/opt/llvm@22/bin" ]]; then
    export PATH="/opt/homebrew/opt/llvm@22/bin:$PATH"
fi
exec python3 -B oracle/check.py "$@"
