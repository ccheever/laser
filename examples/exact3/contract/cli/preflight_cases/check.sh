#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
export TMPDIR="$CARGO_TARGET_DIR/preflight_cases"
mkdir -p "$TMPDIR"
export PYTHONPATH="$PWD/oracle"
python3 -B -c 'from check import main; main()' "$@"
