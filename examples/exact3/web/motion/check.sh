#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export RUSTUP_TOOLCHAIN="$(cd "$RUST_TREE" && rustup show active-toolchain | cut -d" " -f1)"
export TMPDIR="$CARGO_TARGET_DIR/wm"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
