#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export LASER_PIN="${LASER_PIN:-${K_PIN:?}}"
export KS_GROUP=colors
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B colors/oracle/run.py --joined
fi
if [[ ${1:-} == crate ]]; then
    shift
    exec ./check.sh "$@"
fi
case "${1:-}" in
    build) unset RUST_TREE ;;
    ""|bench) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned Rust source}}" ;;
    *) echo 'usage: check.sh [build|bench|crate]' >&2; exit 2 ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?}/colors-${1:-test}"
export TMPDIR="$CARGO_TARGET_DIR/tmp"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
python3 -B colors/oracle/local.py "$@"
if [[ $# == 0 ]]; then
    exec python3 -B colors/oracle/legacy.py
fi
