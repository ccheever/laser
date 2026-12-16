#!/usr/bin/env bash
# The whole check. Tools and trees come from the environment only:
# LASER, LASER_LEAN_CHECK, RUST_TREE (or EXACT3_BASE), CARGO_TARGET_DIR and
# LASER_CACHE_DIR; WORK_DIR is optional (a new temporary directory if unset).
set -eu
cd "$(dirname "$0")"
RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 tree}"
: "${LASER:?set LASER}"
: "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
: "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
WORK_DIR="${WORK_DIR:-$(mktemp -d)}"
mkdir -p "$WORK_DIR"
export RUST_TREE WORK_DIR TMPDIR="$WORK_DIR" CARGO_NET_OFFLINE=true
export LASER LASER_LEAN_CHECK CARGO_TARGET_DIR LASER_CACHE_DIR
export PYTHONDONTWRITEBYTECODE=1
# R2: a bare rustc cannot link thin-LTO rlibs on macOS; build them without LTO.
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 oracle/check.py "$@"
