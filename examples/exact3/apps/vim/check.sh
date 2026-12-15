#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/app-tmp"
mkdir -p "$TMPDIR"
python3 oracle/run.py "$@"
if [[ $# -eq 0 ]]; then python3 oracle/edges.py; fi
if [[ $# -eq 0 ]]; then python3 oracle/trace.py; fi
