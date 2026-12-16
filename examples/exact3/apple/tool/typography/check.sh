#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="${CARGO_TARGET_DIR:?}/typography"
mkdir -p "$TMPDIR"
if [[ ${1:-} == integration ]]; then exec python3 -B oracle/adapter/linked.py; fi
exec python3 -B oracle/check.py "$@"
