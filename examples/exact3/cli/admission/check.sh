#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
exec python3 -B admission/oracle/check.py "$@"
