#!/usr/bin/env bash
set -eo pipefail
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="${CARGO_TARGET_DIR:?}/at_sources"
mkdir -p "$TMPDIR"
if [[ -z ${AT_SDKROOT:-} && $(uname) == Darwin ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26*.sdk; do
        if [[ -d "$sdk" ]]; then export AT_SDKROOT="$sdk"; break; fi
    done
fi
exec python3 -B oracle/check.py "$@"
