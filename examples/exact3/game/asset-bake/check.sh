#!/bin/bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
cd "$(dirname "$0")"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_PROFILE_RELEASE_LTO=false TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
export S="$(mktemp -d "$TMPDIR/bake.XXXXXXXX")"
echo "$S"
python3 oracle/check.py "${1:-check}"
