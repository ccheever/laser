#!/usr/bin/env bash
set -euo pipefail
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/cl-params.XXXXXXXX")"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/k-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != replay && ${1:-} != library ]]; then
    : "${RUST_TREE:?set RUST_TREE or EXACT3_BASE}"
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
