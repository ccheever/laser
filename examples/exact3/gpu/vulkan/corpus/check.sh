#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${K_PIN:?}"
if [[ ${1:-} != replay ]]; then
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}" "${EXACT3_PIN:?}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
unset PYTHONOPTIMIZE
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
cd "$(dirname "$0")"
export S="$CARGO_TARGET_DIR/vulkan_corpus"
case ${1:-} in bench|replay|record) S="${S}_$1" ;; esac
mkdir -p "$S"
export TMPDIR="$S"
exec python3 oracle/corpus.py "$@"
