#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export LASER_PIN="${LASER_PIN:-${K_PIN:?}}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/android-check.XXXXXXXX")
fi
export CARGO_TARGET_DIR
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
case "${1:-all}" in
    k|replay|joined) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}" ;;
esac
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
exec python3 -B oracle/check.py "$@"
