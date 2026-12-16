#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
if [ "${1:-}" = transfers ]; then
    shift
    exec python3 -B admission/oracle/transfers.py "$@"
fi
if [ "${1:-}" = collector ]; then
    exec python3 -B admission/oracle/collect.py
fi
exec python3 -B admission/oracle/check.py "$@"
