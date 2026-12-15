#!/bin/sh
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/cl_work"
if [ "${1:-}" = bench ]; then TMPDIR="${TMPDIR}_bench"; fi
if [ "${1:-}" = cross ]; then TMPDIR="${TMPDIR}_cross"; fi
mkdir -p "$TMPDIR"
exec python3 -Bu oracle/check.py "$@"
