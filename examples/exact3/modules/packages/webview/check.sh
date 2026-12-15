#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
  source "$LANE_ROOT/lane-env.sh"
  export RUST_TREE=${RUST_TREE:-"$LANE_ROOT/rust"}
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/wv"
mkdir -p "$TMPDIR"
if [[ ${1:-} == survey ]]; then exec python3 -B oracle/survey.py; fi
exec python3 -B oracle/run.py "$@"
