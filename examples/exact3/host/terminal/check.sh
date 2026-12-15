#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/terminal-check"
mkdir -p "$TMPDIR"
source oracle/linker.sh
exec python3 -B oracle/check.py "$@"
