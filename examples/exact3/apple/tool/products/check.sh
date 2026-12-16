#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    if [[ -n $target ]]; then export CARGO_TARGET_DIR=$target; fi
    export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
fi
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="${CARGO_TARGET_DIR:?}/apple-products"
mkdir -p "$TMPDIR"
if [[ $(uname) == Darwin ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; do
        if [[ -d "$sdk" ]]; then export AT_SDKROOT=$sdk; fi
    done
fi
if [[ ${1:-} == sweep ]]; then shift; exec python3 -B oracle/sweep.py "$@"; fi
exec python3 -B oracle/check.py "$@"
