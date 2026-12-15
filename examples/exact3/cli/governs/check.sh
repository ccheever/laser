#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
elif [ -z "${LASER:-}" ] && [ -f "${KPORT:-$HOME/k-port}/env.sh" ]; then
    source "${KPORT:-$HOME/k-port}/env.sh"
fi
cd "$(dirname "$0")"
RUST_TREE="${RUST_TREE:-${EXACT3_ROOT:-${LANE_ROOT:+$LANE_ROOT/rust}}}"
RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${RUST_TREE:?set RUST_TREE or EXACT3_BASE}"
: "${LASER:?set LASER}"
WORK_DIR="${WORK_DIR:-${LANE_ROOT:+$LANE_ROOT/scratch}}"
WORK_DIR="${WORK_DIR:-${TMPDIR:-/tmp}/cli-governs-work}"
mkdir -p "$WORK_DIR"
export RUST_TREE WORK_DIR TMPDIR="$WORK_DIR" CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$WORK_DIR/target}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$WORK_DIR/laser-cache}"
export PYTHONDONTWRITEBYTECODE=1
# R2: a bare rustc cannot link thin-LTO rlibs on macOS; build them without LTO.
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 oracle/check.py "$@"
