#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
if [ "${1:-}" = governs ]; then exec python3 -B process/oracle/governs.py; fi
exec python3 -B process/oracle/check.py "$@"
