#!/usr/bin/env bash
set -euo pipefail
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    caller_target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${caller_target:-$CARGO_TARGET_DIR}"
fi
cd "$(dirname "$0")/.."
work="$CARGO_TARGET_DIR/packages"
(
    export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
    export HOME="$work/home" CLANG_MODULE_CACHE_PATH="$work/home/clang" SWIFT_MODULECACHE_PATH="$work/home/swift"
    export EXACT_APPLE_CATALOGUE_CACHE="$work/home/catalogue" TMPDIR="${LANE_ROOT:-$work}/scratch"
    export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
    mkdir -p "$TMPDIR"
    cd "$work/tree"
    "$CARGO_TARGET_DIR/debug/exact-apple-tool" prebuild device
)
exec ./check.sh extended device
