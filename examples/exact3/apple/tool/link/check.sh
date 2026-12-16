#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export CARGO_TARGET_DIR="${target:-${CARGO_TARGET_DIR:?}}"
export TMPDIR="$CARGO_TARGET_DIR/link-job"
mkdir -p "$TMPDIR"
export LINK_LIB="$TMPDIR" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ $(uname) == Darwin && -z ${AT_SDKROOT:-} ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26*.sdk; do
        if [[ -d $sdk ]]; then export AT_SDKROOT="$sdk"; break; fi
    done
fi
if [[ ${1:-} == providers ]]; then exec python3 -B oracle/providers.py; fi
exec python3 -B oracle/check.py "$@"
