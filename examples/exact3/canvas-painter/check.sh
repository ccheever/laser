#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/canvas-painter/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/canvas-painter"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
export RUSTUP_TOOLCHAIN=1.100.1 PYTHONDONTWRITEBYTECODE=1 CFLAGS=-ffp-contract=off
exec python3 oracle/check.py "$@"
