#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B gradients/oracle/run.py --joined
fi
if [[ ${1:-} == combined ]]; then
    export KS_GROUP=gradients
    exec ./check.sh
fi
if [[ ${1:-} != build ]]; then : "${RUST_TREE:?}"; fi
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/gradients"
export TMPDIR="$CARGO_TARGET_DIR/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
ulimit -c 0
exec python3 -B gradients/oracle/verify.py "$@"
