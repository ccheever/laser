#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
here=$(cd "$(dirname "$0")" && pwd -P)
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
export TMPDIR="$CARGO_TARGET_DIR/tools"
mkdir -p "$TMPDIR"
cd "$TMPDIR"
python3 -B "$here/oracle/run.py" "${1:-check}"
if [[ "${1:-check}" == check ]]; then
    python3 -B "$here/oracle/followup.py" check
fi
