#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?point RUST_TREE to the pinned Rust checkout}"
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
