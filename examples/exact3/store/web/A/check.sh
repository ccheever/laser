#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/web_a"
mkdir -p "$TMPDIR"
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
