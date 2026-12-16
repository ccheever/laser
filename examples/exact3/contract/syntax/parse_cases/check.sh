#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
group=$(cd "$(dirname "$0")" && pwd)
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR="$CARGO_TARGET_DIR/parse_cases"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
echo "$here"
cd "$here"
python3 "$group/oracle/check.py" "$@"
