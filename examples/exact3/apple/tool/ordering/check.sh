#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="${ORDER_WORK:-$CARGO_TARGET_DIR/ordering}"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
if [[ ${1:-} != build ]]; then export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"; fi
if [[ $(uname) = Darwin ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26*.sdk; do
        if [[ -d "$sdk" ]]; then export SDKROOT="$sdk"; break; fi
    done
fi
exec python3 -B oracle/check.py "$@"
