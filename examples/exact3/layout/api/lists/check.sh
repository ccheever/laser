#!/usr/bin/env bash
set -eo pipefail
set -u
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
export TMPDIR="$CARGO_TARGET_DIR/layout-lists"
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/gate.py "$@"
