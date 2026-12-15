#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
here="$(cd "$(dirname "$0")" && pwd)"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
cd "$RUST_TREE"
export RUST_TREE="$PWD"
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$here/oracle/check.py" "$@"
