#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B colors/oracle/run.py --joined
fi
export KS_GROUP=colors
if [[ ${1:-} == crate ]]; then
    shift
    exec ./check.sh "$@"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?}/colors-${1:-test}"
export TMPDIR="$CARGO_TARGET_DIR/tmp"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
python3 -B colors/oracle/local.py "$@"
if [[ $# == 0 ]]; then
    exec python3 -B colors/oracle/legacy.py
fi
