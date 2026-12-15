#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/hosted"
mkdir -p "$TMPDIR"
if [[ "$(uname)" == Darwin ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26*.sdk; do
        if [[ -d "$sdk" ]]; then export SDKROOT="$sdk"; break; fi
    done
fi
if [[ "$1" == --file ]]; then exec "$LASER" test "$2"; fi
exec python3 -B oracle/fast.py "$@"
