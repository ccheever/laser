#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
if [ "${1:-all}" = all ]; then
    python3 -B dev/oracle/web_peer.py
fi
exec python3 -B dev/oracle/check.py "$@"
