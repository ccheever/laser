#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [ "${1:-}" != build ]; then : "${RUST_TREE:?}"; fi
exec python3 -B oracle/check.py "$@"
