#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ ${1:-} != build && ${1:-} != replay && ${1:-} != mutant ]]; then : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 tree}"; fi
export S="$CARGO_TARGET_DIR/exact3/${PWD##*/}"
mkdir -p "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
# The macOS Python launcher may set SDKROOT even when the caller did not.
export CHECK_SDKROOT="${SDKROOT:-}"
exec python3 oracle/check.py "$@"
