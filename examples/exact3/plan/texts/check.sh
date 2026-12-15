#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="${TMPDIR:-$(dirname "$CARGO_TARGET_DIR")}" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ "${1:-}" == faults ]]; then
    shift
    exec python3 "$here/oracle/faults.py" --verify "$@"
fi
if [[ "${1:-}" != k-only ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned workspace}"
fi
exec python3 "$here/oracle/check.py" "$@"
