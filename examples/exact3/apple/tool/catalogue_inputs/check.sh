#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export W="$CARGO_TARGET_DIR/at_catalogue_inputs"
mkdir -p "$W"
export TMPDIR="$W" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
if [[ $(uname) == Darwin ]]; then
    for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; do
        if [[ -d "$sdk" ]]; then export AT_SDKROOT="$sdk"; fi
    done
fi
exec python3 -B oracle/check.py "$@"
