#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export CARGO_PROFILE_DEV_DEBUG=0 PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/tree.XXXXXXXX")"
echo "$TMPDIR"
cd "$TMPDIR"
python3 "$here/oracle/run.py" "${1:-check}"
