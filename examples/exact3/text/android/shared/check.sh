#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"/..
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} == all ]]; then
    ./check.sh
    shift
fi
export TMPDIR="$CARGO_TARGET_DIR/ta-shared${TA_SUFFIX:-}"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$TMPDIR" && pwd)"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
exec python3 -Bu oracle/shared.py "$@"
