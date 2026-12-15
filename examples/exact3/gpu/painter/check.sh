#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/gpu-painter/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/gpu/painter"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/gpu/painter" TMPDIR="$LANE_ROOT/scratch"
export RUSTUP_TOOLCHAIN=1.100.1
export PYTHONDONTWRITEBYTECODE=1
export PYTHONUNBUFFERED=1
export CFLAGS="-ffp-contract=off"
exec python3 oracle/check.py "$@"
