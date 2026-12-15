#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [ "${1:-check}" != replay ]; then
    : "${K_PIN:?}" "${EXACT3_PIN:?}"
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
fi
: "${CARGO_TARGET_DIR:=$PWD/target}" "${LASER_CACHE_DIR:=$CARGO_TARGET_DIR/laser-cache}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_TARGET_DIR LASER_CACHE_DIR CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="${TMPDIR:-$CARGO_TARGET_DIR/tmp}"
mkdir -p "$TMPDIR"
python3 ../../base/refresh.py vendor/base
exec python3 oracle/check.py "$@"
