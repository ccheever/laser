#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/apple-gestures/$K_PIN"
if [[ ${1:-} == bench ]]; then export TMPDIR="$TMPDIR/bench"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
