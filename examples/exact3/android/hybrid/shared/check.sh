#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"/..
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/shared/check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 shared/oracle/check.py "$@"
