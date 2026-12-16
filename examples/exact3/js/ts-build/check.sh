#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-$(git rev-parse --show-toplevel)/../rust}"
mkdir -p "$CARGO_TARGET_DIR/ts-build" "$LASER_CACHE_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/ts-build/run.XXXXXXXX")"
echo "$TMPDIR"
exec python3 oracle/check.py "$@"
