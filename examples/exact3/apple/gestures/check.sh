#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-$(basename "$PWD")"
mkdir -p "$TMPDIR"
if [ "$*" = motion ]; then exec python3 -B oracle/motion.py; fi
exec python3 -B ../oracle/group.py "$@"
