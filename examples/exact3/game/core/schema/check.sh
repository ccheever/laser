#!/usr/bin/env bash
set -euo pipefail
export SCHEMA_DIR="$(cd "$(dirname "$0")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export LASER="$(command -v "$LASER")" LASER_LEAN_CHECK="$(command -v "$LASER_LEAN_CHECK")"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-check} != build ]]; then
    export RUST_TREE="$(realpath "${RUST_TREE:?}")"
fi
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/schema.XXXXXXXX")"
cd "$TMPDIR"
echo "Schema results in $TMPDIR"
exec python3 "$SCHEMA_DIR/oracle/check.py" "${1:-check}"
