#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/webcheck"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ $# -eq 0 || $1 == check || $1 == interfaces ]]; then
    python3 -B oracle/interfaces.py
    if [[ ${1:-} == interfaces ]]; then exit 0; fi
fi
python3 -B oracle/check.py "$@"
