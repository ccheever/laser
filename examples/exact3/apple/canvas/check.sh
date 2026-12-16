#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONUNBUFFERED=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-canvas"
mkdir -p "$TMPDIR"
case "${1:-}" in
    bench) python3 -B oracle/run.py build; exec python3 -B oracle/bench.py ;;
    build|quick) exec python3 -B oracle/run.py "$@" ;;
    mutate) python3 -B ../oracle/group.py mutate; exec python3 -B oracle/sweep.py ;;
esac
python3 -B ../oracle/group.py "$@"
exec python3 -B oracle/run.py "$@"
