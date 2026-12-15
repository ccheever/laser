#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$(mkdir -p "$CARGO_TARGET_DIR/webshared" && cd "$CARGO_TARGET_DIR/webshared" && pwd -P)"
mkdir -p "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
