#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/order"
mkdir -p "$TMPDIR"
if [ "$(uname)" = Darwin ]; then
    candidate="$(xcrun --sdk macosx --show-sdk-path)"
    for sdk in "$(dirname "$candidate")"/MacOSX26*.sdk; do
        if [ -d "$sdk" ]; then export SDKROOT="$sdk"; break; fi
    done
fi
exec python3 -B oracle/check.py "$@"
