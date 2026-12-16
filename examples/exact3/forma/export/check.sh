#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/forma-export-tmp" PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="oracle${PYTHONPATH:+:$PYTHONPATH}"
mkdir -p "$TMPDIR"
case "${1:-}" in
  harvest) exec python3 oracle/group.py export harvest ;;
  audit) shift; exec python3 export/oracle/sweep.py export "$@" ;;
  *) exec python3 export/oracle/run.py "$@" ;;
esac
