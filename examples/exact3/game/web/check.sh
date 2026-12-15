#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
export TMPDIR="$CARGO_TARGET_DIR/game_web"
mkdir -p "$TMPDIR"
exec python3 -u oracle/check.py "$@"
