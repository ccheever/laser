#!/bin/bash
# The coordinator supplies tools and trees. Source the lane only when present.
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
if [[ $(uname -s) == Darwin ]]; then
    # lld 21 cannot parse the arm64e.x1 targets in Apple's 27 SDK.
    sdk="$(xcode-select -p)/Platforms/MacOSX.platform/Developer/SDKs"
    library="$(cd / && pwd)Library/"
    for path in "$sdk"/*26*.sdk "${library}Developer/CommandLineTools/SDKs"/*26*.sdk; do
        if [[ -d "$path" ]]; then export SDKROOT="$path"; break; fi
    done
fi
exec python3 oracle/check.py "$@"
