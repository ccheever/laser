#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ ${1:-check} != build ]]; then export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"; fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
if [[ -n ${BUN:-} ]]; then export PATH="$(dirname "$BUN"):$PATH"; fi
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/looks.XXXXXXXX")
echo "Results in $TMPDIR"
exec python3 "$(dirname "$0")/oracle/check.py" "${1:-check}"
