#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
if [[ "${1:-}" != build ]]; then
    : "${RUST_TREE:?set RUST_TREE for the oracle}"
fi
export TMPDIR="${TMPDIR:-$(dirname "$CARGO_TARGET_DIR")}" PYTHONDONTWRITEBYTECODE=1
# Link the standalone Rust oracle with native object code.
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
